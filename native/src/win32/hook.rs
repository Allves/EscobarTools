use crate::assets;
use crate::engine::SharedState;
use crate::keys::WpfKey;
use crate::win32::input::{is_vk_down, play_wav_async, post_key_tap_1ms};
use crate::win32::tray::SystemTray;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU16, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
    PostMessageW, PostThreadMessageW, RegisterClassW, SetWindowsHookExW, TranslateMessage,
    UnhookWindowsHookEx, HHOOK, HWND_MESSAGE, KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_APP,
    WM_KEYDOWN, WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN, WM_SYSKEYUP, WNDCLASSW,
};

const LLKHF_INJECTED: u32 = 0x10;
const PRIORITY_PAUSE_WINDOW_MS: u64 = 500;
const WM_ESCOBAR_TOGGLE_WAKE: u32 = WM_APP + 1;

static START_TIME: OnceLock<Instant> = OnceLock::new();

fn now_ms() -> u64 {
    START_TIME
        .get_or_init(Instant::now)
        .elapsed()
        .as_millis() as u64
}

// Global lock-free hook state (WH_KEYBOARD_LL callbacks must execute in microseconds!)
static TOGGLE_MAIN_VK: AtomicU16 = AtomicU16::new(0x23); // VK_END
static TOGGLE_HEAL_VK: AtomicU16 = AtomicU16::new(0x23); // VK_END
static CAPTURE_MODE: AtomicBool = AtomicBool::new(false);

static MAIN_KEY_HELD: AtomicBool = AtomicBool::new(false);
static MAIN_TOGGLE_PENDING: AtomicBool = AtomicBool::new(false);
static HEAL_TOGGLE_PENDING: AtomicBool = AtomicBool::new(false);
static NOT_CONNECTED_WARN_PENDING: AtomicBool = AtomicBool::new(false);

static LAST_MAIN_TOGGLE_MS: AtomicU64 = AtomicU64::new(0);
static LAST_HEAL_TOGGLE_MS: AtomicU64 = AtomicU64::new(0);

static PRIO_VK_0: AtomicU16 = AtomicU16::new(0);
static PRIO_VK_1: AtomicU16 = AtomicU16::new(0);
static PRIO_VK_2: AtomicU16 = AtomicU16::new(0);
static PRIO_HELD_MASK: AtomicU32 = AtomicU32::new(0);
static PRIO_LAST_VK: AtomicU16 = AtomicU16::new(0);
static PRIO_LAST_PRESS_MS: AtomicU64 = AtomicU64::new(0);
static PRIO_DELAY_MS: AtomicU32 = AtomicU32::new(50);
static GAME_HWND: AtomicIsize = AtomicIsize::new(0);

static PRIO_RESEND_LOCK: Mutex<bool> = Mutex::new(false); // guards `_was_pressed`

static HOOK_THREAD_ID: AtomicU32 = AtomicU32::new(0);
static HOOK_MSG_HWND: AtomicIsize = AtomicIsize::new(0);
static HOOK_RUNTIME: OnceLock<HookRuntime> = OnceLock::new();

struct HookRuntime {
    shared: Arc<SharedState>,
    egui_ctx: egui::Context,
}

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

pub struct GlobalKeyboardHook {
    join_handle: Option<thread::JoinHandle<()>>,
}

