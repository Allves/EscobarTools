use crate::keymacro::{
    self, KeyMacro, MacroStep, Playback, StepAction, Timing, MAX_REPEAT, MAX_STEPS, VK_MBUTTON,
    VK_XBUTTON1, VK_XBUTTON2,
};
use crate::ui::{
    card_frame, chevron_button, compute_key_conflicts, conflict_tooltip_for, key_box, num_u32,
    status_pill, ConflictMap, EscobarApp, KeyCaptureState, ThemePalette, COLOR_OFF, COLOR_ON,
};
use egui::{Align, Color32, CornerRadius, Layout, RichText, Sense, Stroke, Vec2};

const MAX_MACROS: usize = 30;
/// Steps drawn in the one-line preview before it is cut with "+N".
const PREVIEW_STEPS: usize = 5;
/// Longer sequences (usually recorded) scroll inside the card.
const STEPS_MAX_HEIGHT: f32 = 270.0;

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

/// Side-by-side options, all visible at once: (value, label, tooltip).
fn segmented<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    value: &mut T,
    options: &[(T, &str, &str)],
) -> bool {
    let before = *value;
    egui::Frame::new()
        .fill(p.bg_input)
        .stroke(Stroke::new(1.0_f32, p.border_subtle))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::same(2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (v, label, tip) in options {
                    let on = *value == *v;
                    let color = if on { Color32::WHITE } else { p.text_muted };
                    let btn = egui::Button::new(RichText::new(*label).size(11.5).color(color))
                        .fill(if on { p.accent } else { Color32::TRANSPARENT })
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(5));
                    if ui.add(btn).on_hover_text(*tip).clicked() {
                        *value = *v;
                    }
                }
            });
        });
    *value != before
}

fn muted(ui: &mut egui::Ui, p: &ThemePalette, text: impl Into<String>) {
    ui.label(RichText::new(text).size(11.0).color(p.text_muted));
}

/// Same as `muted`, but moves to the next line whole instead of splitting "50 ms".
fn unbroken(ui: &mut egui::Ui, p: &ThemePalette, text: String) {
    let text = RichText::new(text.replace(' ', "\u{a0}")).size(11.0).color(p.text_muted);
    ui.add(egui::Label::new(text).extend());
}

/// Numbered circle used by the guide and by the sections of a macro.
fn number_badge(ui: &mut egui::Ui, p: &ThemePalette, n: usize) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 9.0, p.accent);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        n,
        egui::FontId::proportional(11.0),
        Color32::WHITE,
    );
}

fn section_title(ui: &mut egui::Ui, p: &ThemePalette, n: usize, title: &str, hint: &str) {
    number_badge(ui, p, n);
    ui.label(RichText::new(title).strong().color(p.text_primary));
    muted(ui, p, hint);
}

/// Read-only key drawing. A button, so it wraps as one piece in `horizontal_wrapped`.
fn keycap(ui: &mut egui::Ui, p: &ThemePalette, text: &str, trigger: bool) {
    let (fill, color) = if trigger {
        (p.accent, Color32::WHITE)
    } else {
        (p.key_bound_fill, p.text_primary)
    };
    ui.add(
        egui::Button::new(RichText::new(text).size(11.0).strong().color(color))
            .fill(fill)
            .stroke(Stroke::new(1.0_f32, p.accent))
            .corner_radius(CornerRadius::same(4))
            .min_size(Vec2::new(24.0, 20.0))
            .sense(Sense::hover()),
    );
}

fn trigger_label(m: &KeyMacro) -> Option<String> {
    match m.trigger_mouse {
        0 if m.trigger.to_vk() == 0 => None,
        0 => Some(m.trigger.short_label()),
        VK_MBUTTON => Some("Mouse meio".to_string()),
        VK_XBUTTON1 => Some("Mouse 4".to_string()),
        VK_XBUTTON2 => Some("Mouse 5".to_string()),
        _ => Some("Mouse".to_string()),
    }
}

