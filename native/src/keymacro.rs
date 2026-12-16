//! Macro Livre: player-defined key macros with millisecond timing.
//!
//! Server restriction, on purpose: this module only knows which *physical* key was pressed and
//! which window is in front. It never touches `SharedState`, `GameSnapshot` or process memory,
//! has no conditions, and every playback needs a physical key press (no endless toggle loop).
//! Keep it that way.

use crate::config::ClientDto;
use crate::keys::WpfKey;
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    CreateWaitableTimerExW, GetCurrentProcessId, GetCurrentThread, GetCurrentThreadId, OpenProcess,
    QueryFullProcessImageNameW, SetThreadPriority, SetWaitableTimer, Sleep, WaitForSingleObject,
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, INFINITE, PROCESS_QUERY_LIMITED_INFORMATION,
    THREAD_PRIORITY_HIGHEST, TIMER_ALL_ACCESS,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEINPUT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId, PostThreadMessageW,
    SetWindowsHookExW, UnhookWindowsHookEx, HHOOK, KBDLLHOOKSTRUCT, MSG, MSLLHOOKSTRUCT,
    WH_KEYBOARD_LL, WH_MOUSE_LL, WM_APP, WM_KEYDOWN, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_QUIT,
    WM_SYSKEYDOWN, WM_XBUTTONDOWN, WM_XBUTTONUP,
};

pub const MAX_REPEAT: u32 = 50;
pub const MAX_STEPS: usize = 200;
/// A loop with every delay at 0 would flood the game's message queue.
const MIN_CYCLE_MS: u32 = 5;

pub const VK_MBUTTON: u16 = 0x04;
pub const VK_XBUTTON1: u16 = 0x05;
pub const VK_XBUTTON2: u16 = 0x06;

// =========================================================================
// Configuration (saved inside the profile)
// =========================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Playback {
    #[default]
    Once,
    Repeat,
    WhileHeld,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Timing {
    /// Waits land on the exact millisecond, without accumulating drift.
    #[default]
    Exact,
    /// Same `Sleep` granularity an AHK script gets by default (~15.6 ms steps).
    Ahk,
}

