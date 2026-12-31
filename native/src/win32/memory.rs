use crate::config::{ClientDto, MAX_BUFF_SLOTS, OPEN_CHAT_ADDRESS};
use std::collections::HashMap;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use windows_sys::Win32::Foundation::{CloseHandle, BOOL, HANDLE, HWND, INVALID_HANDLE_VALUE, LPARAM};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_VM_READ};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindow, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
    IsWindow, IsWindowVisible, GW_OWNER,
};

#[derive(Debug, Clone)]
pub struct RunningProcess {
    pub pid: u32,
    pub process_name: String, // without ".exe"
    #[allow(dead_code)]
    pub window_title: String,
    pub hwnd: isize,
}

impl RunningProcess {
    pub fn display_label(&self) -> String {
        format!("{}.exe - {}", self.process_name, self.pid)
    }
}

/// Centralized snapshot of the Ragnarok client memory, read in bulk (~5 tiny syscalls per tick)
/// and shared lock-free / RwLock across all automation workers and the UI HUD!
#[derive(Debug, Clone)]
pub struct GameSnapshot {
    pub connected: bool,
    /// The game is open but the addresses do not hold HP/SP (`connected` is false then).
    pub bad_addresses: bool,
    #[allow(dead_code)]
    pub pid: u32,
    pub hwnd: isize,
    #[allow(dead_code)]
    pub process_name: String,
    pub character_name: String,
    pub current_map: String,
    pub current_hp: u32,
    pub max_hp: u32,
    pub current_sp: u32,
    pub max_sp: u32,
    pub open_chat: bool,
    pub status_slots: [u32; MAX_BUFF_SLOTS],
}

impl Default for GameSnapshot {
    fn default() -> Self {
        Self {
            connected: false,
            bad_addresses: false,
            pid: 0,
            hwnd: 0,
            process_name: String::new(),
            character_name: String::new(),
            current_map: String::new(),
            current_hp: 0,
            max_hp: 0,
            current_sp: 0,
            max_sp: 0,
            open_chat: false,
            status_slots: [u32::MAX; MAX_BUFF_SLOTS],
        }
    }
}

impl GameSnapshot {
    pub fn is_hp_below(&self, percent: u32) -> bool {
        if self.max_hp == 0 || percent == 0 {
            return false;
        }
        (self.current_hp as u64) * 100 < (percent as u64) * (self.max_hp as u64)
    }

    pub fn is_hp_above(&self, percent: u32) -> bool {
        if self.max_hp == 0 || percent == 0 {
            return false;
        }
        (self.current_hp as u64) * 100 > (percent as u64) * (self.max_hp as u64)
    }

    pub fn is_sp_below(&self, percent: u32) -> bool {
        if self.max_sp == 0 || percent == 0 {
            return false;
        }
        (self.current_sp as u64) * 100 < (percent as u64) * (self.max_sp as u64)
    }

    pub fn is_sp_above(&self, percent: u32) -> bool {
        if self.max_sp == 0 || percent == 0 {
            return false;
        }
        (self.current_sp as u64) * 100 > (percent as u64) * (self.max_sp as u64)
    }

    pub fn has_status(&self, status_id: u32) -> bool {
        for (i, &slot) in self.status_slots.iter().enumerate() {
            if slot == u32::MAX {
                continue;
            }
            if i == 0 && slot == 0 {
                continue;
            }
            if slot == status_id {
                return true;
            }
        }
        false
    }

    /// Checks status slots starting at index 0, returning active status IDs (skipping u32::MAX and slot 0 == 0).
    pub fn active_statuses(&self) -> impl Iterator<Item = u32> + '_ {
        self.status_slots
            .iter()
            .enumerate()
            .filter_map(|(i, &slot)| {
                if slot == u32::MAX || (i == 0 && slot == 0) {
                    None
                } else {
                    Some(slot)
                }
            })
    }

    pub fn hp_ratio(&self) -> f32 {
        if self.max_hp == 0 {
            0.0
        } else {
            (self.current_hp as f32 / self.max_hp as f32).clamp(0.0, 1.0)
        }
    }

    pub fn sp_ratio(&self) -> f32 {
        if self.max_sp == 0 {
            0.0
        } else {
            (self.current_sp as f32 / self.max_sp as f32).clamp(0.0, 1.0)
        }
    }
}

