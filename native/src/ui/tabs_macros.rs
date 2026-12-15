use crate::keys::WpfKey;
use crate::profile::{ChainLane, MacroKey};
use crate::ui::{
    card_frame, chevron_button, compute_key_conflicts, conflict_tooltip_for, key_box, num_u32,
    EscobarApp, COLOR_OFF,
};
use egui::{Color32, CornerRadius, RichText, Stroke};

fn lane_has_data(lane: &ChainLane) -> bool {
    lane.trigger.is_valid()
        || lane.instrument_key.is_valid()
        || lane.dagger_key.is_valid()
        || lane.macro_entries.values().any(|e| e.key.is_valid())
}

// =========================================================================
// 1. MACRO SONGS (Collapsible empty lanes)
// =========================================================================
pub fn render_macro_songs(app: &mut EscobarApp, ui: &mut egui::Ui) {
    let p = app.palette;
    let conflicts = compute_key_conflicts(&app.profile);
    let mut changed = false;
    let mut remove_id: Option<usize> = None;

    let empty_count = app
        .profile
        .song_macro
        .chain_configs
        .iter()
        .filter(|l| !lane_has_data(l))
        .count();

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(
                "Configure a tecla gatilho, instrumento, adaga e até 8 músicas em sequência.",
            )
            .size(11.5)
            .color(p.text_muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("+ Adicionar Song").strong().color(Color32::WHITE),
                    )
                    .fill(p.accent)
                    .corner_radius(CornerRadius::same(6)),
                )
                .clicked()
            {
                app.profile.song_macro.add_lane();
                if let Some(last) = app.profile.song_macro.chain_configs.last() {
                    app.expanded_songs.insert(last.id);
                }
                changed = true;
            }

            if empty_count > 0 {
                let lbl = if app.show_empty_songs {
                    "Recolher vazios".to_string()
                } else {
                    format!("Expandir vazios ({})", empty_count)
                };
                if ui.button(RichText::new(lbl).size(11.0)).clicked() {
                    app.show_empty_songs = !app.show_empty_songs;
                }
            }
        });
    });
    ui.add_space(6.0);

    egui::ScrollArea::vertical().show(ui, |ui| {
        let cap = &mut app.capture;
        for lane in &mut app.profile.song_macro.chain_configs {
            let has_data = lane_has_data(lane);
            let expanded = has_data || app.show_empty_songs || app.expanded_songs.contains(&lane.id);

            if !expanded {
                egui::Frame::new()
                    .fill(p.bg_card)
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(10, 5))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if chevron_button(ui, &p, false, "Expandir Song") {
                                app.expanded_songs.insert(lane.id);
                            }
                            ui.label(
                                RichText::new(format!("Song {}", lane.id))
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
                                        .on_hover_text("Remover Song")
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
                        app.expanded_songs.remove(&lane.id);
                    }
                    ui.label(
                        RichText::new(format!("Song {}", lane.id))
                            .strong()
                            .color(p.accent_title),
                    );
                    ui.add_space(10.0);
                    ui.label("Trigger:");
                    let self_lbl = format!("Song {}", lane.id);
                    let c_trig = conflict_tooltip_for(&conflicts, lane.trigger, &self_lbl);
                    changed |= key_box(
                        ui,
                        &p,
                        cap,
                        &format!("song_{}_trig", lane.id),
                        &mut lane.trigger,
                        54.0,
                        c_trig.as_deref(),
                    );
                    ui.label("Delay:");
                    if num_u32(ui, &mut lane.delay, 0..=5000, " ms") {
                        let d = lane.delay;
                        for v in lane.macro_entries.values_mut() {
                            v.delay = d;
                        }
                        changed = true;
                    }
                    ui.label("Instrumento:");
                    changed |= key_box(
                        ui,
                        &p,
                        cap,
                        &format!("song_{}_inst", lane.id),
                        &mut lane.instrument_key,
                        50.0,
                        None,
                    );
                    ui.label("Adaga:");
                    changed |= key_box(
                        ui,
                        &p,
                        cap,
                        &format!("song_{}_dag", lane.id),
                        &mut lane.dagger_key,
                        50.0,
                        None,
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if lane.id > 8 {
                            if ui
                                .button(RichText::new("X").strong().color(COLOR_OFF))
                                .on_hover_text("Remover Song")
                                .clicked()
                            {
                                remove_id = Some(lane.id);
                            }
                        }
                        if ui.button(RichText::new("Reset").size(11.0)).clicked() {
                            let id = lane.id;
                            *lane = ChainLane::new(id);
                            changed = true;
                        }
                    });
                });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Sequência:").size(11.5).color(p.text_muted));
                    for i in 1..=8 {
                        let kname = format!("in{}mac{}", i, lane.id);
                        let entry = lane.macro_entries.entry(kname.clone()).or_insert(MacroKey {
                            key: WpfKey::NONE,
                            delay: lane.delay,
                            has_click: false,
                        });
                        if key_box(ui, &p, cap, &format!("song_{}", kname), &mut entry.key, 50.0, None) {
                            entry.delay = lane.delay;
                            changed = true;
                        }
                        if i < 8 {
                            ui.label(RichText::new("→").size(10.0).color(p.text_muted));
                        }
                    }
                });
            });
            ui.add_space(6.0);
        }
    });

    if let Some(id) = remove_id {
        app.profile.song_macro.remove_lane(id);
        app.expanded_songs.remove(&id);
        changed = true;
    }
    if changed {
        app.save_profile();
    }
}