/// An unknown value falls back to the default instead of discarding the player's macros.
fn timing_or_default<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Timing, D::Error> {
    let value = serde_json::Value::deserialize(d)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StepAction {
    #[default]
    Tap,
    Down,
    Up,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MacroStep {
    pub key: WpfKey,
    pub action: StepAction,
    /// How long a tap (or the click) stays pressed.
    pub hold_ms: u32,
    /// Wait after this step, before the next one.
    pub delay_ms: u32,
    pub click: bool,
}

impl Default for MacroStep {
    fn default() -> Self {
        Self {
            key: WpfKey::NONE,
            action: StepAction::Tap,
            hold_ms: 20,
            delay_ms: 50,
            click: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct KeyMacro {
    pub name: String,
    pub enabled: bool,
    pub trigger: WpfKey,
    /// 0 = keyboard trigger; otherwise a mouse button VK (middle, X1, X2).
    pub trigger_mouse: u16,
    /// Hide the original key press from the game (only the macro steps reach it).
    pub block_trigger: bool,
    pub playback: Playback,
    pub repeat: u32,
    #[serde(deserialize_with = "timing_or_default")]
    pub timing: Timing,
    pub steps: Vec<MacroStep>,
}

impl Default for KeyMacro {
    fn default() -> Self {
        Self {
            name: String::new(),
            enabled: true,
            trigger: WpfKey::NONE,
            trigger_mouse: 0,
            block_trigger: true,
            playback: Playback::Once,
            repeat: 2,
            timing: Timing::Exact,
            steps: vec![MacroStep::default(); 2],
        }
    }
}

impl KeyMacro {
    pub fn trigger_vk(&self) -> u16 {
        if self.trigger_mouse != 0 {
            self.trigger_mouse
        } else {
            self.trigger.to_vk()
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct KeyMacroConfig {
    pub toggle_key: WpfKey,
    pub macros: Vec<KeyMacro>,
}

// =========================================================================
// Playback (pure: everything external goes through `Env`)
// =========================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Key(u16, bool),
    Click(bool),
}

pub trait Env {
    fn emit(&mut self, ev: Event);
    fn wait(&mut self, ms: u32);
    fn aborted(&self) -> bool;
    fn trigger_held(&self) -> bool;
}

pub fn play<E: Env>(m: &KeyMacro, env: &mut E) {
    let mut held: Vec<Event> = Vec::new();
    let mut cycles = 0;
    while play_cycle(m, env, &mut held) {
        cycles += 1;
        let again = match m.playback {
            Playback::Once => false,
            Playback::Repeat => cycles < m.repeat.clamp(1, MAX_REPEAT),
            Playback::WhileHeld => env.trigger_held(),
        };
        if !again {
            break;
        }
    }
    // Whatever the reason for stopping, never leave a key stuck down.
    for ev in held.into_iter().rev() {
        env.emit(ev);
    }
}

/// Returns false when aborted. `held` keeps the release event of everything still pressed.
fn play_cycle<E: Env>(m: &KeyMacro, env: &mut E, held: &mut Vec<Event>) -> bool {
    let waited = Cell::new(0u32);
    let wait = |env: &mut E, ms: u32| {
        waited.set(waited.get().saturating_add(ms));
        if ms > 0 {
            env.wait(ms);
        }
        !env.aborted()
    };
    if env.aborted() {
        return false;
    }
    for s in m.steps.iter().take(MAX_STEPS) {
        let vk = s.key.to_vk();
        if vk != 0 {
            let up = Event::Key(vk, false);
            if s.action != StepAction::Up {
                env.emit(Event::Key(vk, true));
                if !held.contains(&up) {
                    held.push(up);
                }
            }
            if s.action == StepAction::Tap && !wait(env, s.hold_ms) {
                return false;
            }
            if s.action != StepAction::Down {
                env.emit(up);
                held.retain(|e| *e != up);
            }
        }
        if s.click {
            env.emit(Event::Click(true));
            held.push(Event::Click(false));
            if !wait(env, s.hold_ms) {
                return false;
            }
            env.emit(Event::Click(false));
            held.pop();
        }
        if (vk != 0 || s.click || s.delay_ms > 0) && !wait(env, s.delay_ms) {
            return false;
        }
    }
    let pad = MIN_CYCLE_MS.saturating_sub(waited.get());
    m.playback == Playback::Once || wait(env, pad)
}

/// Turns raw key events (vk, is_down, ms since start) into editable steps, keeping real timings.
pub fn steps_from_recording(events: &[(u16, bool, u32)]) -> Vec<MacroStep> {
    let evs: Vec<(WpfKey, bool, u32)> = events
        .iter()
        .map(|&(vk, down, t)| (WpfKey::from_vk(vk), down, t))
        .filter(|(k, _, _)| k.to_vk() != 0)
        .collect();
    let mut steps = Vec::new();
    let mut i = 0;
    while i < evs.len() && steps.len() < MAX_STEPS {
        let (key, down, t) = evs[i];
        let mut step = MacroStep {
            key,
            action: if down { StepAction::Down } else { StepAction::Up },
            hold_ms: 0,
            delay_ms: 0,
            click: false,
        };
        let mut end = t;
        if let Some(&(next, false, t_up)) = evs.get(i + 1) {
            if down && next == key {
                step.action = StepAction::Tap;
                step.hold_ms = t_up.saturating_sub(t);
                end = t_up;
                i += 1;
            }
        }
        i += 1;
        if let Some(&(_, _, t_next)) = evs.get(i) {
            step.delay_ms = t_next.saturating_sub(end);
        }
        steps.push(step);
    }
    steps
}

// =========================================================================
// Shared state between hook, runners and UI
// =========================================================================
struct Slot {
    def: KeyMacro,
    running: AtomicBool,
    stop: AtomicBool,
}

static ACTIVE: AtomicBool = AtomicBool::new(false);
static RECORDING: AtomicBool = AtomicBool::new(false);
static TOGGLE_VK: AtomicU32 = AtomicU32::new(0);
static TOGGLED_BY_KEY: AtomicBool = AtomicBool::new(false);
static SLOTS: RwLock<Vec<Arc<Slot>>> = RwLock::new(Vec::new());
static TARGETS: RwLock<Vec<String>> = RwLock::new(Vec::new());
static RECORDED: Mutex<Vec<(u16, bool, Instant)>> = Mutex::new(Vec::new());
static HOOK_THREAD: AtomicU32 = AtomicU32::new(0);
static HOOK_FAILED: AtomicBool = AtomicBool::new(false);
const WM_REFRESH_HOOKS: u32 = WM_APP + 20;

/// One bit per virtual key.
struct KeyBits([AtomicU64; 4]);

impl KeyBits {
    const fn new() -> Self {
        Self([
            AtomicU64::new(0),
            AtomicU64::new(0),
            AtomicU64::new(0),
            AtomicU64::new(0),
        ])
    }
    fn get(&self, vk: u16) -> bool {
        vk < 256 && self.0[vk as usize / 64].load(Ordering::Acquire) & (1 << (vk % 64)) != 0
    }
    /// Sets the bit and returns the previous value.
    fn set(&self, vk: u16, on: bool) -> bool {
        if vk >= 256 {
            return false;
        }
        let (word, bit) = (&self.0[vk as usize / 64], 1u64 << (vk % 64));
        let old = if on {
            word.fetch_or(bit, Ordering::AcqRel)
        } else {
            word.fetch_and(!bit, Ordering::AcqRel)
        };
        old & bit != 0
    }
    fn clear(&self) {
        for w in &self.0 {
            w.store(0, Ordering::Release);
        }
    }
}

/// Physical state only (injected events are ignored), so a macro that sends its own trigger
/// key neither re-triggers itself nor looks "released".
static PHYSICAL: KeyBits = KeyBits::new();
static SUPPRESSED: KeyBits = KeyBits::new();

pub fn configure(cfg: &KeyMacroConfig) {
    TOGGLE_VK.store(cfg.toggle_key.to_vk() as u32, Ordering::Release);
    let new: Vec<Arc<Slot>> = cfg
        .macros
        .iter()
        .filter(|m| m.enabled && m.trigger_vk() != 0)
        .map(|m| {
            Arc::new(Slot {
                def: m.clone(),
                running: AtomicBool::new(false),
                stop: AtomicBool::new(false),
            })
        })
        .collect();
    if let Ok(mut slots) = SLOTS.write() {
        for s in slots.iter() {
            s.stop.store(true, Ordering::Release);
        }
        *slots = new;
    }
    refresh_hooks();
}

/// Only windows of these executables can receive macros.
pub fn set_targets(servers: &[ClientDto]) {
    if let Ok(mut t) = TARGETS.write() {
        *t = servers.iter().map(|s| s.name.to_lowercase()).collect();
    }
    FOREGROUND_HWND.store(0, Ordering::Release);
}

pub fn is_active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

pub fn set_active(on: bool) {
    ACTIVE.store(on, Ordering::Release);
    if on {
        PHYSICAL.clear();
    }
    refresh_hooks();
}

/// True once after the player flipped ON/OFF with the hotkey (so the UI can play the sound).
pub fn take_toggled_by_key() -> bool {
    TOGGLED_BY_KEY.swap(false, Ordering::AcqRel)
}

pub fn hook_failed() -> bool {
    HOOK_FAILED.load(Ordering::Acquire)
}

pub fn start_recording() {
    if let Ok(mut r) = RECORDED.lock() {
        r.clear();
    }
    PHYSICAL.clear();
    RECORDING.store(true, Ordering::Release);
}

pub fn stop_recording() -> Vec<MacroStep> {
    RECORDING.store(false, Ordering::Release);
    let raw = RECORDED
        .lock()
        .map(|mut r| std::mem::take(&mut *r))
        .unwrap_or_default();
    let Some(start) = raw.first().map(|e| e.2) else {
        return Vec::new();
    };
    let events: Vec<_> = raw
        .iter()
        .map(|&(vk, down, t)| (vk, down, t.duration_since(start).as_millis() as u32))
        .collect();
    steps_from_recording(&events)
}

// =========================================================================
// Foreground window check (window + executable name; no memory access)
// =========================================================================
static FOREGROUND_HWND: AtomicIsize = AtomicIsize::new(0);
static FOREGROUND_IS_GAME: AtomicBool = AtomicBool::new(false);

fn game_in_foreground() -> bool {
    let hwnd = unsafe { GetForegroundWindow() } as isize;
    if hwnd == 0 {
        return false;
    }
    if FOREGROUND_HWND.load(Ordering::Acquire) == hwnd {
        return FOREGROUND_IS_GAME.load(Ordering::Acquire);
    }
    let is_game = window_exe_name(hwnd)
        .map(|n| TARGETS.read().map(|t| t.contains(&n)).unwrap_or(false))
        .unwrap_or(false);
    FOREGROUND_IS_GAME.store(is_game, Ordering::Release);
    FOREGROUND_HWND.store(hwnd, Ordering::Release);
    is_game
}

fn window_exe_name(hwnd: isize) -> Option<String> {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd as _, &mut pid);
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut buf = [0u16; 520];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(h);
        if ok == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]).to_lowercase();
        let file = path.rsplit('\\').next()?;
        Some(file.strip_suffix(".exe").unwrap_or(file).to_string())
    }
}

fn own_window_in_foreground() -> bool {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
        pid == GetCurrentProcessId()
    }
}

// =========================================================================
// Hooks
// =========================================================================
fn refresh_hooks() {
    let tid = HOOK_THREAD.load(Ordering::Acquire);
    if tid != 0 {
        unsafe {
            PostThreadMessageW(tid, WM_REFRESH_HOOKS, 0, 0);
        }
    }
}

fn wants_mouse_hook() -> bool {
    is_active()
        && SLOTS
            .read()
            .map(|s| s.iter().any(|m| m.def.trigger_mouse != 0))
            .unwrap_or(false)
}

pub struct KeyMacroHook {
    handle: Option<thread::JoinHandle<()>>,
}

impl KeyMacroHook {
    pub fn start() -> Self {
        let handle = thread::Builder::new()
            .name("escobar-keymacro-hook".to_string())
            .spawn(|| unsafe {
                SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
                let hmod = GetModuleHandleW(std::ptr::null());
                let kbd = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), hmod, 0);
                HOOK_FAILED.store(kbd.is_null(), Ordering::Release);
                // The mouse hook sees every mouse move, so it only exists while it is needed.
                let mut mouse: HHOOK = std::ptr::null_mut();
                HOOK_THREAD.store(GetCurrentThreadId(), Ordering::Release);

                let mut msg: MSG = std::mem::zeroed();
                loop {
                    let wants = wants_mouse_hook();
                    if wants && mouse.is_null() {
                        mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), hmod, 0);
                    } else if !wants && !mouse.is_null() {
                        UnhookWindowsHookEx(mouse);
                        mouse = std::ptr::null_mut();
                    }
                    if GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) <= 0 {
                        break;
                    }
                }
                HOOK_THREAD.store(0, Ordering::Release);
                if !kbd.is_null() {
                    UnhookWindowsHookEx(kbd);
                }
                if !mouse.is_null() {
                    UnhookWindowsHookEx(mouse);
                }
            })
            .ok();
        Self { handle }
    }
}