/// `None` when the step only waits.
fn step_label(s: &MacroStep) -> Option<String> {
    let key = (s.key.to_vk() != 0).then(|| match s.action {
        StepAction::Tap => s.key.short_label(),
        StepAction::Down => format!("{} ↓", s.key.short_label()),
        StepAction::Up => format!("{} ↑", s.key.short_label()),
    });
    match (key, s.click) {
        (Some(k), true) => Some(format!("{k} + clique")),
        (None, true) => Some("Clique".to_string()),
        (k, false) => k,
    }
}

/// Configured duration of one pass, following the same waits as `keymacro::play`.
fn cycle_ms(steps: &[MacroStep]) -> u32 {
    steps.iter().fold(0u32, |total, s| {
        let tap = s.key.to_vk() != 0 && s.action == StepAction::Tap;
        let holds = u32::from(tap) + u32::from(s.click);
        total
            .saturating_add(s.hold_ms.saturating_mul(holds))
            .saturating_add(s.delay_ms)
    })
}

/// What still has to be filled in before the macro does anything.
fn missing(m: &KeyMacro) -> Option<&'static str> {
    if trigger_label(m).is_none() {
        Some("Falta escolher a tecla que dispara")
    } else if m.steps.iter().all(|s| step_label(s).is_none()) {
        Some("Falta colocar uma tecla na sequência")
    } else {
        None
    }
}

/// "F1 → Q 50 ms W · Uma vez": the whole macro at a glance.
fn preview(ui: &mut egui::Ui, p: &ThemePalette, m: &KeyMacro) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        if let Some(text) = missing(m) {
            ui.label(RichText::new(text).size(11.5).color(p.warn_fg));
            return;
        }
        keycap(ui, p, &trigger_label(m).unwrap_or_default(), true);
        ui.label(RichText::new("→").strong().color(p.accent_title));
        let shown = m.steps.len().min(PREVIEW_STEPS);
        for (j, s) in m.steps[..shown].iter().enumerate() {
            let label = step_label(s);
            if let Some(text) = &label {
                keycap(ui, p, text, false);
            }
            if s.delay_ms > 0 && (j + 1 < m.steps.len() || label.is_none()) {
                unbroken(ui, p, format!("{} ms", s.delay_ms));
            }
        }
        if m.steps.len() > shown {
            unbroken(ui, p, format!("+{} passos", m.steps.len() - shown));
        }
        let mode = match m.playback {
            Playback::Once => "uma vez".to_string(),
            Playback::Repeat => format!("{} vezes", m.repeat),
            Playback::WhileHeld => "enquanto segurar".to_string(),
        };
        unbroken(ui, p, format!("·  {mode}"));
    });
}

fn render_guide(ui: &mut egui::Ui, p: &ThemePalette) {
    const GUIDE: [(&str, &str); 3] = [
        (
            "Escolha o disparo",
            "A tecla ou botão do mouse que você vai apertar no jogo.",
        ),
        (
            "Monte a sequência",
            "As teclas que o macro aperta, na ordem. Use Gravar para copiar o seu ritmo.",
        ),
        (
            "Ligue e use",
            "Clique em MACROS OFF para ligar e aperte o disparo com o jogo aberto na frente.",
        ),
    ];
    ui.columns(3, |cols| {
        for (i, (ui, (title, text))) in cols.iter_mut().zip(GUIDE).enumerate() {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(78.0);
                ui.horizontal(|ui| {
                    number_badge(ui, p, i + 1);
                    ui.label(RichText::new(title).strong().color(p.text_primary));
                });
                ui.add_space(2.0);
                // `columns` justifies its text; undo that for the paragraph.
                ui.with_layout(Layout::top_down(Align::Min), |ui| muted(ui, p, text));
            });
        }
    });
}

fn new_macro_button(ui: &mut egui::Ui, p: &ThemePalette, enabled: bool, text: &str) -> bool {
    let btn = egui::Button::new(RichText::new(text).strong().color(Color32::WHITE))
        .fill(p.accent)
        .corner_radius(CornerRadius::same(6));
    ui.add_enabled(enabled, btn).clicked()
}

