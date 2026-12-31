pub mod tabs_buffs;
pub mod tabs_combat;
pub mod tabs_keymacro;
pub mod tabs_macros;
pub mod tabs_monitor;
pub mod tabs_rein;
pub mod tabs_system;
pub mod theme;

use crate::assets;
use crate::buffs::status_id as sid;
use crate::config::{
    app_base_dir, load_app_state, load_city_list, load_supported_servers, save_app_state,
    save_last_profile, AppState, ClientDto, APP_VERSION, GITHUB_LINK,
};
use crate::engine::{EngineController, SharedState};
use crate::keymacro::{self, KeyMacroHook};
use crate::monitor::Monitor;
use crate::keys::WpfKey;
use crate::profile::Profile;
use crate::updater::{self, UpdateInfo, UpdateProgress};
use crate::win32::hook::GlobalKeyboardHook;
use crate::win32::input::{is_vk_down, open_url, play_wav_async, poll_any_pressed_vk};
use crate::win32::memory::{enumerate_supported_processes, RunningProcess};
use crate::win32::tray::SystemTray;
use egui::{Color32, CornerRadius, RichText, Stroke, TextureHandle, Vec2};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub use theme::{
    apply_font, apply_theme, ThemeKind, ThemePalette, COLOR_HP, COLOR_LIVE_BUFF, COLOR_OFF,
    COLOR_ON, COLOR_SP,
};

/// Clean 5-section navigation (grouped logically with crisp sub-tabs inside each section)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Home,     // Autopot/Ygg/SwitchHeal/Timer + Atalhos Rápidos + Skill Spammer
    Autobuff, // Skills, Stuffs, Auto Switch
    Debuffs,  // Status Recovery + Debuffs
    Macros,   // ATK x DEF, Macro Songs, Macro Switch
    Rein,     // Rédea: montar, desmontar, asa
    Monitor,  // Monitor de Preços: alertas do mercado
    Settings, // Configurações, Perfis, Servidores
}

#[derive(Default)]
pub struct IconCache {
    textures: HashMap<String, Option<TextureHandle>>,
}

impl IconCache {
    pub fn get(&mut self, ctx: &egui::Context, key: &str) -> Option<TextureHandle> {
        if let Some(entry) = self.textures.get(key) {
            return entry.clone();
        }
        let bytes = match key {
            "__app_on" => Some(assets::APP_ICON_ON_PNG),
            "__app_off" => Some(assets::APP_ICON_OFF_PNG),
            "__hp" => Some(assets::HP_ICON_PNG),
            "__sp" => Some(assets::SP_ICON_PNG),
            "__ygg" => Some(assets::YGG_ICON_BMP),
            "__fly_wing" => assets::get_icon_bytes("fly_wing"),
            other => assets::get_icon_bytes(other),
        };
        let handle = bytes.and_then(|b| decode_image_texture(ctx, key, b));
        self.textures.insert(key.to_string(), handle.clone());
        handle
    }
}

fn decode_image_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    let color_img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &img);
    Some(ctx.load_texture(name, color_img, egui::TextureOptions::LINEAR))
}

#[derive(Default)]
pub struct KeyCaptureState {
    pub active_id: Option<String>,
    pub armed_at: Option<Instant>,
}

impl KeyCaptureState {
    pub fn is_capturing(&self) -> bool {
        self.active_id.is_some()
    }

    pub fn start(&mut self, id: String) {
        self.active_id = Some(id);
        self.armed_at = Some(Instant::now());
        GlobalKeyboardHook::set_capture_mode(true);
    }

    pub fn stop(&mut self) {
        self.active_id = None;
        self.armed_at = None;
        GlobalKeyboardHook::set_capture_mode(false);
    }
}

// =========================================================================
// Keybind Conflict Detector
// =========================================================================
pub type ConflictMap = HashMap<u32, Vec<String>>;

pub fn compute_key_conflicts(profile: &Profile) -> ConflictMap {
    let mut map: ConflictMap = HashMap::new();
    let mut add = |key: WpfKey, label: String| {
        if key.is_valid() {
            let entry = map.entry(key.0).or_default();
            if !entry.iter().any(|existing| existing == &label) {
                entry.push(label);
            }
        }
    };

    add(profile.autopot.hp_key, "Autopot HP".to_string());
    add(profile.autopot.sp_key, "Autopot SP".to_string());
    add(profile.autopot_ygg.hp_key, "Ygg HP".to_string());
    add(profile.autopot_ygg.sp_key, "Ygg SP".to_string());
    add(profile.custom.ti_mode, "Transfer Item".to_string());
    add(profile.custom.priority_key, "Prioridade 1".to_string());
    add(profile.custom.priority_key2, "Prioridade 2".to_string());
    add(profile.custom.priority_key3, "Prioridade 3".to_string());

    for cfg in profile.ahk.ahk_entries.values() {
        add(cfg.key, "Skill Spammer".to_string());
    }
    for lane in &profile.atk_def.equip_configs {
        add(lane.key_spammer, format!("ATK×DEF {}", lane.id));
    }
    for &(_, k) in &profile.autobuff_skill.buff_mapping.entries {
        add(k, "Autobuff Skills".to_string());
    }
    for &(_, k) in &profile.autobuff_stuff.buff_mapping.entries {
        add(k, "Autobuff Stuffs".to_string());
    }
    for lane in &profile.song_macro.chain_configs {
        add(lane.trigger, format!("Song {}", lane.id));
    }
    for lane in &profile.macro_switch.chain_configs {
        add(lane.trigger, format!("Switch {}", lane.id));
    }
    add(profile.key_macros.toggle_key, "Macro Livre ON/OFF".to_string());
    for (i, m) in profile.key_macros.macros.iter().enumerate() {
        if m.enabled && m.trigger_mouse == 0 {
            add(m.trigger, format!("Macro Livre {}", i + 1));
        }
    }
    add(profile.user_preferences.get_off_rein_key, "Rédea".to_string());
    if profile.rein.dismount_on_wing {
        add(profile.rein.fly_wing_key, "Asa de Mosca".to_string());
        add(profile.rein.unlimited_wing_key, "Asa Ilimitada".to_string());
    }
    let up = &profile.user_preferences;
    for name in [&up.toggle_state_key, &up.toggle_state_heal_key] {
        add(WpfKey::from_name(name), "Liga/Desliga".to_string());
    }

    map.retain(|_, v| v.len() > 1);
    map
}

pub fn conflict_tooltip_for(conflicts: &ConflictMap, key: WpfKey, self_label: &str) -> Option<String> {
    if !key.is_valid() {
        return None;
    }
    let list = conflicts.get(&key.0)?;
    let others: Vec<&str> = list
        .iter()
        .map(|s| s.as_str())
        .filter(|&s| s != self_label)
        .collect();
    if others.is_empty() {
        None
    } else {
        Some(format!("[!] Conflito: também usada em {}", others.join(", ")))
    }
}

