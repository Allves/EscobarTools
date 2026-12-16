use crate::buffs::skill_display_name;
use crate::config::{save_supported_servers, ClientDto};
use crate::profile::Profile;
use crate::ui::{
    card_frame, key_box, vertical_card, EscobarApp, ThemeKind, COLOR_OFF,
};
use crate::win32::memory::enumerate_all_windowed_process_names;
use egui::{Color32, CornerRadius, RichText, Stroke, Vec2};

// =========================================================================
// 1. CONFIGURAÇÕES (Aparência + Comportamento + Ordem de Autobuff Skills)
// =========================================================================
pub fn render_config(app: &mut EscobarApp, ctx: &egui::Context, ui: &mut egui::Ui) {
    let p = app.palette;
    let mut changed = false;

    egui::ScrollArea::vertical().show(ui, |ui| {
        // --- Card Superior: Aparência, Tema, Fonte e Bandeja do Sistema ---
        card_frame(&p).show(ui, |ui| {
            ui.label(
                RichText::new("Aparência & Sistema")
                    .strong()
                    .color(p.accent_title),
            );
            ui.add_space(6.0);

            // Theme selector: Dark themes row + Light themes row (with 4-swatch preview!)
            let mut chosen_theme: Option<ThemeKind> = None;
            for (row_label, list) in [
                ("Escuros:", ThemeKind::DARK_THEMES),
                ("Claros:  ", ThemeKind::LIGHT_THEMES),
            ] {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(row_label).size(11.5).color(p.text_muted));
                    ui.add_space(4.0);
                    for &kind in list {
                        let selected = app.theme_kind == kind;
                        let swatches = kind.swatches();
                        let frame = egui::Frame::new()
                            .fill(if selected { p.bg_selected } else { p.bg_input })
                            .stroke(Stroke::new(
                                if selected { 1.5_f32 } else { 1.0_f32 },
                                if selected { p.accent_bright } else { p.border_subtle },
                            ))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(8, 4));
                        let resp = frame
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 2.5;
                                    for c in swatches {
                                        let (r, _) = ui.allocate_exact_size(
                                            Vec2::splat(10.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().rect_filled(r, CornerRadius::same(2), c);
                                        ui.painter().rect_stroke(
                                            r,
                                            CornerRadius::same(2),
                                            Stroke::new(0.5_f32, p.border_subtle),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(kind.display_name())
                                            .size(11.5)
                                            .strong()
                                            .color(if selected {
                                                p.selected_text
                                            } else {
                                                p.text_primary
                                            }),
                                    );
                                });
                            })
                            .response
                            .interact(egui::Sense::click());
                        if resp.clicked() {
                            chosen_theme = Some(kind);
                        }
                        ui.add_space(4.0);
                    }
                });
                ui.add_space(3.0);
            }
            if let Some(kind) = chosen_theme {
                app.set_theme(ctx, kind);
            }

            ui.add_space(6.0);

            // Font selector (Segoe UI vs egui default) + Minimize to System Tray
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Fonte:").size(12.0).color(p.text_muted));
                let mut font_choice = app.use_system_font;
                let mut font_changed = false;
                font_changed |= ui
                    .radio_value(&mut font_choice, true, "Segoe UI (Windows)")
                    .changed();
                font_changed |= ui
                    .radio_value(&mut font_choice, false, "egui padrão")
                    .changed();
                if font_changed {
                    app.set_use_system_font(ctx, font_choice);
                }

                ui.add_space(16.0);
                ui.separator();
                ui.add_space(8.0);

                if ui
                    .checkbox(
                        &mut app.minimize_to_tray,
                        "Minimizar para a bandeja do sistema",
                    )
                    .on_hover_text(
                        "Ao minimizar, recolhe o EscobarTools para o ícone ao lado do relógio",
                    )
                    .changed()
                {
                    app.save_ui_preferences();
                }

                if ui
                    .button(RichText::new("Minimizar agora").size(11.0))
                    .clicked()
                {
                    app.tray.hide_to_tray();
                }
            });
        });

        ui.add_space(10.0);

        // --- Linha Inferior: Comportamento + Ordem de Autobuff (responsivo!) ---
        let avail = ui.available_width();
        let inner = (avail - 58.0).max(580.0);
        let right_w = (inner * 0.44).clamp(250.0, 380.0);
        let left_w = (inner - right_w).max(320.0);

        ui.horizontal_top(|ui| {
            // Left card: General EscobarTools preferences
            vertical_card(ui, &p, |ui| {
                ui.set_width(left_w);
                ui.label(
                    RichText::new("Comportamento do EscobarTools")
                        .strong()
                        .color(p.accent_title),
                );
                ui.add_space(6.0);

                let up = &mut app.profile.user_preferences;
                let cap = &mut app.capture;

                changed |= ui
                    .checkbox(
                        &mut up.stop_buffs_city,
                        "Pausar autobuffs / skill timer / auto switch na cidade",
                    )
                    .changed();
                changed |= ui
                    .checkbox(&mut up.stop_heal_city, "Pausar cura (Autopot) na cidade")
                    .changed();
                changed |= ui
                    .checkbox(&mut up.stop_buffs_rein, "Pausar autobuff-skill na rédea")
                    .changed();
                changed |= ui
                    .checkbox(&mut up.stop_with_chat, "Pausar EscobarTools com chat aberto")
                    .changed();

                ui.add_space(8.0);
                ui.separator();

                ui.horizontal(|ui| {
                    changed |= ui
                        .checkbox(&mut up.get_off_rein, "Desmontar da Rédea ao atacar")
                        .changed();
                    ui.add_space(6.0);
                    changed |= key_box(ui, &p, cap, "cfg_rein_key", &mut up.get_off_rein_key, 56.0, None);
                });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    changed |= ui
                        .checkbox(&mut up.switch_ammo, "Troca automática de munição")
                        .changed();
                });
                ui.horizontal(|ui| {
                    ui.add_space(20.0);
                    ui.label("Munição 1:");
                    changed |= key_box(ui, &p, cap, "cfg_ammo1", &mut up.ammo1_key, 54.0, None);
                    ui.add_space(8.0);
                    ui.label("Munição 2:");
                    changed |= key_box(ui, &p, cap, "cfg_ammo2", &mut up.ammo2_key, 54.0, None);
                });
            });

            ui.add_space(10.0);

            // Right card: Autobuff Skill execution priority order
            vertical_card(ui, &p, |ui| {
                ui.set_width(right_w);
                ui.label(
                    RichText::new("Ordem de uso de Autobuff Skills")
                        .strong()
                        .color(p.accent_title),
                );
                ui.label(
                    RichText::new("Use ↑ e ↓ para definir qual skill é aplicada primeiro.")
                        .size(11.0)
                        .color(p.text_muted),
                );
                ui.add_space(6.0);

                let entries = &mut app.profile.autobuff_skill.buff_mapping.entries;
                if entries.is_empty() {
                    ui.label(
                        RichText::new("Nenhuma skill configurada na aba Autobuff → Skills.")
                            .size(12.0)
                            .color(p.text_muted),
                    );
                } else {
                    let len = entries.len();
                    let mut swap_pair: Option<(usize, usize)> = None;

                    egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                        for (idx, &(id, key)) in entries.iter().enumerate() {
                            egui::Frame::new()
                                .fill(p.bg_input)
                                .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                .corner_radius(CornerRadius::same(5))
                                .inner_margin(egui::Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{}. {}",
                                                idx + 1,
                                                skill_display_name(id)
                                            ))
                                            .size(12.0)
                                            .color(p.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(format!("[{}]", key.short_label()))
                                                .size(11.0)
                                                .color(p.text_muted),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui
                                                    .add_enabled(
                                                        idx + 1 < len,
                                                        egui::Button::new("↓")
                                                            .min_size(Vec2::new(22.0, 20.0)),
                                                    )
                                                    .clicked()
                                                {
                                                    swap_pair = Some((idx, idx + 1));
                                                }
                                                if ui
                                                    .add_enabled(
                                                        idx > 0,
                                                        egui::Button::new("↑")
                                                            .min_size(Vec2::new(22.0, 20.0)),
                                                    )
                                                    .clicked()
                                                {
                                                    swap_pair = Some((idx - 1, idx));
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(3.0);
                        }
                    });

                    if let Some((a, b)) = swap_pair {
                        entries.swap(a, b);
                        app.profile.user_preferences.auto_buff_order =
                            entries.iter().map(|(id, _)| *id).collect();
                        changed = true;
                    }
                }
            });
        });
    });

    if changed {
        app.save_profile();
    }
}