pub struct GameClient {
    handle: HANDLE,
    #[allow(dead_code)]
    pub pid: u32,
    pub hwnd: isize,
    #[allow(dead_code)]
    pub process_name: String,
    pub hp_addr: usize,
    pub name_addr: usize,
    pub map_addr: usize,
    pub status_addr: usize,
    pub open_chat_addr: usize,
    // Reusable scratch buffers (zero heap allocation during polling!)
    vitals_buf: [u8; 16],
    status_buf: [u8; MAX_BUFF_SLOTS * 4],
    str_buf: [u8; 40],
}

unsafe impl Send for GameClient {}

impl Drop for GameClient {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                CloseHandle(self.handle);
            }
            self.handle = std::ptr::null_mut();
        }
    }
}

impl GameClient {
    pub fn attach(proc_info: &RunningProcess, servers: &[ClientDto]) -> Result<Self, String> {
        // Read-only: the game's memory is never written.
        let handle = unsafe { OpenProcess(PROCESS_VM_READ, 0, proc_info.pid) };
        if handle.is_null() {
            return Err(format!(
                "Não foi possível abrir o processo {} (PID {}). Execute o EscobarTools como Administrador.",
                proc_info.process_name, proc_info.pid
            ));
        }

        let mut client = Self {
            handle,
            pid: proc_info.pid,
            hwnd: proc_info.hwnd,
            process_name: proc_info.process_name.clone(),
            hp_addr: 0,
            name_addr: 0,
            map_addr: 0,
            status_addr: 0,
            open_chat_addr: OPEN_CHAT_ADDRESS,
            vitals_buf: [0u8; 16],
            status_buf: [0xFFu8; MAX_BUFF_SLOTS * 4],
            str_buf: [0u8; 40],
        };

        // Pick first matching server definition whose HP address reads > 0 (fallback to first matching name)
        let matching: Vec<&ClientDto> = servers
            .iter()
            .filter(|s| s.name.eq_ignore_ascii_case(&proc_info.process_name))
            .collect();

        let chosen = matching
            .iter()
            .copied()
            .find(|s| {
                let addr = s.hp_addr();
                addr != 0 && client.read_u32(addr) > 0
            })
            .or_else(|| matching.first().copied());

        if let Some(dto) = chosen {
            client.hp_addr = dto.hp_addr();
            client.name_addr = dto.name_addr();
            client.map_addr = dto.map_addr();
            client.status_addr = dto.status_addr();
            client.open_chat_addr = dto.chat_addr();
        } else {
            client.open_chat_addr = 0;
        }

        Ok(client)
    }

    fn read_u32(&self, addr: usize) -> u32 {
        let mut buf = [0u8; 4];
        if read_handle_bytes(self.handle, addr, &mut buf) {
            u32::from_le_bytes(buf)
        } else {
            0
        }
    }

    fn read_cstr(&mut self, addr: usize) -> String {
        if addr == 0 {
            return String::new();
        }
        self.str_buf.fill(0);
        if !read_handle_bytes(self.handle, addr, &mut self.str_buf) {
            return String::new();
        }
        let end = self
            .str_buf
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(self.str_buf.len());
        // Latin-1 / Windows-1252 safe decoding so accented character names render cleanly
        self.str_buf[..end].iter().map(|&b| b as char).collect()
    }