/// Interactive keybind capture widget:
/// - Left-click: arms key capture (press Esc/Backspace to clear)
/// - Right-click: clears immediately to None (`-`)
/// - Shows amber highlight + warning tooltip if `conflict` is `Some`
pub fn key_box(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    capture: &mut KeyCaptureState,
    id: &str,
    key: &mut WpfKey,
    width: f32,
    conflict: Option<&str>,
) -> bool {
    let is_this = capture.active_id.as_deref() == Some(id);
    let has_conflict = conflict.is_some() && key.is_valid() && !is_this;

    let label = if is_this {
        "...".to_string()
    } else if has_conflict {
        format!("! {}", key.short_label())
    } else {
        key.short_label()
    };

    let fill = if is_this {
        p.accent
    } else if has_conflict {
        p.warn_bg
    } else if key.is_valid() {
        p.key_bound_fill
    } else {
        p.bg_input
    };

    let stroke = if is_this {
        Stroke::new(1.5_f32, p.accent_bright)
    } else if has_conflict {
        Stroke::new(1.3_f32, p.warn_fg)
    } else if key.is_valid() {
        Stroke::new(1.0_f32, p.accent)
    } else {
        Stroke::new(1.0_f32, p.border_subtle)
    };

    let text_color = if is_this {
        Color32::WHITE
    } else if has_conflict {
        p.warn_fg
    } else if key.is_valid() {
        p.text_primary
    } else {
        p.text_muted
    };

    let btn = egui::Button::new(
        RichText::new(label)
            .size(11.5)
            .strong()
            .color(text_color),
    )
    .fill(fill)
    .stroke(stroke)
    .corner_radius(CornerRadius::same(5))
    .min_size(Vec2::new(width, 23.0));

    let mut tip = if key.is_valid() {
        format!(
            "Tecla: {} (clique esq. altera · clique dir. limpa)",
            key.display_name()
        )
    } else {
        "Clique e pressione uma tecla (clique dir. ou Esc limpa)".to_string()
    };
    if let Some(c) = conflict {
        tip.push('\n');
        tip.push_str(c);
    }

    let resp = ui.add(btn).on_hover_text(tip);

    if resp.secondary_clicked() {
        if is_this {
            capture.stop();
        }
        if key.is_valid() {
            *key = WpfKey::NONE;
            return true;
        }
        return false;
    }

    if resp.clicked() {
        if is_this {
            capture.stop();
        } else {
            capture.start(id.to_string());
        }
        return false;
    }

    if is_this {
        ui.ctx().request_repaint_after(Duration::from_millis(16));
        let armed_elapsed = capture
            .armed_at
            .map(|t| t.elapsed())
            .unwrap_or_else(|| Duration::from_secs(1));
        if armed_elapsed >= Duration::from_millis(150) && resp.clicked_elsewhere() {
            capture.stop();
            return false;
        }
        if armed_elapsed >= Duration::from_millis(100) {
            if let Some(vk) = poll_any_pressed_vk() {
                let captured = WpfKey::from_vk(vk);
                if captured.0 == 13 || captured.0 == 2 {
                    *key = WpfKey::NONE;
                } else {
                    *key = captured;
                }
                capture.stop();
                return true;
            }
        }
    }

    false
}

pub fn card_frame(p: &ThemePalette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.bg_card)
        .stroke(Stroke::new(1.0_f32, p.border_subtle))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(12))
}

/// Always guarantees vertical inner layout even when placed inside `ui.horizontal_top`!
pub fn vertical_card<R>(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    card_frame(p)
        .show(ui, |ui| ui.vertical(add_contents).inner)
        .inner
}

/// Crisp horizontal sub-tab pill bar used inside grouped sections.
pub fn subtab_bar(ui: &mut egui::Ui, p: &ThemePalette, selected: &mut usize, labels: &[&str]) {
    egui::Frame::new()
        .fill(p.bg_sidebar)
        .stroke(Stroke::new(1.0_f32, p.border_subtle))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(egui::Margin::same(3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for (idx, label) in labels.iter().enumerate() {
                    let active = *selected == idx;
                    let btn = egui::Button::new(
                        RichText::new(*label)
                            .size(12.0)
                            .strong()
                            .color(if active { Color32::WHITE } else { p.text_muted }),
                    )
                    .fill(if active { p.accent } else { Color32::TRANSPARENT })
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(5))
                    .min_size(Vec2::new(96.0, 25.0));
                    if ui.add(btn).clicked() {
                        *selected = idx;
                    }
                }
            });
        });
}

pub fn num_u32(
    ui: &mut egui::Ui,
    val: &mut u32,
    range: std::ops::RangeInclusive<u32>,
    suffix: &str,
) -> bool {
    let mut dv = egui::DragValue::new(val).range(range).speed(1.0);
    if !suffix.is_empty() {
        dv = dv.suffix(suffix);
    }
    ui.add(dv).changed()
}

pub fn status_pill(ui: &mut egui::Ui, text: &str, fill: Color32, border: Color32, text_col: Color32) {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(5, 1))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(9.5).strong().color(text_col));
        });
}

/// Crisp vector live status dot (never relies on font glyphs).
pub fn live_dot(ui: &mut egui::Ui, color: Color32, tooltip: &str) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(9.0), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().circle_filled(rect.center(), 3.6, color);
    }
    resp.on_hover_text(tooltip);
}

/// Crisp vector expand/collapse chevron button (`>` when collapsed, `v` when expanded).
pub fn chevron_button(ui: &mut egui::Ui, p: &ThemePalette, expanded: bool, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(4), p.bg_hover);
        }
        let c = rect.center();
        let col = if resp.hovered() { p.text_primary } else { p.text_muted };
        let stroke = Stroke::new(1.6_f32, col);
        if expanded {
            let pts = [
                egui::pos2(c.x - 4.0, c.y - 2.0),
                egui::pos2(c.x, c.y + 2.5),
                egui::pos2(c.x + 4.0, c.y - 2.0),
            ];
            ui.painter().line_segment([pts[0], pts[1]], stroke);
            ui.painter().line_segment([pts[1], pts[2]], stroke);
        } else {
            let pts = [
                egui::pos2(c.x - 2.0, c.y - 4.0),
                egui::pos2(c.x + 2.5, c.y),
                egui::pos2(c.x - 2.0, c.y + 4.0),
            ];
            ui.painter().line_segment([pts[0], pts[1]], stroke);
            ui.painter().line_segment([pts[1], pts[2]], stroke);
        }
    }
    resp.on_hover_text(tooltip).clicked()
}