impl Drop for KeyMacroHook {
    fn drop(&mut self) {
        ACTIVE.store(false, Ordering::Release);
        let tid = HOOK_THREAD.load(Ordering::Acquire);
        if tid != 0 {
            unsafe {
                PostThreadMessageW(tid, WM_QUIT, 0, 0);
            }
            if let Some(h) = self.handle.take() {
                let _ = h.join();
            }
        }
    }
}

unsafe extern "system" fn keyboard_proc(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 && lp != 0 {
        let kb = &*(lp as *const KBDLLHOOKSTRUCT);
        const INJECTED: u32 = 0x10;
        if kb.flags & INJECTED == 0 {
            let down = wp as u32 == WM_KEYDOWN || wp as u32 == WM_SYSKEYDOWN;
            if on_physical(kb.vkCode as u16, down) {
                return 1;
            }
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wp, lp)
}

unsafe extern "system" fn mouse_proc(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 && lp != 0 {
        let msg = wp as u32;
        let down = msg == WM_MBUTTONDOWN || msg == WM_XBUTTONDOWN;
        if down || msg == WM_MBUTTONUP || msg == WM_XBUTTONUP {
            let ms = &*(lp as *const MSLLHOOKSTRUCT);
            const INJECTED: u32 = 0x01;
            if ms.flags & INJECTED == 0 {
                let vk = if msg == WM_MBUTTONDOWN || msg == WM_MBUTTONUP {
                    VK_MBUTTON
                } else if ms.mouseData >> 16 == 1 {
                    VK_XBUTTON1
                } else {
                    VK_XBUTTON2
                };
                if on_physical(vk, down) {
                    return 1;
                }
            }
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wp, lp)
}

/// Handles a physical press/release. Returns true when the event must be hidden from other apps.
fn on_physical(vk: u16, down: bool) -> bool {
    let was_down = PHYSICAL.set(vk, down);
    let edge = down && !was_down;

    if RECORDING.load(Ordering::Acquire) && own_window_in_foreground() {
        if edge || !down {
            if let Ok(mut r) = RECORDED.lock() {
                // A release without its press belongs to a key held before recording began.
                if down || r.iter().any(|e| e.0 == vk) {
                    r.push((vk, down, Instant::now()));
                }
            }
        }
        // Keep Space/Enter/Tab from pressing buttons in our own window while recording.
        return true;
    }

    if !down {
        return SUPPRESSED.set(vk, false);
    }
    if !edge {
        return SUPPRESSED.get(vk);
    }

    if vk as u32 == TOGGLE_VK.load(Ordering::Acquire) && game_in_foreground() {
        ACTIVE.fetch_xor(true, Ordering::AcqRel);
        TOGGLED_BY_KEY.store(true, Ordering::Release);
        refresh_hooks();
        return false;
    }
    if !is_active() || command_modifier_down(vk) || !game_in_foreground() {
        return false;
    }

    let mut block = false;
    if let Ok(slots) = SLOTS.read() {
        for slot in slots.iter().filter(|s| s.def.trigger_vk() == vk) {
            block |= slot.def.block_trigger;
            if !slot.running.swap(true, Ordering::AcqRel) {
                slot.stop.store(false, Ordering::Release);
                let s = slot.clone();
                let spawned = thread::Builder::new()
                    .name("escobar-keymacro-run".to_string())
                    .spawn(move || run_slot(s));
                if spawned.is_err() {
                    slot.running.store(false, Ordering::Release);
                }
            } else if slot.def.playback == Playback::Repeat {
                // Pressing again cancels the remaining repetitions.
                slot.stop.store(true, Ordering::Release);
            }
        }
    }
    if block {
        SUPPRESSED.set(vk, true);
    }
    block
}

/// Alt/Ctrl/Win combinations belong to Windows and the game.
fn command_modifier_down(trigger: u16) -> bool {
    [0xA2u16, 0xA3, 0xA4, 0xA5, 0x5B, 0x5C]
        .iter()
        .any(|&m| m != trigger && PHYSICAL.get(m))
}

// =========================================================================
// Runner
// =========================================================================
fn run_slot(slot: Arc<Slot>) {
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
    }
    let mut env = LiveEnv {
        slot: &slot,
        clock: PreciseClock::new(),
    };
    play(&slot.def, &mut env);
    slot.running.store(false, Ordering::Release);
}

struct LiveEnv<'a> {
    slot: &'a Slot,
    clock: PreciseClock,
}