impl GlobalKeyboardHook {
    pub fn start(shared: Arc<SharedState>, egui_ctx: egui::Context) -> Self {
        let _ = START_TIME.get_or_init(Instant::now);
        let _ = HOOK_RUNTIME.set(HookRuntime { shared, egui_ctx });

        let handle = thread::Builder::new()
            .name("escobar-kbd-hook".to_string())
            .spawn(move || unsafe {
                HOOK_THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);
                let hmod = GetModuleHandleW(std::ptr::null());

                // Create a dedicated hidden message-only window so PostMessageW NEVER drops wakeups!
                let class_name = wide("EscobarToolsHookMsgClass");
                let wc = WNDCLASSW {
                    style: 0,
                    lpfnWndProc: Some(hook_msg_wnd_proc),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: hmod,
                    hIcon: std::ptr::null_mut(),
                    hCursor: std::ptr::null_mut(),
                    hbrBackground: std::ptr::null_mut(),
                    lpszMenuName: std::ptr::null(),
                    lpszClassName: class_name.as_ptr(),
                };
                RegisterClassW(&wc);
                let msg_hwnd = CreateWindowExW(
                    0,
                    class_name.as_ptr(),
                    class_name.as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    HWND_MESSAGE,
                    std::ptr::null_mut(),
                    hmod,
                    std::ptr::null(),
                );
                if !msg_hwnd.is_null() {
                    HOOK_MSG_HWND.store(msg_hwnd as isize, Ordering::SeqCst);
                }

                let hhook: HHOOK =
                    SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), hmod, 0);
                if hhook.is_null() {
                    if !msg_hwnd.is_null() {
                        HOOK_MSG_HWND.store(0, Ordering::SeqCst);
                        DestroyWindow(msg_hwnd);
                    }
                    return;
                }

                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                    if msg.message == WM_ESCOBAR_TOGGLE_WAKE {
                        drain_pending_toggles_inner();
                        continue;
                    }
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                UnhookWindowsHookEx(hhook);
                if !msg_hwnd.is_null() {
                    HOOK_MSG_HWND.store(0, Ordering::SeqCst);
                    DestroyWindow(msg_hwnd);
                }
            })
            .ok();

        Self { join_handle: handle }
    }

    pub fn set_toggle_keys(main_key: WpfKey, heal_key: WpfKey) {
        TOGGLE_MAIN_VK.store(main_key.to_vk(), Ordering::Relaxed);
        TOGGLE_HEAL_VK.store(heal_key.to_vk(), Ordering::Relaxed);
        MAIN_KEY_HELD.store(false, Ordering::Relaxed);
    }

    pub fn set_capture_mode(capturing: bool) {
        CAPTURE_MODE.store(capturing, Ordering::Relaxed);
    }

    pub fn set_priority_keys(keys: [WpfKey; 3], delay_ms: u32) {
        let mut vks = [0u16; 3];
        let mut count = 0;
        for k in keys {
            if k.is_valid() {
                let vk = k.to_vk();
                if vk != 0 && !vks[..count].contains(&vk) {
                    vks[count] = vk;
                    count += 1;
                }
            }
        }
        PRIO_VK_0.store(vks[0], Ordering::Relaxed);
        PRIO_VK_1.store(vks[1], Ordering::Relaxed);
        PRIO_VK_2.store(vks[2], Ordering::Relaxed);
        PRIO_HELD_MASK.store(0, Ordering::Relaxed);
        PRIO_DELAY_MS.store(delay_ms, Ordering::Relaxed);
    }

    pub fn set_game_hwnd(hwnd: isize) {
        GAME_HWND.store(hwnd, Ordering::Relaxed);
    }

    pub fn take_not_connected_warn() -> bool {
        NOT_CONNECTED_WARN_PENDING.swap(false, Ordering::AcqRel)
    }

    /// Safety-net drain callable from the UI thread too.
    pub fn drain_pending_toggles() {
        drain_pending_toggles_inner();
    }

    /// Returns true if the hook already toggled MAIN within the last `window_ms` milliseconds.
    pub fn main_toggled_recently(window_ms: u64) -> bool {
        let last = LAST_MAIN_TOGGLE_MS.load(Ordering::Acquire);
        last > 0 && now_ms().saturating_sub(last) < window_ms
    }

    /// Returns true if the hook already toggled HEAL within the last `window_ms` milliseconds.
    pub fn heal_toggled_recently(window_ms: u64) -> bool {
        let last = LAST_HEAL_TOGGLE_MS.load(Ordering::Acquire);
        last > 0 && now_ms().saturating_sub(last) < window_ms
    }

    pub fn mark_main_toggled_now() {
        LAST_MAIN_TOGGLE_MS.store(now_ms(), Ordering::Release);
    }

    pub fn mark_heal_toggled_now() {
        LAST_HEAL_TOGGLE_MS.store(now_ms(), Ordering::Release);
    }

    /// Mirrors `KeyboardHookHelper.HandlePriorityKey()` 1:1:
    /// Pauses autopot/autobuff/autoswitch while any priority key is held or within 500ms of its last press,
    /// and re-sends the priority key cleanly to the game window after `priorityDelay` ms.
    pub fn handle_priority_key() -> bool {
        let vks = [
            PRIO_VK_0.load(Ordering::Relaxed),
            PRIO_VK_1.load(Ordering::Relaxed),
            PRIO_VK_2.load(Ordering::Relaxed),
        ];
        if vks[0] == 0 && vks[1] == 0 && vks[2] == 0 {
            return false;
        }

        let mask = PRIO_HELD_MASK.load(Ordering::Relaxed);
        let mut pressed_vk = if mask != 0 {
            let last = PRIO_LAST_VK.load(Ordering::Relaxed);
            if last != 0 {
                last
            } else if (mask & 1) != 0 {
                vks[0]
            } else if (mask & 2) != 0 {
                vks[1]
            } else {
                vks[2]
            }
        } else {
            0
        };

        if pressed_vk == 0 {
            for &vk in &vks {
                if vk != 0 && is_vk_down(vk) {
                    pressed_vk = vk;
                    break;
                }
            }
        }

        let is_down = pressed_vk != 0;
        let last_press = PRIO_LAST_PRESS_MS.load(Ordering::Relaxed);
        let in_window =
            last_press > 0 && now_ms().saturating_sub(last_press) < PRIORITY_PAUSE_WINDOW_MS;
        let should_pause = is_down || in_window;

        if let Ok(mut was_pressed) = PRIO_RESEND_LOCK.lock() {
            if is_down && !*was_pressed {
                *was_pressed = true;
                let delay = PRIO_DELAY_MS.load(Ordering::Relaxed);
                let hwnd = GAME_HWND.load(Ordering::Relaxed);
                drop(was_pressed);
                if delay > 0 {
                    thread::sleep(Duration::from_millis(delay as u64));
                }
                if hwnd != 0 {
                    post_key_tap_1ms(hwnd, pressed_vk);
                }
                return true;
            } else if !is_down {
                *was_pressed = false;
            }
        }

        should_pause
    }
}