/// Draws crisp 14x14 vector icons for sidebar tabs — zero font dependency!
fn paint_sidebar_icon(painter: &egui::Painter, c: egui::Pos2, tab: ActiveTab, col: Color32) {
    let s = Stroke::new(1.5_f32, col);
    match tab {
        ActiveTab::Home => {
            // Minimal house: roof + base walls
            let roof_l = egui::pos2(c.x - 5.5, c.y - 0.5);
            let roof_t = egui::pos2(c.x, c.y - 5.5);
            let roof_r = egui::pos2(c.x + 5.5, c.y - 0.5);
            painter.line_segment([roof_l, roof_t], s);
            painter.line_segment([roof_t, roof_r], s);
            let body = egui::Rect::from_min_max(
                egui::pos2(c.x - 4.0, c.y - 0.5),
                egui::pos2(c.x + 4.0, c.y + 5.0),
            );
            painter.rect_stroke(body, CornerRadius::same(1), s, egui::StrokeKind::Middle);
        }
        ActiveTab::Autobuff => {
            // Crisp 4-point diamond/sparkle star
            let pts = vec![
                egui::pos2(c.x, c.y - 6.0),
                egui::pos2(c.x + 2.0, c.y - 2.0),
                egui::pos2(c.x + 6.0, c.y),
                egui::pos2(c.x + 2.0, c.y + 2.0),
                egui::pos2(c.x, c.y + 6.0),
                egui::pos2(c.x - 2.0, c.y + 2.0),
                egui::pos2(c.x - 6.0, c.y),
                egui::pos2(c.x - 2.0, c.y - 2.0),
            ];
            painter.add(egui::Shape::convex_polygon(pts, col, Stroke::NONE));
        }
        ActiveTab::Debuffs => {
            // Medical cross (two clean rounded bars)
            let h = egui::Rect::from_center_size(c, Vec2::new(11.0, 3.6));
            let v = egui::Rect::from_center_size(c, Vec2::new(3.6, 11.0));
            painter.rect_filled(h, CornerRadius::same(1), col);
            painter.rect_filled(v, CornerRadius::same(1), col);
        }
        ActiveTab::Macros => {
            // Sharp lightning bolt
            let p0 = egui::pos2(c.x + 1.5, c.y - 6.0);
            let p1 = egui::pos2(c.x - 3.5, c.y + 0.5);
            let p2 = egui::pos2(c.x + 0.5, c.y + 0.5);
            let p3 = egui::pos2(c.x - 1.5, c.y + 6.0);
            painter.line_segment([p0, p1], Stroke::new(1.8_f32, col));
            painter.line_segment([p1, p2], Stroke::new(1.8_f32, col));
            painter.line_segment([p2, p3], Stroke::new(1.8_f32, col));
        }
        ActiveTab::Rein => {
            // Horseshoe
            let pts: Vec<egui::Pos2> = (0..=12)
                .map(|i| {
                    let a = std::f32::consts::PI * (1.0 + i as f32 / 12.0);
                    egui::pos2(c.x + 4.8 * a.cos(), c.y - 0.8 + 4.8 * a.sin())
                })
                .collect();
            painter.line_segment([pts[0], egui::pos2(c.x - 3.2, c.y + 5.5)], s);
            painter.line_segment([pts[12], egui::pos2(c.x + 3.2, c.y + 5.5)], s);
            painter.add(egui::Shape::line(pts, s));
        }
        ActiveTab::Monitor => {
            // Price tag
            let pts = [(-5.0, 0.0), (0.0, -5.0), (5.5, -5.0), (5.5, 0.5), (0.5, 5.5)]
                .map(|(x, y)| egui::pos2(c.x + x, c.y + y));
            painter.add(egui::Shape::closed_line(pts.to_vec(), s));
            painter.circle_filled(egui::pos2(c.x + 2.8, c.y - 2.3), 1.2, col);
        }
        ActiveTab::Settings => {
            // Three clean horizontal sliders with knobs
            for &(dy, kx) in &[(-4.0_f32, -2.0_f32), (0.0, 2.5), (4.0, -1.0)] {
                let y = c.y + dy;
                painter.line_segment(
                    [egui::pos2(c.x - 5.5, y), egui::pos2(c.x + 5.5, y)],
                    Stroke::new(1.3_f32, col),
                );
                painter.circle_filled(egui::pos2(c.x + kx, y), 2.1, col);
            }
        }
    }
}

/// Crisp vector refresh icon button (circular arc + arrowhead).
fn refresh_icon_button(ui: &mut egui::Ui, p: &ThemePalette, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(24.0, 22.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if resp.hovered() { p.bg_hover } else { p.bg_input };
        let border = if resp.hovered() { p.accent_bright } else { p.border_subtle };
        ui.painter().rect_filled(rect, CornerRadius::same(5), fill);
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(5),
            Stroke::new(1.0_f32, border),
            egui::StrokeKind::Inside,
        );
        let c = rect.center();
        let r = 5.0_f32;
        let col = if resp.hovered() { p.text_primary } else { p.text_muted };
        let stroke = Stroke::new(1.5_f32, col);
        let steps = 12usize;
        let start_a = -0.35_f32;
        let end_a = std::f32::consts::TAU - 1.15_f32;
        for i in 0..steps {
            let a0 = start_a + (end_a - start_a) * (i as f32 / steps as f32);
            let a1 = start_a + (end_a - start_a) * ((i + 1) as f32 / steps as f32);
            ui.painter().line_segment(
                [
                    egui::pos2(c.x + r * a0.cos(), c.y + r * a0.sin()),
                    egui::pos2(c.x + r * a1.cos(), c.y + r * a1.sin()),
                ],
                stroke,
            );
        }
        // Small arrowhead at top-right
        let tip = egui::pos2(c.x + r * start_a.cos(), c.y + r * start_a.sin());
        ui.painter()
            .line_segment([tip, egui::pos2(tip.x - 3.2, tip.y - 0.8)], stroke);
        ui.painter()
            .line_segment([tip, egui::pos2(tip.x - 0.2, tip.y - 3.4)], stroke);
    }
    resp.on_hover_text(tooltip).clicked()
}

/// Crisp vector minimize-to-tray icon button (down arrow into tray bar).
fn tray_icon_button(ui: &mut egui::Ui, p: &ThemePalette, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(26.0, 28.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if resp.hovered() { p.bg_hover } else { p.bg_input };
        let border = if resp.hovered() { p.accent_bright } else { p.border_subtle };
        ui.painter().rect_filled(rect, CornerRadius::same(5), fill);
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(5),
            Stroke::new(1.0_f32, border),
            egui::StrokeKind::Inside,
        );
        let c = rect.center();
        let col = if resp.hovered() { p.text_primary } else { p.text_muted };
        let stroke = Stroke::new(1.6_f32, col);
        // Down arrow
        ui.painter()
            .line_segment([egui::pos2(c.x, c.y - 5.5), egui::pos2(c.x, c.y + 1.5)], stroke);
        ui.painter().line_segment(
            [egui::pos2(c.x - 3.2, c.y - 1.5), egui::pos2(c.x, c.y + 1.8)],
            stroke,
        );
        ui.painter().line_segment(
            [egui::pos2(c.x + 3.2, c.y - 1.5), egui::pos2(c.x, c.y + 1.8)],
            stroke,
        );
        // Bottom tray line
        ui.painter().line_segment(
            [egui::pos2(c.x - 5.0, c.y + 5.2), egui::pos2(c.x + 5.0, c.y + 5.2)],
            stroke,
        );
    }
    resp.on_hover_text(tooltip).clicked()
}

// =========================================================================
// Update UI State
// =========================================================================
pub struct UpdateUiState {
    pub available: Option<UpdateInfo>,
    pub modal_open: bool,
    pub checking: bool,
    pub downloading: bool,
    pub progress: f32,
    pub status_text: String,
    pub error_text: Option<String>,
    pub cancel_flag: Arc<AtomicBool>,
    pub bg_result: Arc<Mutex<Option<Result<Option<UpdateInfo>, String>>>>,
    pub bg_progress: Arc<Mutex<Option<UpdateProgress>>>,
    pub bg_done: Arc<Mutex<Option<Result<PathBuf, String>>>>,
    pub manual_check_toast: Option<(String, Instant)>,
}

impl Default for UpdateUiState {
    fn default() -> Self {
        Self {
            available: None,
            modal_open: false,
            checking: false,
            downloading: false,
            progress: 0.0,
            status_text: String::new(),
            error_text: None,
            cancel_flag: Arc::new(AtomicBool::new(false)),
            bg_result: Arc::new(Mutex::new(None)),
            bg_progress: Arc::new(Mutex::new(None)),
            bg_done: Arc::new(Mutex::new(None)),
            manual_check_toast: None,
        }
    }
}

// =========================================================================
// Main Application Struct
// =========================================================================
pub struct EscobarApp {
    pub base_dir: PathBuf,
    pub servers: Vec<ClientDto>,
    pub processes: Vec<RunningProcess>,
    pub selected_pid: Option<u32>,
    pub profiles: Vec<String>,
    pub profile: Profile,
    pub engine: EngineController,
    pub _kbd_hook: GlobalKeyboardHook,
    _keymacro_hook: KeyMacroHook,
    /// Index of the macro being recorded, if any.
    pub recording_macro: Option<usize>,
    /// Macro Livre card open for editing (one at a time).
    pub expanded_keymacro: Option<usize>,
    pub tray: SystemTray,
    pub monitor: Arc<Monitor>,
    pub monitor_ui: tabs_monitor::MonitorUi,
    pub active_tab: ActiveTab,
    pub icons: IconCache,
    pub capture: KeyCaptureState,
    pub status_banner: Option<(String, bool, Instant)>,

