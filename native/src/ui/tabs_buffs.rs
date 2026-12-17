use crate::buffs::{
    autoswitch_candidates, find_skill_by_id, status_id as sid, BuffCategory, DEBUFF_LIST,
    SKILL_CATEGORIES, STUFF_CATEGORIES,
};
use crate::keys::WpfKey;
use crate::profile::AutoSwitchEntry;
use crate::ui::{
    card_frame, compute_key_conflicts, conflict_tooltip_for, key_box, live_dot, num_u32,
    ConflictMap, EscobarApp, ThemePalette, COLOR_LIVE_BUFF, COLOR_OFF,
};
use crate::win32::memory::GameSnapshot;
use egui::{Color32, CornerRadius, RichText, Stroke, Vec2};

// =========================================================================
// 1. AUTOBUFF — SKILLS (with instant search, class filter, ★ Ativos & live glow!)
// =========================================================================
pub fn render_autobuff_skills(app: &mut EscobarApp, ctx: &egui::Context, ui: &mut egui::Ui) {
    let p = app.palette;
    let snap = app.engine.snapshot();
    let conflicts = compute_key_conflicts(&app.profile);
    let mut changed = false;

    let configured_count = app.profile.autobuff_skill.buff_mapping.entries.len();

    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut app.skill_search)
                .desired_width(205.0)
                .hint_text("Buscar skill..."),
        );
        if !app.skill_search.is_empty() && ui.button("X").clicked() {
            app.skill_search.clear();
        }

        // Ativos (N) quick filter pill
        let active_btn = egui::Button::new(
            RichText::new(format!("Ativos ({})", configured_count))
                .size(11.5)
                .strong()
                .color(if app.skill_only_active {
                    Color32::WHITE
                } else {
                    p.accent_title
                }),
        )
        .fill(if app.skill_only_active {
            p.accent
        } else {
            p.bg_card
        })
        .stroke(Stroke::new(
            1.0_f32,
            if app.skill_only_active {
                p.accent_bright
            } else {
                p.border_subtle
            },
        ))
        .corner_radius(CornerRadius::same(5));
        if ui
            .add(active_btn)
            .on_hover_text("Mostrar somente skills com tecla configurada")
            .clicked()
        {
            app.skill_only_active = !app.skill_only_active;
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .button(RichText::new("Resetar").color(COLOR_OFF))
                .clicked()
            {
                app.profile.autobuff_skill.buff_mapping.clear();
                app.profile.autobuff_skill.delay = 100;
                changed = true;
            }
            changed |= num_u32(ui, &mut app.profile.autobuff_skill.delay, 15..=5000, " ms");
            ui.label(RichText::new("Delay:").color(p.text_muted));
        });
    });

    ui.horizontal_wrapped(|ui| {
        if ui
            .selectable_label(app.skill_class_filter.is_none(), "Todas")
            .clicked()
        {
            app.skill_class_filter = None;
        }
        for (idx, cat) in SKILL_CATEGORIES.iter().enumerate() {
            let short = cat.title.trim_end_matches(" Skills");
            if ui
                .selectable_label(app.skill_class_filter == Some(idx), short)
                .clicked()
            {
                app.skill_class_filter = Some(idx);
            }
        }
    });
    ui.add_space(4.0);

    let search_lower = app.skill_search.trim().to_lowercase();
    let filter_idx = app.skill_class_filter;
    let only_active = app.skill_only_active;

    changed |= render_buff_categories_grid(
        ctx,
        ui,
        &p,
        &snap,
        &conflicts,
        "Autobuff Skills",
        SKILL_CATEGORIES,
        filter_idx,
        only_active,
        &search_lower,
        "skill",
        &mut app.profile.autobuff_skill.buff_mapping,
        &mut app.icons,
        &mut app.capture,
    );

    if changed {
        app.save_profile();
    }
}

