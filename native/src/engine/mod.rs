pub mod rein;

use crate::buffs::status_id as sid;
use crate::config::{ClientDto, MINIMUM_HP_TO_RECOVER};
use crate::keys::WpfKey;
use crate::profile::{AutopotConfig, Profile};
use crate::win32::hook::GlobalKeyboardHook;
use crate::win32::input::{
    cursor_flick_click, is_alt_down, is_vk_down, mouse_event_left_click, post_key_down,
    post_key_down_up, post_left_click, post_right_click, precise_sleep_ms, send_key_down_up,
    send_left_click, set_left_alt_key, set_shift_key,
};
use crate::win32::memory::{GameClient, GameSnapshot, RunningProcess};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const HOT_FLAG_CONNECTED: u32 = 1 << 0;
const HOT_FLAG_VERIFICATION: u32 = 1 << 1;
const HOT_FLAG_OPEN_CHAT: u32 = 1 << 2;
const HOT_FLAG_RIDING: u32 = 1 << 3;

/// Shared runtime state read by all worker threads and the UI without contention.
pub struct SharedState {
    pub snapshot: RwLock<GameSnapshot>,
    pub profile: RwLock<Profile>,
    pub profile_version: AtomicU64,
    pub cities: RwLock<Vec<String>>,
    pub main_active: AtomicBool,
    pub heal_active: AtomicBool,
    pub shutdown: AtomicBool,
    /// Lock-free hot cache updated on every memory snapshot so AHK/ATK-DEF never touch any RwLock!
    pub hot_hwnd: AtomicIsize,
    pub hot_flags: AtomicU32,
    pub dismount: Mutex<rein::DismountCtl>,
    /// When Yggdrasil started being needed (see `ygg_goes_first`).
    ygg_since: Mutex<Option<Instant>>,
}

impl SharedState {
    pub fn new(profile: Profile, cities: Vec<String>) -> Arc<Self> {
        Arc::new(Self {
            snapshot: RwLock::new(GameSnapshot::default()),
            profile: RwLock::new(profile),
            profile_version: AtomicU64::new(1),
            cities: RwLock::new(cities),
            main_active: AtomicBool::new(false),
            heal_active: AtomicBool::new(false),
            shutdown: AtomicBool::new(false),
            hot_hwnd: AtomicIsize::new(0),
            hot_flags: AtomicU32::new(0),
            dismount: Mutex::default(),
            ygg_since: Mutex::new(None),
        })
    }

    #[inline]
    pub fn update_hot_cache(&self, snap: &GameSnapshot) {
        let mut flags = 0u32;
        if snap.connected && snap.hwnd != 0 {
            flags |= HOT_FLAG_CONNECTED;
        }
        if snap.has_status(sid::VERIFICATION) {
            flags |= HOT_FLAG_VERIFICATION;
        }
        if snap.open_chat {
            flags |= HOT_FLAG_OPEN_CHAT;
        }
        if snap.has_status(sid::RIDDING) {
            flags |= HOT_FLAG_RIDING;
        }
        self.hot_hwnd.store(snap.hwnd, Ordering::Relaxed);
        self.hot_flags.store(flags, Ordering::Release);
    }

    pub fn is_city(&self, map_name: &str) -> bool {
        !map_name.is_empty()
            && self
                .cities
                .read()
                .map(|c| c.iter().any(|m| m.trim().eq_ignore_ascii_case(map_name)))
                .unwrap_or(false)
    }

    #[inline]
    pub fn clear_hot_cache(&self) {
        self.hot_hwnd.store(0, Ordering::Relaxed);
        self.hot_flags.store(0, Ordering::Release);
    }

    #[inline]
    pub fn is_hot_connected(&self) -> bool {
        (self.hot_flags.load(Ordering::Acquire) & HOT_FLAG_CONNECTED) != 0
            && self.hot_hwnd.load(Ordering::Relaxed) != 0
    }
}

/// Manages the centralized `GameReader` thread and clean cancellable worker loops.
/// Zero suspended/leaked threads — workers sleep cleanly when OFF and wake/exit cleanly!
pub struct EngineController {
    pub shared: Arc<SharedState>,
    reader_stop: Arc<AtomicBool>,
    reader_handle: Option<JoinHandle<()>>,
    worker_handles: Vec<JoinHandle<()>>,
}

impl EngineController {
    pub fn new(shared: Arc<SharedState>) -> Self {
        let mut workers = Vec::new();
        workers.push(spawn_worker("escobar-autopot", shared.clone(), run_autopot_loop));
        workers.push(spawn_worker("escobar-ygg", shared.clone(), run_ygg_loop));
        workers.push(spawn_worker("escobar-ahk", shared.clone(), run_ahk_loop));
        workers.push(spawn_worker("escobar-autobuff", shared.clone(), run_autobuff_loop));
        workers.push(spawn_worker("escobar-autoswitch", shared.clone(), run_autoswitch_loop));
        workers.push(spawn_worker("escobar-atkdef", shared.clone(), run_atkdef_loop));
        workers.push(spawn_worker("escobar-macros", shared.clone(), run_macros_loop));
        workers.push(spawn_worker("escobar-debuffs", shared.clone(), run_debuffs_loop));
        workers.push(spawn_worker("escobar-timer", shared.clone(), run_skill_timer_loop));
        workers.push(spawn_worker("escobar-custom", shared.clone(), run_custom_loop));
        workers.push(spawn_worker("escobar-rein", shared.clone(), rein::run_rein_loop));

        Self {
            shared,
            reader_stop: Arc::new(AtomicBool::new(false)),
            reader_handle: None,
            worker_handles: workers,
        }
    }

