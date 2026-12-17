use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows_sys::Win32::System::Threading::Sleep;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    keybd_event, mouse_event, GetAsyncKeyState, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, VK_LMENU, VK_RMENU, VK_SHIFT,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetForegroundWindow, PostMessageA, SendMessageA, SetCursorPos, SW_SHOWNORMAL, WM_KEYDOWN, WM_KEYUP,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP,
};

/// Clean OS-yielding sleep using Win32 `Sleep(ms)` with Windows' default timer quantum (15.625ms),
/// matching C# WinForms `Thread.Sleep(ms)` 1:1!
///
/// Why we intentionally do NOT call `timeBeginPeriod(1)`:
/// Classic Ragnarok Online (`ragexe`) polls its Win32 message queue once per frame (~16.67ms at 60 FPS).
/// With `timeBeginPeriod(1)`, `Sleep(1)` between `WM_LBUTTONDOWN` and `WM_LBUTTONUP` shrinks to ~1ms,
/// causing both DOWN and UP to land in the exact same `PeekMessage` drain and dropping ~90% of clicks!
/// Keeping Windows' default 15.6ms quantum guarantees every click straddles a frame boundary cleanly
/// (matching the ~32 registered clicks/sec sweet spot of C# EscobarTools with ~0% CPU usage).
#[inline]
pub fn precise_sleep_ms(ms: u64) {
    unsafe {
        Sleep(ms.min(u32::MAX as u64) as u32);
    }
}

#[inline]
pub fn is_vk_down(vk: u16) -> bool {
    if vk == 0 {
        return false;
    }
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

#[inline]
pub fn is_alt_down() -> bool {
    is_vk_down(VK_LMENU) || is_vk_down(VK_RMENU)
}

#[inline]
pub fn post_key_down(hwnd: isize, vk: u16) {
    if hwnd == 0 || vk == 0 {
        return;
    }
    unsafe {
        PostMessageA(hwnd as HWND, WM_KEYDOWN, vk as usize, 0);
    }
}

#[inline]
pub fn post_key_down_up(hwnd: isize, vk: u16) {
    if hwnd == 0 || vk == 0 {
        return;
    }
    unsafe {
        PostMessageA(hwnd as HWND, WM_KEYDOWN, vk as usize, 0);
        PostMessageA(hwnd as HWND, WM_KEYUP, vk as usize, 0);
    }
}

#[inline]
pub fn post_key_tap_1ms(hwnd: isize, vk: u16) {
    if hwnd == 0 || vk == 0 {
        return;
    }
    unsafe {
        PostMessageA(hwnd as HWND, WM_KEYDOWN, vk as usize, 0);
    }
    precise_sleep_ms(1);
    unsafe {
        PostMessageA(hwnd as HWND, WM_KEYUP, vk as usize, 0);
    }
}

/// Presses a key the player may still be holding: releases it first so the game sees a new press.
pub fn post_held_key_press(hwnd: isize, vk: u16) {
    if hwnd == 0 || vk == 0 {
        return;
    }
    let post = |msg| unsafe {
        PostMessageA(hwnd as HWND, msg, vk as usize, 0);
    };
    post(WM_KEYUP);
    precise_sleep_ms(5);
    post(WM_KEYDOWN);
    precise_sleep_ms(30);
    post(WM_KEYUP);
}

pub fn foreground_hwnd() -> isize {
    unsafe { GetForegroundWindow() as isize }
}

/// Any key or mouse button held right now (mouse movement does not count).
pub fn any_input_down() -> bool {
    (1u16..255).any(is_vk_down)
}

#[inline]
pub fn send_key_down_up(hwnd: isize, vk: u16) {
    if hwnd == 0 || vk == 0 {
        return;
    }
    unsafe {
        SendMessageA(hwnd as HWND, WM_KEYDOWN, vk as usize, 0);
    }
    precise_sleep_ms(1);
    unsafe {
        SendMessageA(hwnd as HWND, WM_KEYUP, vk as usize, 0);
    }
}

#[inline]
pub fn post_left_click(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        PostMessageA(hwnd as HWND, WM_LBUTTONDOWN, 0, 0);
    }
    precise_sleep_ms(1);
    unsafe {
        PostMessageA(hwnd as HWND, WM_LBUTTONUP, 0, 0);
    }
}

#[inline]
pub fn send_left_click(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        SendMessageA(hwnd as HWND, WM_LBUTTONDOWN, 0, 0);
    }
    precise_sleep_ms(1);
    unsafe {
        SendMessageA(hwnd as HWND, WM_LBUTTONUP, 0, 0);
    }
}

#[inline]
pub fn post_right_click(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        PostMessageA(hwnd as HWND, WM_RBUTTONDOWN, 0, 0);
    }
    precise_sleep_ms(1);
    unsafe {
        PostMessageA(hwnd as HWND, WM_RBUTTONUP, 0, 0);
    }
}

#[inline]
pub fn mouse_event_left_click() {
    let mut pt = POINT { x: 0, y: 0 };
    unsafe {
        GetCursorPos(&mut pt);
        mouse_event(MOUSEEVENTF_LEFTDOWN, pt.x, pt.y, 0, 0);
    }
    precise_sleep_ms(1);
    unsafe {
        mouse_event(MOUSEEVENTF_LEFTUP, pt.x, pt.y, 0, 0);
    }
}

pub fn cursor_flick_click(hwnd: isize, synchronous: bool) {
    let mut pt = POINT { x: 0, y: 0 };
    unsafe {
        if GetCursorPos(&mut pt) != 0 {
            SetCursorPos(pt.x - 1, pt.y - 1);
            if synchronous {
                send_left_click(hwnd);
            } else {
                post_left_click(hwnd);
            }
            SetCursorPos(pt.x, pt.y);
            return;
        }
    }
    if synchronous {
        send_left_click(hwnd);
    } else {
        post_left_click(hwnd);
    }
}

#[inline]
pub fn set_shift_key(down: bool) {
    let flags = if down {
        KEYEVENTF_EXTENDEDKEY
    } else {
        KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP
    };
    unsafe {
        keybd_event(VK_SHIFT as u8, 0x45, flags, 0);
    }
}

#[inline]
pub fn set_left_alt_key(down: bool) {
    let flags = if down {
        KEYEVENTF_EXTENDEDKEY
    } else {
        KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP
    };
    unsafe {
        keybd_event(VK_LMENU as u8, 0xA4, flags, 0);
    }
}

/// Polls currently pressed physical key (used for keybind capture widgets so ABNT2/NumPad/F-keys all work cleanly!).
pub fn poll_any_pressed_vk() -> Option<u16> {
    // Check common keys excluding mouse buttons (0x01..0x06) and generic modifiers (0x10..0x12)
    for vk in 0x08u16..=0xE2u16 {
        if matches!(vk, 0x0A..=0x0B | 0x0E..=0x12 | 0x15..=0x1A | 0x1C..=0x1F) {
            continue;
        }
        if is_vk_down(vk) {
            return Some(vk);
        }
    }
    None
}

pub fn play_wav_async(wav_bytes: &'static [u8]) {
    unsafe {
        PlaySoundW(
            wav_bytes.as_ptr() as *const u16,
            std::ptr::null_mut(),
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

pub fn open_url(url: &str) {
    let wide_op: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
    let wide_url: Vec<u16> = OsStr::new(url).encode_wide().chain(Some(0)).collect();
    unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            wide_op.as_ptr(),
            wide_url.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        );
    }
}