// =========================================================================
// 2. AUTOBUFF — STUFFS (with instant search, category filter, ★ Ativos & live glow!)
// =========================================================================
pub fn render_autobuff_stuffs(app: &mut EscobarApp, ctx: &egui::Context, ui: &mut egui::Ui) {
    let p = app.palette;
    let snap = app.engine.snapshot();
    let conflicts = compute_key_conflicts(&app.profile);
    let mut changed = false;

    let configured_count = app.profile.autobuff_stuff.buff_mapping.entries.len();

    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut app.stuff_search)
                .desired_width(205.0)
                .hint_text("Buscar poção, comida, pergaminho..."),
        );
        if !app.stuff_search.is_empty() && ui.button("X").clicked() {
            app.stuff_search.clear();
        }

        let active_btn = egui::Button::new(
            RichText::new(format!("Ativos ({})", configured_count))
                .size(11.5)
                .strong()
                .color(if app.stuff_only_active {
                    Color32::WHITE
                } else {
                    p.accent_title
                }),
        )
        .fill(if app.stuff_only_active {
            p.accent
        } else {
            p.bg_card
        })
        .stroke(Stroke::new(
            1.0_f32,
            if app.stuff_only_active {
                p.accent_bright
            } else {
                p.border_subtle
            },
        ))
        .corner_radius(CornerRadius::same(5));
        if ui
            .add(active_btn)
            .on_hover_text("Mostrar somente itens com tecla configurada")
            .clicked()
        {
            app.stuff_only_active = !app.stuff_only_active;
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .button(RichText::new("Resetar").color(COLOR_OFF))
                .clicked()
            {
                app.profile.autobuff_stuff.buff_mapping.clear();
                app.profile.autobuff_stuff.delay = 100;
                changed = true;
            }
            changed |= num_u32(ui, &mut app.profile.autobuff_stuff.delay, 15..=5000, " ms");
            ui.label(RichText::new("Delay:").color(p.text_muted));
        });
    });

    ui.horizontal_wrapped(|ui| {
        if ui
            .selectable_label(app.stuff_cat_filter.is_none(), "Todos")
            .clicked()
        {
            app.stuff_cat_filter = None;
        }
        for (idx, cat) in STUFF_CATEGORIES.iter().enumerate() {
            if ui
                .selectable_label(app.stuff_cat_filter == Some(idx), cat.title)
                .clicked()
            {
                app.stuff_cat_filter = Some(idx);
            }
        }
    });
    ui.add_space(4.0);

    let search_lower = app.stuff_search.trim().to_lowercase();
    let filter_idx = app.stuff_cat_filter;
    let only_active = app.stuff_only_active;

    changed |= render_buff_categories_grid(
        ctx,
        ui,
        &p,
        &snap,
        &conflicts,
        "Autobuff Stuffs",
        STUFF_CATEGORIES,
        filter_idx,
        only_active,
        &search_lower,
        "stuff",
        &mut app.profile.autobuff_stuff.buff_mapping,
        &mut app.icons,
        &mut app.capture,
    );

    if changed {
        app.save_profile();
    }
}