fn drain_pending_toggles_inner() {
    let Some(rt) = HOOK_RUNTIME.get() else {
        return;
    };
    let mut changed = false;
    if MAIN_TOGGLE_PENDING.swap(false, Ordering::AcqRel) {
        LAST_MAIN_TOGGLE_MS.store(now_ms(), Ordering::Release);
        let was_on = rt.shared.main_active.load(Ordering::Relaxed);
        if was_on {
            rt.shared.main_active.store(false, Ordering::SeqCst);
            play_wav_async(assets::WAV_SPEECH_OFF);
            changed = true;
        } else if rt.shared.is_hot_connected() {
            rt.shared.main_active.store(true, Ordering::SeqCst);
            play_wav_async(assets::WAV_SPEECH_ON);
            changed = true;
        } else {
            NOT_CONNECTED_WARN_PENDING.store(true, Ordering::Release);
            changed = true;
        }
    }
    if HEAL_TOGGLE_PENDING.swap(false, Ordering::AcqRel) {
        LAST_HEAL_TOGGLE_MS.store(now_ms(), Ordering::Release);
        let was_on = rt.shared.heal_active.load(Ordering::Relaxed);
        if was_on {
            rt.shared.heal_active.store(false, Ordering::SeqCst);
            play_wav_async(assets::WAV_HEALING_OFF);
            changed = true;
        } else if rt.shared.is_hot_connected() {
            rt.shared.heal_active.store(true, Ordering::SeqCst);
            play_wav_async(assets::WAV_HEALING_ON);
            changed = true;
        } else {
            NOT_CONNECTED_WARN_PENDING.store(true, Ordering::Release);
            changed = true;
        }
    }
    if changed {
        SystemTray::notify_status_changed();
        rt.egui_ctx.request_repaint();
    }
}

