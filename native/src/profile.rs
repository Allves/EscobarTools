use crate::buffs::{
    parse_status_id_str, status_id as sid, status_id_to_enum_name, DEBUFF_LIST, SKILL_CATEGORIES,
    STUFF_CATEGORIES,
};
use crate::config::{write_atomic, PROFILE_FOLDER};
use crate::keys::WpfKey;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

/// Ordered buff mapping (`Vec<(status_id, WpfKey)>`) preserving exact buff order for `AutobuffSkill`
/// (and serializing cleanly as a JSON object keyed by C# `EffectStatusIDs` enum name).
#[derive(Debug, Clone, Default)]
pub struct BuffKeyMap {
    pub entries: Vec<(u32, WpfKey)>,
}

impl BuffKeyMap {
    pub fn get(&self, id: u32) -> WpfKey {
        self.entries
            .iter()
            .find(|(k, _)| *k == id)
            .map(|(_, v)| *v)
            .unwrap_or(WpfKey::NONE)
    }

    pub fn set(&mut self, id: u32, key: WpfKey) {
        if let Some(pos) = self.entries.iter().position(|(k, _)| *k == id) {
            if key.is_valid() {
                self.entries[pos].1 = key;
            } else {
                self.entries.remove(pos);
            }
        } else if key.is_valid() {
            self.entries.push((id, key));
        }
    }