    // Appearance & system preferences (persisted in app_state.json)
    pub theme_kind: ThemeKind,
    pub palette: ThemePalette,
    pub use_system_font: bool,
    pub minimize_to_tray: bool,
    /// Character name -> profile loaded when it enters the game.
    pub character_profiles: BTreeMap<String, String>,
    last_character: String,
    was_minimized: bool,

    // Grouped sub-tab states
    pub home_subtab: usize,     // 0=Autopot, 1=Yggdrasil, 2=AutoSwitch Heal, 3=Skill Timer
    pub autobuff_subtab: usize, // 0=Skills, 1=Stuffs, 2=Auto Switch
    pub macros_subtab: usize,   // 0=ATK x DEF, 1=Macro Songs, 2=Macro Switch, 3=Macro Livre
    pub settings_subtab: usize, // 0=Configurações, 1=Perfis, 2=Servidores

    // Filter / collapse / form states
    pub skill_search: String,
    pub skill_class_filter: Option<usize>,
    pub skill_only_active: bool,
    pub stuff_search: String,
    pub stuff_cat_filter: Option<usize>,
    pub stuff_only_active: bool,
    pub autoswitch_selected_idx: usize,
    pub expanded_atkdef: HashSet<usize>,
    pub expanded_songs: HashSet<usize>,
    pub expanded_mswitch: HashSet<usize>,
    pub show_empty_atkdef: bool,
    pub show_empty_songs: bool,
    pub show_empty_mswitch: bool,

    pub new_profile_name: String,
    pub selected_profile_list: Option<String>,
    pub renaming_profile: Option<String>,
    pub rename_profile_buf: String,
    pub new_server_name: String,
    pub new_server_hp: String,
    pub new_server_name_addr: String,
    pub new_server_map_addr: String,
    pub known_window_procs: Vec<String>,
    prev_ui_main_down: bool,
    prev_ui_heal_down: bool,

    // Auto-updater state
    pub update_ui: UpdateUiState,
    pub manual_update_check: bool,
}