#[allow(clippy::too_many_arguments)]
fn render_buff_categories_grid(
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    p: &ThemePalette,
    snap: &GameSnapshot,
    conflicts: &ConflictMap,
    conflict_source: &str,
    categories: &[BuffCategory],
    filter_idx: Option<usize>,
    only_active: bool,
    search_lower: &str,
    id_prefix: &str,
    mapping: &mut crate::profile::BuffKeyMap,
    icons: &mut crate::ui::IconCache,
    capture: &mut crate::ui::KeyCaptureState,
) -> bool {
    let mut changed = false;
    let mut any_shown = false;

    egui::ScrollArea::vertical().show(ui, |ui| {
        for (idx, cat) in categories.iter().enumerate() {
            if let Some(f) = filter_idx {
                if f != idx {
                    continue;
                }
            }

            let visible_items: Vec<_> = cat
                .items
                .iter()
                .filter(|b| {
                    let matches_search =
                        search_lower.is_empty() || b.name.to_lowercase().contains(search_lower);
                    let matches_active = !only_active || mapping.get(b.id).is_valid();
                    matches_search && matches_active
                })
                .collect();

            if visible_items.is_empty() {
                continue;
            }
            any_shown = true;

            card_frame(p).show(ui, |ui| {
                ui.label(RichText::new(cat.title).size(13.0).strong().color(p.accent_title));
                ui.add_space(6.0);

                let avail_w = ui.available_width();
                let cell_w = 186.0;
                let cols = ((avail_w / cell_w).floor() as usize).clamp(2, 5);

                egui::Grid::new(format!("{}_cat_{}", id_prefix, idx))
                    .num_columns(cols)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        for (i, buff) in visible_items.iter().enumerate() {
                            let mut key = mapping.get(buff.id);
                            let has_key = key.is_valid();
                            let is_live = snap.connected
                                && (snap.has_status(buff.id)
                                    || (buff.id == sid::WARM
                                        && snap.active_statuses().any(sid::is_warm_variant))
                                    || (buff.id == sid::OVERTHRUST
                                        && snap.has_status(sid::OVERTHRUSTMAX)));

                            let fill = if is_live {
                                p.live_buff_bg
                            } else if has_key {
                                p.bg_selected
                            } else {
                                p.bg_input
                            };
                            let stroke = if is_live {
                                Stroke::new(1.3_f32, COLOR_LIVE_BUFF)
                            } else if has_key {
                                Stroke::new(1.0_f32, p.accent)
                            } else {
                                Stroke::new(1.0_f32, p.border_subtle)
                            };

                            egui::Frame::new()
                                .fill(fill)
                                .stroke(stroke)
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(6, 4))
                                .show(ui, |ui| {
                                    ui.set_min_width(cell_w - 14.0);
                                    ui.horizontal(|ui| {
                                        let hover = if is_live {
                                            format!("{}\nAtivo no personagem agora!", buff.name)
                                        } else {
                                            buff.name.to_string()
                                        };
                                        if let Some(tex) = icons.get(ctx, buff.icon_key) {
                                            ui.image((tex.id(), Vec2::splat(24.0)))
                                                .on_hover_text(&hover);
                                        }
                                        if is_live {
                                            live_dot(ui, COLOR_LIVE_BUFF, "Ativo no personagem agora!");
                                        }
                                        let short_name =
                                            truncate_label(buff.name, if is_live { 12 } else { 14 });
                                        ui.label(
                                            RichText::new(short_name)
                                                .size(11.5)
                                                .color(p.text_primary),
                                        )
                                        .on_hover_text(&hover);

                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                let wid =
                                                    format!("{}_{}_{}", id_prefix, idx, buff.id);
                                                let c_tip = conflict_tooltip_for(
                                                    conflicts,
                                                    key,
                                                    conflict_source,
                                                );
                                                if key_box(
                                                    ui,
                                                    p,
                                                    capture,
                                                    &wid,
                                                    &mut key,
                                                    48.0,
                                                    c_tip.as_deref(),
                                                ) {
                                                    mapping.set(buff.id, key);
                                                    changed = true;
                                                }
                                            },
                                        );
                                    });
                                });

                            if (i + 1) % cols == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });
            ui.add_space(6.0);
        }

        if !any_shown {
            card_frame(p).show(ui, |ui| {
                ui.label(
                    RichText::new(if only_active {
                        "Nenhum buff com tecla configurada corresponde ao filtro atual."
                    } else {
                        "Nenhum buff encontrado para essa busca."
                    })
                    .size(12.0)
                    .color(p.text_muted),
                );
            });
        }
    });

    changed
}

fn truncate_label(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let cut: String = s.chars().take(max_chars - 1).collect();
        format!("{}…", cut)
    }
}

