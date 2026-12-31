use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const APP_NAME: &str = "EscobarTools";
pub const APP_VERSION: &str = "v1.3.0";
pub const GITHUB_LINK: &str = "https://github.com/Allves/EscobarTools";
pub const LATEST_RELEASE_API_URL: &str =
    "https://api.github.com/repos/Allves/EscobarTools/releases/latest";
pub const PROFILE_FOLDER: &str = "Profile";
pub const SUPPORTED_SERVERS_FILE: &str = "supported_servers.json";
pub const CITY_NAME_FILE: &str = "city_name.json";
pub const APP_STATE_FILE: &str = "app_state.json";
pub const MAX_BUFF_SLOTS: usize = 100;
pub const MINIMUM_HP_TO_RECOVER: u32 = 20;
pub const OPEN_CHAT_ADDRESS: usize = 0x012A714C;
/// EddaWorld client: address of the current map name, valid for the client with this HP address.
const EDDA_HP_ADDRESS: &str = "015D8668";
const EDDA_MAP_ADDRESS: &str = "011EDEE8";
pub const STATUS_BUFFER_OFFSET: usize = 0x474;

/// Writes to a temporary file and swaps it in, so a crash never leaves a half-written file.
pub fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let write = || -> std::io::Result<()> {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, path)
    };
    write().map_err(|e| {
        let _ = fs::remove_file(&tmp);
        e.to_string()
    })
}

pub fn app_base_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientDto {
    #[serde(default)]
    pub index: usize,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub hp_address: String,
    #[serde(default)]
    pub name_address: String,
    #[serde(default)]
    pub map_address: Option<String>,
    /// "Chat open" flag; absent = `OPEN_CHAT_ADDRESS`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_address: Option<String>,
    /// Status list, counted from the HP address; absent = `STATUS_BUFFER_OFFSET`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_offset: Option<String>,
    #[serde(default)]
    pub hp_address_pointer: u32,
    #[serde(default)]
    pub name_address_pointer: u32,
    #[serde(default)]
    pub map_address_pointer: u32,
}

impl ClientDto {
    pub fn new(name: String, hp_hex: String, name_hex: String, map_hex: Option<String>) -> Result<Self, String> {
        let hp_ptr = parse_hex_addr(&hp_hex).ok_or("Endereço HP inválido (esperado 8 dígitos hex).")?;
        let name_ptr = parse_hex_addr(&name_hex).ok_or("Endereço Name inválido (esperado 8 dígitos hex).")?;
        let map_ptr = map_hex
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .and_then(parse_hex_addr)
            .unwrap_or(0);
        Ok(Self {
            index: 0,
            description: Some(name.clone()),
            name,
            hp_address: hp_hex.to_uppercase(),
            name_address: name_hex.to_uppercase(),
            map_address: map_hex.map(|s| s.to_uppercase()),
            chat_address: None,
            status_offset: None,
            hp_address_pointer: hp_ptr,
            name_address_pointer: name_ptr,
            map_address_pointer: map_ptr,
        })
    }

    pub fn hp_addr(&self) -> usize {
        parse_hex_addr(&self.hp_address).unwrap_or(self.hp_address_pointer) as usize
    }

    pub fn name_addr(&self) -> usize {
        parse_hex_addr(&self.name_address).unwrap_or(self.name_address_pointer) as usize
    }

    pub fn map_addr(&self) -> usize {
        self.map_address
            .as_deref()
            .and_then(parse_hex_addr)
            .unwrap_or(self.map_address_pointer) as usize
    }

    pub fn chat_addr(&self) -> usize {
        self.chat_address
            .as_deref()
            .and_then(parse_hex_addr)
            .map_or(OPEN_CHAT_ADDRESS, |a| a as usize)
    }

    /// 0 when the HP address is unknown.
    pub fn status_addr(&self) -> usize {
        let offset = self
            .status_offset
            .as_deref()
            .and_then(parse_hex_addr)
            .map_or(STATUS_BUFFER_OFFSET, |o| o as usize);
        match self.hp_addr() {
            0 => 0,
            hp => hp + offset,
        }
    }
}

pub fn parse_hex_addr(hex: &str) -> Option<u32> {
    let s = hex.trim().trim_start_matches("0x").trim_start_matches("0X");
    if s.is_empty() || s.len() > 8 {
        return None;
    }
    u32::from_str_radix(s, 16).ok()
}

pub fn default_servers() -> Vec<ClientDto> {
    vec![ClientDto {
        index: 0,
        name: "EddaWorld".to_string(),
        description: Some("EddaWorld".to_string()),
        hp_address: EDDA_HP_ADDRESS.to_string(),
        name_address: "015DB2B8".to_string(),
        map_address: Some(EDDA_MAP_ADDRESS.to_string()),
        chat_address: Some(format!("{OPEN_CHAT_ADDRESS:08X}")),
        status_offset: Some(format!("{STATUS_BUFFER_OFFSET:X}")),
        hp_address_pointer: 22906472,
        name_address_pointer: 22917816,
        map_address_pointer: 18800360,
    }]
}