    pub fn attach_process(&mut self, proc_info: &RunningProcess, servers: &[ClientDto]) -> Result<(), String> {
        self.detach_process();

        let mut client = GameClient::attach(proc_info, servers)?;
        // Immediate initial read so Character Name & HP/SP populate right away
        let initial = client.read_snapshot();
        GlobalKeyboardHook::set_game_hwnd(initial.hwnd);
        self.shared.update_hot_cache(&initial);
        if let Ok(mut snap) = self.shared.snapshot.write() {
            *snap = initial;
        }

        let stop = Arc::new(AtomicBool::new(false));
        self.reader_stop = stop.clone();
        let shared = self.shared.clone();

        self.reader_handle = Some(
            thread::Builder::new()
                .name("escobar-mem-reader".to_string())
                .spawn(move || {
                    while !stop.load(Ordering::Relaxed) && !shared.shutdown.load(Ordering::Relaxed) {
                        let snap = client.read_snapshot();
                        shared.update_hot_cache(&snap);
                        if let Ok(mut guard) = shared.snapshot.write() {
                            *guard = snap;
                        }
                        // High-speed 8ms refresh when active, relaxed 120ms when idle (near-0% CPU!)
                        let active = shared.main_active.load(Ordering::Relaxed)
                            || shared.heal_active.load(Ordering::Relaxed);
                        thread::sleep(Duration::from_millis(if active { 8 } else { 120 }));
                    }
                })
                .expect("spawn mem-reader"),
        );

        Ok(())
    }

    pub fn detach_process(&mut self) {
        self.reader_stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.reader_handle.take() {
            let _ = h.join();
        }
        GlobalKeyboardHook::set_game_hwnd(0);
        self.shared.clear_hot_cache();
        if let Ok(mut snap) = self.shared.snapshot.write() {
            *snap = GameSnapshot::default();
        }
    }

    pub fn sync_profile(&self, profile: &Profile) {
        if let Ok(mut guard) = self.shared.profile.write() {
            *guard = profile.clone();
        }
        self.shared.profile_version.fetch_add(1, Ordering::Release);
        crate::keymacro::configure(&profile.key_macros);
        GlobalKeyboardHook::set_toggle_keys(
            WpfKey::from_name(&profile.user_preferences.toggle_state_key),
            WpfKey::from_name(&profile.user_preferences.toggle_state_heal_key),
        );
        GlobalKeyboardHook::set_priority_keys(
            [
                profile.custom.priority_key,
                profile.custom.priority_key2,
                profile.custom.priority_key3,
            ],
            profile.custom.priority_delay,
        );
    }

    pub fn is_connected(&self) -> bool {
        self.shared
            .snapshot
            .read()
            .map(|s| s.connected && s.hwnd != 0)
            .unwrap_or(false)
    }

    pub fn snapshot(&self) -> GameSnapshot {
        self.shared
            .snapshot
            .read()
            .map(|s| s.clone())
            .unwrap_or_default()
    }

    pub fn stop_all(&self) {
        self.shared.main_active.store(false, Ordering::SeqCst);
        self.shared.heal_active.store(false, Ordering::SeqCst);
    }
}

impl Drop for EngineController {
    fn drop(&mut self) {
        self.shared.shutdown.store(true, Ordering::SeqCst);
        self.stop_all();
        self.detach_process();
        for h in self.worker_handles.drain(..) {
            let _ = h.join();
        }
    }
}

fn spawn_worker(
    name: &str,
    shared: Arc<SharedState>,
    func: fn(Arc<SharedState>),
) -> JoinHandle<()> {
    thread::Builder::new()
        .name(name.to_string())
        .spawn(move || func(shared))
        .expect("spawn worker")
}

fn sleep_cancellable(ms: u64, flag: &AtomicBool, shutdown: &AtomicBool) {
    let target = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < target {
        if !flag.load(Ordering::Relaxed) || shutdown.load(Ordering::Relaxed) {
            return;
        }
        let rem = target.saturating_duration_since(Instant::now());
        thread::sleep(rem.min(Duration::from_millis(25)));
    }
}

/// Pure lock-free atomic read (~1ns, zero RwLock contention) for hot spam/combat loops.
/// Returns `Some((hwnd, is_riding))` if connected and neither the verification nor (OpenChat && stop_with_chat) is active.
#[inline]
fn hot_spam_state(shared: &SharedState, stop_with_chat: bool) -> Option<(isize, bool)> {
    let flags = shared.hot_flags.load(Ordering::Acquire);
    if (flags & HOT_FLAG_CONNECTED) == 0 {
        return None;
    }
    let hwnd = shared.hot_hwnd.load(Ordering::Relaxed);
    if hwnd == 0 {
        return None;
    }
    if (flags & HOT_FLAG_VERIFICATION) != 0 || ((flags & HOT_FLAG_OPEN_CHAT) != 0 && stop_with_chat) {
        return None;
    }
    Some((hwnd, (flags & HOT_FLAG_RIDING) != 0))
}

fn read_snap(shared: &SharedState) -> GameSnapshot {
    shared
        .snapshot
        .read()
        .map(|s| s.clone())
        .unwrap_or_default()
}

fn read_prof(shared: &SharedState) -> Profile {
    shared
        .profile
        .read()
        .map(|p| p.clone())
        .unwrap_or_else(|_| Profile::new("Default"))
}

