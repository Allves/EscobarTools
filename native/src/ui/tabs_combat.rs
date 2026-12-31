use crate::engine::{Potion, PotionUse};
use crate::keys::WpfKey;
use crate::profile::{AhkKeyConfig, MacroKey};
use crate::ui::{
    card_frame, chevron_button, compute_key_conflicts, conflict_tooltip_for, key_box, num_u32,
    vertical_card, ConflictMap, EscobarApp, ThemePalette, COLOR_OFF,
};
use egui::{Color32, CornerRadius, RichText, Stroke, Vec2};

/// Compact "Usos: 120 · 45" menu with the warning limit and reset of each potion.
fn potion_use_menu(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    used: &PotionUse,
    limits: &mut [u32; 3],
    kinds: &[Potion],
) -> bool {
    let mut changed = false;
    let counts: Vec<String> = kinds.iter().map(|&k| used.get(k).to_string()).collect();
    let title = RichText::new(format!("Usos: {} ⏷", counts.join(" · "))).size(11.0);
    ui.menu_button(title, |ui| {
        ui.set_min_width(270.0);
        ui.label(
            RichText::new("Estimativa: conta quando o HP/SP sobe depois da tecla.")
                .size(10.5)
                .color(p.text_muted),
        );
        egui::Grid::new("potion_use_grid").num_columns(4).spacing([10.0, 6.0]).show(ui, |ui| {
            for &kind in kinds {
                ui.label(kind.label());
                ui.label(RichText::new(used.get(kind).to_string()).strong());
                let limit = &mut limits[kind as usize];
                let edited = ui
                    .add(egui::DragValue::new(limit).range(0..=99_999).prefix("avisar em "))
                    .on_hover_text("Avisa ao chegar neste número de usos. 0 desliga o aviso.")
                    .changed();
                if edited {
                    used.rearm(kind);
                    changed = true;
                }
                if ui.button("Zerar").clicked() {
                    used.reset(kind);
                }
                ui.end_row();
            }
        });
    });
    changed
}