impl Env for LiveEnv<'_> {
    fn emit(&mut self, ev: Event) {
        send_event(ev);
    }

    fn wait(&mut self, ms: u32) {
        match self.slot.def.timing {
            Timing::Ahk => unsafe { Sleep(ms) },
            Timing::Exact => {
                // Slices keep long waits cancellable; the deadline absorbs any slice error.
                let mut left = ms;
                while left > 0 && !self.aborted() {
                    let slice = left.min(10);
                    self.clock.advance(slice);
                    left -= slice;
                }
            }
        }
    }

    fn aborted(&self) -> bool {
        self.slot.stop.load(Ordering::Acquire) || !is_active() || !game_in_foreground()
    }

    fn trigger_held(&self) -> bool {
        PHYSICAL.get(self.slot.def.trigger_vk())
    }
}

/// Deadline-based waiting: a high-resolution timer for most of the wait and a short spin at the
/// end. Does not call `timeBeginPeriod`, which the other loops rely on staying at the default.
struct PreciseClock {
    timer: HANDLE,
    deadline: Cell<Instant>,
}

const SPIN: Duration = Duration::from_micros(700);

impl PreciseClock {
    fn new() -> Self {
        Self {
            timer: unsafe {
                CreateWaitableTimerExW(
                    std::ptr::null(),
                    std::ptr::null(),
                    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                    TIMER_ALL_ACCESS,
                )
            },
            deadline: Cell::new(Instant::now()),
        }
    }

