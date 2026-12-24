use crate::keymacro::{
    self, KeyMacro, MacroStep, Playback, StepAction, Timing, MAX_REPEAT, MAX_STEPS, VK_MBUTTON,
    VK_XBUTTON1, VK_XBUTTON2,
};
use crate::ui::{
    card_frame, compute_key_conflicts, conflict_tooltip_for, key_box, num_u32, EscobarApp,
    COLOR_OFF, COLOR_ON,
};
use egui::{Color32, CornerRadius, RichText};

const MAX_MACROS: usize = 30;

fn combo<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    id: String,
    width: f32,
    value: &mut T,
    options: &[(T, &str)],
) -> bool {
    let before = *value;
    let current = options
        .iter()
        .find(|(v, _)| *v == before)
        .map(|(_, l)| *l)
        .unwrap_or("?");
    egui::ComboBox::from_id_salt(id)
        .width(width)
        .selected_text(RichText::new(current).size(11.5))
        .show_ui(ui, |ui| {
            for (v, label) in options {
                ui.selectable_value(value, *v, *label);
            }
        });
    *value != before
}

/// Macro Livre: key -> delay -> key editor.
pub fn render(app: &mut EscobarApp, ui: &mut egui::Ui) {
    let p = app.palette;
    let conflicts = compute_key_conflicts(&app.profile);
    let mut changed = false;
    let mut remove: Option<usize> = None;
    let mut record_clicked: Option<usize> = None;
    let recording = app.recording_macro;

    ui.horizontal(|ui| {
        let on = keymacro::is_active();
        let label = if on { "MACROS ON" } else { "MACROS OFF" };
        if ui
            .add(
                egui::Button::new(RichText::new(label).strong().color(Color32::WHITE))
                    .fill(if on { COLOR_ON } else { COLOR_OFF })
                    .corner_radius(CornerRadius::same(6)),
            )
            .on_hover_text("Independente do AUTO ON/OFF. Só age com a janela do jogo em foco.")
            .clicked()
        {
            keymacro::set_active(!on);
        }
        ui.label("Tecla ON/OFF:");
        let toggle = &mut app.profile.key_macros.toggle_key;
        let tip = conflict_tooltip_for(&conflicts, *toggle, "Macro Livre ON/OFF");
        changed |= key_box(ui, &p, &mut app.capture, "km_toggle", toggle, 54.0, tip.as_deref());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let full = app.profile.key_macros.macros.len() >= MAX_MACROS;
            let btn = egui::Button::new(
                RichText::new("+ Novo macro").strong().color(Color32::WHITE),
            )
            .fill(p.accent)
            .corner_radius(CornerRadius::same(6));
            if ui.add_enabled(!full, btn).clicked() {
                app.profile.key_macros.macros.push(KeyMacro::default());
                changed = true;
            }
        });
    });
    ui.label(
        RichText::new(
            "Só lê teclas, nunca a memória do jogo. Desligue antes de digitar no chat: o macro não sabe que ele está aberto.",
        )
        .size(11.0)
        .color(p.text_muted),
    );
    if keymacro::hook_failed() {
        ui.colored_label(COLOR_OFF, "O Windows recusou a leitura do teclado. Reinicie o EscobarTools.");
    }
    ui.add_space(6.0);

    egui::ScrollArea::vertical().show(ui, |ui| {
        let cap = &mut app.capture;
        for (i, m) in app.profile.key_macros.macros.iter_mut().enumerate() {
            card_frame(&p).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    changed |= ui.checkbox(&mut m.enabled, "").on_hover_text("Ativar macro").changed();
                    changed |= ui
                        .add(
                            egui::TextEdit::singleline(&mut m.name)
                                .hint_text(format!("Macro {}", i + 1))
                                .desired_width(110.0),
                        )
                        .changed();
                    ui.label("Gatilho:");
                    changed |= combo(
                        ui,
                        format!("km_{i}_src"),
                        92.0,
                        &mut m.trigger_mouse,
                        &[
                            (0, "Tecla"),
                            (VK_MBUTTON, "Mouse meio"),
                            (VK_XBUTTON1, "Mouse 4"),
                            (VK_XBUTTON2, "Mouse 5"),
                        ],
                    );
                    if m.trigger_mouse == 0 {
                        let tip =
                            conflict_tooltip_for(&conflicts, m.trigger, &format!("Macro Livre {}", i + 1));
                        changed |= key_box(
                            ui,
                            &p,
                            cap,
                            &format!("km_{i}_trig"),
                            &mut m.trigger,
                            54.0,
                            tip.as_deref(),
                        );
                    }
                    changed |= combo(
                        ui,
                        format!("km_{i}_play"),
                        130.0,
                        &mut m.playback,
                        &[
                            (Playback::Once, "Tocar uma vez"),
                            (Playback::Repeat, "Tocar N vezes"),
                            (Playback::WhileHeld, "Enquanto segurar"),
                        ],
                    );
                    if m.playback == Playback::Repeat {
                        changed |= num_u32(ui, &mut m.repeat, 1..=MAX_REPEAT, "x");
                    }
                    ui.label("Tempo:");
                    changed |= combo(
                        ui,
                        format!("km_{i}_time"),
                        104.0,
                        &mut m.timing,
                        &[(Timing::Exact, "Exato"), (Timing::Ahk, "AHK (Sleep)")],
                    );
                    changed |= ui
                        .checkbox(&mut m.block_trigger, "Bloquear tecla original")
                        .on_hover_text("O jogo não recebe o gatilho, só os passos do macro")
                        .changed();
                });

                ui.add_space(6.0);
                changed |= render_steps(ui, &p, cap, i, &mut m.steps);
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(m.steps.len() < MAX_STEPS, egui::Button::new("+ Passo"))
                        .clicked()
                    {
                        m.steps.push(MacroStep::default());
                        changed = true;
                    }
                    let is_rec = recording == Some(i);
                    let text = if is_rec { "Parar gravação" } else { "Gravar" };
                    let btn = egui::Button::new(RichText::new(text).color(if is_rec {
                        Color32::WHITE
                    } else {
                        p.text_primary
                    }))
                    .fill(if is_rec { COLOR_OFF } else { p.bg_input });
                    if ui
                        .add_enabled(is_rec || recording.is_none(), btn)
                        .on_hover_text("Grava suas teclas com os tempos reais e substitui os passos")
                        .clicked()
                    {
                        record_clicked = Some(i);
                    }
                    if is_rec {
                        ui.label(
                            RichText::new("Gravando… digite a sequência")
                                .size(11.0)
                                .color(COLOR_OFF),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_enabled(recording.is_none(), egui::Button::new("Excluir macro"))
                            .clicked()
                        {
                            remove = Some(i);
                        }
                    });
                });
            });
            ui.add_space(6.0);
        }
    });

    if let Some(i) = remove {
        app.profile.key_macros.macros.remove(i);
        app.capture.stop();
        changed = true;
    }
    if changed {
        app.save_profile();
    }
    if let Some(i) = record_clicked {
        if app.recording_macro.is_some() {
            app.stop_macro_recording();
        } else {
            app.capture.stop();
            keymacro::start_recording();
            app.recording_macro = Some(i);
        }
    }
}