// =========================================================================
// 1. PRIMEIRA TELA (Início — Layout Responsivo):
//    Topo: [Autopot / Ygg / Switch Heal / Timer] lado a lado com [Atalhos Rápidos]
//    Baixo: [Skill Spammer (6 linhas)] lado a lado com [Configuração AHK]
// =========================================================================
pub fn render_home_dashboard(app: &mut EscobarApp, ctx: &egui::Context, ui: &mut egui::Ui) {
    let p = app.palette;
    let conflicts = compute_key_conflicts(&app.profile);
    let mut changed = false;

    // Responsive column widths (two cards with 12px inner margin each = 48px chrome + 10px gap)
    let avail = ui.available_width();
    let chrome = 58.0; // 2 * (12*2 margin + 2 border) + 10 gap
    let inner_total = (avail - chrome).max(620.0);
    let right_w = (inner_total * 0.375).clamp(242.0, 340.0);
    let left_w = (inner_total - right_w).max(380.0);

    egui::ScrollArea::vertical().show(ui, |ui| {
        // --- LINHA 1: Autopot/Cura (esquerda) + Atalhos Rápidos (direita) ---
        ui.horizontal_top(|ui| {
            // Card Esquerdo: Autopot / Ygg / Switch Heal / Timer
            vertical_card(ui, &p, |ui| {
                ui.set_width(left_w);
                ui.set_min_height(166.0);

                // Compact sub-tabs inside the card
                egui::Frame::new()
                    .fill(p.bg_sidebar)
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::same(2))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            let tab_w = ((left_w - 22.0) / 4.0).clamp(76.0, 120.0);
                            for (idx, label) in
                                ["Autopot", "Yggdrasil", "Switch Heal", "Skill Timer"]
                                    .iter()
                                    .enumerate()
                            {
                                let active = app.home_subtab == idx;
                                let btn = egui::Button::new(
                                    RichText::new(*label)
                                        .size(11.0)
                                        .strong()
                                        .color(if active { Color32::WHITE } else { p.text_muted }),
                                )
                                .fill(if active { p.accent } else { Color32::TRANSPARENT })
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(4))
                                .min_size(Vec2::new(tab_w, 22.0));
                                if ui.add(btn).clicked() {
                                    app.home_subtab = idx;
                                }
                            }
                        });
                    });

                ui.add_space(6.0);

                match app.home_subtab {
                    0 => {
                        let hp_tex = app.icons.get(ctx, "__hp");
                        let sp_tex = app.icons.get(ctx, "__sp");
                        let pot = &mut app.profile.autopot;
                        let cap = &mut app.capture;

                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Primeiro:").size(11.5).color(p.text_muted));
                            changed |= ui
                                .radio_value(&mut pot.first_heal, "firstHP".to_string(), "HP")
                                .changed();
                            changed |= ui
                                .radio_value(&mut pot.first_heal, "firstSP".to_string(), "SP")
                                .changed();
                            ui.add_space(10.0);
                            ui.label(RichText::new("Delay:").size(11.5).color(p.text_muted));
                            changed |= num_u32(ui, &mut pot.delay, 1..=5000, " ms");
                            changed |= potion_use_menu(
                                ui,
                                &p,
                                &app.engine.shared.potions,
                                &mut app.profile.user_preferences.potion_limits,
                                &[Potion::Hp, Potion::Sp],
                            );
                        });

                        ui.add_space(4.0);
                        egui::Grid::new("autopot_normal_grid")
                            .num_columns(5)
                            .spacing([8.0, 6.0])
                            .show(ui, |ui| {
                                ui.label("");
                                ui.label(RichText::new("Tecla").size(10.5).color(p.text_muted));
                                ui.label(RichText::new("Abaixo").size(10.5).color(p.text_muted));
                                ui.label(RichText::new("Eq. Antes").size(10.5).color(p.text_muted));
                                ui.label(RichText::new("Eq. Depois").size(10.5).color(p.text_muted));
                                ui.end_row();

                                ui.horizontal(|ui| {
                                    if let Some(t) = &hp_tex {
                                        ui.image((t.id(), Vec2::splat(18.0)));
                                    }
                                    ui.label(RichText::new("HP").strong());
                                });
                                let c_hp = conflict_tooltip_for(&conflicts, pot.hp_key, "Autopot HP");
                                changed |= key_box(
                                    ui,
                                    &p,
                                    cap,
                                    "pot_hp_key",
                                    &mut pot.hp_key,
                                    52.0,
                                    c_hp.as_deref(),
                                );
                                changed |= num_u32(ui, &mut pot.hp_percent, 0..=100, "%");
                                changed |= key_box(
                                    ui,
                                    &p,
                                    cap,
                                    "pot_hp_eq_before",
                                    &mut pot.hp_equip_before,
                                    52.0,
                                    None,
                                );
                                changed |= key_box(
                                    ui,
                                    &p,
                                    cap,
                                    "pot_hp_eq_after",
                                    &mut pot.hp_equip_after,
                                    52.0,
                                    None,
                                );
                                ui.end_row();

                                ui.horizontal(|ui| {
                                    if let Some(t) = &sp_tex {
                                        ui.image((t.id(), Vec2::splat(18.0)));
                                    }
                                    ui.label(RichText::new("SP").strong());
                                });
                                let c_sp = conflict_tooltip_for(&conflicts, pot.sp_key, "Autopot SP");
                                changed |= key_box(
                                    ui,
                                    &p,
                                    cap,
                                    "pot_sp_key",
                                    &mut pot.sp_key,
                                    52.0,
                                    c_sp.as_deref(),
                                );
                                changed |= num_u32(ui, &mut pot.sp_percent, 0..=100, "%");
                                changed |= key_box(
                                    ui,
                                    &p,
                                    cap,
                                    "pot_sp_eq_before",
                                    &mut pot.sp_equip_before,
                                    52.0,
                                    None,
                                );
                                changed |= key_box(
                                    ui,
                                    &p,
                                    cap,
                                    "pot_sp_eq_after",
                                    &mut pot.sp_equip_after,
                                    52.0,
                                    None,
                                );
                                ui.end_row();
                            });

                        ui.add_space(4.0);
                        changed |= ui
                            .checkbox(&mut pot.stop_witch_fc, "Parar HP com Ferimento Crítico")
                            .changed();
                    }
                    1 => {
                        let ygg_tex = app.icons.get(ctx, "__ygg");
                        let pot = &mut app.profile.autopot_ygg;
                        let cap = &mut app.capture;

                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Primeiro:").size(11.5).color(p.text_muted));
                            changed |= ui
                                .radio_value(&mut pot.first_heal, "firstHP".to_string(), "HP")
                                .changed();
                            changed |= ui
                                .radio_value(&mut pot.first_heal, "firstSP".to_string(), "SP")
                                .changed();
                            ui.add_space(10.0);
                            ui.label(RichText::new("Delay:").size(11.5).color(p.text_muted));
                            changed |= num_u32(ui, &mut pot.delay, 1..=5000, " ms");
                            changed |= potion_use_menu(
                                ui,
                                &p,
                                &app.engine.shared.potions,
                                &mut app.profile.user_preferences.potion_limits,
                                &[Potion::Ygg],
                            );
                        });

                        ui.add_space(6.0);
                        egui::Grid::new("autopot_ygg_grid")
                            .num_columns(3)
                            .spacing([12.0, 7.0])
                            .show(ui, |ui| {
                                ui.label("");
                                ui.label(RichText::new("Tecla Ygg").size(10.5).color(p.text_muted));
                                ui.label(
                                    RichText::new("Usar abaixo de").size(10.5).color(p.text_muted),
                                );
                                ui.end_row();

                                ui.horizontal(|ui| {
                                    if let Some(t) = &ygg_tex {
                                        ui.image((t.id(), Vec2::splat(18.0)));
                                    }
                                    ui.label(RichText::new("HP").strong());
                                });
                                let c_yhp = conflict_tooltip_for(&conflicts, pot.hp_key, "Ygg HP");
                                changed |= key_box(
                                    ui,
                                    &p,
                                    cap,
                                    "ygg_hp_key",
                                    &mut pot.hp_key,
                                    58.0,
                                    c_yhp.as_deref(),
                                );
                                changed |= num_u32(ui, &mut pot.hp_percent, 0..=100, " %");
                                ui.end_row();

                                ui.horizontal(|ui| {
                                    if let Some(t) = &ygg_tex {
                                        ui.image((t.id(), Vec2::splat(18.0)));
                                    }
                                    ui.label(RichText::new("SP").strong());
                                });
                                let c_ysp = conflict_tooltip_for(&conflicts, pot.sp_key, "Ygg SP");
                                changed |= key_box(
                                    ui,
                                    &p,
                                    cap,
                                    "ygg_sp_key",
                                    &mut pot.sp_key,
                                    58.0,
                                    c_ysp.as_deref(),
                                );
                                changed |= num_u32(ui, &mut pot.sp_percent, 0..=100, " %");
                                ui.end_row();
                            });
                    }
                    2 => {
                        let hp_tex = app.icons.get(ctx, "__hp");
                        let sp_tex = app.icons.get(ctx, "__sp");
                        let ash = &mut app.profile.auto_switch_heal;
                        let cap = &mut app.capture;

                        egui::Grid::new("autoswitch_heal_grid")
                            .num_columns(5)
                            .spacing([8.0, 6.0])
                            .show(ui, |ui| {
                                ui.label("");
                                ui.label(RichText::new("Abaixo").size(10.5).color(p.text_muted));
                                ui.label(RichText::new("Equipa").size(10.5).color(p.text_muted));
                                ui.label(RichText::new("Acima").size(10.5).color(p.text_muted));
                                ui.label(RichText::new("Equipa").size(10.5).color(p.text_muted));
                                ui.end_row();

                                ui.horizontal(|ui| {
                                    if let Some(t) = &hp_tex {
                                        ui.image((t.id(), Vec2::splat(18.0)));
                                    }
                                    ui.label(RichText::new("HP").strong());
                                });
                                changed |= num_u32(ui, &mut ash.less_hp_percent, 0..=100, "%");
                                changed |= key_box(
                                    ui,
                                    &p,
                                    cap,
                                    "ash_less_hp",
                                    &mut ash.less_hp_key,
                                    52.0,
                                    None,
                                );
                                changed |= num_u32(ui, &mut ash.more_hp_percent, 0..=100, "%");
                                changed |= key_box(
                                    ui,
                                    &p,
                                    cap,
                                    "ash_more_hp",
                                    &mut ash.more_hp_key,
                                    52.0,
                                    None,
                                );
                                ui.end_row();

                                ui.horizontal(|ui| {
                                    if let Some(t) = &sp_tex {
                                        ui.image((t.id(), Vec2::splat(18.0)));
                                    }
                                    ui.label(RichText::new("SP").strong());
                                });
                                changed |= num_u32(ui, &mut ash.less_sp_percent, 0..=100, "%");
                                changed |= key_box(
                                    ui,
                                    &p,
                                    cap,
                                    "ash_less_sp",
                                    &mut ash.less_sp_key,
                                    52.0,
                                    None,
                                );
                                changed |= num_u32(ui, &mut ash.more_sp_percent, 0..=100, "%");
                                changed |= key_box(
                                    ui,
                                    &p,
                                    cap,
                                    "ash_more_sp",
                                    &mut ash.more_sp_key,
                                    52.0,
                                    None,
                                );
                                ui.end_row();
                            });

                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Delay de troca:").size(11.5).color(p.text_muted));
                            changed |= num_u32(ui, &mut ash.equip_delay, 1..=100, " seg");
                        });
                    }
                    _ => {
                        let cap = &mut app.capture;
                        egui::Grid::new("skill_timer_grid")
                            .num_columns(4)
                            .spacing([10.0, 6.0])
                            .show(ui, |ui| {
                                for row_pair in [(1usize, 2usize), (3usize, 4usize)] {
                                    for slot in [row_pair.0, row_pair.1] {
                                        let key_str = slot.to_string();
                                        let entry = app
                                            .profile
                                            .skill_timer
                                            .skill_timer
                                            .entry(key_str)
                                            .or_insert(MacroKey {
                                                key: WpfKey::NONE,
                                                delay: 5,
                                                has_click: false,
                                            });
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(format!("T{}:", slot)).strong());
                                            changed |= key_box(
                                                ui,
                                                &p,
                                                cap,
                                                &format!("skill_timer_{}", slot),
                                                &mut entry.key,
                                                50.0,
                                                None,
                                            );
                                            changed |= num_u32(ui, &mut entry.delay, 1..=10000, "s");
                                        });
                                    }
                                    ui.end_row();
                                }
                            });
                    }
                }
            });

            ui.add_space(10.0);

            // Card Direito: Atalhos Rápidos (Transfer Item + 3 Teclas Prioritárias)
            let fly_tex = app.icons.get(ctx, "__fly_wing");
            let custom = &mut app.profile.custom;
            let cap = &mut app.capture;

            vertical_card(ui, &p, |ui| {
                ui.set_width(right_w);
                ui.set_min_height(166.0);

                ui.horizontal(|ui| {
                    if let Some(t) = &fly_tex {
                        ui.image((t.id(), Vec2::splat(18.0)));
                    }
                    ui.label(
                        RichText::new("Atalhos Rápidos")
                            .size(13.0)
                            .strong()
                            .color(p.accent_title),
                    );
                });
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label("Transfer Item (Alt+Dir):").on_hover_text(
                        "Segure para transferir itens rapidamente entre armazém e inventário",
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let c_ti = conflict_tooltip_for(&conflicts, custom.ti_mode, "Transfer Item");
                        changed |= key_box(
                            ui,
                            &p,
                            cap,
                            "custom_ti_mode",
                            &mut custom.ti_mode,
                            56.0,
                            c_ti.as_deref(),
                        );
                    });
                });

                ui.add_space(6.0);
                ui.label(
                    RichText::new("Teclas Prioritárias (pausa 500ms)")
                        .size(11.0)
                        .color(p.text_muted),
                )
                .on_hover_text(
                    "Ex.: Asa de Mosca, Borboleta, Teleporte — pausa Autopot/Autobuff por 500ms",
                );

                ui.horizontal(|ui| {
                    let c1 = conflict_tooltip_for(&conflicts, custom.priority_key, "Prioridade 1");
                    let c2 = conflict_tooltip_for(&conflicts, custom.priority_key2, "Prioridade 2");
                    let c3 = conflict_tooltip_for(&conflicts, custom.priority_key3, "Prioridade 3");
                    let kw = ((right_w - 16.0) / 3.0).clamp(54.0, 82.0);
                    changed |= key_box(
                        ui,
                        &p,
                        cap,
                        "custom_prio_1",
                        &mut custom.priority_key,
                        kw,
                        c1.as_deref(),
                    );
                    changed |= key_box(
                        ui,
                        &p,
                        cap,
                        "custom_prio_2",
                        &mut custom.priority_key2,
                        kw,
                        c2.as_deref(),
                    );
                    changed |= key_box(
                        ui,
                        &p,
                        cap,
                        "custom_prio_3",
                        &mut custom.priority_key3,
                        kw,
                        c3.as_deref(),
                    );
                });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Delay prioridade:").size(11.5).color(p.text_muted));
                    changed |= num_u32(ui, &mut custom.priority_delay, 0..=5000, " ms");
                });
            });
        });

        ui.add_space(10.0);

        // --- LINHA 2: Skill Spammer (AHK) + Configuração AHK lado a lado na 1ª tela! ---
        changed |= render_skill_spammer_section(app, &p, &conflicts, left_w, right_w, ui);
    });

    if changed {
        app.save_profile();
    }
}