unsafe extern "system" fn hook_msg_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_ESCOBAR_TOGGLE_WAKE {
        drain_pending_toggles_inner();
        return 0;
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

impl Drop for GlobalKeyboardHook {
    fn drop(&mut self) {
        let tid = HOOK_THREAD_ID.swap(0, Ordering::SeqCst);
        if tid != 0 {
            unsafe {
                PostThreadMessageW(tid, WM_QUIT, 0, 0);
            }
        }
        if let Some(h) = self.join_handle.take() {
            let _ = h.join();
        }
    }
}

unsafe extern "system" fn ll_keyboard_proc(n_code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    if n_code >= 0 && l_param != 0 {
        let kb = &*(l_param as *const KBDLLHOOKSTRUCT);
        let vk = kb.vkCode as u16;
        let is_down = w_param == WM_KEYDOWN as usize || w_param == WM_SYSKEYDOWN as usize;
        let is_up = w_param == WM_KEYUP as usize || w_param == WM_SYSKEYUP as usize;

        // 1. Track physical (non-injected) priority keys
        if (kb.flags & LLKHF_INJECTED) == 0 {
            let p0 = PRIO_VK_0.load(Ordering::Relaxed);
            let p1 = PRIO_VK_1.load(Ordering::Relaxed);
            let p2 = PRIO_VK_2.load(Ordering::Relaxed);
            let bit = if vk != 0 && vk == p0 {
                1u32
            } else if vk != 0 && vk == p1 {
                2u32
            } else if vk != 0 && vk == p2 {
                4u32
            } else {
                0u32
            };
            if bit != 0 {
                if is_down {
                    PRIO_HELD_MASK.fetch_or(bit, Ordering::Relaxed);
                    PRIO_LAST_VK.store(vk, Ordering::Relaxed);
                    PRIO_LAST_PRESS_MS.store(now_ms(), Ordering::Relaxed);
                } else if is_up {
                    PRIO_HELD_MASK.fetch_and(!bit, Ordering::Relaxed);
                }
            }
        }

        // 2. Global Toggle hotkeys (skip while user is capturing a new keybind in UI!)
        // Guards against OS key-repeat so holding the hotkey only toggles once per press.
        if !CAPTURE_MODE.load(Ordering::Relaxed) {
            let mut wake = false;
            let main_vk = TOGGLE_MAIN_VK.load(Ordering::Relaxed);
            let heal_vk = TOGGLE_HEAL_VK.load(Ordering::Relaxed);

            if is_down && main_vk != 0 && vk == main_vk {
                if !MAIN_KEY_HELD.swap(true, Ordering::AcqRel) {
                    MAIN_TOGGLE_PENDING.store(true, Ordering::Release);
                    wake = true;
                }
            } else if is_up {
                if main_vk != 0 && vk == main_vk {
                    MAIN_KEY_HELD.store(false, Ordering::Release);
                }
                if heal_vk != 0 && vk == heal_vk {
                    HEAL_TOGGLE_PENDING.store(true, Ordering::Release);
                    wake = true;
                }
            }

            if wake {
                let hwnd = HOOK_MSG_HWND.load(Ordering::Acquire);
                if hwnd != 0 {
                    PostMessageW(hwnd as HWND, WM_ESCOBAR_TOGGLE_WAKE, 0, 0);
                } else {
                    let tid = HOOK_THREAD_ID.load(Ordering::Relaxed);
                    if tid != 0 {
                        PostThreadMessageW(tid, WM_ESCOBAR_TOGGLE_WAKE, 0, 0);
                    }
                }
            }
        }
    }

    CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param)
}
