//! Clipboard, "open file" dialog and local time.
use std::path::PathBuf;
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::Foundation::GlobalFree;
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR, OPENFILENAMEW,
};

pub fn copy_text(text: &str) -> bool {
    const CF_UNICODETEXT: u32 = 13;
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return false;
        }
        EmptyClipboard();
        let mem = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2);
        let mut done = false;
        if !mem.is_null() {
            let dst = GlobalLock(mem) as *mut u16;
            if !dst.is_null() {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
                GlobalUnlock(mem);
                // On success the clipboard owns the memory.
                done = !SetClipboardData(CF_UNICODETEXT, mem as _).is_null();
            }
            if !done {
                GlobalFree(mem);
            }
        }
        CloseClipboard();
        done
    }
}

/// Blocks until the player picks a file or cancels; call it outside the UI thread.
pub fn pick_json_file() -> Option<PathBuf> {
    let filter: Vec<u16> = "Alertas (*.json)\0*.json\0\0".encode_utf16().collect();
    let mut path = [0u16; 1024];
    unsafe {
        let mut ofn: OPENFILENAMEW = std::mem::zeroed();
        ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.lpstrFilter = filter.as_ptr();
        ofn.lpstrFile = path.as_mut_ptr();
        ofn.nMaxFile = path.len() as u32;
        ofn.Flags = OFN_FILEMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR;
        if GetOpenFileNameW(&mut ofn) == 0 {
            return None;
        }
    }
    let len = path.iter().position(|&c| c == 0)?;
    Some(PathBuf::from(String::from_utf16_lossy(&path[..len])))
}

/// Local time minus UTC, in minutes.
pub fn utc_offset_min() -> i64 {
    const DAYLIGHT: u32 = 2;
    unsafe {
        let mut tz: TIME_ZONE_INFORMATION = std::mem::zeroed();
        let extra = if GetTimeZoneInformation(&mut tz) == DAYLIGHT { tz.DaylightBias } else { tz.StandardBias };
        -i64::from(tz.Bias + extra)
    }
}