    /// Reads the entire game state in just 5 tiny syscalls (instead of 100+ per worker thread!).
    pub fn read_snapshot(&mut self) -> GameSnapshot {
        let mut snap = GameSnapshot {
            connected: true,
            pid: self.pid,
            hwnd: self.hwnd,
            process_name: self.process_name.clone(),
            ..Default::default()
        };

        // 1. HP, MaxHP, SP, MaxSP in ONE 16-byte syscall
        let vitals_read =
            self.hp_addr != 0 && read_handle_bytes(self.handle, self.hp_addr, &mut self.vitals_buf);
        if vitals_read {
            snap.current_hp = u32::from_le_bytes(self.vitals_buf[0..4].try_into().unwrap());
            snap.max_hp = u32::from_le_bytes(self.vitals_buf[4..8].try_into().unwrap());
            snap.current_sp = u32::from_le_bytes(self.vitals_buf[8..12].try_into().unwrap());
            snap.max_sp = u32::from_le_bytes(self.vitals_buf[12..16].try_into().unwrap());
        }

        let window_open = unsafe { IsWindow(self.hwnd as HWND) } != 0;
        let trusted = self.hp_addr == 0 || (vitals_read && vitals_are_plausible(&snap));
        if !window_open || !trusted {
            // Workers treat this as "no game", so nothing acts on garbage.
            return GameSnapshot {
                pid: self.pid,
                hwnd: self.hwnd,
                bad_addresses: window_open,
                ..Default::default()
            };
        }

        // 2. All 100 status slots in ONE 400-byte syscall
        if self.status_addr != 0
            && read_handle_bytes(self.handle, self.status_addr, &mut self.status_buf)
        {
            for i in 0..MAX_BUFF_SLOTS {
                let off = i * 4;
                snap.status_slots[i] =
                    u32::from_le_bytes(self.status_buf[off..off + 4].try_into().unwrap());
            }
        }

        // 3. Character Name
        snap.character_name = self.read_cstr(self.name_addr);

        // 4. Current Map (if configured)
        snap.current_map = clean_map_name(&self.read_cstr(self.map_addr));

        // 5. Open Chat flag (1 byte)
        let mut chat = [0u8; 1];
        if read_handle_bytes(self.handle, self.open_chat_addr, &mut chat) {
            snap.open_chat = chat[0] != 0;
        }

        snap
    }
}

/// Everything zeroed is the login screen. The maximum may drop below the current value for an
/// instant when gear is swapped, hence the slack.
fn vitals_are_plausible(s: &GameSnapshot) -> bool {
    const MAX_HP: u32 = 10_000_000;
    const MAX_SP: u32 = 1_000_000;
    if (s.current_hp, s.max_hp, s.current_sp, s.max_sp) == (0, 0, 0, 0) {
        return true;
    }
    (1..=MAX_HP).contains(&s.max_hp)
        && s.max_sp <= MAX_SP
        && s.current_hp <= s.max_hp * 2
        && s.current_sp <= s.max_sp * 2
}

/// `prontera.gat` -> `prontera`; anything that cannot be a map name (wrong address) becomes empty.
fn clean_map_name(raw: &str) -> String {
    let name = raw.split('.').next().unwrap_or("");
    let valid = name.len() <= 24
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '@' | '#'));
    if valid {
        name.to_ascii_lowercase()
    } else {
        String::new()
    }
}

fn read_handle_bytes(handle: HANDLE, addr: usize, dst: &mut [u8]) -> bool {
    if handle.is_null() || addr == 0 || dst.is_empty() {
        return false;
    }
    let mut read: usize = 0;
    let ok = unsafe {
        ReadProcessMemory(
            handle,
            addr as *const _,
            dst.as_mut_ptr() as *mut _,
            dst.len(),
            &mut read,
        )
    };
    ok != 0 && read == dst.len()
}

struct WindowEnumCtx {
    pid_to_window: HashMap<u32, (isize, String)>,
}

unsafe extern "system" fn enum_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    if IsWindowVisible(hwnd) == 0 || !GetWindow(hwnd, GW_OWNER).is_null() {
        return 1;
    }
    let len = GetWindowTextLengthW(hwnd);
    if len <= 0 {
        return 1;
    }
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == 0 {
        return 1;
    }

    let ctx = &mut *(lparam as *mut WindowEnumCtx);
    if !ctx.pid_to_window.contains_key(&pid) {
        let mut title_buf = vec![0u16; (len + 1) as usize];
        let copied = GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
        if copied > 0 {
            let title = OsString::from_wide(&title_buf[..copied as usize])
                .to_string_lossy()
                .into_owned();
            if !title.is_empty() {
                ctx.pid_to_window.insert(pid, (hwnd as isize, title));
            }
        }
    }
    1
}

