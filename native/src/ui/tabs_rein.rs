use crate::buffs::status_id as sid;
use crate::ui::{
    card_frame, compute_key_conflicts, conflict_tooltip_for, key_box, num_u32, EscobarApp,
};
use egui::RichText;

/// Rédea: every option uses the same mount/dismount key.
pub fn render(app: &mut EscobarApp, ui: &mut egui::Ui) {
    let p = app.palette;
    let snap = app.engine.snapshot();
    let conflicts = compute_key_conflicts(&app.profile);
    let mut changed = false;

    ui.heading("Rédea");
    ui.add_space(6.0);

    egui::ScrollArea::vertical().show(ui, |ui| {
        let up = &mut app.profile.user_preferences;
        let r = &mut app.profile.rein;
        let cap = &mut app.capture;
        let title = |ui: &mut egui::Ui, text: &str| {
            ui.label(RichText::new(text).strong().color(p.accent_title));
            ui.add_space(6.0);
        };
        let hint = |ui: &mut egui::Ui, text: &str| {
            ui.label(RichText::new(text).size(11.0).color(p.text_muted));
        };

        card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            title(ui, "Tecla da Rédea");
            ui.horizontal(|ui| {
                ui.label("Montar / desmontar:");
                let c = conflict_tooltip_for(&conflicts, up.get_off_rein_key, "Rédea");
                changed |= key_box(ui, &p, cap, "rein_key", &mut up.get_off_rein_key, 56.0, c.as_deref());
                if snap.connected {
                    let mut state = vec![if snap.has_status(sid::RIDDING) { "montado" } else { "desmontado" }];
                    if snap.open_chat {
                        state.push("chat aberto");
                    }
                    ui.label(RichText::new(format!("Agora: {}", state.join(", "))).color(p.text_muted));
                }
            });
            let uses_key = up.get_off_rein || r.dismount_on_keys || r.dismount_on_wing || r.auto_mount;
            if uses_key && !up.get_off_rein_key.is_valid() {
                ui.colored_label(p.warn_fg, "Defina a tecla da Rédea para as opções abaixo funcionarem.");
            }
            changed |= ui
                .checkbox(&mut up.stop_buffs_rein, "Pausar o autobuff de skills enquanto estiver montado")
                .changed();
        });
        ui.add_space(8.0);

        card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            title(ui, "Desmontar ao atacar");
            changed |= ui
                .checkbox(&mut up.get_off_rein, "Com as teclas do Skill Spammer e do ATK × DEF")
                .changed();
            ui.horizontal(|ui| {
                changed |= ui
                    .checkbox(&mut r.dismount_on_keys, "Também com estas teclas de skill:")
                    .changed();
                for (i, key) in r.dismount_keys.iter_mut().enumerate() {
                    changed |= key_box(ui, &p, cap, &format!("rein_skill_{i}"), key, 56.0, None);
                }
            });
            hint(ui, "Fora do spammer, aperte a skill de novo depois de desmontar.");
        });
        ui.add_space(8.0);

        card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            title(ui, "Asa de Mosca montado");
            changed |= ui
                .checkbox(&mut r.dismount_on_wing, "Desmontar e usar a asa automaticamente")
                .changed();
            ui.horizontal(|ui| {
                ui.label("Asa de Mosca:");
                let c = conflict_tooltip_for(&conflicts, r.fly_wing_key, "Asa de Mosca");
                changed |= key_box(ui, &p, cap, "rein_wing", &mut r.fly_wing_key, 56.0, c.as_deref());
                ui.add_space(8.0);
                ui.label("Asa Ilimitada:");
                let c = conflict_tooltip_for(&conflicts, r.unlimited_wing_key, "Asa Ilimitada");
                changed |= key_box(ui, &p, cap, "rein_uwing", &mut r.unlimited_wing_key, 56.0, c.as_deref());
                ui.add_space(8.0);
                ui.label("Espera:")
                    .on_hover_text("Contada a partir do aperto da Rédea. Aumente se a asa não sair.");
                changed |= num_u32(ui, &mut r.wing_wait_ms, 0..=2000, " ms");
            });
        });
        ui.add_space(8.0);

        card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            title(ui, "Montar sozinho");
            ui.horizontal(|ui| {
                changed |= ui
                    .checkbox(&mut r.auto_mount, "Montar após ficar sem apertar nada por")
                    .changed();
                changed |= num_u32(ui, &mut r.idle_seconds, 1..=600, " s");
            });
            hint(ui, "Só com o jogo em foco e o chat fechado. Após 3 tentativas sem montar, espera você apertar algo.");
        });
        ui.add_space(6.0);
        hint(ui, "Tudo nesta aba funciona com o EscobarTools ligado (ON).");
    });

    if changed {
        app.save_profile();
    }
}