// =========================================================================
// 2. PERFIS (Create / Duplicate / Delete / Switch)
// =========================================================================
pub fn render_profiles(app: &mut EscobarApp, ui: &mut egui::Ui) {
    let p = app.palette;

    card_frame(&p).show(ui, |ui| {
        ui.label(
            RichText::new("Criar ou duplicar perfil")
                .strong()
                .color(p.accent_title),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut app.new_profile_name)
                    .desired_width(240.0)
                    .hint_text("Nome do perfil (ex.: Bio_Cheffenia)"),
            );

            if ui
                .add(
                    egui::Button::new(RichText::new("Criar novo").strong().color(Color32::WHITE))
                        .fill(p.accent)
                        .corner_radius(CornerRadius::same(6)),
                )
                .clicked()
            {
                let name = app.new_profile_name.trim().to_string();
                if name.is_empty() {
                    app.set_banner("Digite um nome para o perfil.".to_string(), true);
                } else if app.profiles.iter().any(|pr| pr.eq_ignore_ascii_case(&name)) {
                    app.set_banner(format!("O perfil '{}' já existe.", name), true);
                } else {
                    let prof = Profile::new(&name);
                    if let Err(e) = prof.save(&app.base_dir) {
                        app.set_banner(e, true);
                    } else {
                        app.profiles = Profile::list_all(&app.base_dir);
                        app.new_profile_name.clear();
                        app.selected_profile_list = Some(name.clone());
                        app.switch_profile(&name);
                    }
                }
            }

            if ui
                .button("Duplicar selecionado")
                .on_hover_text("Cria uma cópia do perfil selecionado na lista abaixo")
                .clicked()
            {
                let src = app
                    .selected_profile_list
                    .clone()
                    .unwrap_or_else(|| app.profile.name.clone());
                let dst = if app.new_profile_name.trim().is_empty() {
                    format!("{}_copy", src)
                } else {
                    app.new_profile_name.trim().to_string()
                };
                match Profile::duplicate(&app.base_dir, &src, &dst) {
                    Ok(_) => {
                        app.profiles = Profile::list_all(&app.base_dir);
                        app.new_profile_name.clear();
                        app.selected_profile_list = Some(dst.clone());
                        app.switch_profile(&dst);
                        app.set_banner(
                            format!("Perfil '{}' duplicado para '{}'.", src, dst),
                            false,
                        );
                    }
                    Err(e) => app.set_banner(e, true),
                }
            }
        });
    });

    ui.add_space(10.0);

    card_frame(&p).show(ui, |ui| {
        ui.label(
            RichText::new("Perfis disponíveis")
                .strong()
                .color(p.accent_title),
        );
        ui.add_space(6.0);

        let mut switch_to: Option<String> = None;
        let mut delete_name: Option<String> = None;
        let mut commit_rename: Option<(String, String)> = None;
        let mut start_rename: Option<String> = None;
        let mut cancel_rename = false;

        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
            for p_name in &app.profiles {
                let is_active = p_name == &app.profile.name;
                let is_selected = app.selected_profile_list.as_deref() == Some(p_name.as_str());
                let is_renaming = app.renaming_profile.as_deref() == Some(p_name.as_str());

                egui::Frame::new()
                    .fill(if is_selected { p.bg_selected } else { p.bg_input })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if is_active { p.accent_bright } else { p.border_subtle },
                    ))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if is_renaming {
                                let edit_resp = ui.add(
                                    egui::TextEdit::singleline(&mut app.rename_profile_buf)
                                        .desired_width(200.0),
                                );
                                if edit_resp.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                                {
                                    commit_rename =
                                        Some((p_name.clone(), app.rename_profile_buf.clone()));
                                }
                                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                                    cancel_rename = true;
                                }

                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button(RichText::new("Cancelar").size(11.0)).clicked() {
                                        cancel_rename = true;
                                    }
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new("Salvar")
                                                    .size(11.0)
                                                    .strong()
                                                    .color(Color32::WHITE),
                                            )
                                            .fill(p.accent)
                                            .corner_radius(CornerRadius::same(5)),
                                        )
                                        .clicked()
                                    {
                                        commit_rename =
                                            Some((p_name.clone(), app.rename_profile_buf.clone()));
                                    }
                                });
                            } else {
                                if ui
                                    .selectable_label(is_selected, RichText::new(p_name).strong())
                                    .clicked()
                                {
                                    app.selected_profile_list = Some(p_name.clone());
                                }
                                if is_active {
                                    ui.label(
                                        RichText::new("(em uso)")
                                            .size(11.0)
                                            .color(p.accent_title),
                                    );
                                }
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if p_name != "Default" {
                                        if ui
                                            .button(
                                                RichText::new("Remover").size(11.0).color(COLOR_OFF),
                                            )
                                            .clicked()
                                        {
                                            delete_name = Some(p_name.clone());
                                        }
                                        if ui.button(RichText::new("Renomear").size(11.0)).clicked()
                                        {
                                            start_rename = Some(p_name.clone());
                                        }
                                    }
                                    if !is_active
                                        && ui.button(RichText::new("Carregar").size(11.0)).clicked()
                                    {
                                        switch_to = Some(p_name.clone());
                                    }
                                });
                            }
                        });
                    });
                ui.add_space(4.0);
            }
        });

        if cancel_rename {
            app.renaming_profile = None;
            app.rename_profile_buf.clear();
        }
        if let Some(target) = start_rename {
            app.renaming_profile = Some(target.clone());
            app.rename_profile_buf = target;
        }
        if let Some((old_name, new_name)) = commit_rename {
            match Profile::rename(&app.base_dir, &old_name, &new_name) {
                Ok(final_name) => {
                    app.renaming_profile = None;
                    app.rename_profile_buf.clear();
                    app.profiles = Profile::list_all(&app.base_dir);
                    if app.profile.name == old_name {
                        app.profile.name = final_name.clone();
                        app.save_ui_preferences();
                        app.engine.sync_profile(&app.profile);
                    }
                    app.selected_profile_list = Some(final_name.clone());
                    app.set_banner(
                        format!("Perfil '{}' renomeado para '{}'.", old_name, final_name),
                        false,
                    );
                }
                Err(e) => app.set_banner(e, true),
            }
        }
        if let Some(name) = switch_to {
            app.renaming_profile = None;
            app.switch_profile(&name);
        }
        if let Some(name) = delete_name {
            if app.renaming_profile.as_deref() == Some(name.as_str()) {
                app.renaming_profile = None;
            }
            if name == app.profile.name {
                app.switch_profile("Default");
            }
            match Profile::delete(&app.base_dir, &name) {
                Ok(()) => {
                    app.profiles = Profile::list_all(&app.base_dir);
                    app.selected_profile_list = Some(app.profile.name.clone());
                    app.set_banner(format!("Perfil '{}' removido.", name), false);
                }
                Err(e) => app.set_banner(e, true),
            }
        }
    });
}