// =========================================================================
// 3. AUTO SWITCH (Item -> Skill -> Próximo Item)
// =========================================================================
pub fn render_autoswitch(app: &mut EscobarApp, ctx: &egui::Context, ui: &mut egui::Ui) {
    let p = app.palette;
    let candidates = autoswitch_candidates();
    if app.autoswitch_selected_idx >= candidates.len() {
        app.autoswitch_selected_idx = 0;
    }

    let mut changed = false;

    card_frame(&p).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label("Skill:");
            let selected_name = candidates
                .get(app.autoswitch_selected_idx)
                .map(|b| b.name)
                .unwrap_or("-");
            egui::ComboBox::from_id_salt("autoswitch_skill_cb")
                .width(210.0)
                .selected_text(selected_name)
                .show_ui(ui, |ui| {
                    for (i, b) in candidates.iter().enumerate() {
                        ui.selectable_value(&mut app.autoswitch_selected_idx, i, b.name);
                    }
                });

            if ui
                .add(
                    egui::Button::new(RichText::new("+ Adicionar").strong().color(Color32::WHITE))
                        .fill(p.accent)
                        .corner_radius(CornerRadius::same(6)),
                )
                .clicked()
            {
                if let Some(chosen) = candidates.get(app.autoswitch_selected_idx) {
                    if !app
                        .profile
                        .auto_switch
                        .entries
                        .iter()
                        .any(|e| e.skill_id == chosen.id)
                    {
                        app.profile.auto_switch.entries.push(AutoSwitchEntry {
                            skill_id: chosen.id,
                            item_key: WpfKey::NONE,
                            skill_key: WpfKey::NONE,
                            next_item_key: WpfKey::NONE,
                        });
                        changed = true;
                    }
                }
            }

            ui.separator();
            ui.label("Delay:");
            changed |= num_u32(ui, &mut app.profile.auto_switch.delay, 50..=5000, " ms");
            ui.label("Troca:");
            changed |= num_u32(
                ui,
                &mut app.profile.auto_switch.switch_equip_delay,
                50..=5000,
                " ms",
            );
        });
    });

    ui.add_space(8.0);

    let mut remove_idx: Option<usize> = None;

    card_frame(&p).show(ui, |ui| {
        ui.label(RichText::new("Customizados").strong().color(p.accent_title));
        ui.add_space(4.0);

        if app.profile.auto_switch.entries.is_empty() {
            ui.label(
                RichText::new(
                    "Nenhuma skill adicionada. Selecione uma skill acima e clique em '+ Adicionar'.",
                )
                .size(12.0)
                .color(p.text_muted),
            );
        } else {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("autoswitch_entries_grid")
                    .num_columns(7)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new("Skill").size(11.5).color(p.text_muted));
                        ui.label(RichText::new("Item").size(11.5).color(p.text_muted));
                        ui.label("");
                        ui.label(RichText::new("Skill").size(11.5).color(p.text_muted));
                        ui.label("");
                        ui.label(RichText::new("Próximo Item").size(11.5).color(p.text_muted));
                        ui.label("");
                        ui.end_row();

                        for (idx, entry) in app.profile.auto_switch.entries.iter_mut().enumerate() {
                            let info = find_skill_by_id(entry.skill_id);
                            ui.horizontal(|ui| {
                                if let Some(b) = info {
                                    if let Some(tex) = app.icons.get(ctx, b.icon_key) {
                                        ui.image((tex.id(), Vec2::splat(24.0)));
                                    }
                                    ui.label(b.name);
                                } else {
                                    ui.label(format!("Status #{}", entry.skill_id));
                                }
                            });

                            changed |= key_box(
                                ui,
                                &p,
                                &mut app.capture,
                                &format!("as_item_{}", entry.skill_id),
                                &mut entry.item_key,
                                56.0,
                                None,
                            );
                            ui.label(RichText::new("→").color(p.text_muted));
                            changed |= key_box(
                                ui,
                                &p,
                                &mut app.capture,
                                &format!("as_skill_{}", entry.skill_id),
                                &mut entry.skill_key,
                                56.0,
                                None,
                            );
                            ui.label(RichText::new("→").color(p.text_muted));
                            changed |= key_box(
                                ui,
                                &p,
                                &mut app.capture,
                                &format!("as_next_{}", entry.skill_id),
                                &mut entry.next_item_key,
                                56.0,
                                None,
                            );

                            if ui
                                .button(RichText::new("X").strong().color(COLOR_OFF))
                                .on_hover_text("Remover")
                                .clicked()
                            {
                                remove_idx = Some(idx);
                            }
                            ui.end_row();
                        }
                    });
            });
        }
    });

    if let Some(i) = remove_idx {
        app.profile.auto_switch.entries.remove(i);
        changed = true;
    }
    if changed {
        app.save_profile();
    }
}

