use crate::assets;
use crate::engine::SharedState;
use crate::win32::input::play_wav_async;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NIIF_INFO, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, EnumWindows, GetCursorPos, GetMessageW, GetWindow, GetWindowThreadProcessId,
    IsIconic, IsWindowVisible, LoadIconW, PostMessageW, PostThreadMessageW, RegisterClassW,
    SetForegroundWindow, ShowWindow, TrackPopupMenu, TranslateMessage, GW_OWNER, IDI_APPLICATION,
    MF_CHECKED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED, MSG, SW_HIDE, SW_RESTORE, SW_SHOW,
    TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RIGHTBUTTON, WM_APP, WM_CLOSE, WM_COMMAND,
    WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_NULL, WM_QUIT, WM_RBUTTONUP, WM_USER, WNDCLASSW,
};

const WM_TRAY_CALLBACK: u32 = WM_APP + 20;
const WM_TRAY_UPDATE_TIP: u32 = WM_APP + 21;
const WM_TRAY_BALLOON: u32 = WM_APP + 22;
const NIN_BALLOONUSERCLICK: u32 = WM_USER + 5;
const TRAY_ICON_ID: u32 = 1;

const CMD_OPEN: usize = 1001;
const CMD_TOGGLE_BOT: usize = 1002;
const CMD_TOGGLE_HEAL: usize = 1003;
const CMD_EXIT: usize = 1004;
const CMD_MONITOR_HOUR: usize = 1005;
const CMD_MONITOR_PAUSE: usize = 1006;
const CMD_MONITOR_RESUME: usize = 1007;

static APP_HWND: AtomicIsize = AtomicIsize::new(0);
static TRAY_HWND: AtomicIsize = AtomicIsize::new(0);
/// Notice waiting for the tray window.
static BALLOON: Mutex<Option<Balloon>> = Mutex::new(None);
/// Text copied when the player clicks the notice on screen.
static BALLOON_COPY: Mutex<Option<String>> = Mutex::new(None);
static TRAY_THREAD_ID: AtomicU32 = AtomicU32::new(0);
static TRAY_CTX: OnceLock<TrayRuntime> = OnceLock::new();

struct Balloon {
    title: String,
    body: String,
    copy: Option<String>,
}

struct TrayRuntime {
    shared: Arc<SharedState>,
    egui_ctx: egui::Context,
}

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn fill_tip(dst: &mut [u16], text: &str) {
    dst.fill(0);
    let room = dst.len() - 1;
    for (i, u) in text.encode_utf16().take(room).enumerate() {
        dst[i] = u;
    }
}

unsafe fn show_pending_balloon(hwnd: HWND) {
    let Some(b) = BALLOON.lock().ok().and_then(|mut b| b.take()) else {
        return;
    };
    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ICON_ID;
    nid.uFlags = NIF_INFO;
    nid.dwInfoFlags = NIIF_INFO;
    fill_tip(&mut nid.szInfoTitle, &b.title);
    fill_tip(&mut nid.szInfo, &b.body);
    if let Ok(mut copy) = BALLOON_COPY.lock() {
        *copy = b.copy;
    }
    Shell_NotifyIconW(NIM_MODIFY, &nid);
}

/// Locates this process's visible top-level `eframe` window handle.
pub fn find_own_main_hwnd() -> isize {
    struct FindCtx {
        pid: u32,
        found: isize,
    }
    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam as *mut FindCtx);
        if IsWindowVisible(hwnd) == 0 || !GetWindow(hwnd, GW_OWNER).is_null() {
            return 1;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == ctx.pid {
            ctx.found = hwnd as isize;
            return 0;
        }
        1
    }
    let mut ctx = FindCtx {
        pid: unsafe { GetCurrentProcessId() },
        found: 0,
    };
    unsafe {
        EnumWindows(Some(enum_proc), &mut ctx as *mut FindCtx as LPARAM);
    }
    ctx.found
}

pub struct SystemTray {
    join_handle: Option<thread::JoinHandle<()>>,
}