// =========================================================================
// 2. MACRO SWITCH (Collapsible empty lanes, 7 slots with per-slot delay & Click)
// =========================================================================
pub fn render_macro_switch(app: &mut EscobarApp, ui: &mut egui::Ui) {
    let p = app.palette;
    let conflicts = compute_key_conflicts(&app.profile);
    let mut changed = false;
    let mut remove_id: Option<usize> = None;

    let empty_count = app
        .profile
        .macro_switch
        .chain_configs
        .iter()
        .filter(|l| !lane_has_data(l))
        .count();

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("A tecla do Slot 1 atua como gatilho (trigger) da sequência.")
                .size(11.5)
                .color(p.text_muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("+ Adicionar Switch").strong().color(Color32::WHITE),
                    )
                    .fill(p.accent)
                    .corner_radius(CornerRadius::same(6)),
                )
                .clicked()
            {
                app.profile.macro_switch.add_lane();
                if let Some(last) = app.profile.macro_switch.chain_configs.last() {
                    app.expanded_mswitch.insert(last.id);
                }
                changed = true;
            }

            if empty_count > 0 {
                let lbl = if app.show_empty_mswitch {
                    "Recolher vazios".to_string()
                } else {
                    format!("Expandir vazios ({})", empty_count)
                };
                if ui.button(RichText::new(lbl).size(11.0)).clicked() {
                    app.show_empty_mswitch = !app.show_empty_mswitch;
                }
            }
        });
    });
    ui.add_space(6.0);

    egui::ScrollArea::vertical().show(ui, |ui| {
        let cap = &mut app.capture;
        for lane in &mut app.profile.macro_switch.chain_configs {
            let has_data = lane_has_data(lane);
            let expanded =
                has_data || app.show_empty_mswitch || app.expanded_mswitch.contains(&lane.id);

            if !expanded {
                egui::Frame::new()
                    .fill(p.bg_card)
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(10, 5))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if chevron_button(ui, &p, false, "Expandir Switch") {
                                app.expanded_mswitch.insert(lane.id);
                            }
                            ui.label(
                                RichText::new(format!("Switch {}", lane.id))
                                    .size(12.0)
                                    .color(p.text_muted),
                            );
                            ui.label(
                                RichText::new("— vazio (clique para configurar)")
                                    .size(11.0)
                                    .color(p.text_muted),
                            );
                            if lane.id > 10 {
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui
                                        .button(RichText::new("X").strong().color(COLOR_OFF))
                                        .on_hover_text("Remover Switch")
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
                        app.expanded_mswitch.remove(&lane.id);
                    }
                    ui.label(
                        RichText::new(format!("Switch {}", lane.id))
                            .strong()
                            .color(p.accent_title),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if lane.id > 10 {
                            if ui
                                .button(RichText::new("X").strong().color(COLOR_OFF))
                                .on_hover_text("Remover Switch")
                                .clicked()
                            {
                                remove_id = Some(lane.id);
                            }
                        }
                        if ui.button(RichText::new("Reset").size(11.0)).clicked() {
                            let id = lane.id;
                            *lane = ChainLane::new(id);
                            changed = true;
                        }
                    });
                });

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    let self_lbl = format!("Switch {}", lane.id);
                    for i in 1..=7 {
                        let kname = format!("in{}mac{}", i, lane.id);
                        let entry = lane.macro_entries.entry(kname.clone()).or_insert(MacroKey {
                            key: WpfKey::NONE,
                            delay: 0,
                            has_click: false,
                        });
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(if i == 1 {
                                    "1 (Trigger)".to_string()
                                } else {
                                    format!("Slot {}", i)
                                })
                                .size(10.0)
                                .color(p.text_muted),
                            );
                            let c_tip = if i == 1 {
                                conflict_tooltip_for(&conflicts, entry.key, &self_lbl)
                            } else {
                                None
                            };
                            if key_box(
                                ui,
                                &p,
                                cap,
                                &format!("msw_{}", kname),
                                &mut entry.key,
                                66.0,
                                c_tip.as_deref(),
                            ) {
                                if i == 1 {
                                    lane.trigger = entry.key;
                                }
                                changed = true;
                            }
                            ui.horizontal(|ui| {
                                changed |= num_u32(ui, &mut entry.delay, 0..=5000, "ms");
                            });
                            changed |= ui.checkbox(&mut entry.has_click, "Clique").changed();
                        });
                        ui.add_space(6.0);
                    }
                });
            });
            ui.add_space(6.0);
        }
    });

    if let Some(id) = remove_id {
        app.profile.macro_switch.remove_lane(id);
        app.expanded_mswitch.remove(&id);
        changed = true;
    }
    if changed {
        app.save_profile();
    }
}