/// Returns whether the key was sent.
fn post_if_no_alt(hwnd: isize, key: WpfKey) -> bool {
    let send = key.is_valid() && !is_alt_down();
    if send {
        post_key_down(hwnd, key.to_vk());
    }
    send
}

fn press_pot_key(hwnd: isize, key: WpfKey) {
    if key.is_valid() && !is_alt_down() {
        post_key_down_up(hwnd, key.to_vk());
    }
}

// =========================================================================
// 1. AUTOPOT (Normal + Yggdrasil) + AUTOSWITCH HEAL (Heal Status)
// =========================================================================
fn run_autopot_loop(shared: Arc<SharedState>) {
    let mut last_switch_heal = Instant::now() - Duration::from_secs(60);

    while !shared.shutdown.load(Ordering::Relaxed) {
        if !shared.heal_active.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(40));
            continue;
        }

        if GlobalKeyboardHook::handle_priority_key() {
            thread::sleep(Duration::from_millis(10));
            continue;
        }

        let snap = read_snap(&shared);
        if !snap.connected || snap.hwnd == 0 {
            thread::sleep(Duration::from_millis(50));
            continue;
        }

        let prof = read_prof(&shared);
        let in_city = shared.is_city(&snap.current_map);

        // Keeps the Yggdrasil window up to date even when no normal potion is due.
        ygg_goes_first(&shared, &snap);

        let can_heal = snap.current_hp > 0
            && !snap.has_status(sid::VERIFICATION)
            && !snap.has_status(sid::COMPETITIVA)
            && !(snap.open_chat && prof.user_preferences.stop_with_chat)
            && !(prof.user_preferences.stop_heal_city && in_city);

        if can_heal {
            let has_fc = snap.has_status(sid::CRITICALWOUND);
            // Normal Autopot
            run_single_autopot(&shared, &prof.autopot, false, has_fc);

            // AutoSwitch Heal
            let ash = &prof.auto_switch_heal;
            let delay_secs = ash.equip_delay.max(1) as u64;
            if last_switch_heal.elapsed() >= Duration::from_secs(delay_secs) {
                let s = read_snap(&shared);
                let mut did_any = false;
                if ash.less_hp_percent > 0 && s.is_hp_below(ash.less_hp_percent) {
                    post_if_no_alt(s.hwnd, ash.less_hp_key);
                    did_any = true;
                } else if ash.more_hp_percent > 0 && s.is_hp_above(ash.more_hp_percent) {
                    post_if_no_alt(s.hwnd, ash.more_hp_key);
                    did_any = true;
                }

                if ash.less_sp_percent > 0 && s.is_sp_below(ash.less_sp_percent) {
                    post_if_no_alt(s.hwnd, ash.less_sp_key);
                    did_any = true;
                } else if ash.more_sp_percent > 0 && s.is_sp_above(ash.more_sp_percent) {
                    post_if_no_alt(s.hwnd, ash.more_sp_key);
                    did_any = true;
                }
                if did_any {
                    last_switch_heal = Instant::now();
                }
            }
        }

        let delay = prof.autopot.delay.max(1) as u64;
        precise_sleep_ms(delay);
    }
}

/// Yggdrasil runs on its own thread, so a normal potion that is not keeping up never delays it.
fn run_ygg_loop(shared: Arc<SharedState>) {
    while !shared.shutdown.load(Ordering::Relaxed) {
        if !shared.heal_active.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(40));
            continue;
        }
        let cfg = read_prof(&shared).autopot_ygg;
        run_single_autopot(&shared, &cfg, true, false);
        precise_sleep_ms((cfg.delay.max(1) as u64).min(20));
    }
}

/// Head start Yggdrasil gets over the normal potion. It is bounded so that running out of
/// Yggdrasil never stops the normal potion.
const YGG_HEAD_START: Duration = Duration::from_millis(150);

fn within_head_start(since: &mut Option<Instant>, needed: bool, now: Instant) -> bool {
    if !needed {
        *since = None;
        return false;
    }
    now.duration_since(*since.get_or_insert(now)) < YGG_HEAD_START
}

fn ygg_goes_first(shared: &SharedState, s: &GameSnapshot) -> bool {
    let needed = shared
        .profile
        .read()
        .map(|p| {
            let y = &p.autopot_ygg;
            (y.hp_key.is_valid() && s.is_hp_below(y.hp_percent))
                || (y.sp_key.is_valid() && s.is_sp_below(y.sp_percent))
        })
        .unwrap_or(false);
    shared
        .ygg_since
        .lock()
        .map(|mut since| within_head_start(&mut since, needed, Instant::now()))
        .unwrap_or(false)
}

fn run_single_autopot(shared: &SharedState, cfg: &AutopotConfig, is_ygg: bool, has_fc: bool) {
    if cfg.hp_key.is_none() && cfg.sp_key.is_none() {
        return;
    }
    if cfg.first_heal == "firstSP" {
        heal_sp(shared, cfg, is_ygg, has_fc, true);
    } else {
        heal_hp(shared, cfg, is_ygg, has_fc, true);
    }
}

fn can_continue_heal(shared: &SharedState) -> Option<GameSnapshot> {
    if !shared.heal_active.load(Ordering::Relaxed) || shared.shutdown.load(Ordering::Relaxed) {
        return None;
    }
    if GlobalKeyboardHook::handle_priority_key() {
        return None;
    }
    let s = read_snap(shared);
    if !s.connected || s.hwnd == 0 {
        return None;
    }
    let p = read_prof(shared);
    let in_city = shared.is_city(&s.current_map);
    if s.current_hp == 0
        || s.has_status(sid::VERIFICATION)
        || s.has_status(sid::COMPETITIVA)
        || (s.open_chat && p.user_preferences.stop_with_chat)
        || (p.user_preferences.stop_heal_city && in_city)
    {
        return None;
    }
    Some(s)
}

