//! Rédea: one press per dismount (the same key mounts and dismounts), Fly Wing while mounted,
//! dismount on chosen skill keys and auto-mount after a period without input.
use super::{sleep_cancellable, SharedState, HOT_FLAG_VERIFICATION, HOT_FLAG_CONNECTED, HOT_FLAG_OPEN_CHAT, HOT_FLAG_RIDING};
use crate::profile::ReinConfig;
use crate::win32::input::{
    any_input_down, foreground_hwnd, is_alt_down, is_vk_down, post_held_key_press, post_key_tap_1ms,
};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// How long the server gets to drop the status before the only retry.
const VERIFY: Duration = Duration::from_millis(600);
const MAX_PRESSES: u8 = 2;
const MIN_BETWEEN_MOUNTS: Duration = Duration::from_millis(2500);
/// After this many mounts without effect, wait for the player to do something first.
const MAX_MOUNT_TRIES: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dismount {
    Done,
    Press,
    Wait,
    GiveUp,
}

/// Shared by every worker that dismounts, so two of them never press the toggle key back to back.
#[derive(Debug, Default)]
pub struct DismountCtl {
    presses: u8,
    last_press: Option<Instant>,
}

impl DismountCtl {
    /// `new_attempt` marks a fresh key press by the player.
    pub fn request(&mut self, riding: bool, new_attempt: bool, now: Instant) -> Dismount {
        if !riding {
            self.presses = 0;
            return Dismount::Done;
        }
        if self.last_press.is_some_and(|t| now.duration_since(t) < VERIFY) {
            return Dismount::Wait;
        }
        if new_attempt {
            self.presses = 0;
        }
        if self.presses >= MAX_PRESSES {
            return Dismount::GiveUp;
        }
        self.presses += 1;
        self.last_press = Some(now);
        Dismount::Press
    }

    fn note_mount(&mut self, now: Instant) {
        self.last_press = Some(now);
    }
}

/// Asks for a dismount and presses the rein key when it is due.
pub fn dismount(shared: &SharedState, hwnd: isize, rein_vk: u16, new_attempt: bool) -> Dismount {
    let riding = is_riding(shared);
    let action = match shared.dismount.lock() {
        Ok(mut ctl) => ctl.request(riding, new_attempt, Instant::now()),
        Err(_) => return Dismount::GiveUp,
    };
    if action == Dismount::Press {
        post_key_tap_1ms(hwnd, rein_vk);
    }
    action
}

fn is_riding(shared: &SharedState) -> bool {
    shared.hot_flags.load(Ordering::Acquire) & HOT_FLAG_RIDING != 0
}

/// Window handle, only while the player is really in the game: focused, chat closed, no verification.
fn playable_hwnd(shared: &SharedState) -> Option<isize> {
    let flags = shared.hot_flags.load(Ordering::Acquire);
    let hwnd = shared.hot_hwnd.load(Ordering::Relaxed);
    let ok = flags & HOT_FLAG_CONNECTED != 0
        && flags & (HOT_FLAG_VERIFICATION | HOT_FLAG_OPEN_CHAT) == 0
        && hwnd != 0
        && foreground_hwnd() == hwnd;
    ok.then_some(hwnd)
}

struct AutoMount {
    last_activity: Instant,
    last_press: Option<Instant>,
    tries: u8,
}

impl AutoMount {
    fn new(now: Instant) -> Self {
        Self { last_activity: now, last_press: None, tries: 0 }
    }

    fn activity(&mut self, now: Instant) {
        self.last_activity = now;
        self.tries = 0;
    }

    fn should_mount(&mut self, riding: bool, idle: Duration, now: Instant) -> bool {
        if riding {
            self.tries = 0;
            return false;
        }
        if self.tries >= MAX_MOUNT_TRIES
            || now.duration_since(self.last_activity) < idle
            || self.last_press.is_some_and(|t| now.duration_since(t) < MIN_BETWEEN_MOUNTS)
        {
            return false;
        }
        self.tries += 1;
        self.last_press = Some(now);
        true
    }
}

/// Remembers held keys so each physical press is reported once.
#[derive(Default)]
struct Edges([bool; 5]);

impl Edges {
    fn pressed(&mut self, slot: usize, down: bool) -> bool {
        let was_down = std::mem::replace(&mut self.0[slot], down);
        down && !was_down
    }
}