impl SystemTray {
    pub fn start(shared: Arc<SharedState>, egui_ctx: egui::Context) -> Self {
        let _ = TRAY_CTX.set(TrayRuntime { shared, egui_ctx });
        let handle = thread::Builder::new()
            .name("escobar-tray".to_string())
            .spawn(|| unsafe {
                TRAY_THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);
                let hmod = GetModuleHandleW(std::ptr::null());
                let class_name = wide("EscobarToolsTrayClass");

                let wc = WNDCLASSW {
                    style: 0,
                    lpfnWndProc: Some(tray_wnd_proc),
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

                let hwnd = CreateWindowExW(
                    0,
                    class_name.as_ptr(),
                    class_name.as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    hmod,
                    std::ptr::null(),
                );
                if hwnd.is_null() {
                    return;
                }

                // Load embedded EscobarIcon.ico (resource ID 1 in release builds), fallback to default icon
                let mut hicon = LoadIconW(hmod, 1usize as *const u16);
                if hicon.is_null() {
                    hicon = LoadIconW(std::ptr::null_mut(), IDI_APPLICATION);
                }

                let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = hwnd;
                nid.uID = TRAY_ICON_ID;
                nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
                nid.uCallbackMessage = WM_TRAY_CALLBACK;
                nid.hIcon = hicon;
                fill_tip(&mut nid.szTip, "EscobarTools — Desligado");
                Shell_NotifyIconW(NIM_ADD, &nid);
                TRAY_HWND.store(hwnd as isize, Ordering::Release);
                // A notice may have been queued before the icon existed.
                show_pending_balloon(hwnd);

                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                    if msg.message == WM_TRAY_UPDATE_TIP {
                        if let Some(rt) = TRAY_CTX.get() {
                            let bot = rt.shared.main_active.load(Ordering::Relaxed);
                            let heal = rt.shared.heal_active.load(Ordering::Relaxed);
                            let tip = format!(
                                "EscobarTools — BOT {} | HEAL {}",
                                if bot { "ON" } else { "OFF" },
                                if heal { "ON" } else { "OFF" }
                            );
                            nid.uFlags = NIF_TIP;
                            fill_tip(&mut nid.szTip, &tip);
                            Shell_NotifyIconW(NIM_MODIFY, &nid);
                        }
                        continue;
                    }
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                TRAY_HWND.store(0, Ordering::Release);
                Shell_NotifyIconW(NIM_DELETE, &nid);
                DestroyWindow(hwnd);
            })
            .ok();

        Self { join_handle: handle }
    }

    /// False if the icon was not created: hiding the window then would leave no way back.
    pub fn is_ready() -> bool {
        TRAY_HWND.load(Ordering::Acquire) != 0
    }

    pub fn ensure_app_hwnd(&self) {
        if APP_HWND.load(Ordering::Relaxed) == 0 {
            let hwnd = find_own_main_hwnd();
            if hwnd != 0 {
                APP_HWND.store(hwnd, Ordering::Release);
            }
        }
    }

    pub fn hide_to_tray(&self) {
        self.ensure_app_hwnd();
        let hwnd = APP_HWND.load(Ordering::Acquire);
        if hwnd != 0 {
            unsafe {
                ShowWindow(hwnd as HWND, SW_HIDE);
            }
        }
    }

    /// Windows notification. Clicking it copies `copy` to the clipboard, without leaving the game.
    pub fn show_notice(title: &str, body: &str, copy: Option<String>) {
        if let Ok(mut b) = BALLOON.lock() {
            *b = Some(Balloon { title: title.to_string(), body: body.to_string(), copy });
        }
        let hwnd = TRAY_HWND.load(Ordering::Acquire);
        if hwnd != 0 {
            unsafe {
                PostMessageW(hwnd as HWND, WM_TRAY_BALLOON, 0, 0);
            }
        }
    }

    pub fn notify_status_changed() {
        let tid = TRAY_THREAD_ID.load(Ordering::Relaxed);
        if tid != 0 {
            unsafe {
                PostThreadMessageW(tid, WM_TRAY_UPDATE_TIP, 0, 0);
            }
        }
    }
}