fn render_steps(
    ui: &mut egui::Ui,
    p: &crate::ui::ThemePalette,
    cap: &mut crate::ui::KeyCaptureState,
    macro_idx: usize,
    steps: &mut Vec<MacroStep>,
) -> bool {
    let mut changed = false;
    let mut remove: Option<usize> = None;
    let count = steps.len();

    egui::ScrollArea::horizontal()
        .id_salt(format!("km_{macro_idx}_steps"))
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                for (j, s) in steps.iter_mut().enumerate() {
                    ui.vertical(|ui| {
                        ui.set_width(78.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{}", j + 1)).size(10.0).color(p.text_muted),
                            );
                            if ui
                                .small_button("x")
                                .on_hover_text("Remover passo")
                                .clicked()
                            {
                                remove = Some(j);
                            }
                        });
                        changed |= key_box(
                            ui,
                            p,
                            cap,
                            &format!("km_{macro_idx}_{j}"),
                            &mut s.key,
                            74.0,
                            None,
                        );
                        changed |= combo(
                            ui,
                            format!("km_{macro_idx}_{j}_act"),
                            74.0,
                            &mut s.action,
                            &[
                                (StepAction::Tap, "Tocar"),
                                (StepAction::Down, "Apertar"),
                                (StepAction::Up, "Soltar"),
                            ],
                        );
                        if s.action == StepAction::Tap || s.click {
                            ui.label(RichText::new("Segurar").size(10.0).color(p.text_muted));
                            ui.scope(|ui| {
                                changed |= num_u32(ui, &mut s.hold_ms, 0..=5000, " ms");
                            })
                            .response
                            .on_hover_text(
                                "Com clique, use 17 ms ou mais: abaixo de um quadro o jogo pode ignorar",
                            );
                        }
                        ui.label(RichText::new("Delay").size(10.0).color(p.text_muted));
                        changed |= num_u32(ui, &mut s.delay_ms, 0..=5000, " ms");
                        changed |= ui.checkbox(&mut s.click, "Click").changed();
                    });
                    if j + 1 < count {
                        ui.vertical(|ui| {
                            ui.add_space(22.0);
                            ui.label(RichText::new("→").strong().color(p.accent_title));
                        });
                    }
                }
            });
        });

    if let Some(j) = remove {
        steps.remove(j);
        cap.stop();
        changed = true;
    }
    changed
}