fn heal_hp(shared: &SharedState, cfg: &AutopotConfig, is_ygg: bool, has_fc: bool, chain_sp: bool) {
    let Some(snap) = can_continue_heal(shared) else { return };
    if cfg.hp_key.is_none() || !snap.is_hp_below(cfg.hp_percent) {
        if chain_sp {
            heal_sp(shared, cfg, is_ygg, has_fc, false);
        }
        return;
    }
    if !is_ygg && cfg.stop_witch_fc && has_fc {
        if chain_sp {
            heal_sp(shared, cfg, is_ygg, has_fc, false);
        }
        return;
    }

    let mut equipped_before = false;
    if !is_ygg && cfg.hp_equip_before.is_valid() {
        press_pot_key(snap.hwnd, cfg.hp_equip_before);
        press_pot_key(snap.hwnd, cfg.hp_equip_before);
        equipped_before = true;
    }

    let mut pot_count = 0u32;
    let delay = cfg.delay.max(1) as u64;
    while let Some(s) = can_continue_heal(shared) {
        if !s.is_hp_below(cfg.hp_percent) {
            break;
        }
        if !is_ygg && ygg_goes_first(shared, &s) {
            precise_sleep_ms(5);
            continue;
        }
        press_pot_key(s.hwnd, cfg.hp_key);
        pot_count += 1;
        if pot_count > 3 && cfg.sp_key.is_valid() && s.is_sp_below(cfg.sp_percent) {
            press_pot_key(s.hwnd, cfg.sp_key);
            break;
        }
        precise_sleep_ms(delay);
    }

    if equipped_before && cfg.hp_equip_after.is_valid() {
        press_pot_key(snap.hwnd, cfg.hp_equip_after);
        press_pot_key(snap.hwnd, cfg.hp_equip_after);
    }

    if chain_sp {
        heal_sp(shared, cfg, is_ygg, has_fc, false);
    }
}

fn heal_sp(shared: &SharedState, cfg: &AutopotConfig, is_ygg: bool, has_fc: bool, chain_hp: bool) {
    let Some(snap) = can_continue_heal(shared) else { return };
    if cfg.sp_key.is_none() || !snap.is_sp_below(cfg.sp_percent) {
        if chain_hp {
            heal_hp(shared, cfg, is_ygg, has_fc, false);
        }
        return;
    }

    let mut equipped_before = false;
    if !is_ygg && cfg.sp_equip_before.is_valid() {
        press_pot_key(snap.hwnd, cfg.sp_equip_before);
        press_pot_key(snap.hwnd, cfg.sp_equip_before);
        equipped_before = true;
    }

    let mut pot_count = 0u32;
    let delay = cfg.delay.max(1) as u64;
    while let Some(s) = can_continue_heal(shared) {
        if !s.is_sp_below(cfg.sp_percent) {
            break;
        }
        if !is_ygg && ygg_goes_first(shared, &s) {
            precise_sleep_ms(5);
            continue;
        }
        press_pot_key(s.hwnd, cfg.sp_key);
        pot_count += 1;
        if pot_count > 3 && cfg.hp_key.is_valid() && s.is_hp_below(cfg.hp_percent) {
            if is_ygg || !(cfg.stop_witch_fc && has_fc) {
                press_pot_key(s.hwnd, cfg.hp_key);
            }
            break;
        }
        precise_sleep_ms(delay);
    }

    if equipped_before && cfg.sp_equip_after.is_valid() {
        press_pot_key(snap.hwnd, cfg.sp_equip_after);
        press_pot_key(snap.hwnd, cfg.sp_equip_after);
    }

    if chain_hp {
        heal_hp(shared, cfg, is_ygg, has_fc, false);
    }
}

// =========================================================================
// 2. SKILL SPAMMER / AHK (Main Status — Zero-Allocation High-Precision Loop)
// =========================================================================
#[inline]
fn maybe_get_off_rein_fast(
    shared: &SharedState,
    hwnd: isize,
    is_riding: bool,
    up: &crate::profile::UserPreferences,
    new_attempt: &mut bool,
) {
    if up.get_off_rein && is_riding && up.get_off_rein_key.is_valid() {
        rein::dismount(shared, hwnd, up.get_off_rein_key.to_vk(), *new_attempt);
        *new_attempt = false;
    }
}

#[inline]
fn maybe_switch_ammo_fast(hwnd: isize, up: &crate::profile::UserPreferences, toggle: &mut bool) {
    if up.switch_ammo && up.ammo1_key.is_valid() && up.ammo2_key.is_valid() {
        let k = if !*toggle {
            *toggle = true;
            up.ammo1_key
        } else {
            *toggle = false;
            up.ammo2_key
        };
        post_key_down(hwnd, k.to_vk());
    }
}