impl EscobarApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let base_dir = app_base_dir();
        let app_state = load_app_state(&base_dir);
        let theme_kind = ThemeKind::from_id(&app_state.theme);
        let palette = apply_theme(&cc.egui_ctx, theme_kind);
        apply_font(&cc.egui_ctx, app_state.use_system_font);

        let servers = load_supported_servers(&base_dir);
        let cities = load_city_list(&base_dir);
        let profiles = Profile::list_all(&base_dir);
        let startup_profile_name = app_state
            .last_profile
            .as_deref()
            .and_then(|last| {
                profiles
                    .iter()
                    .find(|p| p.eq_ignore_ascii_case(last))
                    .cloned()
            })
            .unwrap_or_else(|| "Default".to_string());
        let profile = Profile::load(&base_dir, &startup_profile_name)
            .or_else(|_| Profile::load(&base_dir, "Default"))
            .unwrap_or_else(|_| Profile::new("Default"));
        save_last_profile(&base_dir, &profile.name);

        let shared = SharedState::new(profile.clone(), cities);
        let kbd_hook = GlobalKeyboardHook::start(shared.clone(), cc.egui_ctx.clone());
        let keymacro_hook = KeyMacroHook::start();
        keymacro::set_targets(&servers);
        let tray = SystemTray::start(shared.clone(), cc.egui_ctx.clone());
        let monitor = Monitor::start(&base_dir);
        let mut engine = EngineController::new(shared);
        engine.sync_profile(&profile);

        let processes = enumerate_supported_processes(&servers);
        let mut selected_pid = None;
        if let Some(first) = processes.first() {
            if engine.attach_process(first, &servers).is_ok() {
                selected_pid = Some(first.pid);
            }
        }

        let initial_profile_name = profile.name.clone();
        let mut app = Self {
            base_dir,
            servers,
            processes,
            selected_pid,
            profiles,
            profile,
            engine,
            _kbd_hook: kbd_hook,
            _keymacro_hook: keymacro_hook,
            recording_macro: None,
            expanded_keymacro: None,
            tray,
            monitor,
            monitor_ui: Default::default(),
            active_tab: ActiveTab::Home,
            icons: IconCache::default(),
            capture: KeyCaptureState::default(),
            status_banner: None,
            theme_kind,
            palette,
            use_system_font: app_state.use_system_font,
            minimize_to_tray: app_state.minimize_to_tray,
            character_profiles: app_state.character_profiles,
            last_character: String::new(),
            was_minimized: false,
            home_subtab: 0,
            autobuff_subtab: 0,
            macros_subtab: 0,
            settings_subtab: 0,
            skill_search: String::new(),
            skill_class_filter: None,
            skill_only_active: false,
            stuff_search: String::new(),
            stuff_cat_filter: None,
            stuff_only_active: false,
            autoswitch_selected_idx: 0,
            expanded_atkdef: HashSet::new(),
            expanded_songs: HashSet::new(),
            expanded_mswitch: HashSet::new(),
            show_empty_atkdef: false,
            show_empty_songs: false,
            show_empty_mswitch: false,
            new_profile_name: String::new(),
            selected_profile_list: Some(initial_profile_name),
            renaming_profile: None,
            rename_profile_buf: String::new(),
            new_server_name: String::new(),
            new_server_hp: String::new(),
            new_server_name_addr: String::new(),
            new_server_map_addr: String::new(),
            known_window_procs: Vec::new(),
            prev_ui_main_down: false,
            prev_ui_heal_down: false,
            update_ui: UpdateUiState::default(),
            manual_update_check: false,
        };

        app.start_update_check(false);
        app
    }

    pub fn save_ui_preferences(&self) {
        let state = AppState {
            last_profile: Some(self.profile.name.clone()),
            theme: self.theme_kind.id().to_string(),
            use_system_font: self.use_system_font,
            minimize_to_tray: self.minimize_to_tray,
            character_profiles: self.character_profiles.clone(),
        };
        save_app_state(&self.base_dir, &state);
    }

    pub fn set_theme(&mut self, ctx: &egui::Context, kind: ThemeKind) {
        if self.theme_kind != kind {
            self.theme_kind = kind;
            self.palette = apply_theme(ctx, kind);
            self.save_ui_preferences();
        }
    }

    pub fn set_use_system_font(&mut self, ctx: &egui::Context, use_system: bool) {
        if self.use_system_font != use_system {
            self.use_system_font = use_system;
            apply_font(ctx, use_system);
            self.save_ui_preferences();
        }
    }

    pub fn save_profile(&mut self) {
        self.engine.sync_profile(&self.profile);
        if let Err(e) = self.profile.save(&self.base_dir) {
            crate::logfile::write(&format!("Erro ao salvar perfil: {e}"));
            self.set_banner(format!("Erro ao salvar perfil: {}", e), true);
        }
    }

    pub fn set_banner(&mut self, msg: String, is_error: bool) {
        self.status_banner = Some((msg, is_error, Instant::now()));
    }

    /// Loads the linked profile when another character enters the game. Only on the change, so a
    /// profile picked by hand afterwards stays.
    fn follow_character(&mut self) {
        let snap = self.engine.snapshot();
        let name = snap.character_name.trim();
        if !snap.connected || snap.max_hp == 0 || name.is_empty() || name == self.last_character {
            return;
        }
        self.last_character = name.to_string();
        let Some(target) = self.character_profiles.get(name).cloned() else {
            return;
        };
        if target != self.profile.name && self.profiles.contains(&target) {
            let was_on = self.engine.shared.main_active.load(Ordering::Relaxed)
                || self.engine.shared.heal_active.load(Ordering::Relaxed);
            self.switch_profile(&target);
            if self.profile.name == target {
                let off = if was_on { " AUTO e HEAL foram desligados." } else { "" };
                self.set_banner(format!("{name}: perfil '{target}' carregado.{off}"), false);
            }
        }
    }

    fn not_connected_message(&self) -> String {
        if self.engine.shared.bad_addresses.load(Ordering::Relaxed) {
            "Endereços do jogo inválidos: não é possível ligar.".to_string()
        } else {
            "Selecione um cliente Ragnarok válido antes de iniciar!".to_string()
        }
    }

    pub fn switch_profile(&mut self, name: &str) {
        if name == self.profile.name {
            return;
        }
        self.turn_off_all(true);
        match Profile::load(&self.base_dir, name) {
            Ok(p) => {
                self.profile = p;
                self.expanded_atkdef.clear();
                self.expanded_songs.clear();
                self.expanded_mswitch.clear();
                self.expanded_keymacro = None;
                save_last_profile(&self.base_dir, &self.profile.name);
                self.engine.sync_profile(&self.profile);
                self.set_banner(format!("Perfil '{}' carregado.", name), false);
            }
            Err(e) => self.set_banner(e, true),
        }
    }

    pub fn refresh_processes(&mut self) {
        self.processes = enumerate_supported_processes(&self.servers);
        if let Some(pid) = self.selected_pid {
            if !self.processes.iter().any(|p| p.pid == pid) {
                self.selected_pid = None;
                self.engine.detach_process();
            }
        }
        if self.selected_pid.is_none() {
            if let Some(first) = self.processes.first().cloned() {
                if self.engine.attach_process(&first, &self.servers).is_ok() {
                    self.selected_pid = Some(first.pid);
                }
            }
        }
    }

    pub fn toggle_main(&mut self) {
        GlobalKeyboardHook::mark_main_toggled_now();
        let currently_on = self.engine.shared.main_active.load(Ordering::Relaxed);
        if currently_on {
            self.engine.shared.main_active.store(false, Ordering::SeqCst);
            play_wav_async(assets::WAV_SPEECH_OFF);
            SystemTray::notify_status_changed();
        } else if self.engine.is_connected() {
            self.engine.shared.main_active.store(true, Ordering::SeqCst);
            play_wav_async(assets::WAV_SPEECH_ON);
            SystemTray::notify_status_changed();
        } else {
            self.set_banner(self.not_connected_message(), true);
        }
    }

    pub fn toggle_heal(&mut self) {
        GlobalKeyboardHook::mark_heal_toggled_now();
        let currently_on = self.engine.shared.heal_active.load(Ordering::Relaxed);
        if currently_on {
            self.engine.shared.heal_active.store(false, Ordering::SeqCst);
            play_wav_async(assets::WAV_HEALING_OFF);
            SystemTray::notify_status_changed();
        } else if self.engine.is_connected() {
            self.engine.shared.heal_active.store(true, Ordering::SeqCst);
            play_wav_async(assets::WAV_HEALING_ON);
            SystemTray::notify_status_changed();
        } else {
            self.set_banner(self.not_connected_message(), true);
        }
    }

    pub fn turn_off_all(&mut self, play_sounds: bool) {
        let mut any = false;
        keymacro::set_active(false);
        self.stop_macro_recording();
        if self.engine.shared.main_active.swap(false, Ordering::SeqCst) {
            any = true;
            if play_sounds {
                play_wav_async(assets::WAV_SPEECH_OFF);
            }
        }
        if self.engine.shared.heal_active.swap(false, Ordering::SeqCst) {
            any = true;
            if play_sounds {
                play_wav_async(assets::WAV_HEALING_OFF);
            }
        }
        if any {
            SystemTray::notify_status_changed();
        }
    }

    /// Ends the current recording (if any) and stores the captured steps in its macro.
    pub fn stop_macro_recording(&mut self) {
        let Some(idx) = self.recording_macro.take() else {
            return;
        };
        let steps = keymacro::stop_recording();
        if steps.is_empty() {
            return;
        }
        if let Some(m) = self.profile.key_macros.macros.get_mut(idx) {
            m.steps = steps;
            self.save_profile();
        }
    }

    pub fn start_update_check(&mut self, manual: bool) {
        if self.update_ui.checking || self.update_ui.downloading {
            return;
        }
        self.update_ui.checking = true;
        self.manual_update_check = manual;
        let slot = self.update_ui.bg_result.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(400));
            updater::cleanup_old_files();
            let info = updater::check_for_update();
            if let Ok(mut guard) = slot.lock() {
                *guard = Some(info);
            }
        });
    }

    fn start_download_update(&mut self) {
        let Some(info) = self.update_ui.available.clone() else {
            return;
        };
        self.update_ui.downloading = true;
        self.update_ui.error_text = None;
        self.update_ui.progress = 0.02;
        self.update_ui.status_text = "Conectando ao GitHub...".to_string();
        self.update_ui.cancel_flag.store(false, Ordering::SeqCst);

        let cancel = self.update_ui.cancel_flag.clone();
        let prog_slot = self.update_ui.bg_progress.clone();
        let done_slot = self.update_ui.bg_done.clone();

        thread::spawn(move || {
            let res = updater::download_and_apply_update(&info, cancel, |p| {
                if let Ok(mut g) = prog_slot.lock() {
                    *g = Some(p);
                }
            });
            if let Ok(mut g) = done_slot.lock() {
                *g = Some(res);
            }
        });
    }

    fn poll_background_events(&mut self, ctx: &egui::Context, focused: bool) {
        if keymacro::take_toggled_by_key() {
            play_wav_async(if keymacro::is_active() {
                assets::WAV_SPEECH_ON
            } else {
                assets::WAV_SPEECH_OFF
            });
        }
        if !focused {
            self.stop_macro_recording();
        }

        // 1. Always drain any pending global hook toggles
        GlobalKeyboardHook::drain_pending_toggles();

        // 2. Guaranteed focused-window fallback: allows toggling AUTO/HEAL with the hotkey
        //    directly while EscobarTools is the active window (unless typing in a TextEdit or capturing a key).
        let main_vk = WpfKey::from_name(&self.profile.user_preferences.toggle_state_key).to_vk();
        let heal_vk =
            WpfKey::from_name(&self.profile.user_preferences.toggle_state_heal_key).to_vk();
        let main_down = main_vk != 0 && is_vk_down(main_vk);
        let heal_down = heal_vk != 0 && is_vk_down(heal_vk);

        if focused && !self.capture.is_capturing() && !ctx.wants_keyboard_input() {
            if main_down && !self.prev_ui_main_down && !GlobalKeyboardHook::main_toggled_recently(200) {
                self.toggle_main();
            }
            if !heal_down && self.prev_ui_heal_down && !GlobalKeyboardHook::heal_toggled_recently(200) {
                self.toggle_heal();
            }
        }
        self.prev_ui_main_down = main_down;
        self.prev_ui_heal_down = heal_down;

        if GlobalKeyboardHook::take_not_connected_warn() {
            self.set_banner(self.not_connected_message(), true);
        }

        if let Ok(mut guard) = self.update_ui.bg_result.try_lock() {
            if let Some(res) = guard.take() {
                self.update_ui.checking = false;
                let toast = match res {
                    Ok(Some(info)) => {
                        self.update_ui.available = Some(info);
                        self.update_ui.modal_open = true;
                        None
                    }
                    Ok(None) => Some("Já está atualizado!"),
                    Err(e) => {
                        crate::logfile::write(&format!("Falha ao verificar atualização: {e}"));
                        Some("Falha ao verificar.")
                    }
                };
                if let Some(text) = toast.filter(|_| self.manual_update_check) {
                    self.update_ui.manual_check_toast = Some((text.to_string(), Instant::now()));
                }
            }
        }

        if let Ok(mut guard) = self.update_ui.bg_progress.try_lock() {
            if let Some(p) = guard.take() {
                self.update_ui.progress = p.percent;
                self.update_ui.status_text = p.status;
            }
        }

        let done_res = self
            .update_ui
            .bg_done
            .try_lock()
            .ok()
            .and_then(|mut g| g.take());
        if let Some(res) = done_res {
            self.update_ui.downloading = false;
            match res {
                Ok(exe_path) => {
                    self.turn_off_all(false);
                    updater::launch_and_exit(&exe_path);
                }
                Err(err) => {
                    crate::logfile::write(&format!("Falha ao atualizar: {err}"));
                    self.update_ui.progress = 0.0;
                    self.update_ui.error_text = Some(err);
                }
            }
        }
    }

    fn render_top_bar(&mut self, ctx: &egui::Context) {
        let p = self.palette;
        let snap = self.engine.snapshot();
        let main_on = self.engine.shared.main_active.load(Ordering::Relaxed);
        let heal_on = self.engine.shared.heal_active.load(Ordering::Relaxed);
        let in_city = snap.connected && self.engine.shared.is_city(&snap.current_map);

        egui::TopBottomPanel::top("top_hud")
            .frame(
                egui::Frame::new()
                    .fill(p.bg_sidebar)
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .inner_margin(egui::Margin::symmetric(12, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(tex) =
                        self.icons.get(ctx, if main_on { "__app_on" } else { "__app_off" })
                    {
                        ui.image((tex.id(), Vec2::splat(28.0)));
                    }

                    // Process Selector
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Cliente").size(10.0).color(p.text_muted));
                        ui.horizontal(|ui| {
                            let selected_label = self
                                .processes
                                .iter()
                                .find(|pr| Some(pr.pid) == self.selected_pid)
                                .map(|pr| pr.display_label())
                                .unwrap_or_else(|| "Nenhum cliente...".to_string());

                            let mut newly_selected: Option<RunningProcess> = None;
                            egui::ComboBox::from_id_salt("process_cb")
                                .width(136.0)
                                .selected_text(selected_label)
                                .show_ui(ui, |ui| {
                                    for proc_info in &self.processes {
                                        let selected = Some(proc_info.pid) == self.selected_pid;
                                        if ui
                                            .selectable_label(selected, proc_info.display_label())
                                            .clicked()
                                        {
                                            newly_selected = Some(proc_info.clone());
                                        }
                                    }
                                });

                            if let Some(pr) = newly_selected {
                                match self.engine.attach_process(&pr, &self.servers) {
                                    Ok(()) => {
                                        self.selected_pid = Some(pr.pid);
                                        self.set_banner(
                                            format!("Conectado a {}", pr.display_label()),
                                            false,
                                        );
                                    }
                                    Err(e) => self.set_banner(e, true),
                                }
                            }

                            if refresh_icon_button(ui, &p, "Atualizar lista de clientes") {
                                self.refresh_processes();
                            }
                        });
                    });

                    ui.separator();

                    // Live Character + State Badges + HP/SP HUD
                    ui.vertical(|ui| {
                        let char_name = if snap.connected && !snap.character_name.is_empty() {
                            snap.character_name.as_str()
                        } else {
                            "—"
                        };
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            ui.label(RichText::new("Char:").size(10.5).color(p.text_muted));
                            ui.label(
                                RichText::new(char_name)
                                    .size(11.5)
                                    .strong()
                                    .color(if snap.connected { p.accent_title } else { p.text_muted }),
                            );

                            // Live game state badges
                            if snap.connected {
                                if !snap.current_map.is_empty() {
                                    status_pill(
                                        ui,
                                        &snap.current_map,
                                        p.bg_input,
                                        p.border_subtle,
                                        p.text_muted,
                                    );
                                }
                                let up = &self.profile.user_preferences;
                                if snap.has_status(sid::VERIFICATION) {
                                    status_pill(
                                        ui,
                                        "Verificação",
                                        Color32::from_rgb(90, 14, 20),
                                        COLOR_OFF,
                                        Color32::WHITE,
                                    );
                                }
                                if in_city && (up.stop_buffs_city || up.stop_heal_city) {
                                    status_pill(ui, "Cidade", p.warn_bg, p.warn_fg, p.warn_fg);
                                }
                                if snap.open_chat && up.stop_with_chat {
                                    status_pill(ui, "Chat", p.warn_bg, p.warn_fg, p.warn_fg);
                                }
                                if snap.has_status(sid::RIDDING) {
                                    status_pill(
                                        ui,
                                        "Rédea",
                                        if p.is_light {
                                            Color32::from_rgb(219, 234, 254)
                                        } else {
                                            Color32::from_rgb(20, 38, 66)
                                        },
                                        COLOR_SP,
                                        if p.is_light {
                                            Color32::from_rgb(29, 78, 216)
                                        } else {
                                            Color32::from_rgb(150, 200, 255)
                                        },
                                    );
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::ProgressBar::new(snap.hp_ratio())
                                    .desired_width(74.0)
                                    .desired_height(13.0)
                                    .fill(COLOR_HP)
                                    .text(
                                        RichText::new(if snap.max_hp > 0 {
                                            format!("HP {}%", (snap.hp_ratio() * 100.0) as u32)
                                        } else {
                                            "HP —".to_string()
                                        })
                                        .size(9.5)
                                        .color(Color32::WHITE),
                                    ),
                            );
                            ui.add(
                                egui::ProgressBar::new(snap.sp_ratio())
                                    .desired_width(74.0)
                                    .desired_height(13.0)
                                    .fill(COLOR_SP)
                                    .text(
                                        RichText::new(if snap.max_sp > 0 {
                                            format!("SP {}%", (snap.sp_ratio() * 100.0) as u32)
                                        } else {
                                            "SP —".to_string()
                                        })
                                        .size(9.5)
                                        .color(Color32::WHITE),
                                    ),
                            );
                        });
                    });

                    ui.separator();

                    // Profile Selector
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Perfil").size(10.0).color(p.text_muted));
                        let mut target_profile: Option<String> = None;
                        egui::ComboBox::from_id_salt("profile_cb")
                            .width(102.0)
                            .selected_text(&self.profile.name)
                            .show_ui(ui, |ui| {
                                for p_name in &self.profiles {
                                    if ui
                                        .selectable_label(p_name == &self.profile.name, p_name)
                                        .clicked()
                                    {
                                        target_profile = Some(p_name.clone());
                                    }
                                }
                            });
                        if let Some(name) = target_profile {
                            self.switch_profile(&name);
                        }
                    });

                    // Right: Tray button + MAIN & HEAL ON/OFF toggles + hotkeys
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if tray_icon_button(ui, &p, "Minimizar para a bandeja do sistema") {
                            self.tray.hide_to_tray();
                        }

                        let mut heal_key =
                            WpfKey::from_name(&self.profile.user_preferences.toggle_state_heal_key);
                        if key_box(
                            ui,
                            &p,
                            &mut self.capture,
                            "toggle_heal_key",
                            &mut heal_key,
                            40.0,
                            None,
                        ) {
                            self.profile.user_preferences.toggle_state_heal_key =
                                heal_key.display_name();
                            self.save_profile();
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(if heal_on { "HEAL ON" } else { "HEAL OFF" })
                                        .size(11.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(if heal_on { COLOR_ON } else { COLOR_OFF })
                                .corner_radius(CornerRadius::same(6))
                                .min_size(Vec2::new(70.0, 28.0)),
                            )
                            .clicked()
                        {
                            self.toggle_heal();
                        }

                        ui.add_space(3.0);

                        let mut main_key =
                            WpfKey::from_name(&self.profile.user_preferences.toggle_state_key);
                        if key_box(
                            ui,
                            &p,
                            &mut self.capture,
                            "toggle_main_key",
                            &mut main_key,
                            40.0,
                            None,
                        ) {
                            self.profile.user_preferences.toggle_state_key =
                                main_key.display_name();
                            self.save_profile();
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(if main_on { "AUTO ON" } else { "AUTO OFF" })
                                        .size(11.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(if main_on { COLOR_ON } else { COLOR_OFF })
                                .corner_radius(CornerRadius::same(6))
                                .min_size(Vec2::new(70.0, 28.0)),
                            )
                            .clicked()
                        {
                            self.toggle_main();
                        }
                    });
                });
            });
    }

    fn render_sidebar(&mut self, ctx: &egui::Context) {
        let p = self.palette;
        let ahk_count = self.profile.ahk.ahk_entries.len();
        let autobuff_count = self.profile.autobuff_skill.buff_mapping.entries.len()
            + self.profile.autobuff_stuff.buff_mapping.entries.len()
            + self.profile.auto_switch.entries.len();
        let debuff_count = self.profile.status_recovery.buff_mapping.entries.len()
            + self.profile.debuffs_recovery.buff_mapping.entries.len();
        let macros_count = self
            .profile
            .atk_def
            .equip_configs
            .iter()
            .filter(|l| l.key_spammer.is_valid() || !l.atk_keys.is_empty() || !l.def_keys.is_empty())
            .count()
            + self
                .profile
                .song_macro
                .chain_configs
                .iter()
                .filter(|l| l.trigger.is_valid())
                .count()
            + self
                .profile
                .macro_switch
                .chain_configs
                .iter()
                .filter(|l| l.trigger.is_valid())
                .count();

        let rein_count = {
            let r = &self.profile.rein;
            [
                self.profile.user_preferences.get_off_rein,
                r.dismount_on_keys,
                r.dismount_on_wing,
                r.auto_mount,
            ]
            .into_iter()
            .filter(|on| *on)
            .count()
        };

        egui::SidePanel::left("sidebar_nav")
            .resizable(false)
            .exact_width(194.0)
            .frame(
                egui::Frame::new()
                    .fill(p.bg_sidebar)
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .inner_margin(egui::Margin::symmetric(6, 12)),
            )
            .show(ctx, |ui| {
                let items = [
                    (ActiveTab::Home, "Início", ahk_count),
                    (ActiveTab::Autobuff, "Autobuff", autobuff_count),
                    (ActiveTab::Debuffs, "Debuffs", debuff_count),
                    (ActiveTab::Macros, "Macros", macros_count),
                    (ActiveTab::Rein, "Rédea", rein_count),
                    (ActiveTab::Monitor, "Monitor de Preços EDDA", 0),
                    (ActiveTab::Settings, "Ajustes", 0),
                ];

                for (tab, label, badge_count) in items {
                    let selected = self.active_tab == tab;
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(182.0, 34.0), egui::Sense::click());
                    let hovered = resp.hovered();

                    if ui.is_rect_visible(rect) {
                        let bg = if selected {
                            p.bg_selected
                        } else if hovered {
                            p.bg_hover
                        } else {
                            Color32::TRANSPARENT
                        };
                        ui.painter().rect_filled(rect, CornerRadius::same(7), bg);

                        if selected {
                            // Crisp thin vertical active indicator bar (Discord/Linear style)
                            let bar = egui::Rect::from_min_size(
                                egui::pos2(rect.left() + 2.0, rect.top() + 6.0),
                                Vec2::new(3.0, rect.height() - 12.0),
                            );
                            ui.painter()
                                .rect_filled(bar, CornerRadius::same(2), p.accent_bright);
                            ui.painter().rect_stroke(
                                rect,
                                CornerRadius::same(7),
                                Stroke::new(1.0_f32, p.accent),
                                egui::StrokeKind::Inside,
                            );
                        }

                        let text_col = if selected {
                            p.selected_text
                        } else if hovered {
                            p.text_primary
                        } else {
                            p.text_muted
                        };

                        paint_sidebar_icon(
                            ui.painter(),
                            egui::pos2(rect.left() + 17.0, rect.center().y),
                            tab,
                            if selected { p.accent_title } else { text_col },
                        );
                        ui.painter().text(
                            egui::pos2(rect.left() + 30.0, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            label,
                            egui::FontId::proportional(13.0),
                            text_col,
                        );

                        if badge_count > 0 {
                            let badge_txt = badge_count.to_string();
                            let badge_w = if badge_count >= 10 { 22.0 } else { 18.0 };
                            let badge_rect = egui::Rect::from_center_size(
                                egui::pos2(rect.right() - 15.0, rect.center().y),
                                Vec2::new(badge_w, 16.0),
                            );
                            ui.painter().rect_filled(
                                badge_rect,
                                CornerRadius::same(8),
                                if selected { p.accent } else { p.bg_card },
                            );
                            ui.painter().text(
                                badge_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                badge_txt,
                                egui::FontId::proportional(10.0),
                                if selected { Color32::WHITE } else { p.accent_title },
                            );
                        }
                    }

                    if resp.clicked() {
                        self.active_tab = tab;
                    }
                    ui.add_space(3.0);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(APP_VERSION).size(11.0).color(p.text_muted));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .link(RichText::new("GitHub").size(11.0).color(p.accent_title))
                                .clicked()
                            {
                                open_url(GITHUB_LINK);
                            }
                        });
                    });

                    let upd_label = if self.update_ui.checking {
                        "Verificando..."
                    } else if self.update_ui.available.is_some() {
                        "Atualizar!"
                    } else {
                        "Buscar update"
                    };
                    let upd_btn = egui::Button::new(
                        RichText::new(upd_label).size(11.5).color(
                            if self.update_ui.available.is_some() {
                                Color32::WHITE
                            } else {
                                p.text_primary
                            },
                        ),
                    )
                    .fill(if self.update_ui.available.is_some() {
                        p.accent
                    } else {
                        p.accent_soft
                    })
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .corner_radius(CornerRadius::same(6))
                    .min_size(Vec2::new(182.0, 26.0));
                    if ui.add(upd_btn).clicked() {
                        if self.update_ui.available.is_some() {
                            self.update_ui.modal_open = true;
                        } else {
                            self.start_update_check(true);
                        }
                    }

                    if let Some((toast, when)) = &self.update_ui.manual_check_toast {
                        if when.elapsed() < Duration::from_secs(4) {
                            ui.label(RichText::new(toast).size(10.5).color(p.accent_title));
                        }
                    }
                    ui.separator();
                });
            });
    }

    fn render_update_modal(&mut self, ctx: &egui::Context) {
        if !self.update_ui.modal_open {
            return;
        }
        let Some(info) = self.update_ui.available.clone() else {
            self.update_ui.modal_open = false;
            return;
        };
        let p = self.palette;

        egui::Window::new("Nova atualização disponível!")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(450.0, 310.0))
            .frame(
                egui::Frame::window(&ctx.style())
                    .fill(p.bg_sidebar)
                    .stroke(Stroke::new(1.5_f32, p.accent)),
            )
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(format!(
                        "Versão atual: {}  →  Nova versão: {}",
                        APP_VERSION, info.tag_name
                    ))
                    .size(13.0)
                    .strong()
                    .color(p.accent_title),
                );
                ui.add_space(6.0);
                ui.label(RichText::new("Novidades:").size(12.0).color(p.text_muted));

                egui::Frame::new()
                    .fill(p.bg_input)
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical().max_height(145.0).show(ui, |ui| {
                            let notes = if info.release_notes.trim().is_empty() {
                                "Melhorias e correções gerais."
                            } else {
                                info.release_notes.trim()
                            };
                            ui.label(RichText::new(notes).size(12.0).color(p.text_primary));
                        });
                    });

                ui.add_space(6.0);
                if self.update_ui.downloading {
                    ui.label(
                        RichText::new(&self.update_ui.status_text)
                            .size(11.5)
                            .color(p.text_muted),
                    );
                    ui.add(
                        egui::ProgressBar::new(self.update_ui.progress)
                            .fill(p.accent)
                            .animate(true),
                    );
                } else if let Some(err) = &self.update_ui.error_text {
                    ui.label(RichText::new(err).size(11.5).color(COLOR_OFF));
                } else {
                    ui.label(
                        RichText::new(
                            "Seus perfis salvos e servidores customizados serão mantidos.",
                        )
                        .size(11.0)
                        .color(p.text_muted),
                    );
                }

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui
                        .link(RichText::new("Ver no GitHub").size(12.0).color(p.accent_title))
                        .clicked()
                    {
                        open_url(&info.html_url);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let primary_btn = egui::Button::new(
                            RichText::new(if self.update_ui.downloading {
                                "Atualizando..."
                            } else {
                                "Atualizar agora"
                            })
                            .strong()
                            .color(Color32::WHITE),
                        )
                        .fill(p.accent)
                        .corner_radius(CornerRadius::same(6))
                        .min_size(Vec2::new(122.0, 28.0));

                        if ui
                            .add_enabled(!self.update_ui.downloading, primary_btn)
                            .clicked()
                        {
                            self.start_download_update();
                        }

                        let cancel_label = if self.update_ui.downloading {
                            "Cancelar"
                        } else {
                            "Agora não"
                        };
                        if ui
                            .add(
                                egui::Button::new(cancel_label)
                                    .fill(p.bg_card)
                                    .min_size(Vec2::new(92.0, 28.0)),
                            )
                            .clicked()
                        {
                            if self.update_ui.downloading {
                                self.update_ui.cancel_flag.store(true, Ordering::SeqCst);
                            } else {
                                self.update_ui.modal_open = false;
                            }
                        }
                    });
                });
            });
    }
}