pub(super) fn run_rein_loop(shared: Arc<SharedState>) {
    let mut cached_ver = 0u64;
    let mut cfg = ReinConfig::default();
    let mut rein_vk = 0u16;
    let mut edges = Edges::default();
    let mut mount = AutoMount::new(Instant::now());
    let mut dismounting = false;

    while !shared.shutdown.load(Ordering::Relaxed) {
        let ver = shared.profile_version.load(Ordering::Acquire);
        if ver != cached_ver {
            if let Ok(p) = shared.profile.read() {
                cfg = p.rein.clone();
                rein_vk = p.user_preferences.get_off_rein_key.to_vk();
                cached_ver = ver;
            }
        }

        let enabled = cfg.auto_mount || cfg.dismount_on_wing || cfg.dismount_on_keys;
        let on = shared.main_active.load(Ordering::Relaxed);
        if !on || rein_vk == 0 || !enabled {
            mount.activity(Instant::now());
            dismounting = false;
            thread::sleep(Duration::from_millis(50));
            continue;
        }

        let wings = [cfg.fly_wing_key.to_vk(), cfg.unlimited_wing_key.to_vk()];
        let mut wing = None;
        for (i, vk) in wings.into_iter().enumerate() {
            if edges.pressed(i, is_vk_down(vk)) {
                wing = wing.or(Some(vk));
            }
        }
        let mut attacked = false;
        for (i, key) in cfg.dismount_keys.iter().enumerate() {
            attacked |= edges.pressed(wings.len() + i, is_vk_down(key.to_vk()));
        }

        let Some(hwnd) = playable_hwnd(&shared) else {
            mount.activity(Instant::now());
            dismounting = false;
            thread::sleep(Duration::from_millis(20));
            continue;
        };
        let alt = is_alt_down();

        if let Some(wing) = wing.filter(|_| cfg.dismount_on_wing && !alt && is_riding(&shared)) {
            dismount_then_wing(&shared, hwnd, rein_vk, wing, cfg.wing_wait_ms as u64);
            mount.activity(Instant::now());
            dismounting = false;
            continue;
        }

        let new_attempt = attacked && cfg.dismount_on_keys && !alt;
        if dismounting || new_attempt {
            dismounting = matches!(
                dismount(&shared, hwnd, rein_vk, new_attempt),
                Dismount::Press | Dismount::Wait
            );
        }

        if cfg.auto_mount {
            let now = Instant::now();
            if any_input_down() {
                mount.activity(now);
            }
            let alive = shared.snapshot.read().map(|s| s.current_hp > 0).unwrap_or(false);
            let idle = Duration::from_secs(cfg.idle_seconds.max(1) as u64);
            if alive && mount.should_mount(is_riding(&shared), idle, now) {
                if let Ok(mut ctl) = shared.dismount.lock() {
                    ctl.note_mount(now);
                }
                post_key_tap_1ms(hwnd, rein_vk);
            }
        }

        thread::sleep(Duration::from_millis(10));
    }
}

fn dismount_then_wing(shared: &SharedState, hwnd: isize, rein_vk: u16, wing_vk: u16, wait_ms: u64) {
    let mut new_attempt = true;
    loop {
        if !shared.main_active.load(Ordering::Relaxed)
            || shared.shutdown.load(Ordering::Relaxed)
            || playable_hwnd(shared).is_none()
        {
            return;
        }
        match dismount(shared, hwnd, rein_vk, new_attempt) {
            Dismount::Done => break,
            Dismount::GiveUp => return,
            Dismount::Press => new_attempt = false,
            // Still inside another worker's press: keep ours as the pending new attempt.
            Dismount::Wait => {}
        }
        thread::sleep(Duration::from_millis(5));
    }

    // The wait counts from the rein press, not from when the status disappeared.
    let since_press = shared
        .dismount
        .lock()
        .ok()
        .and_then(|c| c.last_press)
        .map(|t| t.elapsed().as_millis() as u64)
        .unwrap_or(0);
    sleep_cancellable(wait_ms.saturating_sub(since_press), &shared.main_active, &shared.shutdown);
    if shared.main_active.load(Ordering::Relaxed) && playable_hwnd(shared).is_some() {
        post_held_key_press(hwnd, wing_vk);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(v: u64) -> Duration {
        Duration::from_millis(v)
    }

    #[test]
    fn dismount_presses_once_then_retries_once() {
        let t = Instant::now();
        let mut c = DismountCtl::default();
        assert_eq!(c.request(true, true, t), Dismount::Press);
        // Spam repeating every few ms must not press the toggle again.
        for i in 1..60 {
            assert_eq!(c.request(true, false, t + ms(i * 10)), Dismount::Wait);
        }
        assert_eq!(c.request(true, false, t + ms(600)), Dismount::Press);
        assert_eq!(c.request(true, false, t + ms(900)), Dismount::Wait);
        assert_eq!(c.request(true, false, t + ms(1300)), Dismount::GiveUp);
        assert_eq!(c.request(true, true, t + ms(1400)), Dismount::Press);
    }

    #[test]
    fn dismount_stops_when_off_the_mount_and_ignores_double_requests() {
        let t = Instant::now();
        let mut c = DismountCtl::default();
        assert_eq!(c.request(false, true, t), Dismount::Done);
        assert_eq!(c.request(true, true, t), Dismount::Press);
        assert_eq!(c.request(true, true, t + ms(50)), Dismount::Wait);
        assert_eq!(c.request(false, false, t + ms(120)), Dismount::Done);
        assert_eq!(c.request(true, true, t + ms(3000)), Dismount::Press);
    }

    #[test]
    fn auto_mount_waits_for_idle_and_spaces_tries() {
        let t = Instant::now();
        let mut m = AutoMount::new(t);
        let idle = ms(3000);
        assert!(!m.should_mount(false, idle, t + ms(2999)));
        assert!(m.should_mount(false, idle, t + ms(3000)));
        assert!(!m.should_mount(false, idle, t + ms(5400)));
        assert!(m.should_mount(false, idle, t + ms(5500)));
        assert!(m.should_mount(false, idle, t + ms(8000)));
        assert!(!m.should_mount(false, idle, t + ms(60_000)), "gives up until new input");
        m.activity(t + ms(61_000));
        assert!(!m.should_mount(false, idle, t + ms(62_000)));
        assert!(m.should_mount(false, idle, t + ms(64_000)));
        assert!(!m.should_mount(true, idle, t + ms(90_000)));
    }

    #[test]
    fn edges_fire_once_per_press() {
        let mut e = Edges::default();
        assert!(e.pressed(0, true));
        assert!(!e.pressed(0, true));
        assert!(!e.pressed(0, false));
        assert!(e.pressed(0, true));
    }
}