fn run_ahk_loop(shared: Arc<SharedState>) {
    let mut cached_ver = 0u64;
    let mut cached_entries: Vec<(u16, bool)> = Vec::new();
    let mut cached_delay = 10u64;
    let mut cached_mode = 0u8; // 0=Compat, 1=Sync, 2=SpeedBoost
    let mut cached_flick = false;
    let mut cached_no_shift = false;
    let mut cached_prefs = crate::profile::UserPreferences::default();

    while !shared.shutdown.load(Ordering::Relaxed) {
        if !shared.main_active.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(30));
            continue;
        }

        let ver = shared.profile_version.load(Ordering::Acquire);
        if ver != cached_ver {
            if let Ok(p) = shared.profile.read() {
                cached_entries.clear();
                for entry in p.ahk.ahk_entries.values() {
                    let vk = entry.key.to_vk();
                    if vk != 0 {
                        cached_entries.push((vk, entry.click_active));
                    }
                }
                cached_delay = p.ahk.ahk_delay as u64;
                cached_mode = match p.ahk.ahk_mode.as_str() {
                    "ahkSynchronous" => 1,
                    "ahkSpeedBoost" => 2,
                    _ => 0,
                };
                cached_flick = p.ahk.mouse_flick;
                cached_no_shift = p.ahk.no_shift;
                cached_prefs = p.user_preferences.clone();
                cached_ver = ver;
            }
        }

        if cached_entries.is_empty() {
            thread::sleep(Duration::from_millis(30));
            continue;
        }

        for &(vk, click_active) in &cached_entries {
            if !shared.main_active.load(Ordering::Relaxed) {
                break;
            }
            if !is_vk_down(vk) {
                continue;
            }

            match cached_mode {
                0 => {
                    // Compatibility
                    if is_alt_down() {
                        continue;
                    }
                    if click_active {
                        if cached_no_shift {
                            set_shift_key(true);
                        }
                        let mut ammo = false;
                        let mut new_attempt = true;
                        while is_vk_down(vk) && shared.main_active.load(Ordering::Relaxed) {
                            if let Some((hwnd, riding)) =
                                hot_spam_state(&shared, cached_prefs.stop_with_chat)
                            {
                                maybe_get_off_rein_fast(&shared, hwnd, riding, &cached_prefs, &mut new_attempt);
                                maybe_switch_ammo_fast(hwnd, &cached_prefs, &mut ammo);
                                post_key_down(hwnd, vk);
                                if cached_flick {
                                    cursor_flick_click(hwnd, false);
                                } else {
                                    post_left_click(hwnd);
                                }
                                precise_sleep_ms(cached_delay);
                            } else {
                                precise_sleep_ms(5);
                            }
                        }
                        if cached_no_shift {
                            set_shift_key(false);
                        }
                    } else {
                        let mut ammo = false;
                        let mut new_attempt = true;
                        while is_vk_down(vk) && shared.main_active.load(Ordering::Relaxed) {
                            if let Some((hwnd, riding)) =
                                hot_spam_state(&shared, cached_prefs.stop_with_chat)
                            {
                                maybe_get_off_rein_fast(&shared, hwnd, riding, &cached_prefs, &mut new_attempt);
                                maybe_switch_ammo_fast(hwnd, &cached_prefs, &mut ammo);
                                post_key_down(hwnd, vk);
                                precise_sleep_ms(cached_delay);
                            } else {
                                precise_sleep_ms(5);
                            }
                        }
                    }
                }
                1 => {
                    // Synchronous
                    let mut ammo = false;
                    let mut new_attempt = true;
                    while is_vk_down(vk) && shared.main_active.load(Ordering::Relaxed) {
                        if cached_no_shift {
                            set_shift_key(true);
                        }
                        if let Some((hwnd, riding)) =
                            hot_spam_state(&shared, cached_prefs.stop_with_chat)
                        {
                            maybe_get_off_rein_fast(&shared, hwnd, riding, &cached_prefs, &mut new_attempt);
                            maybe_switch_ammo_fast(hwnd, &cached_prefs, &mut ammo);
                            send_key_down_up(hwnd, vk);
                            if click_active {
                                if cached_flick {
                                    cursor_flick_click(hwnd, true);
                                } else {
                                    send_left_click(hwnd);
                                }
                            }
                            precise_sleep_ms(cached_delay);
                        } else {
                            precise_sleep_ms(5);
                        }
                        if cached_no_shift {
                            set_shift_key(false);
                        }
                    }
                }
                _ => {
                    // Speed Boost
                    let mut ammo = false;
                    let mut new_attempt = true;
                    while is_vk_down(vk) && shared.main_active.load(Ordering::Relaxed) {
                        if let Some((hwnd, riding)) =
                            hot_spam_state(&shared, cached_prefs.stop_with_chat)
                        {
                            maybe_get_off_rein_fast(&shared, hwnd, riding, &cached_prefs, &mut new_attempt);
                            maybe_switch_ammo_fast(hwnd, &cached_prefs, &mut ammo);
                            post_key_down(hwnd, vk);
                            if click_active {
                                mouse_event_left_click();
                            }
                            precise_sleep_ms(cached_delay);
                        } else {
                            precise_sleep_ms(5);
                        }
                    }
                }
            }
        }

        // Clean OS-yielding 1ms idle poll (~0.01% CPU, 5x faster first-press wakeup than C#'s 5ms _4RThread!)
        precise_sleep_ms(1);
    }
}

// =========================================================================
// 3. AUTOBUFF SKILLS & AUTOBUFF STUFFS (Main Status)
// =========================================================================
/// Buffs the game refuses under Quagmire / Decrease AGI. Only these are skipped, not the queue.
fn buff_is_blocked(id: u32, quagmire: bool, dec_agi: bool) -> bool {
    (quagmire
        && matches!(
            id,
            sid::CONCENTRATION
                | sid::INC_AGI
                | sid::TRUESIGHT
                | sid::ADRENALINE
                | sid::SPEARQUICKEN
                | sid::ONEHANDQUICKEN
                | sid::WINDWALK
                | sid::TWOHANDQUICKEN
        ))
        || (dec_agi
            && matches!(
                id,
                sid::TWOHANDQUICKEN
                    | sid::ADRENALINE
                    | sid::ADRENALINE2
                    | sid::ONEHANDQUICKEN
                    | sid::SPEARQUICKEN
            ))
}