impl eframe::App for EscobarApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.tray.ensure_app_hwnd();
        let focused = ctx.input(|i| i.focused);
        let minimized = ctx.input(|i| i.viewport().minimized == Some(true));
        self.poll_background_events(ctx, focused);
        self.follow_character();
        if let Some(name) = crate::profile::take_restored() {
            self.set_banner(
                format!("O perfil '{name}' estava corrompido e foi restaurado do último backup."),
                true,
            );
        }

        // Detect window minimize -> hide to System Tray if enabled
        if minimized && !self.was_minimized && self.minimize_to_tray {
            self.tray.hide_to_tray();
        }
        self.was_minimized = minimized;

        // Throttle OpenGL repaints when EscobarTools is behind Ragnarok so we don't contend
        // with the game's GPU / Windows DWM compositor! (Global hotkeys toggle independently in <0.1ms.)
        if self.capture.is_capturing() || self.update_ui.downloading {
            ctx.request_repaint_after(Duration::from_millis(16));
        } else if !minimized {
            ctx.request_repaint_after(Duration::from_millis(if focused { 40 } else { 500 }));
        }

        self.render_top_bar(ctx);
        self.render_sidebar(ctx);

        let p = self.palette;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.bg_canvas)
                    .inner_margin(egui::Margin::same(14)),
            )
            .show(ctx, |ui| {
                if self.engine.shared.bad_addresses.load(Ordering::Relaxed) {
                    egui::Frame::new()
                        .fill(p.banner_err_bg)
                        .stroke(Stroke::new(1.0_f32, COLOR_OFF))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(10, 5))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(
                                    "Endereços do jogo inválidos: tudo o que depende dele está pausado. \
                                     O cliente pode ter sido atualizado; procure uma versão nova do \
                                     EscobarTools ou corrija o supported_servers.json.",
                                )
                                .size(12.0)
                                .color(p.banner_err_fg),
                            );
                        });
                    ui.add_space(6.0);
                }
                if let Some((msg, is_err, when)) = &self.status_banner {
                    if when.elapsed() < Duration::from_secs(4) {
                        egui::Frame::new()
                            .fill(if *is_err { p.banner_err_bg } else { p.bg_card })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if *is_err { COLOR_OFF } else { p.accent },
                            ))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(10, 5))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(msg).size(12.0).color(if *is_err {
                                        p.banner_err_fg
                                    } else {
                                        p.accent_title
                                    }),
                                );
                            });
                        ui.add_space(6.0);
                    }
                }

                match self.active_tab {
                    ActiveTab::Home => tabs_combat::render_home_dashboard(self, ctx, ui),
                    ActiveTab::Autobuff => {
                        subtab_bar(
                            ui,
                            &p,
                            &mut self.autobuff_subtab,
                            &["Skills", "Stuffs", "Auto Switch"],
                        );
                        ui.add_space(10.0);
                        match self.autobuff_subtab {
                            0 => tabs_buffs::render_autobuff_skills(self, ctx, ui),
                            1 => tabs_buffs::render_autobuff_stuffs(self, ctx, ui),
                            _ => tabs_buffs::render_autoswitch(self, ctx, ui),
                        }
                    }
                    ActiveTab::Debuffs => tabs_buffs::render_debuffs(self, ctx, ui),
                    ActiveTab::Macros => {
                        subtab_bar(
                            ui,
                            &p,
                            &mut self.macros_subtab,
                            &["ATK × DEF", "Macro Songs", "Macro Switch", "Macro Livre"],
                        );
                        ui.add_space(10.0);
                        match self.macros_subtab {
                            0 => tabs_combat::render_atk_def(self, ui),
                            1 => tabs_macros::render_macro_songs(self, ui),
                            2 => tabs_macros::render_macro_switch(self, ui),
                            _ => tabs_keymacro::render(self, ui),
                        }
                    }
                    ActiveTab::Rein => tabs_rein::render(self, ui),
                    ActiveTab::Monitor => {
                        tabs_monitor::render(ui, &p, &self.monitor, &mut self.monitor_ui)
                    }
                    ActiveTab::Settings => {
                        subtab_bar(
                            ui,
                            &p,
                            &mut self.settings_subtab,
                            &["Configurações", "Perfis", "Servidores"],
                        );
                        ui.add_space(10.0);
                        match self.settings_subtab {
                            0 => tabs_system::render_config(self, ctx, ui),
                            1 => tabs_system::render_profiles(self, ui),
                            _ => tabs_system::render_servers(self, ui),
                        }
                    }
                }
            });

        self.render_update_modal(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.turn_off_all(false);
        self.monitor.stop();
    }
}