impl Drop for SystemTray {
    fn drop(&mut self) {
        let tid = TRAY_THREAD_ID.swap(0, Ordering::SeqCst);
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

unsafe fn restore_main_window() {
    let hwnd = APP_HWND.load(Ordering::Acquire);
    if hwnd != 0 {
        ShowWindow(hwnd as HWND, SW_SHOW);
        if IsIconic(hwnd as HWND) != 0 {
            ShowWindow(hwnd as HWND, SW_RESTORE);
        }
        SetForegroundWindow(hwnd as HWND);
    }
    if let Some(rt) = TRAY_CTX.get() {
        rt.egui_ctx.request_repaint();
    }
}

unsafe fn show_tray_context_menu(tray_hwnd: HWND) {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }

    let (bot_on, heal_on) = TRAY_CTX
        .get()
        .map(|rt| {
            (
                rt.shared.main_active.load(Ordering::Relaxed),
                rt.shared.heal_active.load(Ordering::Relaxed),
            )
        })
        .unwrap_or((false, false));

    let lbl_open = wide("Abrir EscobarTools");
    let lbl_bot = wide(if bot_on { "BOT: Ligado (desligar)" } else { "BOT: Desligado (ligar)" });
    let lbl_heal = wide(if heal_on { "HEAL: Ligado (desligar)" } else { "HEAL: Desligado (ligar)" });
    let lbl_hour = wide("Monitor de Preços: pausar por 1 hora");
    let lbl_pause = wide("Monitor de Preços: pausar até eu retomar");
    let lbl_resume = wide("Monitor de Preços: retomar");
    let lbl_exit = wide("Sair");

    AppendMenuW(menu, MF_STRING, CMD_OPEN, lbl_open.as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
    AppendMenuW(
        menu,
        MF_STRING | if bot_on { MF_CHECKED } else { MF_UNCHECKED },
        CMD_TOGGLE_BOT,
        lbl_bot.as_ptr(),
    );
    AppendMenuW(
        menu,
        MF_STRING | if heal_on { MF_CHECKED } else { MF_UNCHECKED },
        CMD_TOGGLE_HEAL,
        lbl_heal.as_ptr(),
    );
    if let Some(m) = crate::monitor::get().filter(|m| !m.store().alerts.is_empty()) {
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        if m.is_paused() {
            AppendMenuW(menu, MF_STRING, CMD_MONITOR_RESUME, lbl_resume.as_ptr());
        } else {
            AppendMenuW(menu, MF_STRING, CMD_MONITOR_HOUR, lbl_hour.as_ptr());
            AppendMenuW(menu, MF_STRING, CMD_MONITOR_PAUSE, lbl_pause.as_ptr());
        }
    }
    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
    AppendMenuW(menu, MF_STRING, CMD_EXIT, lbl_exit.as_ptr());

    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    SetForegroundWindow(tray_hwnd);
    TrackPopupMenu(
        menu,
        TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON,
        pt.x,
        pt.y,
        0,
        tray_hwnd,
        std::ptr::null(),
    );
    PostMessageW(tray_hwnd, WM_NULL, 0, 0);
    DestroyMenu(menu);
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TRAY_CALLBACK => {
            let evt = (lparam & 0xFFFF) as u32;
            if evt == WM_LBUTTONUP || evt == WM_LBUTTONDBLCLK {
                restore_main_window();
            } else if evt == WM_RBUTTONUP {
                show_tray_context_menu(hwnd);
            } else if evt == NIN_BALLOONUSERCLICK {
                if let Some(text) = BALLOON_COPY.lock().ok().and_then(|c| c.clone()) {
                    crate::win32::desktop::copy_text(&text);
                }
            }
            0
        }
        WM_TRAY_BALLOON => {
            show_pending_balloon(hwnd);
            0
        }
        WM_COMMAND => {
            let cmd = wparam & 0xFFFF;
            match cmd {
                CMD_OPEN => restore_main_window(),
                CMD_TOGGLE_BOT => {
                    if let Some(rt) = TRAY_CTX.get() {
                        if rt.shared.main_active.load(Ordering::Relaxed) {
                            rt.shared.main_active.store(false, Ordering::SeqCst);
                            play_wav_async(assets::WAV_SPEECH_OFF);
                        } else if rt.shared.is_hot_connected() {
                            rt.shared.main_active.store(true, Ordering::SeqCst);
                            play_wav_async(assets::WAV_SPEECH_ON);
                        }
                        SystemTray::notify_status_changed();
                        rt.egui_ctx.request_repaint();
                    }
                }
                CMD_TOGGLE_HEAL => {
                    if let Some(rt) = TRAY_CTX.get() {
                        if rt.shared.heal_active.load(Ordering::Relaxed) {
                            rt.shared.heal_active.store(false, Ordering::SeqCst);
                            play_wav_async(assets::WAV_HEALING_OFF);
                        } else if rt.shared.is_hot_connected() {
                            rt.shared.heal_active.store(true, Ordering::SeqCst);
                            play_wav_async(assets::WAV_HEALING_ON);
                        }
                        SystemTray::notify_status_changed();
                        rt.egui_ctx.request_repaint();
                    }
                }
                CMD_MONITOR_HOUR | CMD_MONITOR_PAUSE | CMD_MONITOR_RESUME => {
                    if let Some(m) = crate::monitor::get() {
                        let _ = match cmd {
                            CMD_MONITOR_HOUR => m.pause(Some(60)),
                            CMD_MONITOR_PAUSE => m.pause(None),
                            _ => m.resume(),
                        };
                    }
                    if let Some(rt) = TRAY_CTX.get() {
                        rt.egui_ctx.request_repaint();
                    }
                }
                CMD_EXIT => {
                    if let Some(rt) = TRAY_CTX.get() {
                        rt.shared.main_active.store(false, Ordering::SeqCst);
                        rt.shared.heal_active.store(false, Ordering::SeqCst);
                        rt.shared.shutdown.store(true, Ordering::SeqCst);
                    }
                    let app_hwnd = APP_HWND.load(Ordering::Acquire);
                    if app_hwnd != 0 {
                        ShowWindow(app_hwnd as HWND, SW_SHOW);
                        PostMessageW(app_hwnd as HWND, WM_CLOSE, 0, 0);
                    }
                }
                _ => {}
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