fn run_autobuff_loop(shared: Arc<SharedState>) {
    while !shared.shutdown.load(Ordering::Relaxed) {
        if !shared.main_active.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(50));
            continue;
        }

        if GlobalKeyboardHook::handle_priority_key() {
            thread::sleep(Duration::from_millis(20));
            continue;
        }

        let snap = read_snap(&shared);
        let prof = read_prof(&shared);
        if !snap.connected || snap.hwnd == 0 {
            thread::sleep(Duration::from_millis(100));
            continue;
        }

        let in_city = shared.is_city(&snap.current_map);
        let can_buff = !snap.has_status(sid::VERIFICATION)
            && !(snap.open_chat && prof.user_preferences.stop_with_chat)
            && !(prof.user_preferences.stop_buffs_city && in_city);

        if can_buff {
            // --- Skills ---
            let on_mount = snap.has_status(sid::RIDDING);
            if !on_mount || !prof.user_preferences.stop_buffs_rein {
                let found_quag = snap.has_status(sid::QUAGMIRE);
                let found_dec_agi = snap.has_status(sid::DECREASE_AGI);
                let has_overthrust_max = snap.has_status(sid::OVERTHRUSTMAX);
                let has_any_warm = snap.active_statuses().any(sid::is_warm_variant);

                for &(id, key) in &prof.autobuff_skill.buff_mapping.entries {
                    if !shared.main_active.load(Ordering::Relaxed) || GlobalKeyboardHook::handle_priority_key() {
                        break;
                    }
                    let already_active = snap.has_status(id)
                        || (id == sid::OVERTHRUST && has_overthrust_max)
                        || (id == sid::WARM && has_any_warm);
                    if already_active {
                        continue;
                    }
                    if buff_is_blocked(id, found_quag, found_dec_agi) {
                        continue;
                    }
                    let live = read_snap(&shared);
                    if live.current_hp >= MINIMUM_HP_TO_RECOVER {
                        post_if_no_alt(live.hwnd, key);
                        sleep_cancellable(
                            prof.autobuff_skill.delay.max(15) as u64,
                            &shared.main_active,
                            &shared.shutdown,
                        );
                    }
                }
            }

            // --- Stuffs ---
            let snap2 = read_snap(&shared);
            let found_quag = snap2.has_status(sid::QUAGMIRE);
            let found_dec_agi = snap2.has_status(sid::DECREASE_AGI);
            let has_overthrust_max = snap2.has_status(sid::OVERTHRUSTMAX);

            for &(id, key) in &prof.autobuff_stuff.buff_mapping.entries {
                if !shared.main_active.load(Ordering::Relaxed) || GlobalKeyboardHook::handle_priority_key() {
                    break;
                }
                let already_active =
                    snap2.has_status(id) || (id == sid::OVERTHRUST && has_overthrust_max);
                if already_active {
                    continue;
                }
                if buff_is_blocked(id, found_quag, found_dec_agi) {
                    continue;
                }
                let live = read_snap(&shared);
                if live.current_hp >= MINIMUM_HP_TO_RECOVER {
                    post_if_no_alt(live.hwnd, key);
                    sleep_cancellable(
                        prof.autobuff_stuff.delay.max(15) as u64,
                        &shared.main_active,
                        &shared.shutdown,
                    );
                }
            }
        }

        sleep_cancellable(500, &shared.main_active, &shared.shutdown);
    }
}

// =========================================================================
// 4. AUTO SWITCH (Main Status)
// =========================================================================
fn run_autoswitch_loop(shared: Arc<SharedState>) {
    while !shared.shutdown.load(Ordering::Relaxed) {
        if !shared.main_active.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(50));
            continue;
        }
        if GlobalKeyboardHook::handle_priority_key() {
            thread::sleep(Duration::from_millis(20));
            continue;
        }

        let snap = read_snap(&shared);
        let prof = read_prof(&shared);
        if !snap.connected || snap.hwnd == 0 || prof.auto_switch.entries.is_empty() {
            thread::sleep(Duration::from_millis(100));
            continue;
        }

        let in_city = shared.is_city(&snap.current_map);
        let can_switch = !snap.has_status(sid::VERIFICATION)
            && !(snap.open_chat && prof.user_preferences.stop_with_chat)
            && !(prof.user_preferences.stop_buffs_city && in_city);

        if can_switch {
            let has_any_warm = snap.active_statuses().any(sid::is_warm_variant);
            let switch_delay = prof.auto_switch.switch_equip_delay as u64;

            for entry in &prof.auto_switch.entries {
                if !shared.main_active.load(Ordering::Relaxed) {
                    break;
                }
                if entry.item_key.is_none() {
                    continue;
                }
                let already = snap.has_status(entry.skill_id)
                    || (entry.skill_id == sid::WARM && has_any_warm);
                if already {
                    continue;
                }
                let live = read_snap(&shared);
                if live.current_sp > 8 {
                    post_if_no_alt(live.hwnd, entry.item_key);
                    sleep_cancellable(switch_delay, &shared.main_active, &shared.shutdown);
                    post_if_no_alt(live.hwnd, entry.skill_key);
                    sleep_cancellable(switch_delay, &shared.main_active, &shared.shutdown);
                    post_if_no_alt(live.hwnd, entry.next_item_key);
                    sleep_cancellable(switch_delay, &shared.main_active, &shared.shutdown);
                }
            }
        }

        sleep_cancellable(
            prof.auto_switch.delay.max(50) as u64,
            &shared.main_active,
            &shared.shutdown,
        );
    }
}