/// Macro Livre: trigger -> sequence of keys and waits.
pub fn render(app: &mut EscobarApp, ui: &mut egui::Ui) {
    let p = app.palette;
    let conflicts = compute_key_conflicts(&app.profile);
    let recording = app.recording_macro;
    let count = app.profile.key_macros.macros.len();
    let guide_id = egui::Id::new("km_guide_open");
    let mut guide_open = ui.data(|d| d.get_temp::<bool>(guide_id)).unwrap_or(false);
    let mut changed = false;
    let mut create = false;
    let mut remove: Option<usize> = None;
    let mut record_clicked: Option<usize> = None;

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
        ui.label("Tecla para ligar/desligar:");
        let toggle = &mut app.profile.key_macros.toggle_key;
        let tip = conflict_tooltip_for(&conflicts, *toggle, "Macro Livre ON/OFF");
        changed |= key_box(ui, &p, &mut app.capture, "km_toggle", toggle, 54.0, tip.as_deref());
        if count > 0 {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                create |= new_macro_button(ui, &p, count < MAX_MACROS, "+ Novo macro");
                if ui.selectable_label(guide_open, "Como usar").clicked() {
                    guide_open = !guide_open;
                    ui.data_mut(|d| d.insert_temp(guide_id, guide_open));
                }
            });
        }
    });
    ui.add_space(2.0);
    muted(
        ui,
        &p,
        "Desligue antes de digitar no chat: o macro só lê teclas, nunca a memória do jogo, e não sabe que o chat está aberto.",
    );
    if keymacro::hook_failed() {
        ui.colored_label(COLOR_OFF, "O Windows recusou a leitura do teclado. Reinicie o EscobarTools.");
    }
    ui.add_space(8.0);

    egui::ScrollArea::vertical().show(ui, |ui| {
        if guide_open || count == 0 {
            render_guide(ui, &p);
            ui.add_space(8.0);
        }
        if count == 0 {
            ui.add_space(16.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Você ainda não tem macros").size(15.0).strong());
                muted(ui, &p, "Exemplo: apertar F1 e o macro toca Q, espera 50 ms e toca W.");
                ui.add_space(6.0);
                create |= new_macro_button(ui, &p, true, "+ Criar meu primeiro macro");
            });
        }

        for (i, m) in app.profile.key_macros.macros.iter_mut().enumerate() {
            let is_rec = recording == Some(i);
            // The recording card stays open so its stop button is always reachable.
            let open = is_rec || app.expanded_keymacro == Some(i);
            card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let mut toggle_open = false;
                ui.horizontal(|ui| {
                    let tip = if open { "Fechar" } else { "Editar" };
                    toggle_open |= chevron_button(ui, &p, open, tip);
                    changed |= ui
                        .checkbox(&mut m.enabled, "")
                        .on_hover_text("Usar este macro")
                        .changed();
                    let fallback = format!("Macro {}", i + 1);
                    if open {
                        changed |= ui
                            .add(
                                egui::TextEdit::singleline(&mut m.name)
                                    .hint_text(format!("{fallback} (dê um nome)"))
                                    .desired_width(200.0),
                            )
                            .changed();
                    } else {
                        let name = if m.name.trim().is_empty() { &fallback } else { &m.name };
                        let color = if m.enabled { p.text_primary } else { p.text_muted };
                        toggle_open |= ui
                            .add(
                                egui::Label::new(RichText::new(name).strong().color(color))
                                    .truncate()
                                    .sense(Sense::click()),
                            )
                            .on_hover_text("Editar")
                            .clicked();
                    }
                    if !m.enabled {
                        status_pill(ui, "DESATIVADO", p.bg_input, p.border_subtle, p.text_muted);
                    }
                    if open {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add_enabled(recording.is_none(), egui::Button::new("Excluir macro"))
                                .clicked()
                            {
                                remove = Some(i);
                            }
                        });
                    }
                });
                if toggle_open && !is_rec {
                    app.expanded_keymacro = if open { None } else { Some(i) };
                    app.capture.stop();
                }
                ui.add_space(2.0);
                preview(ui, &p, m);

                if open {
                    changed |= render_editor(
                        ui,
                        &p,
                        &mut app.capture,
                        &conflicts,
                        i,
                        m,
                        recording,
                        &mut record_clicked,
                    );
                }
            });
            ui.add_space(6.0);
        }
    });

    if let Some(i) = remove {
        app.profile.key_macros.macros.remove(i);
        app.expanded_keymacro = None;
        app.capture.stop();
        changed = true;
    }
    if create {
        app.profile.key_macros.macros.push(KeyMacro::default());
        app.expanded_keymacro = Some(app.profile.key_macros.macros.len() - 1);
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

#[allow(clippy::too_many_arguments)]
fn render_editor(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    cap: &mut KeyCaptureState,
    conflicts: &ConflictMap,
    i: usize,
    m: &mut KeyMacro,
    recording: Option<usize>,
    record_clicked: &mut Option<usize>,
) -> bool {
    let mut changed = false;

    ui.separator();
    ui.horizontal(|ui| section_title(ui, p, 1, "Disparo", "o que você aperta no jogo"));
    ui.indent(("km_s1", i), |ui| {
        ui.horizontal(|ui| {
            ui.label("Quando eu apertar");
            changed |= combo(
                ui,
                format!("km_{i}_src"),
                110.0,
                &mut m.trigger_mouse,
                &[
                    (0, "Tecla"),
                    (VK_MBUTTON, "Mouse meio"),
                    (VK_XBUTTON1, "Mouse 4"),
                    (VK_XBUTTON2, "Mouse 5"),
                ],
            );
            if m.trigger_mouse == 0 {
                let own = format!("Macro Livre {}", i + 1);
                let tip = conflict_tooltip_for(conflicts, m.trigger, &own);
                let id = format!("km_{i}_trig");
                changed |= key_box(ui, p, cap, &id, &mut m.trigger, 64.0, tip.as_deref());
            }
            ui.add_space(8.0);
            changed |= ui
                .checkbox(&mut m.block_trigger, "Esconder do jogo")
                .on_hover_text(
                    "Marcado: o jogo não recebe o disparo, só os passos do macro.\nDesmarcado: o jogo recebe os dois.",
                )
                .changed();
        });
    });

    ui.separator();
    let is_rec = recording == Some(i);
    ui.horizontal(|ui| {
        section_title(ui, p, 2, "Sequência", "o que o macro aperta, de cima para baixo");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (text, fill, color) = if is_rec {
                ("Parar gravação", COLOR_OFF, Color32::WHITE)
            } else {
                ("Gravar", p.bg_input, p.text_primary)
            };
            let btn = egui::Button::new(RichText::new(text).color(color)).fill(fill);
            if ui
                .add_enabled(is_rec || recording.is_none(), btn)
                .on_hover_text("Grava suas teclas com os tempos reais e substitui os passos")
                .clicked()
            {
                *record_clicked = Some(i);
            }
        });
    });
    ui.indent(("km_s2", i), |ui| {
        if is_rec {
            ui.colored_label(
                COLOR_OFF,
                "Gravando… digite a sequência no seu ritmo e clique em Parar gravação.",
            );
            return;
        }
        let scroll_id = egui::Id::new(("km_scroll_end", i));
        changed |= render_steps(ui, p, cap, i, &mut m.steps, scroll_id);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(m.steps.len() < MAX_STEPS, egui::Button::new("+ Adicionar passo"))
                .clicked()
            {
                m.steps.push(MacroStep::default());
                ui.data_mut(|d| d.insert_temp(scroll_id, true));
                changed = true;
            }
            muted(ui, p, format!("Duração de uma passada: cerca de {} ms", cycle_ms(&m.steps)));
        });
    });

    ui.separator();
    ui.horizontal(|ui| section_title(ui, p, 3, "Repetição", "quantas vezes a sequência toca"));
    ui.indent(("km_s3", i), |ui| {
        ui.horizontal(|ui| {
            changed |= segmented(
                ui,
                p,
                &mut m.playback,
                &[
                    (Playback::Once, "Uma vez", "Cada aperto toca a sequência uma vez"),
                    (Playback::Repeat, "N vezes", "Cada aperto toca a sequência N vezes"),
                    (
                        Playback::WhileHeld,
                        "Enquanto segurar",
                        "Repete até você soltar o disparo",
                    ),
                ],
            );
            if m.playback == Playback::Repeat {
                changed |= num_u32(ui, &mut m.repeat, 1..=MAX_REPEAT, " vezes");
            }
            ui.add_space(12.0);
            ui.label("Tempo:");
            changed |= segmented(
                ui,
                p,
                &mut m.timing,
                &[
                    (Timing::Exact, "Exato", "Respeita cada milissegundo configurado"),
                    (
                        Timing::Ahk,
                        "AHK (Sleep)",
                        "Mesmo ritmo do Sleep de um script AHK, em saltos de cerca de 15,6 ms",
                    ),
                ],
            );
        });
    });
    changed
}