    fn advance(&self, ms: u32) {
        let now = Instant::now();
        let mut deadline = self.deadline.get() + Duration::from_millis(ms as u64);
        if deadline < now {
            // Fell behind (system hiccup): resume from now instead of rushing to catch up.
            deadline = now + Duration::from_millis(ms as u64);
        }
        self.deadline.set(deadline);

        let coarse = deadline.saturating_duration_since(now).saturating_sub(SPIN);
        // Null on Windows older than 10 1803: the spin below still gives the right timing.
        if !coarse.is_zero() && !self.timer.is_null() {
            let due = -((coarse.as_nanos() / 100) as i64);
            unsafe {
                if SetWaitableTimer(self.timer, &due, 0, None, std::ptr::null(), 0) != 0 {
                    WaitForSingleObject(self.timer, INFINITE);
                }
            }
        }
        while Instant::now() < deadline {
            std::hint::spin_loop();
        }
    }
}

impl Drop for PreciseClock {
    fn drop(&mut self) {
        if !self.timer.is_null() {
            unsafe {
                CloseHandle(self.timer);
            }
        }
    }
}

fn is_extended(vk: u16) -> bool {
    matches!(vk, 0x21..=0x28 | 0x2C..=0x2E | 0x5B..=0x5D | 0x6F | 0x90 | 0xA3 | 0xA5)
}