// =========================================================================
// 2. SKILL SPAMMER / AHK (6-row keyboard layout + side config panel)
// =========================================================================
const AHK_ROWS: &[(&str, &[(&str, &str, &str)])] = &[
    (
        "F1–F9",
        &[
            ("chkF1", "F1", "F1"),
            ("chkF2", "F2", "F2"),
            ("chkF3", "F3", "F3"),
            ("chkF4", "F4", "F4"),
            ("chkF5", "F5", "F5"),
            ("chkF6", "F6", "F6"),
            ("chkF7", "F7", "F7"),
            ("chkF8", "F8", "F8"),
            ("chkF9", "F9", "F9"),
        ],
    ),
    (
        "1–9",
        &[
            ("chk1", "1", "D1"),
            ("chk2", "2", "D2"),
            ("chk3", "3", "D3"),
            ("chk4", "4", "D4"),
            ("chk5", "5", "D5"),
            ("chk6", "6", "D6"),
            ("chk7", "7", "D7"),
            ("chk8", "8", "D8"),
            ("chk9", "9", "D9"),
        ],
    ),
    (
        "Num",
        &[
            ("chkNum1", "N1", "NumPad1"),
            ("chkNum2", "N2", "NumPad2"),
            ("chkNum3", "N3", "NumPad3"),
            ("chkNum4", "N4", "NumPad4"),
            ("chkNum5", "N5", "NumPad5"),
            ("chkNum6", "N6", "NumPad6"),
            ("chkNum7", "N7", "NumPad7"),
            ("chkNum8", "N8", "NumPad8"),
            ("chkNum9", "N9", "NumPad9"),
        ],
    ),
    (
        "Q–O",
        &[
            ("chkQ", "Q", "Q"),
            ("chkW", "W", "W"),
            ("chkE", "E", "E"),
            ("chkR", "R", "R"),
            ("chkT", "T", "T"),
            ("chkY", "Y", "Y"),
            ("chkU", "U", "U"),
            ("chkI", "I", "I"),
            ("chkO", "O", "O"),
        ],
    ),
    (
        "A–L",
        &[
            ("chkA", "A", "A"),
            ("chkS", "S", "S"),
            ("chkD", "D", "D"),
            ("chkF", "F", "F"),
            ("chkG", "G", "G"),
            ("chkH", "H", "H"),
            ("chkJ", "J", "J"),
            ("chkK", "K", "K"),
            ("chkL", "L", "L"),
        ],
    ),
    (
        "Z–M",
        &[
            ("chkZ", "Z", "Z"),
            ("chkX", "X", "X"),
            ("chkC", "C", "C"),
            ("chkV", "V", "V"),
            ("chkB", "B", "B"),
            ("chkN", "N", "N"),
            ("chkM", "M", "M"),
        ],
    ),
];