// =========================================================================
// 5. ATK x DEF (Main Status — Zero-Allocation High-Precision Loop)
// =========================================================================
fn run_atkdef_loop(shared: Arc<SharedState>) {
    let mut cached_ver = 0u64;
    let mut cached_lanes: Vec<crate::profile::EquipLane> = Vec::new();
    let mut cached_prefs = crate::profile::UserPreferences::default();

    while !shared.shutdown.load(Ordering::Relaxed) {
        if !shared.main_active.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(30));
            continue;
        }

        let ver = shared.profile_version.load(Ordering::Acquire);
        if ver != cached_ver {
            if let Ok(p) = shared.profile.read() {
                cached_lanes = p.atk_def.equip_configs.clone();
                cached_prefs = p.user_preferences.clone();
                cached_ver = ver;
            }
        }

        for lane in &cached_lanes {
            let vk = lane.key_spammer.to_vk();
            if vk == 0 || !is_vk_down(vk) || is_alt_down() {
                continue;
            }

            let mut equipped_atk = false;
            let mut ammo = false;
            let mut new_attempt = true;
            let ahk_delay = lane.ahk_delay as u64;
            let sw_delay = lane.switch_delay as u64;

            while is_vk_down(vk) && shared.main_active.load(Ordering::Relaxed) {
                let Some((hwnd, riding)) = hot_spam_state(&shared, cached_prefs.stop_with_chat)
                else {
                    break;
                };
                if !equipped_atk {
                    for i in 1..=6 {
                        let key_name = format!("in{}Atk{}", lane.id, i);
                        if let Some(&k) = lane.atk_keys.get(&key_name) {
                            if k.is_valid() {
                                post_key_down(hwnd, k.to_vk());
                                precise_sleep_ms(sw_delay);
                            }
                        }
                    }
                    equipped_atk = true;
                }

                maybe_get_off_rein_fast(&shared, hwnd, riding, &cached_prefs, &mut new_attempt);
                post_key_down(hwnd, vk);
                if lane.key_spammer_with_click {
                    maybe_switch_ammo_fast(hwnd, &cached_prefs, &mut ammo);
                    post_left_click(hwnd);
                }
                precise_sleep_ms(ahk_delay);
            }

            if equipped_atk {
                if let Some((hwnd, _)) = hot_spam_state(&shared, cached_prefs.stop_with_chat) {
                    for i in 1..=6 {
                        let key_name = format!("in{}Def{}", lane.id, i);
                        if let Some(&k) = lane.def_keys.get(&key_name) {
                            if k.is_valid() {
                                post_key_down(hwnd, k.to_vk());
                                precise_sleep_ms(sw_delay);
                            }
                        }
                    }
                }
            }
        }

        // Clean OS-yielding 1ms idle poll (~0.01% CPU!)
        precise_sleep_ms(1);
    }
}

// =========================================================================
// 6. MACRO SONGS & MACRO SWITCH (Main Status)
// =========================================================================
fn run_macros_loop(shared: Arc<SharedState>) {
    while !shared.shutdown.load(Ordering::Relaxed) {
        if !shared.main_active.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(50));
            continue;
        }

        let prof = read_prof(&shared);
        let snap = read_snap(&shared);
        if snap.connected
            && snap.hwnd != 0
            && !snap.has_status(sid::VERIFICATION)
            && !(snap.open_chat && prof.user_preferences.stop_with_chat)
        {
            execute_macro_chains(&shared, snap.hwnd, &prof.song_macro.chain_configs);
            execute_macro_chains(&shared, snap.hwnd, &prof.macro_switch.chain_configs);
        }

        thread::sleep(Duration::from_millis(50));
    }
}

fn execute_macro_chains(
    shared: &SharedState,
    hwnd: isize,
    chains: &[crate::profile::ChainLane],
) {
    for chain in chains {
        let trig_vk = chain.trigger.to_vk();
        if trig_vk == 0 || !is_vk_down(trig_vk) {
            continue;
        }
        for i in 1..=8 {
            if !shared.main_active.load(Ordering::Relaxed) {
                return;
            }
            let kname = format!("in{}mac{}", i, chain.id);
            let Some(entry) = chain.macro_entries.get(&kname) else {
                continue;
            };
            if !entry.key.is_valid() {
                continue;
            }
            if chain.instrument_key.is_valid() {
                post_key_down(hwnd, chain.instrument_key.to_vk());
                thread::sleep(Duration::from_millis(30));
            }
            if entry.delay > 0 {
                thread::sleep(Duration::from_millis(entry.delay as u64));
            }
            post_key_down(hwnd, entry.key.to_vk());
            if entry.has_click {
                post_left_click(hwnd);
            }
            if chain.dagger_key.is_valid() {
                post_key_down(hwnd, chain.dagger_key.to_vk());
                thread::sleep(Duration::from_millis(30));
            }
        }
    }
}

// =========================================================================
// 7. STATUS RECOVERY & DEBUFFS RECOVERY (Main Status)
// =========================================================================
fn cure_ready(last: Option<&Instant>, cooldown: Duration, now: Instant) -> bool {
    last.map_or(true, |t| now.duration_since(*t) >= cooldown)
}