/// Sends through the system input queue with both VK and scan code.
fn send_event(ev: Event) {
    let input = match ev {
        Event::Key(vk, down) => {
            let mut flags = if down { 0 } else { KEYEVENTF_KEYUP };
            if is_extended(vk) {
                flags |= KEYEVENTF_EXTENDEDKEY;
            }
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: vk,
                        wScan: unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16,
                        dwFlags: flags,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            }
        }
        Event::Click(down) => INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: 0,
                    dwFlags: if down { MOUSEEVENTF_LEFTDOWN } else { MOUSEEVENTF_LEFTUP },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
    };
    unsafe {
        SendInput(1, &input, std::mem::size_of::<INPUT>() as i32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct FakeEnv {
        now: u32,
        log: Vec<(u32, Event)>,
        release_at: u32,
        abort_at: Option<u32>,
    }

    impl Env for FakeEnv {
        fn emit(&mut self, ev: Event) {
            self.log.push((self.now, ev));
        }
        fn wait(&mut self, ms: u32) {
            self.now += ms;
        }
        fn aborted(&self) -> bool {
            self.abort_at.is_some_and(|t| self.now >= t)
        }
        fn trigger_held(&self) -> bool {
            self.now < self.release_at
        }
    }

    fn tap(name: &str, hold_ms: u32, delay_ms: u32) -> MacroStep {
        MacroStep {
            key: WpfKey::from_name(name),
            hold_ms,
            delay_ms,
            ..Default::default()
        }
    }

    fn mac(playback: Playback, steps: Vec<MacroStep>) -> KeyMacro {
        KeyMacro {
            playback,
            steps,
            ..Default::default()
        }
    }

    const S: u16 = 0x53;
    const C: u16 = 0x43;

    #[test]
    fn sequence_uses_configured_times() {
        let mut second = tap("C", 10, 0);
        second.click = true;
        let mut env = FakeEnv::default();
        play(&mac(Playback::Once, vec![tap("S", 20, 50), second]), &mut env);
        assert_eq!(
            env.log,
            vec![
                (0, Event::Key(S, true)),
                (20, Event::Key(S, false)),
                (70, Event::Key(C, true)),
                (80, Event::Key(C, false)),
                (80, Event::Click(true)),
                (90, Event::Click(false)),
            ]
        );
    }

    #[test]
    fn repeat_and_hold_stop_when_expected() {
        let count = |env: &FakeEnv| env.log.iter().filter(|e| e.1 == Event::Key(S, true)).count();

        let mut m = mac(Playback::Repeat, vec![tap("S", 0, 10)]);
        m.repeat = 3;
        let mut env = FakeEnv::default();
        play(&m, &mut env);
        assert_eq!(count(&env), 3);

        m.repeat = u32::MAX;
        let mut env = FakeEnv::default();
        play(&m, &mut env);
        assert_eq!(count(&env), MAX_REPEAT as usize);

        let mut env = FakeEnv { release_at: 25, ..Default::default() };
        play(&mac(Playback::WhileHeld, vec![tap("S", 0, 10)]), &mut env);
        assert_eq!(count(&env), 3);

        // Zero delays must still advance time, or a held key would flood the game.
        let mut env = FakeEnv { release_at: 20, ..Default::default() };
        play(&mac(Playback::WhileHeld, vec![tap("S", 0, 0)]), &mut env);
        assert_eq!(count(&env), 4);
    }

    #[test]
    fn abort_releases_everything_still_pressed() {
        let mut down = tap("LShift", 0, 10);
        down.key = WpfKey(116);
        down.action = StepAction::Down;
        let mut env = FakeEnv { abort_at: Some(15), ..Default::default() };
        play(&mac(Playback::Once, vec![down, tap("S", 20, 50), tap("C", 20, 0)]), &mut env);
        let mut pressed: Vec<u16> = Vec::new();
        for (_, ev) in &env.log {
            match *ev {
                Event::Key(vk, true) => pressed.push(vk),
                Event::Key(vk, false) => pressed.retain(|v| *v != vk),
                _ => {}
            }
        }
        assert!(pressed.is_empty(), "stuck keys: {pressed:?}");
        assert!(!env.log.iter().any(|e| e.1 == Event::Key(C, true)));
    }

    #[test]
    fn recording_keeps_timing_and_overlaps() {
        let steps = steps_from_recording(&[(S, true, 0), (S, false, 35), (C, true, 100), (C, false, 120)]);
        assert_eq!(steps, vec![tap("S", 35, 65), tap("C", 20, 0)]);

        // S held while C is tapped
        let steps = steps_from_recording(&[(S, true, 0), (C, true, 10), (C, false, 30), (S, false, 50)]);
        let actions: Vec<_> = steps.iter().map(|s| (s.action, s.hold_ms, s.delay_ms)).collect();
        assert_eq!(
            actions,
            vec![
                (StepAction::Down, 0, 10),
                (StepAction::Tap, 20, 20),
                (StepAction::Up, 0, 0),
            ]
        );
    }

    #[test]
    fn config_roundtrip_and_defaults() {
        let cfg = KeyMacroConfig {
            toggle_key: WpfKey::from_name("Insert"),
            macros: vec![mac(Playback::WhileHeld, vec![tap("S", 5, 7)])],
        };
        let json = serde_json::to_string(&cfg).unwrap();
        assert_eq!(serde_json::from_str::<KeyMacroConfig>(&json).unwrap(), cfg);
        assert_eq!(
            serde_json::from_str::<KeyMacroConfig>("{}").unwrap(),
            KeyMacroConfig::default()
        );
        let odd: KeyMacro = serde_json::from_str(r#"{"name":"A","timing":"other"}"#).unwrap();
        assert_eq!((odd.name.as_str(), odd.timing), ("A", Timing::Exact));
    }

    #[test]
    fn precise_clock_does_not_drift() {
        let clock = PreciseClock::new();
        let start = Instant::now();
        let mut worst = Duration::ZERO;
        for i in 1..=100u32 {
            clock.advance(10);
            let ideal = start + Duration::from_millis(10 * i as u64);
            worst = worst.max(Instant::now().saturating_duration_since(ideal));
        }
        let total = start.elapsed();
        println!("100 x 10ms = {total:?}, worst lateness {worst:?}");
        assert!(total >= Duration::from_millis(999), "too fast: {total:?}");
        assert!(total < Duration::from_millis(1100), "drifted: {total:?}");
    }
}