// =========================================================================
// 4. DEBUFFS & STATUS RECOVERY (with live active status glow!)
// =========================================================================
pub fn render_debuffs(app: &mut EscobarApp, ctx: &egui::Context, ui: &mut egui::Ui) {
    let p = app.palette;
    let snap = app.engine.snapshot();

    ui.heading("Debuffs & Status Recovery");
    ui.add_space(6.0);

    let mut changed = false;

    // Top bar: 2 bulk StatusRecovery keys
    card_frame(&p).show(ui, |ui| {
        ui.label(
            RichText::new("Cura em Grupo (Status Recovery)")
                .strong()
                .color(p.accent_title),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let mut bulk1 = app.profile.status_recovery.buff_mapping.get(sid::SILENCE);
            ui.label(
                "Panaceia / Poção Verde (Veneno, Silêncio, Cegueira, Caos, Alucinação, Maldição):",
            );
            if key_box(ui, &p, &mut app.capture, "status_bulk_1", &mut bulk1, 56.0, None) {
                for id in [
                    sid::POISON,
                    sid::SILENCE,
                    sid::BLIND,
                    sid::CONFUSION,
                    sid::HALLUCINATION,
                    sid::CURSE,
                ] {
                    app.profile.status_recovery.buff_mapping.set(id, bulk1);
                }
                changed = true;
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let mut bulk2 = app
                .profile
                .status_recovery
                .buff_mapping
                .get(sid::CRITICALWOUND);
            ui.label("Status Avançados (Conj. Lenta, Ferim. Crítico, Congelando, Mandrágora, Incêndio, Sono Prof.):");
            if key_box(ui, &p, &mut app.capture, "status_bulk_2", &mut bulk2, 56.0, None) {
                for id in [
                    sid::SLOW_CAST,
                    sid::CRITICALWOUND,
                    sid::FREEZING,
                    sid::MANDRAGORA,
                    sid::BURNING,
                    sid::DEEP_SLEEP,
                ] {
                    app.profile.status_recovery.buff_mapping.set(id, bulk2);
                }
                changed = true;
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Cooldown para repetir a mesma tecla de cura:")
                .on_hover_text("Vale para as teclas em grupo e para os debuffs individuais. 0 = sem espera.");
            changed |= num_u32(
                ui,
                &mut app.profile.user_preferences.cure_cooldown_ms,
                0..=60_000,
                " ms",
            );
        });
    });

    ui.add_space(8.0);

    // Individual Debuffs grid (14 debuffs)
    card_frame(&p).show(ui, |ui| {
        ui.label(RichText::new("Debuffs Individuais").strong().color(p.accent_title));
        ui.add_space(6.0);

        let avail_w = ui.available_width();
        let cell_w = 192.0;
        let cols = ((avail_w / cell_w).floor() as usize).clamp(2, 5);

        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("debuffs_grid")
                .num_columns(cols)
                .spacing([10.0, 8.0])
                .show(ui, |ui| {
                    for (i, debuff) in DEBUFF_LIST.iter().enumerate() {
                        let mut key = app.profile.debuffs_recovery.buff_mapping.get(debuff.id);
                        let has_key = key.is_valid();
                        let is_live = snap.connected && snap.has_status(debuff.id);

                        let fill = if is_live {
                            p.live_debuff_bg
                        } else if has_key {
                            p.bg_selected
                        } else {
                            p.bg_input
                        };
                        let stroke = if is_live {
                            Stroke::new(1.4_f32, COLOR_OFF)
                        } else if has_key {
                            Stroke::new(1.0_f32, p.accent)
                        } else {
                            Stroke::new(1.0_f32, p.border_subtle)
                        };

                        egui::Frame::new()
                            .fill(fill)
                            .stroke(stroke)
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(6, 5))
                            .show(ui, |ui| {
                                ui.set_min_width(cell_w - 14.0);
                                ui.horizontal(|ui| {
                                    let hover = if is_live {
                                        format!("{}\nAtivo no personagem agora!", debuff.name)
                                    } else {
                                        debuff.name.to_string()
                                    };
                                    if let Some(tex) = app.icons.get(ctx, debuff.icon_key) {
                                        ui.image((tex.id(), Vec2::splat(26.0)))
                                            .on_hover_text(&hover);
                                    }
                                    if is_live {
                                        live_dot(ui, COLOR_OFF, "Debuff ativo agora!");
                                    }
                                    ui.label(
                                        RichText::new(debuff.name)
                                            .size(11.5)
                                            .color(p.text_primary),
                                    )
                                    .on_hover_text(&hover);
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if key_box(
                                                ui,
                                                &p,
                                                &mut app.capture,
                                                &format!("debuff_{}", debuff.id),
                                                &mut key,
                                                48.0,
                                                None,
                                            ) {
                                                app.profile
                                                    .debuffs_recovery
                                                    .buff_mapping
                                                    .set(debuff.id, key);
                                                changed = true;
                                            }
                                        },
                                    );
                                });
                            });

                        if (i + 1) % cols == 0 {
                            ui.end_row();
                        }
                    }
                });
        });
    });

    if changed {
        app.save_profile();
    }
}