fn run_debuffs_loop(shared: Arc<SharedState>) {
    // One cooldown per key: a single potion often cures several statuses.
    let mut last_use: HashMap<u32, Instant> = HashMap::new();
    while !shared.shutdown.load(Ordering::Relaxed) {
        if !shared.main_active.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(50));
            continue;
        }

        let snap = read_snap(&shared);
        let prof = read_prof(&shared);
        let cooldown = Duration::from_millis(prof.user_preferences.cure_cooldown_ms as u64);
        if snap.connected
            && snap.hwnd != 0
            && !snap.has_status(sid::VERIFICATION)
            && !(snap.open_chat && prof.user_preferences.stop_with_chat)
        {
            for active in snap.active_statuses() {
                for map in [&prof.status_recovery.buff_mapping, &prof.debuffs_recovery.buff_mapping] {
                    let key = map.get(active);
                    let now = Instant::now();
                    if key.is_valid()
                        && cure_ready(last_use.get(&key.0), cooldown, now)
                        && post_if_no_alt(snap.hwnd, key)
                    {
                        last_use.insert(key.0, now);
                    }
                }
            }
        }

        let delay = prof.debuffs_recovery.delay.max(5) as u64;
        thread::sleep(Duration::from_millis(delay));
    }
}

// =========================================================================
// 8. SKILL TIMER — all 4 independent slots in 1 lightweight loop! (Main Status)
// =========================================================================
fn run_skill_timer_loop(shared: Arc<SharedState>) {
    let mut next_fire: [Option<Instant>; 4] = [None; 4];
    let mut was_active = false;

    while !shared.shutdown.load(Ordering::Relaxed) {
        let active = shared.main_active.load(Ordering::Relaxed);
        if !active {
            was_active = false;
            next_fire = [None; 4];
            thread::sleep(Duration::from_millis(50));
            continue;
        }

        let now = Instant::now();
        if !was_active {
            was_active = true;
            next_fire = [Some(now); 4];
        }

        let snap = read_snap(&shared);
        let prof = read_prof(&shared);
        let in_city = shared.is_city(&snap.current_map);
        let allowed = snap.connected
            && snap.hwnd != 0
            && !snap.has_status(sid::VERIFICATION)
            && !(snap.open_chat && prof.user_preferences.stop_with_chat)
            && !(prof.user_preferences.stop_buffs_city && in_city);

        for slot in 0..4usize {
            let key_str = (slot + 1).to_string();
            let Some(cfg) = prof.skill_timer.skill_timer.get(&key_str) else {
                continue;
            };
            if !cfg.key.is_valid() {
                continue;
            }
            let due = next_fire[slot].map(|t| now >= t).unwrap_or(true);
            if due {
                if allowed {
                    post_key_down(snap.hwnd, cfg.key.to_vk());
                }
                let secs = cfg.delay.max(1) as u64;
                next_fire[slot] = Some(now + Duration::from_secs(secs));
            }
        }

        thread::sleep(Duration::from_millis(50));
    }
}

// =========================================================================
// 9. CUSTOM — Transfer Item (Alt + Right Click spam) (Main Status)
// =========================================================================
fn run_custom_loop(shared: Arc<SharedState>) {
    while !shared.shutdown.load(Ordering::Relaxed) {
        if !shared.main_active.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(50));
            continue;
        }

        let prof = read_prof(&shared);
        let ti_vk = prof.custom.ti_mode.to_vk();
        if ti_vk != 0 && is_vk_down(ti_vk) {
            let snap = read_snap(&shared);
            if snap.connected
                && snap.hwnd != 0
                && !snap.has_status(sid::VERIFICATION)
                && !(snap.open_chat && prof.user_preferences.stop_with_chat)
            {
                set_left_alt_key(true);
                while is_vk_down(ti_vk) && shared.main_active.load(Ordering::Relaxed) {
                    post_right_click(snap.hwnd);
                    precise_sleep_ms(10);
                }
                set_left_alt_key(false);
            }
        }

        thread::sleep(Duration::from_millis(40));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dead_character_never_pots() {
        let shared = SharedState::new(Profile::new("T"), Vec::new());
        shared.heal_active.store(true, Ordering::SeqCst);
        let set_hp = |hp| {
            let mut s = shared.snapshot.write().unwrap();
            s.connected = true;
            s.hwnd = 1;
            s.max_hp = 100;
            s.current_hp = hp;
        };
        set_hp(0);
        assert!(can_continue_heal(&shared).is_none());
        set_hp(1);
        assert!(can_continue_heal(&shared).is_some());
    }

    #[test]
    fn ygg_head_start_is_bounded() {
        let t = Instant::now();
        let mut since = None;
        assert!(within_head_start(&mut since, true, t));
        assert!(!within_head_start(&mut since, true, t + YGG_HEAD_START));
        assert!(!within_head_start(&mut since, false, t + YGG_HEAD_START));
        assert!(within_head_start(&mut since, true, t + Duration::from_secs(1)));
    }

    #[test]
    fn only_the_refused_buffs_are_blocked() {
        assert!(buff_is_blocked(sid::INC_AGI, true, false));
        assert!(buff_is_blocked(sid::ADRENALINE2, false, true));
        assert!(!buff_is_blocked(sid::INC_AGI, false, true));
        assert!(!buff_is_blocked(sid::OVERTHRUST, true, true));
    }

    #[test]
    fn cure_respects_cooldown() {
        let t = Instant::now();
        let cd = Duration::from_millis(200);
        assert!(cure_ready(None, cd, t));
        assert!(!cure_ready(Some(&t), cd, t + Duration::from_millis(199)));
        assert!(cure_ready(Some(&t), cd, t + cd));
    }
}