/// Files saved before v1.1 have no map address for EddaWorld; an address set by the user is kept.
fn fill_known_map_address(dto: &mut ClientDto) {
    if dto.map_addr() == 0
        && dto.name.eq_ignore_ascii_case("EddaWorld")
        && Some(dto.hp_addr() as u32) == parse_hex_addr(EDDA_HP_ADDRESS)
    {
        dto.map_address = Some(EDDA_MAP_ADDRESS.to_string());
        dto.map_address_pointer = parse_hex_addr(EDDA_MAP_ADDRESS).unwrap_or(0);
    }
}

pub fn load_supported_servers(base_dir: &Path) -> Vec<ClientDto> {
    let path = base_dir.join(SUPPORTED_SERVERS_FILE);
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(mut list) = serde_json::from_str::<Vec<ClientDto>>(&content) {
            if !list.is_empty() {
                for (i, item) in list.iter_mut().enumerate() {
                    item.index = i;
                    fill_known_map_address(item);
                }
                return list;
            }
        }
    }
    let defaults = default_servers();
    let _ = save_supported_servers(base_dir, &defaults);
    defaults
}

pub fn save_supported_servers(base_dir: &Path, servers: &[ClientDto]) -> Result<(), String> {
    let path = base_dir.join(SUPPORTED_SERVERS_FILE);
    let json = serde_json::to_string_pretty(servers).map_err(|e| e.to_string())?;
    write_atomic(&path, &json)
}

pub fn default_cities() -> Vec<String> {
    [
        "prontera", "morocc", "geffen", "payon", "alberta", "izlude", "aldebaran", "xmas",
        "comodo", "yuno", "amatsu", "gonryun", "umbala", "niflheim", "louyang", "jawaii",
        "ayothaya", "einbroch", "lighthalzen", "einbech", "hugel", "rachel", "veins",
        "moscovia", "brasilis", "harboro1", "wave_vip", "moc_para01", "party_room",
        "market_01", "market_02", "verus04", "map_events", "pay_arche", "ecl_tdun04",
        "purgatory", "prt_monk", "dewata", "malangdo", "malaya", "eclage", "mora", "dicastes01",
        "manuk", "splendide", "lasagna", "rockridge", "mid_camp", "lhz_in01", "prt_in", "new_1-1",
        "new_zone01",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect()
}

pub fn load_city_list(base_dir: &Path) -> Vec<String> {
    let path = base_dir.join(CITY_NAME_FILE);
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(mut list) = serde_json::from_str::<Vec<String>>(&content) {
            // Keep the player's own cities and add the ones shipped later.
            for city in default_cities() {
                if !list.iter().any(|c| c.trim().eq_ignore_ascii_case(&city)) {
                    list.push(city);
                }
            }
            return list;
        }
    }
    let defaults = default_cities();
    if let Ok(json) = serde_json::to_string_pretty(&defaults) {
        let _ = write_atomic(&path, &json);
    }
    defaults
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    #[serde(default)]
    pub last_profile: Option<String>,
    #[serde(default = "default_theme_name")]
    pub theme: String, // `ThemeKind::id`, "edda" by default
    #[serde(default = "default_true_flag")]
    pub use_system_font: bool, // true = Segoe UI, false = egui default
    #[serde(default = "default_true_flag")]
    pub minimize_to_tray: bool,
    /// Character name -> profile loaded when that character enters the game.
    #[serde(default)]
    pub character_profiles: BTreeMap<String, String>,
}

fn default_theme_name() -> String {
    "edda".to_string()
}

fn default_true_flag() -> bool {
    true
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            last_profile: None,
            theme: default_theme_name(),
            use_system_font: true,
            minimize_to_tray: true,
            character_profiles: BTreeMap::new(),
        }
    }
}

pub fn load_app_state(base_dir: &Path) -> AppState {
    let path = base_dir.join(APP_STATE_FILE);
    fs::read_to_string(path)
        .ok()
        .and_then(|c| serde_json::from_str::<AppState>(&c).ok())
        .unwrap_or_default()
}

pub fn save_app_state(base_dir: &Path, state: &AppState) {
    let path = base_dir.join(APP_STATE_FILE);
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = write_atomic(&path, &json);
    }
}

/// Loads the last active profile name persisted in `app_state.json`, if any.
#[allow(dead_code)]
pub fn load_last_profile(base_dir: &Path) -> Option<String> {
    load_app_state(base_dir)
        .last_profile
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Persists the active profile name to `app_state.json` so it auto-loads on next launch.
pub fn save_last_profile(base_dir: &Path, profile_name: &str) {
    let mut state = load_app_state(base_dir);
    state.last_profile = Some(profile_name.to_string());
    save_app_state(base_dir, &state);
}