fn render_skill_spammer_section(
    app: &mut EscobarApp,
    p: &ThemePalette,
    conflicts: &ConflictMap,
    left_w: f32,
    right_w: f32,
    ui: &mut egui::Ui,
) -> bool {
    let mut changed = false;
    let ahk = &mut app.profile.ahk;

    ui.horizontal_top(|ui| {
        // Left: 6 responsive keyboard rows
        vertical_card(ui, p, |ui| {
            ui.set_width(left_w);
            let active_count = ahk.ahk_entries.len();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if active_count > 0 {
                        format!("Skill Spammer · {}", active_count)
                    } else {
                        "Skill Spammer".to_string()
                    })
                    .size(13.0)
                    .strong()
                    .color(p.accent_title),
                );
                ui.add_space(6.0);
                legend_chip(ui, p.bg_input, p.border_subtle, "Off", p.text_muted);
                legend_chip(ui, p.accent, p.accent_bright, "Com clique", Color32::WHITE);
                legend_chip(
                    ui,
                    p.no_click_fill,
                    p.no_click_border,
                    "Sem clique",
                    Color32::WHITE,
                );
            });
            ui.add_space(5.0);
            ui.separator();
            ui.add_space(5.0);

            let key_w = ((left_w - 34.0 - 9.0 * 4.0) / 9.0).clamp(34.0, 56.0);

            for (row_idx, (row_tag, row_keys)) in AHK_ROWS.iter().enumerate() {
                if row_idx == 3 {
                    ui.add_space(3.0);
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.add_sized(
                        Vec2::new(34.0, 25.0),
                        egui::Label::new(RichText::new(*row_tag).size(10.0).color(p.text_muted)),
                    );
                    for &(entry_name, label, key_name) in *row_keys {
                        let wpf_k = WpfKey::from_name(key_name);
                        let state = match ahk.ahk_entries.get(entry_name) {
                            None => 0u8,
                            Some(cfg) if cfg.click_active => 1u8,
                            Some(_) => 2u8,
                        };
                        let conflict = if state > 0 {
                            conflict_tooltip_for(conflicts, wpf_k, "Skill Spammer")
                        } else {
                            None
                        };
                        let has_conflict = conflict.is_some();

                        let (fill, stroke, text_col) = match state {
                            1 => (
                                p.accent,
                                Stroke::new(
                                    if has_conflict { 1.6_f32 } else { 1.2_f32 },
                                    if has_conflict { p.warn_fg } else { p.accent_bright },
                                ),
                                Color32::WHITE,
                            ),
                            2 => (
                                p.no_click_fill,
                                Stroke::new(
                                    if has_conflict { 1.6_f32 } else { 1.2_f32 },
                                    if has_conflict { p.warn_fg } else { p.no_click_border },
                                ),
                                Color32::WHITE,
                            ),
                            _ => (p.bg_input, Stroke::new(1.0_f32, p.border_subtle), p.text_muted),
                        };

                        let btn_text = if has_conflict {
                            format!("!{}", label)
                        } else {
                            label.to_string()
                        };
                        let btn = egui::Button::new(
                            RichText::new(btn_text).size(11.0).strong().color(text_col),
                        )
                        .fill(fill)
                        .stroke(stroke)
                        .corner_radius(CornerRadius::same(4))
                        .min_size(Vec2::new(key_w, 25.0));

                        let mut tip =
                            "Clique esq.: Off → Com clique → Sem clique\nClique dir.: desligar tecla"
                                .to_string();
                        if let Some(c) = &conflict {
                            tip.push('\n');
                            tip.push_str(c);
                        }

                        let resp = ui.add(btn).on_hover_text(tip);

                        if resp.secondary_clicked() && state != 0 {
                            ahk.ahk_entries.remove(entry_name);
                            changed = true;
                        } else if resp.clicked() {
                            changed = true;
                            match state {
                                0 => {
                                    ahk.ahk_entries.insert(
                                        entry_name.to_string(),
                                        AhkKeyConfig {
                                            key: wpf_k,
                                            click_active: true,
                                        },
                                    );
                                }
                                1 => {
                                    ahk.ahk_entries.insert(
                                        entry_name.to_string(),
                                        AhkKeyConfig {
                                            key: wpf_k,
                                            click_active: false,
                                        },
                                    );
                                }
                                _ => {
                                    ahk.ahk_entries.remove(entry_name);
                                }
                            }
                        }
                    }
                });
                ui.add_space(1.5);
            }
        });

        ui.add_space(10.0);

        // Right: AHK Configuration + Key Config + Spammer Delay
        vertical_card(ui, p, |ui| {
            ui.set_width(right_w);
            ui.label(
                RichText::new("AHK Configuration")
                    .size(13.0)
                    .strong()
                    .color(p.accent_title),
            );
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            changed |= ui
                .radio_value(
                    &mut ahk.ahk_mode,
                    "ahkCompatibility".to_string(),
                    "Compatibility",
                )
                .changed();
            changed |= ui
                .radio_value(
                    &mut ahk.ahk_mode,
                    "ahkSpeedBoost".to_string(),
                    "Speed boost",
                )
                .changed();
            changed |= ui
                .radio_value(
                    &mut ahk.ahk_mode,
                    "ahkSynchronous".to_string(),
                    "Síncrono",
                )
                .changed();

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(3.0);
            ui.label(RichText::new("Key Config").size(11.0).strong().color(p.text_muted));

            let is_speed = ahk.ahk_mode == "ahkSpeedBoost";
            ui.add_enabled_ui(!is_speed, |ui| {
                ui.horizontal(|ui| {
                    changed |= ui.checkbox(&mut ahk.mouse_flick, "Mouse Flick").changed();
                    changed |= ui.checkbox(&mut ahk.no_shift, "No Shift").changed();
                });
            });

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(3.0);
            ui.label(
                RichText::new("Spammer Delay")
                    .size(11.0)
                    .strong()
                    .color(p.text_muted),
            );
            ui.horizontal(|ui| {
                if ui.button("-").clicked() && ahk.ahk_delay > 0 {
                    ahk.ahk_delay = ahk.ahk_delay.saturating_sub(1);
                    changed = true;
                }
                changed |= num_u32(ui, &mut ahk.ahk_delay, 0..=1000, " ms");
                if ui.button("+").clicked() && ahk.ahk_delay < 1000 {
                    ahk.ahk_delay += 1;
                    changed = true;
                }
            });

            ui.add_space(8.0);
            if ui
                .button(RichText::new("Limpar teclas").size(11.0).color(COLOR_OFF))
                .clicked()
            {
                ahk.ahk_entries.clear();
                changed = true;
            }
        });
    });

    changed
}

