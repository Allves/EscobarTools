//! Small local log (`EscobarTools.log`, next to the exe). Never leaves the computer.

use crate::config::{app_base_dir, APP_VERSION};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;
use windows_sys::Win32::Foundation::SYSTEMTIME;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

const LOG_FILE: &str = "EscobarTools.log";
const PREVIOUS_LOG_FILE: &str = "EscobarTools.1.log";
const MAX_BYTES: u64 = 256 * 1024;

static LOCK: Mutex<()> = Mutex::new(());

pub fn write(msg: &str) {
    if cfg!(test) {
        return;
    }
    // A panic while the lock is held must not stop the panic itself from being logged.
    let _guard = LOCK.try_lock();
    append(&app_base_dir(), msg, MAX_BYTES);
}

/// Records the reason before the app closes on an internal error.
pub fn install_panic_hook() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        write(&format!("ERRO FATAL na thread '{}': {info}", thread.name().unwrap_or("?")));
        default(info);
    }));
    write(&format!("Iniciado {APP_VERSION}"));
}

fn append(dir: &Path, msg: &str, max_bytes: u64) {
    let path = dir.join(LOG_FILE);
    if fs::metadata(&path).is_ok_and(|m| m.len() >= max_bytes) {
        let _ = fs::rename(&path, dir.join(PREVIOUS_LOG_FILE));
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{} {msg}", timestamp());
    }
}

fn timestamp() -> String {
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_rotates_and_keeps_one_previous_file() {
        let dir = std::env::temp_dir().join("escobar_test_log");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        append(&dir, "primeira", 10);
        append(&dir, "segunda", 10);
        assert!(fs::read_to_string(dir.join(PREVIOUS_LOG_FILE)).unwrap().contains("primeira"));
        let current = fs::read_to_string(dir.join(LOG_FILE)).unwrap();
        assert!(current.contains("segunda") && !current.contains("primeira"));
        let _ = fs::remove_dir_all(&dir);
    }
}