/// Enumerates running processes with a visible non-empty window whose name matches `supported_servers`.
pub fn enumerate_supported_processes(servers: &[ClientDto]) -> Vec<RunningProcess> {
    let mut ctx = WindowEnumCtx {
        pid_to_window: HashMap::new(),
    };
    unsafe {
        EnumWindows(Some(enum_windows_proc), &mut ctx as *mut WindowEnumCtx as LPARAM);
    }

    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snap == INVALID_HANDLE_VALUE || snap.is_null() {
        return Vec::new();
    }

    let mut result = Vec::new();
    let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
    entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

    if unsafe { Process32FirstW(snap, &mut entry) } != 0 {
        loop {
            let pid = entry.th32ProcessID;
            if let Some((hwnd, title)) = ctx.pid_to_window.get(&pid) {
                let end = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let exe_name = OsString::from_wide(&entry.szExeFile[..end])
                    .to_string_lossy()
                    .into_owned();
                let proc_name = exe_name
                    .strip_suffix(".exe")
                    .or_else(|| exe_name.strip_suffix(".EXE"))
                    .unwrap_or(&exe_name)
                    .to_string();

                let is_supported = servers
                    .iter()
                    .any(|s| s.name.eq_ignore_ascii_case(&proc_name));
                if is_supported {
                    result.push(RunningProcess {
                        pid,
                        process_name: proc_name,
                        window_title: title.clone(),
                        hwnd: *hwnd,
                    });
                }
            }
            if unsafe { Process32NextW(snap, &mut entry) } == 0 {
                break;
            }
        }
    }

    unsafe {
        CloseHandle(snap);
    }
    result
}

/// Enumerates ALL visible windowed processes (used in the "Add Server" helper dropdown).
pub fn enumerate_all_windowed_process_names() -> Vec<String> {
    let mut ctx = WindowEnumCtx {
        pid_to_window: HashMap::new(),
    };
    unsafe {
        EnumWindows(Some(enum_windows_proc), &mut ctx as *mut WindowEnumCtx as LPARAM);
    }

    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snap == INVALID_HANDLE_VALUE || snap.is_null() {
        return Vec::new();
    }

    let mut names = Vec::new();
    let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
    entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

    if unsafe { Process32FirstW(snap, &mut entry) } != 0 {
        loop {
            if ctx.pid_to_window.contains_key(&entry.th32ProcessID) {
                let end = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let exe_name = OsString::from_wide(&entry.szExeFile[..end])
                    .to_string_lossy()
                    .into_owned();
                let proc_name = exe_name
                    .strip_suffix(".exe")
                    .or_else(|| exe_name.strip_suffix(".EXE"))
                    .unwrap_or(&exe_name)
                    .to_string();
                if !names.iter().any(|n: &String| n.eq_ignore_ascii_case(&proc_name)) {
                    names.push(proc_name);
                }
            }
            if unsafe { Process32NextW(snap, &mut entry) } == 0 {
                break;
            }
        }
    }

    unsafe {
        CloseHandle(snap);
    }
    names.sort_by_key(|s| s.to_lowercase());
    names
}

#[cfg(test)]
mod tests {
    use super::{clean_map_name, vitals_are_plausible, GameSnapshot};

    #[test]
    fn garbage_vitals_are_refused() {
        let ok = |hp, max_hp, sp, max_sp| {
            vitals_are_plausible(&GameSnapshot {
                current_hp: hp,
                max_hp,
                current_sp: sp,
                max_sp,
                ..Default::default()
            })
        };
        assert!(ok(0, 0, 0, 0)); // login screen
        assert!(ok(0, 9000, 10, 500)); // dead
        assert!(ok(9000, 9000, 500, 500));
        assert!(ok(9500, 9000, 500, 480)); // gear swap
        assert!(!ok(50, 0, 0, 0));
        assert!(!ok(9000, 100, 0, 0));
        assert!(!ok(1, 0x7FF6_1234, 0, 0));
        assert!(!ok(u32::MAX, u32::MAX, u32::MAX, u32::MAX));
    }

    #[test]
    fn map_names_are_cleaned_and_garbage_is_dropped() {
        assert_eq!(clean_map_name("prontera.gat"), "prontera");
        assert_eq!(clean_map_name("Prontera"), "prontera");
        assert_eq!(clean_map_name("new_1-1.rsw"), "new_1-1");
        assert_eq!(clean_map_name("1@orcs"), "1@orcs");
        assert_eq!(clean_map_name(""), "");
        assert_eq!(clean_map_name("\u{8b}\u{45}x"), "");
        assert_eq!(clean_map_name("a b"), "");
    }
}