fn render_steps(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    cap: &mut KeyCaptureState,
    macro_idx: usize,
    steps: &mut Vec<MacroStep>,
    scroll_id: egui::Id,
) -> bool {
    if steps.is_empty() {
        muted(ui, p, "Nenhum passo ainda. Adicione um ou use Gravar.");
        return false;
    }
    let mut changed = false;
    let mut remove: Option<usize> = None;
    let count = steps.len();
    let scroll_to_end = ui
        .data_mut(|d| d.remove_temp::<bool>(scroll_id))
        .unwrap_or(false);

    egui::ScrollArea::vertical()
        .id_salt(format!("km_{macro_idx}_steps"))
        .max_height(STEPS_MAX_HEIGHT)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            egui::Grid::new(format!("km_{macro_idx}_grid"))
                .num_columns(7)
                .min_col_width(18.0)
                .spacing(Vec2::new(14.0, 6.0))
                .show(ui, |ui| {
                    for title in ["", "Tecla", "Ação", "Segura por", "Clique", "Depois espera", ""] {
                        muted(ui, p, title);
                    }
                    ui.end_row();

                    for (j, s) in steps.iter_mut().enumerate() {
                        muted(ui, p, format!("{}", j + 1));
                        let id = format!("km_{macro_idx}_{j}");
                        changed |= key_box(ui, p, cap, &id, &mut s.key, 64.0, None);
                        changed |= combo(
                            ui,
                            format!("km_{macro_idx}_{j}_act"),
                            124.0,
                            &mut s.action,
                            &[
                                (StepAction::Tap, "Apertar e soltar"),
                                (StepAction::Down, "Só apertar"),
                                (StepAction::Up, "Só soltar"),
                            ],
                        );
                        if s.action == StepAction::Tap || s.click {
                            ui.scope(|ui| changed |= num_u32(ui, &mut s.hold_ms, 0..=5000, " ms"))
                                .response
                                .on_hover_text(
                                    "Com clique, use 17 ms ou mais: abaixo de um quadro o jogo pode ignorar",
                                );
                        } else {
                            muted(ui, p, "—");
                        }
                        changed |= ui
                            .checkbox(&mut s.click, "")
                            .on_hover_text("Clica com o botão esquerdo do mouse depois da tecla")
                            .changed();
                        changed |= num_u32(ui, &mut s.delay_ms, 0..=5000, " ms");
                        let del = ui.small_button("×").on_hover_text("Remover passo");
                        if del.clicked() {
                            remove = Some(j);
                        }
                        if scroll_to_end && j + 1 == count {
                            del.scroll_to_me(Some(Align::BOTTOM));
                        }
                        ui.end_row();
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::WpfKey;

    #[test]
    fn cycle_time_and_labels_follow_playback() {
        let step = |key: &str, action, click| MacroStep {
            key: WpfKey::from_name(key),
            action,
            hold_ms: 20,
            delay_ms: 50,
            click,
        };
        let steps = [
            step("Q", StepAction::Tap, false),
            step("Q", StepAction::Tap, true),
            step("Q", StepAction::Down, false),
            MacroStep::default(),
        ];
        assert_eq!(cycle_ms(&steps), 70 + 90 + 50 + 50);
        assert_eq!(step_label(&steps[1]).as_deref(), Some("Q + clique"));
        assert_eq!(step_label(&steps[3]), None);
    }

    #[test]
    fn missing_reports_trigger_then_steps() {
        let mut m = KeyMacro::default();
        assert!(missing(&m).unwrap().contains("dispara"));
        m.trigger_mouse = VK_XBUTTON1;
        assert!(missing(&m).unwrap().contains("sequência"));
        m.steps[0].click = true;
        assert_eq!(missing(&m), None);
    }
}
