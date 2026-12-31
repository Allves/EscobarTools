#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod buffs;
mod config;
mod engine;
mod keymacro;
mod logfile;
mod monitor;
mod keys;
mod profile;
mod ui;
mod updater;
mod win32;

use crate::config::{APP_NAME, APP_VERSION};
use crate::ui::EscobarApp;
use egui::Vec2;

fn main() -> eframe::Result<()> {
    logfile::install_panic_hook();
    updater::cleanup_old_files();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title(format!("{} — {}", APP_NAME, APP_VERSION))
        .with_inner_size(Vec2::new(956.0, 640.0))
        .with_min_inner_size(Vec2::new(856.0, 560.0));

    if let Some(icon) = assets::load_window_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let result = eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(EscobarApp::new(cc)))),
    );
    match &result {
        Ok(()) => logfile::write("Encerrado"),
        Err(e) => logfile::write(&format!("ERRO ao abrir a janela: {e}")),
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buffs::{DEBUFF_LIST, SKILL_CATEGORIES, STUFF_CATEGORIES};
    use crate::keys::WpfKey;
    use crate::profile::Profile;

    #[test]
    fn test_wpf_key_roundtrip() {
        for (name, expected_wpf, expected_vk) in [
            ("End", 21u32, 0x23u16),
            ("F1", 90, 0x70),
            ("F9", 98, 0x78),
            ("D1", 35, 0x31),
            ("Q", 60, 0x51),
            ("NumPad1", 75, 0x61),
        ] {
            let k = WpfKey::from_name(name);
            assert_eq!(k.0, expected_wpf, "name={name}");
            assert_eq!(k.to_vk(), expected_vk, "vk for {name}");
            assert_eq!(WpfKey::from_vk(expected_vk), k, "from_vk for {name}");
        }
    }

    #[test]
    fn test_all_buff_icons_embedded_and_decodable() {
        let mut count = 0;
        for cat in SKILL_CATEGORIES.iter().chain(STUFF_CATEGORIES.iter()) {
            for b in cat.items {
                let bytes = assets::get_icon_bytes(b.icon_key)
                    .unwrap_or_else(|| panic!("Missing embedded icon: {}", b.icon_key));
                assert!(
                    image::load_from_memory(bytes).is_ok(),
                    "Failed to decode icon: {}",
                    b.icon_key
                );
                count += 1;
            }
        }
        for d in DEBUFF_LIST {
            let bytes = assets::get_icon_bytes(d.icon_key)
                .unwrap_or_else(|| panic!("Missing debuff icon: {}", d.icon_key));
            assert!(image::load_from_memory(bytes).is_ok());
            count += 1;
        }
        for ui_icon in [
            assets::APP_ICON_ON_PNG,
            assets::APP_ICON_OFF_PNG,
            assets::HP_ICON_PNG,
            assets::SP_ICON_PNG,
            assets::YGG_ICON_BMP,
        ] {
            assert!(image::load_from_memory(ui_icon).is_ok());
        }
        assert!(count >= 160, "Expected >=160 icons, got {count}");
    }

    #[test]
    fn test_csharp_profile_json_compatibility() {
        let tmp = std::env::temp_dir().join("escobar_test_csharp_compat");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("Profile")).unwrap();
        let legacy_json = r#"{
            "Name": "Default",
            "UserPreferences": "{\"toggleStateKey\":\"End\",\"toggleStateHealKey\":\"End\",\"stopWithChat\":false}",
            "AHK20": "{\"AhkEntries\":{\"chkW\":{\"key\":66,\"ClickActive\":true}},\"AhkDelay\":10,\"ahkMode\":\"ahkCompatibility\"}",
            "Autopot": "{\"hpKey\":52,\"hpPercent\":75,\"spKey\":58,\"spPercent\":10,\"delay\":15,\"firstHeal\":\"firstHP\"}"
        }"#;
        std::fs::write(tmp.join("Profile").join("Default.json"), legacy_json).unwrap();
        let loaded = Profile::load(&tmp, "Default").expect("Should load C# JSON seamlessly");
        assert_eq!(loaded.name, "Default");
        assert_eq!(loaded.user_preferences.toggle_state_key, "End");
        assert_eq!(loaded.ahk.ahk_mode, "ahkCompatibility");
        assert_eq!(loaded.ahk.ahk_entries.len(), 1);
        assert_eq!(loaded.autopot.hp_percent, 75);
        assert_eq!(loaded.song_macro.chain_configs.len(), 8);
        assert_eq!(loaded.macro_switch.chain_configs.len(), 10);
        assert_eq!(loaded.atk_def.equip_configs.len(), 8);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_old_files_gain_edda_map_and_cities() {
        let tmp = std::env::temp_dir().join("escobar_test_edda_map");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let server = |name: &str, hp: &str, map: &str| {
            format!(r#"{{"name":"{name}","hpAddress":"{hp}","nameAddress":"015DB2B8"{map}}}"#)
        };
        let json = format!(
            "[{},{},{}]",
            server("EddaWorld", "015D8668", ""),
            server("EddaWorld", "015D8668", r#","mapAddress":"01000000""#),
            server("Outro", "015D8668", ""),
        );
        std::fs::write(tmp.join(config::SUPPORTED_SERVERS_FILE), json).unwrap();
        let maps: Vec<usize> = config::load_supported_servers(&tmp).iter().map(|s| s.map_addr()).collect();
        assert_eq!(maps, [0x011EDEE8, 0x01000000, 0]);

        std::fs::write(tmp.join(config::CITY_NAME_FILE), r#"["minha_vila","Prontera"]"#).unwrap();
        let cities = config::load_city_list(&tmp);
        assert_eq!(cities[0], "minha_vila");
        assert!(cities.iter().any(|c| c == "malangdo"));
        assert_eq!(cities.iter().filter(|c| c.eq_ignore_ascii_case("prontera")).count(), 1);
        let shared = engine::SharedState::new(Profile::new("T"), cities);
        assert!(shared.is_city("prontera"));
        assert!(!shared.is_city("") && !shared.is_city("prt_fild08"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_chat_and_status_addresses_come_from_the_file() {
        let parse = |extra: &str| -> config::ClientDto {
            serde_json::from_str(&format!(r#"{{"name":"X","hpAddress":"00001000"{extra}}}"#)).unwrap()
        };
        let old = parse("");
        assert_eq!(old.chat_addr(), config::OPEN_CHAT_ADDRESS);
        assert_eq!(old.status_addr(), 0x1000 + config::STATUS_BUFFER_OFFSET);
        let new = parse(r#","chatAddress":"00002000","statusOffset":"10""#);
        assert_eq!((new.chat_addr(), new.status_addr()), (0x2000, 0x1010));

        let shipped: Vec<config::ClientDto> =
            serde_json::from_str(include_str!("../../supported_servers.json")).unwrap();
        assert_eq!(shipped[0].chat_addr(), config::OPEN_CHAT_ADDRESS);
        assert_eq!(shipped[0].status_addr(), 0x015D8668 + config::STATUS_BUFFER_OFFSET);
    }

    #[test]
    fn test_corrupt_profile_is_restored_from_backup() {
        let tmp = std::env::temp_dir().join("escobar_test_backup");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let mut p = Profile::new("Farm");
        p.ahk.ahk_delay = 25;
        p.save(&tmp).unwrap();
        p.save(&tmp).unwrap(); // the second save backs up the first
        let dir = tmp.join("Profile");
        std::fs::write(dir.join("Farm.json"), "{cortado").unwrap();
        assert_eq!(Profile::load(&tmp, "Farm").unwrap().ahk.ahk_delay, 25);
        assert_eq!(std::fs::read_to_string(dir.join("Farm.json.corrompido")).unwrap(), "{cortado");
        assert_eq!(profile::take_restored().as_deref(), Some("Farm"));
        // backups and leftovers are not listed as profiles
        assert_eq!(Profile::list_all(&tmp), ["Default", "Farm"]);
        Profile::delete(&tmp, "Farm").unwrap();
        assert!(!dir.join("Farm.json.bak").exists());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_rein_settings_roundtrip_and_defaults() {
        let tmp = std::env::temp_dir().join("escobar_test_rein");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("Profile")).unwrap();
        std::fs::write(tmp.join("Profile").join("Old.json"), r#"{"Name":"Old"}"#).unwrap();
        let mut p = Profile::load(&tmp, "Old").unwrap();
        assert!(!p.rein.auto_mount);
        assert_eq!((p.rein.wing_wait_ms, p.user_preferences.cure_cooldown_ms), (150, 200));
        p.rein.auto_mount = true;
        p.rein.fly_wing_key = WpfKey::from_name("F5");
        p.rein.dismount_keys[2] = WpfKey::from_name("Q");
        p.save(&tmp).unwrap();
        assert_eq!(Profile::load(&tmp, "Old").unwrap().rein, p.rein);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_semver_comparison() {
        assert!(updater::parse_semver("v1.0.2") > updater::parse_semver("v1.0.1"));
        assert!(updater::parse_semver("v1.0.2") == updater::parse_semver("1.0.2.0"));
        assert!(updater::parse_semver("v2.0.0-beta") > updater::parse_semver("v1.9.9"));
        assert!(updater::parse_semver("invalid").is_none());
    }

    #[test]
    fn test_default_timer_click_hold_parity() {
        let start = std::time::Instant::now();
        // Without timeBeginPeriod(1), 5 cycles of Sleep(1)+Sleep(10) match C# WinForms' ~15.6ms quantum (~150ms)
        // so WM_LBUTTONDOWN and WM_LBUTTONUP straddle Ragnarok's ~16.6ms game frame without getting dropped.
        for _ in 0..5 {
            win32::input::precise_sleep_ms(1);
            win32::input::precise_sleep_ms(10);
        }
        let elapsed_ms = start.elapsed().as_millis();
        assert!(
            elapsed_ms >= 50 && elapsed_ms <= 260,
            "5 cycles of Sleep(1)+Sleep(10) took unexpected {elapsed_ms}ms"
        );
    }

    #[test]
    fn test_last_profile_persistence() {
        let tmp = std::env::temp_dir().join("escobar_test_last_profile");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        assert_eq!(config::load_last_profile(&tmp), None);
        config::save_last_profile(&tmp, "mistakes-farm");
        assert_eq!(
            config::load_last_profile(&tmp).as_deref(),
            Some("mistakes-farm")
        );
        let mut st = config::load_app_state(&tmp);
        assert_eq!(st.theme, "edda");
        assert!(st.use_system_font);
        assert!(st.minimize_to_tray);
        for &kind in ui::ThemeKind::DARK_THEMES
            .iter()
            .chain(ui::ThemeKind::LIGHT_THEMES.iter())
        {
            assert_eq!(ui::ThemeKind::from_id(kind.id()), kind);
        }
        st.theme = "rose".to_string();
        st.use_system_font = false;
        config::save_app_state(&tmp, &st);
        let reloaded = config::load_app_state(&tmp);
        assert_eq!(reloaded.theme, "rose");
        assert!(!reloaded.use_system_font);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_key_conflict_detection() {
        let mut prof = Profile::new("Test");
        prof.autopot.hp_key = WpfKey::from_name("F1");
        prof.ahk.ahk_entries.insert(
            "chkF1".to_string(),
            profile::AhkKeyConfig {
                key: WpfKey::from_name("F1"),
                click_active: true,
            },
        );
        let conflicts = ui::compute_key_conflicts(&prof);
        let tip = ui::conflict_tooltip_for(&conflicts, WpfKey::from_name("F1"), "Autopot HP");
        assert!(tip.as_deref().unwrap_or("").contains("Skill Spammer"));
    }

    #[test]
    fn test_profile_rename() {
        let tmp = std::env::temp_dir().join("escobar_test_profile_rename");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let mut p = Profile::new("OldName");
        p.ahk.ahk_delay = 25;
        p.save(&tmp).unwrap();
        let renamed = Profile::rename(&tmp, "OldName", "NewName").unwrap();
        assert_eq!(renamed, "NewName");
        assert!(!tmp.join("Profile").join("OldName.json").exists());
        let loaded = Profile::load(&tmp, "NewName").unwrap();
        assert_eq!(loaded.name, "NewName");
        assert_eq!(loaded.ahk.ahk_delay, 25);
        assert!(Profile::rename(&tmp, "Default", "Other").is_err());
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