    pub fn remove(&mut self, id: u32) -> Option<WpfKey> {
        if let Some(pos) = self.entries.iter().position(|(k, _)| *k == id) {
            Some(self.entries.remove(pos).1)
        } else {
            None
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn replace_id(&mut self, old_id: u32, new_id: u32) -> bool {
        if let Some(key) = self.remove(old_id) {
            if self.get(new_id).is_none() {
                self.set(new_id, key);
            }
            true
        } else {
            false
        }
    }

    pub fn from_json_map(val: &Value) -> Self {
        let mut map = Self::default();
        if let Some(obj) = val.as_object() {
            for (k, v) in obj {
                if let Some(id) = parse_status_id_str(k) {
                    let key = match v {
                        Value::Number(n) => WpfKey(n.as_u64().unwrap_or(0) as u32),
                        Value::String(s) => WpfKey::from_name(s),
                        _ => WpfKey::NONE,
                    };
                    if key.is_valid() {
                        map.set(id, key);
                    }
                }
            }
        }
        map
    }

    pub fn to_json_value(&self) -> Value {
        let mut obj = Map::new();
        for &(id, key) in &self.entries {
            if key.is_valid() {
                obj.insert(status_id_to_enum_name(id), Value::Number(key.0.into()));
            }
        }
        Value::Object(obj)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserPreferences {
    #[serde(default = "default_end_key")]
    pub toggle_state_key: String,
    #[serde(default = "default_end_key")]
    pub toggle_state_heal_key: String,
    #[serde(default)]
    pub auto_buff_order: Vec<u32>,
    #[serde(default)]
    pub stop_buffs_city: bool,
    #[serde(default)]
    pub stop_buffs_rein: bool,
    #[serde(default)]
    pub stop_heal_city: bool,
    #[serde(default)]
    pub get_off_rein: bool,
    #[serde(default)]
    pub stop_with_chat: bool,
    #[serde(default)]
    pub get_off_rein_key: WpfKey,
    #[serde(default)]
    pub switch_ammo: bool,
    #[serde(default)]
    pub ammo1_key: WpfKey,
    #[serde(default)]
    pub ammo2_key: WpfKey,
    #[serde(default)]
    pub stop_spammers_bot: bool,
    /// Minimum time before the same status-cure key is pressed again.
    #[serde(default = "default_cure_cooldown")]
    pub cure_cooldown_ms: u32,
    /// Warn after about this many uses of: HP potion, SP potion, Yggdrasil (0 = off).
    #[serde(default)]
    pub potion_limits: [u32; 3],
}

const BACKUP_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
static RESTORED: Mutex<Option<String>> = Mutex::new(None);

/// Name of a profile recovered from its backup since the last call.
pub fn take_restored() -> Option<String> {
    RESTORED.lock().ok().and_then(|mut r| r.take())
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(".");
    s.push(suffix);
    PathBuf::from(s)
}

/// Keeps `<profile>.json.bak`, renewed at most once a day and only from a readable file.
fn backup_daily(path: &Path) {
    let bak = with_suffix(path, "bak");
    let recent = fs::metadata(&bak)
        .and_then(|m| m.modified())
        .is_ok_and(|t| t.elapsed().is_ok_and(|age| age < BACKUP_EVERY));
    if recent {
        return;
    }
    if let Ok(text) = fs::read_to_string(path) {
        if serde_json::from_str::<Value>(&text).is_ok() {
            let _ = write_atomic(&bak, &text);
        }
    }
}

/// Puts the backup back in place of an unreadable profile, which is kept as `.corrompido`.
fn restore_backup(path: &Path, name: &str) -> Option<Value> {
    let text = fs::read_to_string(with_suffix(path, "bak")).ok()?;
    let root = serde_json::from_str(&text).ok()?;
    fs::copy(path, with_suffix(path, "corrompido")).ok()?;
    write_atomic(path, &text).ok()?;
    crate::logfile::write(&format!("Perfil '{name}' ilegível: backup restaurado"));
    if let Ok(mut r) = RESTORED.lock() {
        *r = Some(name.to_string());
    }
    Some(root)
}

fn default_cure_cooldown() -> u32 { 200 }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReinConfig {
    pub auto_mount: bool,
    pub idle_seconds: u32,
    pub dismount_on_wing: bool,
    pub fly_wing_key: WpfKey,
    pub unlimited_wing_key: WpfKey,
    /// Counted from the rein press.
    pub wing_wait_ms: u32,
    pub dismount_on_keys: bool,
    pub dismount_keys: [WpfKey; 3],
}

impl Default for ReinConfig {
    fn default() -> Self {
        Self {
            auto_mount: false,
            idle_seconds: 3,
            dismount_on_wing: false,
            fly_wing_key: WpfKey::NONE,
            unlimited_wing_key: WpfKey::NONE,
            wing_wait_ms: 150,
            dismount_on_keys: false,
            dismount_keys: [WpfKey::NONE; 3],
        }
    }
}

fn default_end_key() -> String {
    "End".to_string()
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            toggle_state_key: "End".to_string(),
            toggle_state_heal_key: "End".to_string(),
            auto_buff_order: Vec::new(),
            stop_buffs_city: false,
            stop_buffs_rein: false,
            stop_heal_city: false,
            get_off_rein: false,
            stop_with_chat: false,
            get_off_rein_key: WpfKey::NONE,
            switch_ammo: false,
            ammo1_key: WpfKey::NONE,
            ammo2_key: WpfKey::NONE,
            stop_spammers_bot: false,
            cure_cooldown_ms: default_cure_cooldown(),
            potion_limits: [0; 3],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AhkKeyConfig {
    pub key: WpfKey,
    #[serde(rename = "ClickActive")]
    pub click_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AhkConfig {
    #[serde(rename = "AhkEntries", default)]
    pub ahk_entries: BTreeMap<String, AhkKeyConfig>,
    #[serde(rename = "AhkDelay", default = "default_10")]
    pub ahk_delay: u32,
    #[serde(rename = "mouseFlick", default)]
    pub mouse_flick: bool,
    #[serde(rename = "noShift", default)]
    pub no_shift: bool,
    #[serde(rename = "ahkMode", default = "default_ahk_mode")]
    pub ahk_mode: String,
}

fn default_10() -> u32 { 10 }
fn default_15() -> u32 { 15 }
fn default_50() -> u32 { 50 }
fn default_3() -> u32 { 3 }
fn default_true() -> bool { true }
fn default_first_hp() -> String { "firstHP".to_string() }
fn default_ahk_mode() -> String { "ahkCompatibility".to_string() }

impl Default for AhkConfig {
    fn default() -> Self {
        Self {
            ahk_entries: BTreeMap::new(),
            ahk_delay: 10,
            mouse_flick: false,
            no_shift: false,
            ahk_mode: "ahkCompatibility".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutopotConfig {
    #[serde(default)]
    pub hp_key: WpfKey,
    #[serde(default)]
    pub hp_percent: u32,
    #[serde(default)]
    pub sp_key: WpfKey,
    #[serde(default)]
    pub sp_percent: u32,
    #[serde(default = "default_15")]
    pub delay: u32,
    #[serde(default = "default_50")]
    pub delay_ygg: u32,
    #[serde(default)]
    pub stop_witch_fc: bool,
    #[serde(default = "default_first_hp")]
    pub first_heal: String,
    #[serde(default)]
    pub hp_equip_before: WpfKey,
    #[serde(default)]
    pub hp_equip_after: WpfKey,
    #[serde(default)]
    pub sp_equip_before: WpfKey,
    #[serde(default)]
    pub sp_equip_after: WpfKey,
    #[serde(default)]
    pub action_name: String,
}

impl AutopotConfig {
    pub fn default_with_name(name: &str) -> Self {
        Self {
            hp_key: WpfKey::NONE,
            hp_percent: 0,
            sp_key: WpfKey::NONE,
            sp_percent: 0,
            delay: 15,
            delay_ygg: 50,
            stop_witch_fc: false,
            first_heal: "firstHP".to_string(),
            hp_equip_before: WpfKey::NONE,
            hp_equip_after: WpfKey::NONE,
            sp_equip_before: WpfKey::NONE,
            sp_equip_after: WpfKey::NONE,
            action_name: name.to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MacroKey {
    #[serde(default)]
    pub key: WpfKey,
    #[serde(default = "default_50")]
    pub delay: u32,
    #[serde(default)]
    pub has_click: bool,
}

impl Default for MacroKey {
    fn default() -> Self {
        Self {
            key: WpfKey::NONE,
            delay: 50,
            has_click: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillTimerConfig {
    #[serde(default = "default_skill_timers")]
    pub skill_timer: BTreeMap<String, MacroKey>,
}

fn default_skill_timers() -> BTreeMap<String, MacroKey> {
    let mut m = BTreeMap::new();
    for i in 1..=4 {
        m.insert(
            i.to_string(),
            MacroKey {
                key: WpfKey::NONE,
                delay: 5,
                has_click: false,
            },
        );
    }
    m
}

impl Default for SkillTimerConfig {
    fn default() -> Self {
        Self {
            skill_timer: default_skill_timers(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AutobuffConfig {
    pub action_name: String,
    pub delay: u32,
    pub buff_mapping: BuffKeyMap,
}

impl AutobuffConfig {
    pub fn new(action_name: &str, delay: u32) -> Self {
        Self {
            action_name: action_name.to_string(),
            delay,
            buff_mapping: BuffKeyMap::default(),
        }
    }

    pub fn from_json(val: &Value, default_name: &str, default_delay: u32) -> Self {
        let action_name = val
            .get("actionName")
            .and_then(|v| v.as_str())
            .unwrap_or(default_name)
            .to_string();
        let delay = val
            .get("delay")
            .and_then(|v| v.as_u64())
            .map(|d| d as u32)
            .unwrap_or(default_delay);
        let buff_mapping = val
            .get("buffMapping")
            .map(BuffKeyMap::from_json_map)
            .unwrap_or_default();
        Self {
            action_name,
            delay,
            buff_mapping,
        }
    }

    pub fn to_json(&self, include_action_name: bool) -> Value {
        let mut obj = Map::new();
        obj.insert("buffMapping".to_string(), self.buff_mapping.to_json_value());
        if include_action_name {
            obj.insert("actionName".to_string(), Value::String(self.action_name.clone()));
        }
        obj.insert("delay".to_string(), Value::Number(self.delay.into()));
        Value::Object(obj)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoSwitchEntry {
    pub skill_id: u32,
    #[serde(default)]
    pub item_key: WpfKey,
    #[serde(default)]
    pub skill_key: WpfKey,
    #[serde(default)]
    pub next_item_key: WpfKey,
}

#[derive(Debug, Clone)]
pub struct AutoSwitchConfig {
    pub delay: u32,
    pub switch_equip_delay: u32,
    pub entries: Vec<AutoSwitchEntry>,
}

impl Default for AutoSwitchConfig {
    fn default() -> Self {
        Self {
            delay: 500,
            switch_equip_delay: 3000,
            entries: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoSwitchHealConfig {
    #[serde(default)]
    pub less_hp_key: WpfKey,
    #[serde(default)]
    pub more_hp_key: WpfKey,
    #[serde(default)]
    pub less_hp_percent: u32,
    #[serde(default)]
    pub more_hp_percent: u32,
    #[serde(default)]
    pub less_sp_key: WpfKey,
    #[serde(default)]
    pub more_sp_key: WpfKey,
    #[serde(default)]
    pub less_sp_percent: u32,
    #[serde(default)]
    pub more_sp_percent: u32,
    #[serde(default = "default_3")]
    pub equip_delay: u32,
}

impl Default for AutoSwitchHealConfig {
    fn default() -> Self {
        Self {
            less_hp_key: WpfKey::NONE,
            more_hp_key: WpfKey::NONE,
            less_hp_percent: 0,
            more_hp_percent: 0,
            less_sp_key: WpfKey::NONE,
            more_sp_key: WpfKey::NONE,
            less_sp_percent: 0,
            more_sp_percent: 0,
            equip_delay: 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipLane {
    pub id: usize,
    #[serde(default = "default_10")]
    pub ahk_delay: u32,
    #[serde(default = "default_50")]
    pub switch_delay: u32,
    #[serde(default)]
    pub key_spammer: WpfKey,
    #[serde(default = "default_true")]
    pub key_spammer_with_click: bool,
    #[serde(default)]
    pub def_keys: BTreeMap<String, WpfKey>,
    #[serde(default)]
    pub atk_keys: BTreeMap<String, WpfKey>,
}

impl EquipLane {
    pub fn new(id: usize) -> Self {
        Self {
            id,
            ahk_delay: 10,
            switch_delay: 50,
            key_spammer: WpfKey::NONE,
            key_spammer_with_click: true,
            def_keys: BTreeMap::new(),
            atk_keys: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AtkDefConfig {
    #[serde(default)]
    pub equip_configs: Vec<EquipLane>,
}

impl Default for AtkDefConfig {
    fn default() -> Self {
        Self {
            equip_configs: (1..=8).map(EquipLane::new).collect(),
        }
    }
}

impl AtkDefConfig {
    pub fn add_lane(&mut self) {
        let next_id = self.equip_configs.iter().map(|c| c.id).max().unwrap_or(0) + 1;
        self.equip_configs.push(EquipLane::new(next_id));
    }

    pub fn remove_lane(&mut self, id: usize) {
        self.equip_configs.retain(|c| c.id != id);
        for (idx, lane) in self.equip_configs.iter_mut().enumerate() {
            let new_id = idx + 1;
            if lane.id != new_id {
                let old_id = lane.id;
                lane.atk_keys = remap_atkdef_keys(&lane.atk_keys, old_id, new_id, "Atk");
                lane.def_keys = remap_atkdef_keys(&lane.def_keys, old_id, new_id, "Def");
                lane.id = new_id;
            }
        }
    }
}

fn remap_atkdef_keys(src: &BTreeMap<String, WpfKey>, old_id: usize, new_id: usize, kind: &str) -> BTreeMap<String, WpfKey> {
    let old_prefix = format!("in{}{}", old_id, kind);
    let new_prefix = format!("in{}{}", new_id, kind);
    src.iter()
        .map(|(k, &v)| {
            let nk = if let Some(rest) = k.strip_prefix(&old_prefix) {
                format!("{}{}", new_prefix, rest)
            } else {
                k.clone()
            };
            (nk, v)
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChainLane {
    pub id: usize,
    #[serde(default)]
    pub trigger: WpfKey,
    #[serde(default)]
    pub dagger_key: WpfKey,
    #[serde(default)]
    pub instrument_key: WpfKey,
    #[serde(default = "default_50")]
    pub delay: u32,
    #[serde(default)]
    pub macro_entries: BTreeMap<String, MacroKey>,
}

impl ChainLane {
    pub fn new(id: usize) -> Self {
        Self {
            id,
            trigger: WpfKey::NONE,
            dagger_key: WpfKey::NONE,
            instrument_key: WpfKey::NONE,
            delay: 50,
            macro_entries: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MacroConfig {
    pub action_name: String,
    #[serde(default)]
    pub chain_configs: Vec<ChainLane>,
}

impl MacroConfig {
    pub fn new(action_name: &str, lanes: usize) -> Self {
        Self {
            action_name: action_name.to_string(),
            chain_configs: (1..=lanes).map(ChainLane::new).collect(),
        }
    }

    pub fn add_lane(&mut self) {
        let next_id = self.chain_configs.iter().map(|c| c.id).max().unwrap_or(0) + 1;
        self.chain_configs.push(ChainLane::new(next_id));
    }

    pub fn remove_lane(&mut self, id: usize) {
        self.chain_configs.retain(|c| c.id != id);
        for (idx, lane) in self.chain_configs.iter_mut().enumerate() {
            let new_id = idx + 1;
            if lane.id != new_id {
                let old_suffix = format!("mac{}", lane.id);
                let new_suffix = format!("mac{}", new_id);
                let mut remapped = BTreeMap::new();
                for (k, v) in &lane.macro_entries {
                    let nk = if let Some(prefix) = k.strip_suffix(&old_suffix) {
                        format!("{}{}", prefix, new_suffix)
                    } else {
                        k.clone()
                    };
                    remapped.insert(nk, v.clone());
                }
                lane.macro_entries = remapped;
                lane.id = new_id;
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomConfig {
    #[serde(default)]
    pub action_name: Option<String>,
    #[serde(default)]
    pub ti_mode: WpfKey,
    #[serde(default)]
    pub priority_key: WpfKey,
    #[serde(default)]
    pub priority_key2: WpfKey,
    #[serde(default)]
    pub priority_key3: WpfKey,
    #[serde(default = "default_50")]
    pub priority_delay: u32,
}

impl Default for CustomConfig {
    fn default() -> Self {
        Self {
            action_name: None,
            ti_mode: WpfKey::NONE,
            priority_key: WpfKey::NONE,
            priority_key2: WpfKey::NONE,
            priority_key3: WpfKey::NONE,
            priority_delay: 50,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Profile {
    pub name: String,
    pub user_preferences: UserPreferences,
    pub ahk: AhkConfig,
    pub autopot: AutopotConfig,
    pub autopot_ygg: AutopotConfig,
    pub skill_timer: SkillTimerConfig,
    pub autobuff_skill: AutobuffConfig,
    pub autobuff_stuff: AutobuffConfig,
    pub status_recovery: AutobuffConfig,
    pub debuffs_recovery: AutobuffConfig,
    pub song_macro: MacroConfig,
    pub macro_switch: MacroConfig,
    pub atk_def: AtkDefConfig,
    pub auto_switch: AutoSwitchConfig,
    pub auto_switch_heal: AutoSwitchHealConfig,
    pub custom: CustomConfig,
    pub key_macros: crate::keymacro::KeyMacroConfig,
    pub rein: ReinConfig,
}

impl Profile {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            user_preferences: UserPreferences::default(),
            ahk: AhkConfig::default(),
            autopot: AutopotConfig::default_with_name("Autopot"),
            autopot_ygg: AutopotConfig::default_with_name("AutopotYgg"),
            skill_timer: SkillTimerConfig::default(),
            autobuff_skill: AutobuffConfig::new("AutobuffSkill", 100),
            autobuff_stuff: AutobuffConfig::new("AutobuffStuff", 100),
            status_recovery: AutobuffConfig::new("StatusAutoBuff", 1),
            debuffs_recovery: AutobuffConfig::new("DebuffsRecovery", 1),
            song_macro: MacroConfig::new("SongMacro2.0", 8),
            macro_switch: MacroConfig::new("MacroSwitch2.0", 10),
            atk_def: AtkDefConfig::default(),
            auto_switch: AutoSwitchConfig::default(),
            auto_switch_heal: AutoSwitchHealConfig::default(),
            custom: CustomConfig::default(),
            key_macros: Default::default(),
            rein: Default::default(),
        }
    }

    /// Reads an action section from raw C# Profile JSON:
    /// prefers `action_key` (e.g. `"AHK20"`), falls back to `prop_key` (e.g. `"AHK"`),
    /// and transparently unwraps double-encoded JSON strings!
    fn extract_section(root: &Value, action_key: &str, prop_key: &str) -> Option<Value> {
        let raw = root.get(action_key).or_else(|| root.get(prop_key))?;
        match raw {
            Value::String(s) => serde_json::from_str::<Value>(s).ok(),
            other => Some(other.clone()),
        }
    }

    pub fn load(base_dir: &Path, name: &str) -> Result<Self, String> {
        let path = base_dir.join(PROFILE_FOLDER).join(format!("{}.json", name));
        if !path.exists() {
            let p = Self::new(name);
            p.save(base_dir)?;
            return Ok(p);
        }

        let content = fs::read(&path).map_err(|e| e.to_string())?;
        let root: Value = match serde_json::from_slice(&content) {
            Ok(root) => root,
            Err(e) => restore_backup(&path, name)
                .ok_or_else(|| format!("Erro ao ler perfil '{}': {}", name, e))?,
        };

        let mut p = Self::new(name);

        if let Some(v) = Self::extract_section(&root, "UserPreferences", "UserPreferences") {
            if let Ok(parsed) = serde_json::from_value(v) {
                p.user_preferences = parsed;
            }
        }
        if let Some(v) = Self::extract_section(&root, "AHK20", "AHK") {
            if let Ok(parsed) = serde_json::from_value(v) {
                p.ahk = parsed;
            }
        }
        if let Some(v) = Self::extract_section(&root, "Autopot", "Autopot") {
            if let Ok(mut parsed) = serde_json::from_value::<AutopotConfig>(v) {
                parsed.action_name = "Autopot".to_string();
                p.autopot = parsed;
            }
        }
        if let Some(v) = Self::extract_section(&root, "AutopotYgg", "AutopotYgg") {
            if let Ok(mut parsed) = serde_json::from_value::<AutopotConfig>(v) {
                parsed.action_name = "AutopotYgg".to_string();
                p.autopot_ygg = parsed;
            }
        }
        if let Some(v) = Self::extract_section(&root, "AutoRefreshSpammer", "AutoRefreshSpammer") {
            if let Ok(mut parsed) = serde_json::from_value::<SkillTimerConfig>(v) {
                for i in 1..=4 {
                    parsed.skill_timer.entry(i.to_string()).or_insert(MacroKey {
                        key: WpfKey::NONE,
                        delay: 5,
                        has_click: false,
                    });
                }
                p.skill_timer = parsed;
            }
        }
        if let Some(v) = Self::extract_section(&root, "AutobuffSkill", "AutobuffSkill") {
            p.autobuff_skill = AutobuffConfig::from_json(&v, "AutobuffSkill", 100);
            if p.autobuff_skill.delay < 15 {
                p.autobuff_skill.delay = 100;
            }
        }
        if let Some(v) = Self::extract_section(&root, "AutobuffStuff", "AutobuffStuff") {
            p.autobuff_stuff = AutobuffConfig::from_json(&v, "AutobuffStuff", 100);
            if p.autobuff_stuff.delay < 15 {
                p.autobuff_stuff.delay = 100;
            }
        }
        if let Some(v) = Self::extract_section(&root, "StatusAutoBuff", "StatusRecovery") {
            p.status_recovery = AutobuffConfig::from_json(&v, "StatusAutoBuff", 1);
        }
        if let Some(v) = Self::extract_section(&root, "DebuffsRecovery", "DebuffsRecovery") {
            p.debuffs_recovery = AutobuffConfig::from_json(&v, "DebuffsRecovery", 1);
        }
        if let Some(v) = Self::extract_section(&root, "SongMacro2.0", "SongMacro") {
            if let Ok(mut parsed) = serde_json::from_value::<MacroConfig>(v) {
                parsed.action_name = "SongMacro2.0".to_string();
                if parsed.chain_configs.is_empty() {
                    parsed.chain_configs = (1..=8).map(ChainLane::new).collect();
                }
                p.song_macro = parsed;
            }
        }
        if let Some(v) = Self::extract_section(&root, "MacroSwitch2.0", "MacroSwitch") {
            if let Ok(mut parsed) = serde_json::from_value::<MacroConfig>(v) {
                parsed.action_name = "MacroSwitch2.0".to_string();
                if parsed.chain_configs.is_empty() {
                    parsed.chain_configs = (1..=10).map(ChainLane::new).collect();
                }
                p.macro_switch = parsed;
            }
        }
        if let Some(v) = Self::extract_section(&root, "ATKDEFMode", "AtkDefMode") {
            if let Ok(mut parsed) = serde_json::from_value::<AtkDefConfig>(v) {
                if parsed.equip_configs.is_empty() {
                    parsed.equip_configs = (1..=8).map(EquipLane::new).collect();
                }
                p.atk_def = parsed;
            }
        }
        if let Some(v) = Self::extract_section(&root, "AutoSwitch", "AutoSwitch") {
            let delay = v.get("delay").and_then(|x| x.as_u64()).unwrap_or(500) as u32;
            let switch_equip_delay = v
                .get("switchEquipDelay")
                .and_then(|x| x.as_u64())
                .unwrap_or(3000) as u32;
            let entries = v
                .get("autoSwitchGenericMapping")
                .and_then(|x| serde_json::from_value::<Vec<AutoSwitchEntry>>(x.clone()).ok())
                .unwrap_or_default();
            p.auto_switch = AutoSwitchConfig {
                delay,
                switch_equip_delay,
                entries,
            };
        }
        if let Some(v) = Self::extract_section(&root, "AutoSwitchHeal", "AutoSwitchHeal") {
            if let Ok(parsed) = serde_json::from_value(v) {
                p.auto_switch_heal = parsed;
            }
        }
        if let Some(v) = Self::extract_section(&root, "Custom", "Custom") {
            if let Ok(parsed) = serde_json::from_value(v) {
                p.custom = parsed;
            }
        }
        if let Some(v) = Self::extract_section(&root, "KeyMacros", "KeyMacros") {
            if let Ok(parsed) = serde_json::from_value(v) {
                p.key_macros = parsed;
            }
        }
        if let Some(v) = Self::extract_section(&root, "Rein", "Rein") {
            if let Ok(parsed) = serde_json::from_value(v) {
                p.rein = parsed;
            }
        }

        p.migrate_and_prune();
        Ok(p)
    }

    /// Applies exact EddaWorld ID migrations & prunes removed 3rd/4th class buffs (1:1 with `ProfileSingleton.Load`).
    fn migrate_and_prune(&mut self) {
        // 1. Swordsman replaced skills
        for (old_id, new_id) in [
            (sid::AURABLADE, sid::ENCHANT_BLADE),
            (sid::LKCONCENTRATION, sid::EFST_EXEEDBREAK),
            (sid::MAGNUM, sid::EDDA_MAGNUM_ATK),
            (sid::FULL_PROTECTION, sid::PROTECTARMOR),
        ] {
            self.autobuff_skill.buff_mapping.replace_id(old_id, new_id);
        }

        // 2. Biscuit sticks -> Cash foods
        for (old_id, new_id) in [
            (sid::STR_BISCUIT_STICK, sid::FOOD_STR_CASH),
            (sid::AGI_BISCUIT_STICK, sid::FOOD_AGI_CASH),
            (sid::VIT_BISCUIT_STICK, sid::FOOD_VIT_CASH),
            (sid::INT_BISCUIT_STICK, sid::FOOD_INT_CASH),
            (sid::DEX_BISCUIT_STICK, sid::FOOD_DEX_CASH),
            (sid::LUK_BISCUIT_STICK, sid::FOOD_LUK_CASH),
        ] {
            self.autobuff_stuff.buff_mapping.replace_id(old_id, new_id);
        }

        // 3. Old status IDs mapping
        let remap_old = |id: u32| -> u32 {
            match id {
                2015 => sid::PROVOKE,
                2108 => sid::BERSERK,
                1402 => sid::KAITE,
                145 => sid::RUN,
                1400 => sid::CASH_PLUSEXP,
                2113 => sid::MIRACLE,
                2063 => sid::FUSION,
                298 => sid::MENTAL_POTION,
                131 => sid::EDDA_MAGNUM_ATK,
                2045 => sid::PROTECTARMOR,
                103 => sid::ENCHANT_BLADE,
                105 => sid::EFST_EXEEDBREAK,
                other => other,
            }
        };

        for entry in &mut self.auto_switch.entries {
            entry.skill_id = remap_old(entry.skill_id);
        }
        for id in &mut self.user_preferences.auto_buff_order {
            *id = remap_old(*id);
        }

        // 4. Prune removed buffs
        let skill_ids: HashSet<u32> = SKILL_CATEGORIES
            .iter()
            .flat_map(|c| c.items.iter().map(|b| b.id))
            .collect();
        let stuff_ids: HashSet<u32> = STUFF_CATEGORIES
            .iter()
            .flat_map(|c| c.items.iter().map(|b| b.id))
            .collect();
        let debuff_ids: HashSet<u32> = DEBUFF_LIST.iter().map(|b| b.id).collect();

        self.autobuff_skill
            .buff_mapping
            .entries
            .retain(|(id, _)| skill_ids.contains(id));
        self.autobuff_stuff
            .buff_mapping
            .entries
            .retain(|(id, _)| stuff_ids.contains(id));
        self.debuffs_recovery
            .buff_mapping
            .entries
            .retain(|(id, _)| debuff_ids.contains(id));
        self.auto_switch
            .entries
            .retain(|e| skill_ids.contains(&e.skill_id) || e.skill_id == sid::SPIRIT);

        // Apply saved autoBuffOrder to autobuff_skill.buff_mapping insertion order
        if !self.user_preferences.auto_buff_order.is_empty() {
            let mut ordered = Vec::new();
            for &id in &self.user_preferences.auto_buff_order {
                if let Some(pos) = self
                    .autobuff_skill
                    .buff_mapping
                    .entries
                    .iter()
                    .position(|(k, _)| *k == id)
                {
                    ordered.push(self.autobuff_skill.buff_mapping.entries.remove(pos));
                }
            }
            ordered.extend(self.autobuff_skill.buff_mapping.entries.drain(..));
            self.autobuff_skill.buff_mapping.entries = ordered;
        }
    }

    /// Saves the profile in exact C#-compatible JSON format (writing authoritative ActionName keys as stringified JSON,
    /// so users can seamlessly switch back and forth between C# v1.0.2 and native Rust!).
    pub fn save(&self, base_dir: &Path) -> Result<(), String> {
        let dir = base_dir.join(PROFILE_FOLDER);
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(format!("{}.json", self.name));

        let mut root = Map::new();
        root.insert("Name".to_string(), Value::String(self.name.clone()));

        let encode_str = |v: Value| Value::String(serde_json::to_string(&v).unwrap_or_default());

        let up_val = serde_json::to_value(&self.user_preferences).unwrap();
        let ahk_val = serde_json::to_value(&self.ahk).unwrap();
        let pot_val = serde_json::to_value(&self.autopot).unwrap();
        let ygg_val = serde_json::to_value(&self.autopot_ygg).unwrap();
        let timer_val = serde_json::to_value(&self.skill_timer).unwrap();
        let skill_val = self.autobuff_skill.to_json(true);
        let stuff_val = self.autobuff_stuff.to_json(true);
        let status_val = self.status_recovery.to_json(false);
        let debuff_val = self.debuffs_recovery.to_json(false);
        let song_val = serde_json::to_value(&self.song_macro).unwrap();
        let mswitch_val = serde_json::to_value(&self.macro_switch).unwrap();
        let atkdef_val = serde_json::to_value(&self.atk_def).unwrap();
        let custom_val = serde_json::to_value(&self.custom).unwrap();
        let keymacro_val = serde_json::to_value(&self.key_macros).unwrap();
        let rein_val = serde_json::to_value(&self.rein).unwrap();
        let asheal_val = serde_json::to_value(&self.auto_switch_heal).unwrap();

        let mut as_obj = Map::new();
        as_obj.insert("buffMapping".to_string(), Value::Object(Map::new()));
        as_obj.insert(
            "autoSwitchGenericMapping".to_string(),
            serde_json::to_value(&self.auto_switch.entries).unwrap(),
        );
        as_obj.insert("delay".to_string(), Value::Number(self.auto_switch.delay.into()));
        as_obj.insert(
            "switchEquipDelay".to_string(),
            Value::Number(self.auto_switch.switch_equip_delay.into()),
        );
        let as_val = Value::Object(as_obj);

        root.insert("UserPreferences".to_string(), encode_str(up_val));
        root.insert("AHK20".to_string(), encode_str(ahk_val));
        root.insert("Autopot".to_string(), encode_str(pot_val));
        root.insert("AutopotYgg".to_string(), encode_str(ygg_val));
        root.insert("AutoRefreshSpammer".to_string(), encode_str(timer_val));
        root.insert("AutobuffSkill".to_string(), encode_str(skill_val));
        root.insert("AutobuffStuff".to_string(), encode_str(stuff_val));
        root.insert("StatusAutoBuff".to_string(), encode_str(status_val));
        root.insert("DebuffsRecovery".to_string(), encode_str(debuff_val));
        root.insert("SongMacro2.0".to_string(), encode_str(song_val));
        root.insert("MacroSwitch2.0".to_string(), encode_str(mswitch_val));
        root.insert("ATKDEFMode".to_string(), encode_str(atkdef_val));
        root.insert("AutoSwitch".to_string(), encode_str(as_val));
        root.insert("AutoSwitchHeal".to_string(), encode_str(asheal_val));
        root.insert("Custom".to_string(), encode_str(custom_val));
        root.insert("KeyMacros".to_string(), encode_str(keymacro_val));
        root.insert("Rein".to_string(), encode_str(rein_val));

        let pretty = serde_json::to_string_pretty(&Value::Object(root)).map_err(|e| e.to_string())?;
        backup_daily(&path);
        write_atomic(&path, &pretty)
    }

    pub fn list_all(base_dir: &Path) -> Vec<String> {
        let dir = base_dir.join(PROFILE_FOLDER);
        let mut names = Vec::new();
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("json")).unwrap_or(false) {
                    if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                        names.push(stem.to_string());
                    }
                }
            }
        }
        if !names.iter().any(|n| n == "Default") {
            let _ = Self::new("Default").save(base_dir);
            names.push("Default".to_string());
        }
        names.sort_by(|a, b| {
            if a == "Default" {
                std::cmp::Ordering::Less
            } else if b == "Default" {
                std::cmp::Ordering::Greater
            } else {
                a.to_lowercase().cmp(&b.to_lowercase())
            }
        });
        names
    }

    pub fn duplicate(base_dir: &Path, src: &str, dst: &str) -> Result<Self, String> {
        let dst = dst.trim();
        if dst.is_empty() {
            return Err("Informe um nome válido para o novo perfil.".to_string());
        }
        let target = base_dir.join(PROFILE_FOLDER).join(format!("{}.json", dst));
        if target.exists() {
            return Err(format!("Já existe um perfil chamado '{}'.", dst));
        }
        let mut loaded = Self::load(base_dir, src)?;
        loaded.name = dst.to_string();
        loaded.save(base_dir)?;
        Ok(loaded)
    }

    pub fn rename(base_dir: &Path, old_name: &str, new_name: &str) -> Result<String, String> {
        if old_name.eq_ignore_ascii_case("Default") {
            return Err("O perfil 'Default' não pode ser renomeado.".to_string());
        }
        let dst = new_name.trim();
        if dst.is_empty() {
            return Err("Informe um nome válido para o perfil.".to_string());
        }
        if dst
            .chars()
            .any(|c| matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        {
            return Err("O nome do perfil contém caracteres inválidos.".to_string());
        }
        if dst.eq_ignore_ascii_case("Default") {
            return Err("Não é possível usar o nome reservado 'Default'.".to_string());
        }
        if old_name == dst {
            return Ok(dst.to_string());
        }

        let dir = base_dir.join(PROFILE_FOLDER);
        let old_path = dir.join(format!("{}.json", old_name));
        let new_path = dir.join(format!("{}.json", dst));
        let case_only = old_name.eq_ignore_ascii_case(dst);

        if !old_path.exists() {
            return Err(format!("Perfil '{}' não encontrado.", old_name));
        }
        if !case_only && new_path.exists() {
            return Err(format!("Já existe um perfil chamado '{}'.", dst));
        }

        let mut loaded = Self::load(base_dir, old_name)?;
        loaded.name = dst.to_string();
        if case_only {
            let _ = fs::remove_file(&old_path);
            loaded.save(base_dir)?;
        } else {
            loaded.save(base_dir)?;
            let _ = fs::remove_file(&old_path);
            let _ = fs::remove_file(with_suffix(&old_path, "bak"));
        }
        Ok(dst.to_string())
    }

    pub fn delete(base_dir: &Path, name: &str) -> Result<(), String> {
        if name == "Default" {
            return Err("O perfil 'Default' não pode ser removido.".to_string());
        }
        let path = base_dir.join(PROFILE_FOLDER).join(format!("{}.json", name));
        if path.exists() {
            fs::remove_file(&path).map_err(|e| e.to_string())?;
            let _ = fs::remove_file(with_suffix(&path, "bak"));
        }
        Ok(())
    }
}