// =========================================================================
// 3. SERVIDORES (supported_servers.json manager)
// =========================================================================
pub fn render_servers(app: &mut EscobarApp, ui: &mut egui::Ui) {
    let p = app.palette;

    ui.label(
        RichText::new(
            "Gerencia os clientes reconhecidos em supported_servers.json (preservados nas atualizações).",
        )
        .size(11.5)
        .color(p.text_muted),
    );
    ui.add_space(4.0);

    card_frame(&p).show(ui, |ui| {
        ui.label(
            RichText::new("Servidores cadastrados")
                .strong()
                .color(p.accent_title),
        );
        ui.add_space(4.0);

        let mut remove_idx: Option<usize> = None;
        egui::Grid::new("servers_table")
            .num_columns(5)
            .spacing([14.0, 6.0])
            .show(ui, |ui| {
                ui.label(RichText::new("Processo").size(11.5).color(p.text_muted));
                ui.label(RichText::new("HP Address").size(11.5).color(p.text_muted));
                ui.label(RichText::new("Name Address").size(11.5).color(p.text_muted));
                ui.label(RichText::new("Map Address").size(11.5).color(p.text_muted));
                ui.label("");
                ui.end_row();

                for (idx, srv) in app.servers.iter().enumerate() {
                    ui.label(RichText::new(&srv.name).strong());
                    ui.monospace(&srv.hp_address);
                    ui.monospace(&srv.name_address);
                    ui.monospace(srv.map_address.as_deref().unwrap_or("—"));
                    if app.servers.len() > 1 {
                        if ui
                            .button(RichText::new("Remover").size(11.0).color(COLOR_OFF))
                            .clicked()
                        {
                            remove_idx = Some(idx);
                        }
                    } else {
                        ui.label("");
                    }
                    ui.end_row();
                }
            });

        if let Some(i) = remove_idx {
            app.servers.remove(i);
            crate::keymacro::set_targets(&app.servers);
            let _ = save_supported_servers(&app.base_dir, &app.servers);
            app.refresh_processes();
        }
    });

    ui.add_space(10.0);

    card_frame(&p).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Adicionar servidor customizado")
                    .strong()
                    .color(p.accent_title),
            );
            if ui.button("Listar janelas abertas").clicked() {
                app.known_window_procs = enumerate_all_windowed_process_names();
            }
        });
        ui.add_space(6.0);

        egui::Grid::new("add_server_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label("Nome do processo (sem .exe):");
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut app.new_server_name)
                            .desired_width(180.0)
                            .hint_text("Ex.: EddaWorld"),
                    );
                    if !app.known_window_procs.is_empty() {
                        egui::ComboBox::from_id_salt("proc_pick_cb")
                            .width(150.0)
                            .selected_text("Escolher processo...")
                            .show_ui(ui, |ui| {
                                for n in &app.known_window_procs {
                                    if ui.selectable_label(false, n).clicked() {
                                        app.new_server_name = n.clone();
                                    }
                                }
                            });
                    }
                });
                ui.end_row();

                ui.label("HP Address (Hex):");
                ui.add(
                    egui::TextEdit::singleline(&mut app.new_server_hp)
                        .desired_width(140.0)
                        .hint_text("015D8668"),
                );
                ui.end_row();

                ui.label("Name Address (Hex):");
                ui.add(
                    egui::TextEdit::singleline(&mut app.new_server_name_addr)
                        .desired_width(140.0)
                        .hint_text("015DB2B8"),
                );
                ui.end_row();

                ui.label("Map Address (Hex, opcional):");
                ui.add(
                    egui::TextEdit::singleline(&mut app.new_server_map_addr)
                        .desired_width(140.0)
                        .hint_text("Opcional"),
                );
                ui.end_row();
            });

        ui.add_space(6.0);
        if ui
            .add(
                egui::Button::new(
                    RichText::new("+ Adicionar servidor")
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(p.accent)
                .corner_radius(CornerRadius::same(6)),
            )
            .clicked()
        {
            let map_opt = if app.new_server_map_addr.trim().is_empty() {
                None
            } else {
                Some(app.new_server_map_addr.trim().to_string())
            };
            if app.new_server_name.trim().is_empty() {
                app.set_banner("Informe o nome do processo.".to_string(), true);
            } else {
                match ClientDto::new(
                    app.new_server_name.trim().to_string(),
                    app.new_server_hp.trim().to_string(),
                    app.new_server_name_addr.trim().to_string(),
                    map_opt,
                ) {
                    Ok(mut dto) => {
                        dto.index = app.servers.len();
                        app.servers.push(dto);
                        crate::keymacro::set_targets(&app.servers);
                        let _ = save_supported_servers(&app.base_dir, &app.servers);
                        app.new_server_name.clear();
                        app.new_server_hp.clear();
                        app.new_server_name_addr.clear();
                        app.new_server_map_addr.clear();
                        app.refresh_processes();
                        app.set_banner("Servidor adicionado com sucesso!".to_string(), false);
                    }
                    Err(e) => app.set_banner(e, true),
                }
            }
        }
    });
}