fn legend_chip(ui: &mut egui::Ui, fill: Color32, border: Color32, text: &str, text_col: Color32) {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).color(text_col));
        });
}

// =========================================================================
// 3. ATK x DEF (Collapsible empty lanes — first tab of Macros)
// =========================================================================
pub fn render_atk_def(app: &mut EscobarApp, ui: &mut egui::Ui) {
    let p = app.palette;
    let conflicts = compute_key_conflicts(&app.profile);
    let mut changed = false;
    let mut remove_id: Option<usize> = None;

    let empty_count = app
        .profile
        .atk_def
        .equip_configs
        .iter()
        .filter(|l| !l.key_spammer.is_valid() && l.atk_keys.is_empty() && l.def_keys.is_empty())
        .count();

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Segure a tecla Spammer para equipar ATK + spammar e voltar para DEF ao soltar.")
                .size(11.5)
                .color(p.text_muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("+ Adicionar ATK × DEF")
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .fill(p.accent)
                    .corner_radius(CornerRadius::same(6)),
                )
                .clicked()
            {
                app.profile.atk_def.add_lane();
                if let Some(last) = app.profile.atk_def.equip_configs.last() {
                    app.expanded_atkdef.insert(last.id);
                }
                changed = true;
            }

            if empty_count > 0 {
                let lbl = if app.show_empty_atkdef {
                    "Recolher vazios".to_string()
                } else {
                    format!("Expandir vazios ({})", empty_count)
                };
                if ui.button(RichText::new(lbl).size(11.0)).clicked() {
                    app.show_empty_atkdef = !app.show_empty_atkdef;
                }
            }
        });
    });
    ui.add_space(6.0);

    egui::ScrollArea::vertical().show(ui, |ui| {
        let cap = &mut app.capture;
        for lane in &mut app.profile.atk_def.equip_configs {
            let has_data =
                lane.key_spammer.is_valid() || !lane.atk_keys.is_empty() || !lane.def_keys.is_empty();
            let expanded = has_data || app.show_empty_atkdef || app.expanded_atkdef.contains(&lane.id);

            if !expanded {
                egui::Frame::new()
                    .fill(p.bg_card)
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(10, 5))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if chevron_button(ui, &p, false, "Expandir bloco") {
                                app.expanded_atkdef.insert(lane.id);
                            }
                            ui.label(
                                RichText::new(format!("ATK × DEF {}", lane.id))
                                    .size(12.0)
                                    .color(p.text_muted),
                            );
                            ui.label(
                                RichText::new("— vazio (clique para configurar)")
                                    .size(11.0)
                                    .color(p.text_muted),
                            );
                            if lane.id > 8 {
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui
                                        .button(RichText::new("X").strong().color(COLOR_OFF))
                                        .on_hover_text("Remover bloco")
                                        .clicked()
                                    {
                                        remove_id = Some(lane.id);
                                    }
                                });
                            }
                        });
                    });
                ui.add_space(4.0);
                continue;
            }

            card_frame(&p).show(ui, |ui| {
                ui.horizontal(|ui| {
                    if !has_data && chevron_button(ui, &p, true, "Recolher bloco vazio") {
                        app.expanded_atkdef.remove(&lane.id);
                    }
                    ui.label(
                        RichText::new(format!("ATK × DEF {}", lane.id))
                            .strong()
                            .color(p.accent_title),
                    );
                    ui.add_space(10.0);
                    ui.label("Spammer:");
                    let self_lbl = format!("ATK×DEF {}", lane.id);
                    let c_sp = conflict_tooltip_for(&conflicts, lane.key_spammer, &self_lbl);
                    changed |= key_box(
                        ui,
                        &p,
                        cap,
                        &format!("atkdef_{}_spam", lane.id),
                        &mut lane.key_spammer,
                        54.0,
                        c_sp.as_deref(),
                    );
                    ui.label("Spam:");
                    changed |= num_u32(ui, &mut lane.ahk_delay, 0..=5000, "ms");
                    ui.label("Switch:");
                    changed |= num_u32(ui, &mut lane.switch_delay, 0..=500, "ms");
                    changed |= ui
                        .checkbox(&mut lane.key_spammer_with_click, "Clique")
                        .changed();

                    if lane.id > 8 {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .button(RichText::new("X").strong().color(COLOR_OFF))
                                .on_hover_text("Remover bloco")
                                .clicked()
                            {
                                remove_id = Some(lane.id);
                            }
                        });
                    }
                });

                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("ATK:")
                            .size(11.5)
                            .strong()
                            .color(p.atk_label),
                    );
                    for i in 1..=6 {
                        let kname = format!("in{}Atk{}", lane.id, i);
                        let mut k = lane.atk_keys.get(&kname).copied().unwrap_or(WpfKey::NONE);
                        if key_box(ui, &p, cap, &kname, &mut k, 46.0, None) {
                            if k.is_valid() {
                                lane.atk_keys.insert(kname, k);
                            } else {
                                lane.atk_keys.remove(&kname);
                            }
                            changed = true;
                        }
                    }

                    ui.add_space(10.0);

                    ui.label(
                        RichText::new("DEF:")
                            .size(11.5)
                            .strong()
                            .color(p.def_label),
                    );
                    for i in 1..=6 {
                        let kname = format!("in{}Def{}", lane.id, i);
                        let mut k = lane.def_keys.get(&kname).copied().unwrap_or(WpfKey::NONE);
                        if key_box(ui, &p, cap, &kname, &mut k, 46.0, None) {
                            if k.is_valid() {
                                lane.def_keys.insert(kname, k);
                            } else {
                                lane.def_keys.remove(&kname);
                            }
                            changed = true;
                        }
                    }
                });
            });
            ui.add_space(6.0);
        }
    });

    if let Some(id) = remove_id {
        app.profile.atk_def.remove_lane(id);
        app.expanded_atkdef.remove(&id);
        changed = true;
    }
    if changed {
        app.save_profile();
    }
}
