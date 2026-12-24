use crate::monitor::core::{fold, parse_price, zeny, Alert, Cards, Offer, Price, Quiet, Row, Store};
use crate::monitor::net::Reference;
use crate::monitor::{self, clock, shop_command, IconState, Job, Monitor};
use crate::ui::{card_frame, decode_image_texture, subtab_bar, ThemePalette, COLOR_OFF, COLOR_ON};
use egui::{Color32, CornerRadius, RichText, TextureHandle, Vec2};
use std::collections::HashMap;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const PAGE: usize = 60;
const SEARCH_DELAY: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Price,
    Discount,
    Always,
}

#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Cheapest,
    Priciest,
    Deal,
    Name,
}

struct Form {
    /// None = alerta novo
    id: Option<String>,
    item: Option<(u64, String)>,
    query: String,
    typed_at: Instant,
    mode: Mode,
    price: String,
    discount: u8,
    cards: Cards,
    equipped: bool,
    min_refine: i64,
    min_qty: u64,
    active: bool,
}

impl Form {
    fn new(item: Option<(u64, String)>) -> Self {
        Self {
            id: None,
            item,
            query: String::new(),
            typed_at: Instant::now(),
            mode: Mode::Price,
            price: String::new(),
            discount: 20,
            cards: Cards::Any,
            equipped: false,
            min_refine: 0,
            min_qty: 1,
            active: true,
        }
    }

    fn edit(a: &Alert) -> Self {
        Self {
            id: Some(a.id.clone()),
            mode: match (a.max_price, a.discount) {
                (Some(_), _) => Mode::Price,
                (None, Some(_)) => Mode::Discount,
                _ => Mode::Always,
            },
            price: a.max_price.map(|p| zeny(p).trim_end_matches(" z").to_string()).unwrap_or_default(),
            discount: a.discount.unwrap_or(20),
            cards: a.cards,
            equipped: a.equipped,
            min_refine: a.min_refine,
            min_qty: a.min_qty,
            active: a.active,
            ..Self::new(Some((a.item_id, a.item_name.clone())))
        }
    }

    fn to_alert(&self, is_card: bool) -> Result<Alert, String> {
        let (item_id, item_name) = self.item.clone().ok_or("Escolha um item da lista.")?;
        let max_price = match self.mode {
            Mode::Price => Some(parse_price(&self.price).ok_or("Informe o preço, por exemplo 500k ou 1,5kk.")?),
            _ => None,
        };
        // o desconto compara com a mediana do item comum: sem refino nem carta
        let plain = self.mode == Mode::Discount;
        Ok(Alert {
            id: self.id.clone().unwrap_or_else(|| format!("esc-{}", monitor::now())),
            item_id,
            item_name,
            max_price,
            discount: plain.then_some(self.discount),
            cards: if plain || is_card { Cards::Any } else { self.cards },
            equipped: !plain && is_card && self.equipped,
            min_refine: if plain { 0 } else { self.min_refine },
            min_qty: self.min_qty,
            active: self.active,
        })
    }
}

pub struct MonitorUi {
    subtab: usize,
    form: Option<Form>,
    confirm_delete: Option<String>,
    pausing: bool,
    pause_amount: i64,
    pause_unit: i64,
    query: String,
    with_cards: bool,
    sort: Sort,
    shown: usize,
    message: Option<(String, bool, Instant)>,
    import: Arc<Job<(), String>>,
    import_seen: bool,
    icons: HashMap<u64, Option<TextureHandle>>,
}

impl Default for MonitorUi {
    fn default() -> Self {
        Self {
            subtab: 0,
            form: None,
            confirm_delete: None,
            pausing: false,
            pause_amount: 1,
            pause_unit: 60,
            query: String::new(),
            with_cards: true,
            sort: Sort::Cheapest,
            shown: PAGE,
            message: None,
            import: Arc::new(Job::new()),
            import_seen: true,
            icons: HashMap::new(),
        }
    }
}

impl MonitorUi {
    fn tell(&mut self, text: impl Into<String>, is_error: bool) {
        self.message = Some((text.into(), is_error, Instant::now()));
    }

    fn report(&mut self, r: Result<(), String>) -> bool {
        match r {
            Ok(()) => true,
            Err(e) => {
                self.tell(e, true);
                false
            }
        }
    }

    fn icon(&mut self, ui: &mut egui::Ui, m: &Monitor, id: u64) {
        let size = Vec2::splat(24.0);
        if !self.icons.contains_key(&id) {
            match m.icon(id) {
                IconState::Loading => {}
                IconState::Missing => {
                    self.icons.insert(id, None);
                }
                IconState::Ready(b) => {
                    let tex = decode_image_texture(ui.ctx(), &format!("item_{id}"), &b);
                    self.icons.insert(id, tex);
                }
            }
        }
        match self.icons.get(&id) {
            Some(Some(t)) => {
                ui.add(egui::Image::new((t.id(), t.size_vec2())).fit_to_exact_size(size).maintain_aspect_ratio(true));
            }
            _ => {
                ui.allocate_exact_size(size, egui::Sense::hover());
            }
        }
    }

    /// Preço, vendedor e o botão que copia o comando da loja.
    #[allow(clippy::too_many_arguments)]
    fn offer(&mut self, ui: &mut egui::Ui, p: &ThemePalette, prefix: &str, price: u64, qty: u64, seller: &str, vs: Option<i64>, shop: u64) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(zeny(price)).strong().color(p.text_primary));
            let seller = if seller.is_empty() { "vendedor desconhecido" } else { seller };
            muted(ui, p, format!("{prefix}{qty} un. com {seller}"));
            if let Some(d) = vs {
                let (text, color) = match d {
                    -4..=4 => ("na média do mercado".to_string(), p.text_muted),
                    d if d < 0 => (format!("{}% abaixo do mercado", -d), COLOR_ON),
                    d => (format!("{d}% acima do mercado"), p.text_muted),
                };
                ui.label(RichText::new(text).size(11.5).color(color));
            }
            let command = shop_command(shop);
            if ui.small_button(&command).on_hover_text("Copiar o comando que abre a loja no jogo").clicked() {
                ui.ctx().copy_text(command.clone());
                self.tell(format!("{command} copiado. Cole no chat do jogo."), false);
            }
        });
    }

    fn found_offer(&mut self, ui: &mut egui::Ui, p: &ThemePalette, o: &Offer) {
        let refine = if o.refine > 0 { format!("+{} ", o.refine) } else { String::new() };
        let prefix = if o.card.is_some() {
            format!("{refine}{}, ", o.item_name)
        } else if o.refine > 0 {
            format!("+{}, ", o.refine)
        } else {
            String::new()
        };
        self.offer(ui, p, &prefix, o.price, o.qty, &o.seller, o.vs_market, o.shop_id);
    }
}

fn muted(ui: &mut egui::Ui, p: &ThemePalette, text: impl Into<String>) {
    ui.label(RichText::new(text).size(11.5).color(p.text_muted));
}

fn primary(ui: &mut egui::Ui, p: &ThemePalette, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).strong().color(Color32::WHITE))
            .fill(p.accent)
            .corner_radius(CornerRadius::same(6)),
    )
}

/// Preço que um alerta de desconto usa hoje.
fn discount_target(price: Option<Price>, discount: u8) -> Option<u64> {
    price.and_then(|x| x.target(discount))
}

fn rule_text(a: &Alert, s: &Store) -> String {
    let mut parts = vec![match (a.discount, a.max_price) {
        (Some(d), _) => {
            let today = discount_target(s.prices.get(&a.item_id).copied(), d)
                .map_or("ainda sem preço de mercado confiável".into(), |t| format!("hoje, até {}", zeny(t)));
            format!("{d}% abaixo do mercado ({today})")
        }
        (None, Some(p)) => format!("Até {}", zeny(p)),
        _ => "Avisar sempre".into(),
    }];
    if a.equipped {
        parts.push("solta ou equipada".into());
    }
    match a.cards {
        Cards::Any => {}
        Cards::WithCard => parts.push("com carta".into()),
        Cards::FreeSlot => parts.push("com slot livre".into()),
    }
    if a.min_refine > 0 {
        parts.push(format!("+{} ou mais", a.min_refine));
    }
    if a.min_qty > 1 {
        parts.push(format!("{} unidades ou mais", a.min_qty));
    }
    parts.join(", ")
}

fn ago(sec: u64) -> String {
    match sec {
        0..=3599 => format!("há {} min", (sec / 60).max(1)),
        3600..=86_399 => format!("há {} h", sec / 3600),
        86_400..=172_799 => "ontem".into(),
        _ => format!("há {} dias", sec / 86_400),
    }
}

fn plural(n: u64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

pub fn render(ui: &mut egui::Ui, p: &ThemePalette, m: &Arc<Monitor>, st: &mut MonitorUi) {
    if !st.import_seen {
        if let Some(Some(r)) = st.import.get(&()) {
            st.import_seen = true;
            match r {
                Ok(text) if text.is_empty() => {}
                Ok(text) => st.tell(text, false),
                Err(e) => st.tell(e, true),
            }
        }
    }

    subtab_bar(ui, p, &mut st.subtab, &["Alertas", "Buscar", "Avisos", "Opções"]);
    ui.add_space(8.0);
    if let Some((text, is_error, at)) = &st.message {
        if at.elapsed() < Duration::from_secs(6) {
            ui.colored_label(if *is_error { COLOR_OFF } else { p.accent_title }, text);
            ui.add_space(4.0);
        }
    }

    let s = m.store();
    match st.subtab {
        0 => alerts(ui, p, m, &s, st),
        1 => market(ui, p, m, &s, st),
        2 => history(ui, p, &s, st),
        _ => options(ui, p, m, &s, st),
    }
}

// =========================================================================
// Alertas
// =========================================================================
fn status(ui: &mut egui::Ui, p: &ThemePalette, m: &Arc<Monitor>, s: &Store, st: &mut MonitorUi) {
    card_frame(p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        if s.paused(monitor::now()) {
            ui.horizontal(|ui| {
                let until = match s.paused_until {
                    Some(t) if t > 0 => format!("até {}", clock(t, true)),
                    _ => "até você retomar".into(),
                };
                ui.colored_label(p.warn_fg, format!("Monitor pausado {until}."));
                if primary(ui, p, "Retomar").clicked() {
                    let r = m.resume();
                    st.report(r);
                }
            });
            return;
        }
        let active = s.alerts.iter().any(|a| a.active);
        ui.horizontal(|ui| {
            let text = if m.is_checking() {
                "Verificando o mercado...".to_string()
            } else if !active {
                "Nenhum alerta ativo. O mercado não está sendo consultado.".into()
            } else {
                let last = s.last_success.map_or("Ainda não verificado".into(), |t| format!("Última verificação às {}", clock(t, false)));
                m.next_check().map_or(last.clone(), |t| format!("{last}, próxima às {}", clock(t, false)))
            };
            ui.label(RichText::new(text).color(p.text_primary));
            if active {
                if ui.add_enabled(!m.is_checking(), egui::Button::new("Verificar agora")).clicked() {
                    let r = m.check_now();
                    st.report(r);
                }
                if ui.button("Pausar").clicked() {
                    st.pausing = !st.pausing;
                }
            }
        });
        if st.pausing && active {
            ui.horizontal(|ui| {
                ui.label("Por");
                ui.add(egui::DragValue::new(&mut st.pause_amount).range(1..=999));
                for (unit, label) in [(1, "min"), (60, "h"), (1440, "dias")] {
                    ui.radio_value(&mut st.pause_unit, unit, label);
                }
                let timed = primary(ui, p, "Pausar").clicked();
                let open = ui.button("Até eu retomar").clicked();
                if timed || open {
                    st.pausing = false;
                    let r = m.pause(timed.then_some(st.pause_amount * st.pause_unit));
                    st.report(r);
                }
            });
        }
        if let Some(e) = &s.last_error {
            ui.colored_label(COLOR_OFF, e);
        }
        if m.migrated > 0 {
            ui.colored_label(
                p.warn_fg,
                format!(
                    "{} do Monitor Edda. Feche o app antigo para não receber avisos em dobro.",
                    plural(m.migrated as u64, "alerta trazido", "alertas trazidos")
                ),
            );
        }
    });
}

fn alerts(ui: &mut egui::Ui, p: &ThemePalette, m: &Arc<Monitor>, s: &Store, st: &mut MonitorUi) {
    status(ui, p, m, s, st);
    ui.add_space(8.0);
    let creating = st.form.as_ref().is_some_and(|f| f.id.is_none());
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        if creating {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                form(ui, p, m, s, st);
            });
        } else if primary(ui, p, "Novo alerta").clicked() {
            st.form = Some(Form::new(None));
        }
        ui.add_space(8.0);
        if s.alerts.is_empty() && !creating {
            muted(ui, p, "Crie um alerta para ser avisado quando um item aparecer à venda pelo preço que você quer.");
        }
        for a in &s.alerts {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                alert_card(ui, p, m, s, st, a);
            });
            ui.add_space(6.0);
        }
    });
}

fn alert_card(ui: &mut egui::Ui, p: &ThemePalette, m: &Arc<Monitor>, s: &Store, st: &mut MonitorUi, a: &Alert) {
    let editing = st.form.as_ref().is_some_and(|f| f.id.as_deref() == Some(&a.id));
    ui.horizontal(|ui| {
        st.icon(ui, m, a.item_id);
        ui.label(RichText::new(&a.item_name).strong().color(if a.active { p.accent_title } else { p.text_muted }));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let confirming = st.confirm_delete.as_deref() == Some(&a.id);
            let label = if confirming { "Confirmar exclusão" } else { "Excluir" };
            if ui.button(RichText::new(label).color(COLOR_OFF)).clicked() {
                if confirming {
                    st.confirm_delete = None;
                    let r = m.delete_alert(&a.id);
                    st.report(r);
                } else {
                    st.confirm_delete = Some(a.id.clone());
                }
            }
            if confirming && ui.button("Cancelar").clicked() {
                st.confirm_delete = None;
            }
            if ui.button(if editing { "Fechar" } else { "Editar" }).clicked() {
                st.form = (!editing).then(|| Form::edit(a));
            }
            if ui.button(if a.active { "Pausar" } else { "Retomar" }).clicked() {
                let r = m.save_alert(Alert { active: !a.active, ..a.clone() });
                st.report(r);
            }
        });
    });
    muted(ui, p, format!("{}{}", if a.active { "" } else { "Pausado. " }, rule_text(a, s)));
    if editing {
        ui.separator();
        form(ui, p, m, s, st);
    }
    if a.active && !s.paused(monitor::now()) && s.last_success.is_some() {
        let mut any = false;
        for o in s.current.iter().filter(|o| o.alert_id == a.id) {
            any = true;
            st.found_offer(ui, p, o);
        }
        if !any {
            muted(ui, p, "Nenhuma oferta nessas condições.");
        }
    }
}

fn form(ui: &mut egui::Ui, p: &ThemePalette, m: &Arc<Monitor>, s: &Store, st: &mut MonitorUi) {
    // fora do estado enquanto é desenhado, para o resto da tela continuar acessível
    let Some(mut f) = st.form.take() else { return };
    let mut close = false;

    let Some((id, name)) = f.item.clone() else {
        ui.horizontal(|ui| {
            ui.label("Item:");
            if ui.add(egui::TextEdit::singleline(&mut f.query).desired_width(260.0).hint_text("Digite pelo menos 3 letras")).changed() {
                f.typed_at = Instant::now();
            }
            close = ui.button("Cancelar").clicked();
        });
        pick_item(ui, p, m, st, &mut f);
        if !close {
            st.form = Some(f);
        }
        return;
    };

    if f.id.is_none() {
        ui.horizontal(|ui| {
            st.icon(ui, m, id);
            ui.label(RichText::new(&name).strong().color(p.accent_title));
            if ui.button("Trocar item").clicked() {
                f.item = None;
            }
        });
    }
    let known = match m.reference.get(&id) {
        None => {
            m.start_reference(id);
            None
        }
        Some(None) => {
            muted(ui, p, "Buscando o preço de mercado...");
            None
        }
        Some(Some(Err(e))) => {
            muted(ui, p, e);
            None
        }
        Some(Some(Ok(r))) => {
            reference(ui, p, &r);
            Some(r)
        }
    };
    let is_card = known.as_ref().map_or(f.equipped, |r| r.kind == "carta");
    let price = known.as_ref().map(|r| Price { m30: r.median, n30: r.sales });

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.label("Avisar:");
        ui.radio_value(&mut f.mode, Mode::Price, "até um preço máximo");
        ui.radio_value(&mut f.mode, Mode::Discount, "abaixo do preço de mercado");
        ui.radio_value(&mut f.mode, Mode::Always, "sempre que estiver à venda");
    });
    match f.mode {
        Mode::Price => {
            ui.horizontal_wrapped(|ui| {
                ui.label("Preço máximo por unidade:");
                ui.add(egui::TextEdit::singleline(&mut f.price).desired_width(110.0).hint_text("500k"));
                muted(ui, p, price_hint(&f.price, price));
            });
        }
        Mode::Discount => {
            ui.horizontal_wrapped(|ui| {
                ui.label("Desconto mínimo:");
                ui.add(egui::DragValue::new(&mut f.discount).range(1..=90).suffix("%"));
                let hint = match (price, discount_target(price, f.discount)) {
                    (_, Some(t)) => format!("Hoje, avisa por {} ou menos. O valor acompanha o mercado.", zeny(t)),
                    (Some(_), None) => "Este item vendeu pouco no último mês. O alerta só funciona com duas vendas ou mais.".into(),
                    _ => "O valor acompanha o preço de mercado.".into(),
                };
                muted(ui, p, hint);
            });
            muted(ui, p, "Só compara itens sem refino e sem carta, porque eles mudam o valor.");
        }
        Mode::Always => {}
    }
    if f.mode != Mode::Discount && is_card {
        ui.checkbox(&mut f.equipped, "Incluir equipamentos que já têm esta carta");
    }
    ui.horizontal_wrapped(|ui| {
        if f.mode != Mode::Discount {
            ui.label("Refino mínimo:");
            ui.add(egui::DragValue::new(&mut f.min_refine).range(0..=20).prefix("+"));
            if !is_card {
                ui.label("Cartas:");
                ui.radio_value(&mut f.cards, Cards::Any, "tanto faz");
                ui.radio_value(&mut f.cards, Cards::WithCard, "com carta");
                ui.radio_value(&mut f.cards, Cards::FreeSlot, "slot livre");
            }
        }
        ui.label("Quantidade mínima:");
        ui.add(egui::DragValue::new(&mut f.min_qty).range(1..=30_000));
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if primary(ui, p, "Salvar alerta").clicked() {
            // pausar ou retomar no cartão não pode ser desfeito pelo formulário aberto
            if let Some(a) = s.alerts.iter().find(|a| Some(&a.id) == f.id.as_ref()) {
                f.active = a.active;
            }
            let r = f.to_alert(is_card).and_then(|a| m.save_alert(a));
            close = st.report(r);
        }
        close |= ui.button("Cancelar").clicked();
    });
    if !close {
        st.form = Some(f);
    }
}

fn pick_item(ui: &mut egui::Ui, p: &ThemePalette, m: &Arc<Monitor>, st: &mut MonitorUi, f: &mut Form) {
    let q = f.query.trim().to_string();
    if q.chars().count() < 3 {
        return;
    }
    match m.search.get(&q) {
        None => {
            if f.typed_at.elapsed() >= SEARCH_DELAY {
                m.start_search(q);
            } else {
                ui.ctx().request_repaint_after(SEARCH_DELAY);
            }
        }
        Some(None) => muted(ui, p, "Buscando..."),
        Some(Some(Err(e))) => {
            ui.colored_label(COLOR_OFF, e);
        }
        Some(Some(Ok(found))) if found.rows.is_empty() => muted(ui, p, "Nenhum item com esse nome."),
        Some(Some(Ok(found))) => {
            for r in found.rows.iter().take(12) {
                ui.horizontal(|ui| {
                    st.icon(ui, m, r.id);
                    let slots = if r.slots > 0 { format!(" [{}]", r.slots) } else { String::new() };
                    if ui.button(format!("{}{slots}", r.name)).clicked() {
                        f.item = Some((r.id, r.name.clone()));
                    }
                    muted(ui, p, format!("ID {}", r.id));
                });
            }
            let shown = found.rows.len().min(12) as u64;
            if found.total > shown {
                muted(ui, p, format!("Mostrando {shown} de {}. Digite mais para refinar.", found.total));
            }
        }
    }
}

fn price_hint(text: &str, price: Option<Price>) -> String {
    let Some(v) = parse_price(text) else { return "Aceita 500k, 1,5kk ou o número inteiro".into() };
    let base = format!("Avisa por {} ou menos", zeny(v));
    let Some(median) = discount_target(price, 0).filter(|m| *m > 0) else { return base };
    match ((v as f64 / median as f64 - 1.0) * 100.0).round() as i64 {
        0 => format!("{base}, igual ao preço de mercado"),
        d if d < 0 => format!("{base}, {}% abaixo do preço de mercado", -d),
        d => format!("{base}, {d}% acima do preço de mercado"),
    }
}

fn reference(ui: &mut egui::Ui, p: &ThemePalette, r: &Reference) {
    let market = r.median.map_or("sem vendas".into(), |m| format!("{} em {}", zeny(m.round() as u64), plural(r.sales, "venda", "vendas")));
    let last = r.last_price.map_or("nenhuma".into(), |v| format!("{} {}", zeny(v), r.last_ago.map(ago).unwrap_or_default()));
    let now = r.cheapest.map_or("ninguém vendendo".into(), |v| format!("{} em {}", zeny(v), plural(r.offers, "oferta", "ofertas")));
    ui.horizontal_wrapped(|ui| {
        for (label, value) in [("Mercado, 30 dias:", market), ("Última venda:", last), ("Mais barato agora:", now)] {
            muted(ui, p, label);
            ui.label(RichText::new(value).size(12.0).color(p.text_primary));
            ui.add_space(8.0);
        }
    });
}

// =========================================================================
// Buscar no mercado
// =========================================================================
fn filter_rows<'a>(rows: &'a [Row], query: &str, with_cards: bool, sort: Sort) -> Vec<&'a Row> {
    let q = fold(query);
    let has = |key: &str| q.split(' ').all(|w| key.contains(w));
    let mut out: Vec<&Row> = rows.iter().filter(|r| has(&r.key) || (with_cards && r.cards.iter().any(|c| has(&c.key)))).collect();
    out.sort_by(|a, b| match sort {
        Sort::Cheapest => a.price.cmp(&b.price),
        Sort::Priciest => b.price.cmp(&a.price),
        Sort::Deal => a.vs_market.unwrap_or(i64::MAX).cmp(&b.vs_market.unwrap_or(i64::MAX)).then(a.price.cmp(&b.price)),
        Sort::Name => a.key.cmp(&b.key).then(a.price.cmp(&b.price)),
    });
    out
}

fn market(ui: &mut egui::Ui, p: &ThemePalette, m: &Arc<Monitor>, s: &Store, st: &mut MonitorUi) {
    m.refresh_rows_if_old();
    let before = (st.query.clone(), st.with_cards, st.sort);
    ui.horizontal_wrapped(|ui| {
        ui.add(egui::TextEdit::singleline(&mut st.query).desired_width(220.0).hint_text("Item ou carta"));
        for (sort, label) in [(Sort::Cheapest, "Menor preço"), (Sort::Priciest, "Maior preço"), (Sort::Deal, "Melhor oferta"), (Sort::Name, "Nome")] {
            ui.selectable_value(&mut st.sort, sort, label);
        }
        ui.checkbox(&mut st.with_cards, "Incluir equipamentos com a carta");
    });
    if before != (st.query.clone(), st.with_cards, st.sort) {
        st.shown = PAGE;
    }
    ui.add_space(4.0);

    let Some((at, rows)) = m.rows() else {
        match &s.last_error {
            Some(e) if !m.is_checking() => {
                ui.colored_label(COLOR_OFF, e);
            }
            _ => muted(ui, p, "Lendo o mercado..."),
        }
        return;
    };
    let found = filter_rows(&rows, &st.query, st.with_cards, st.sort);
    muted(ui, p, format!("{}, lidas às {}", plural(found.len() as u64, "oferta", "ofertas"), clock(at, false)));
    if found.is_empty() {
        muted(ui, p, "Ninguém está vendendo isso agora. Você pode criar um alerta em Alertas.");
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for r in found.iter().take(st.shown) {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    st.icon(ui, m, r.item_id);
                    let refine = if r.refine > 0 { format!("+{} ", r.refine) } else { String::new() };
                    let slots = if r.slots > 0 { format!(" [{}]", r.slots) } else { String::new() };
                    ui.label(RichText::new(format!("{refine}{}{slots}", r.name)).strong().color(p.accent_title));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Criar alerta").clicked() {
                            st.form = Some(Form::new(Some((r.item_id, r.name.clone()))));
                            st.subtab = 0;
                        }
                    });
                });
                if !r.cards.is_empty() {
                    let names: Vec<&str> = r.cards.iter().map(|c| c.name.as_str()).collect();
                    ui.add(egui::Label::new(RichText::new(format!("Com {}", names.join(", "))).size(11.5).color(p.text_muted)).wrap());
                }
                st.offer(ui, p, "", r.price, r.qty, &r.seller, r.vs_market, r.shop_id);
            });
            ui.add_space(5.0);
        }
        if found.len() > st.shown && ui.button("Mostrar mais").clicked() {
            st.shown += PAGE;
        }
    });
}

// =========================================================================
// Avisos enviados
// =========================================================================
fn history(ui: &mut egui::Ui, p: &ThemePalette, s: &Store, st: &mut MonitorUi) {
    if s.history.is_empty() {
        muted(ui, p, "Os avisos enviados aparecem aqui.");
        return;
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for n in &s.history {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                muted(ui, p, clock(n.at, true));
                let mut last = "";
                let mut offers: Vec<&Offer> = n.offers.iter().collect();
                offers.sort_by_key(|o| o.card.as_ref().unwrap_or(&o.item_name));
                for o in offers {
                    let name = o.card.as_ref().unwrap_or(&o.item_name);
                    if name != last {
                        ui.label(RichText::new(name).strong().color(p.accent_title));
                        last = name;
                    }
                    st.found_offer(ui, p, o);
                }
            });
            ui.add_space(5.0);
        }
    });
}

// =========================================================================
// Opções
// =========================================================================
fn options(ui: &mut egui::Ui, p: &ThemePalette, m: &Arc<Monitor>, s: &Store, st: &mut MonitorUi) {
    let title = |ui: &mut egui::Ui, text: &str| {
        ui.label(RichText::new(text).strong().color(p.accent_title));
        ui.add_space(4.0);
    };
    let (mut interval, mut quiet) = (s.settings.interval_min, s.settings.quiet);

    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            title(ui, "Consulta ao mercado");
            ui.horizontal(|ui| {
                ui.label("Verificar a cada:");
                for min in [15, 30, 60] {
                    ui.radio_value(&mut interval, min, format!("{min} minutos"));
                }
            });
            muted(ui, p, "Só consulta quando há algum alerta ativo. O mínimo de 15 minutos evita pesar no site.");
            ui.add_space(6.0);
            let mut on = quiet.is_some();
            if ui.checkbox(&mut on, "Horário de silêncio, todos os dias").changed() {
                quiet = on.then_some(Quiet { from: 23 * 60, to: 7 * 60 });
            }
            if let Some(q) = &mut quiet {
                ui.horizontal(|ui| {
                    for (label, value) in [("Das", &mut q.from), ("até", &mut q.to)] {
                        ui.label(label);
                        let (mut h, mut min) = (*value / 60, *value % 60);
                        ui.add(egui::DragValue::new(&mut h).range(0..=23).suffix(" h").speed(0.1));
                        ui.add(egui::DragValue::new(&mut min).range(0..=59).suffix(" min").speed(0.3));
                        *value = h * 60 + min;
                    }
                });
                muted(ui, p, "Ao terminar, você recebe o que ainda estiver à venda.");
            }
        });
        ui.add_space(8.0);

        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            title(ui, "Alertas em outro computador");
            ui.horizontal(|ui| {
                if ui.add_enabled(!s.alerts.is_empty(), egui::Button::new("Exportar alertas")).clicked() {
                    match m.export() {
                        Ok(path) => st.tell(format!("Salvo em {}", path.display()), false),
                        Err(e) => st.tell(e, true),
                    }
                }
                let busy = !st.import_seen;
                if ui.add_enabled(!busy, egui::Button::new("Importar alertas")).clicked() {
                    st.import_seen = false;
                    st.import.begin(());
                    let (job, m) = (st.import.clone(), m.clone());
                    // a janela de escolha trava quem a abre; por isso, fora da tela
                    thread::spawn(move || {
                        let r = match crate::win32::desktop::pick_json_file() {
                            None => Ok(String::new()),
                            Some(path) => m.import_file(&path).map(|n| match n {
                                0 => "Nenhum alerta novo: todos já existiam aqui.".into(),
                                n => plural(n as u64, "alerta importado.", "alertas importados."),
                            }),
                        };
                        job.finish(&(), r);
                    });
                }
            });
        });
        ui.add_space(8.0);

        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            title(ui, "Avisos do Windows");
            muted(ui, p, "Os alertas valem para todos os perfis e funcionam com o BOT desligado, mas só com o EscobarTools aberto. Ele pode ficar na bandeja, perto do relógio.");
            if ui.button("Testar notificação").clicked() {
                monitor::test_notice();
                st.tell("Enviada. Se não apareceu, veja se o Não incomodar do Windows está ligado.", false);
            }
        });
    });

    if (interval, quiet.map(|q| (q.from, q.to))) != (s.settings.interval_min, s.settings.quiet.map(|q| (q.from, q.to))) {
        let r = m.set_settings(interval, quiet);
        st.report(r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monitor::core::{rows, Market};
    use crate::ui::{apply_font, apply_theme, ThemeKind};
    use serde_json::json;

    fn sample() -> Market {
        serde_json::from_value(json!({
            "shops": [{"id": 1, "s": "Vendedor Com Nome Grande"}],
            "list": [
                {"v": 1, "id": 10, "q": 30000, "p": 1_999_999_999u64, "r": 0},
                {"v": 1, "id": 77, "q": 1, "p": 900, "r": 7, "c": [10, 10, 10, 10]}
            ],
            "prices": {"10": {"m30": 2_500_000_000f64, "n30": 9}},
            "items": {"77": ["Armadura de Âmago", "arm", "", 1, 0], "10": ["Carta PecoPeco", "carta", "armadura", 0, 0]}
        }))
        .unwrap()
    }

    #[test]
    fn search_ignores_accents_and_finds_equipped_cards() {
        let rows = rows(&sample());
        let names = |q: &str, cards| filter_rows(&rows, q, cards, Sort::Cheapest).iter().map(|r| r.item_id).collect::<Vec<_>>();
        assert_eq!(names("amago", false), [77]);
        assert_eq!(names("peco CARTA", true), [77, 10]);
        assert_eq!(names("peco", false), [10]);
        assert_eq!(names("", false), [77, 10]);
        assert_eq!(filter_rows(&rows, "", false, Sort::Deal)[0].item_id, 10);
    }

    #[test]
    fn form_keeps_the_alert_rules() {
        let mut f = Form::new(Some((10, "Item".into())));
        assert!(f.to_alert(false).is_err(), "sem preço");
        f.price = "1,5kk".into();
        f.min_refine = 7;
        let a = f.to_alert(false).unwrap();
        assert!(a.valid() && a.max_price == Some(1_500_000) && a.min_refine == 7);
        let again = Form::edit(&a).to_alert(false).unwrap();
        assert_eq!((again.id, again.max_price), (a.id, a.max_price));
        f.mode = Mode::Discount;
        assert!(f.to_alert(false).unwrap().valid(), "desconto descarta o refino");
    }

    /// Desenha as quatro telas sem janela, no menor tamanho permitido, e confere que nada passa da largura.
    #[test]
    fn every_screen_fits_the_smallest_window() {
        let dir = std::env::temp_dir().join("escobar_test_monitor_ui");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (m, _icons) = Monitor::new(&dir, None);
        let m = Arc::new(m);
        let mut f = Form::new(Some((10, "Carta PecoPeco".into())));
        f.price = "1.999.999.999".into();
        m.save_alert(Alert { equipped: true, min_refine: 7, min_qty: 3000, ..f.to_alert(true).unwrap() }).unwrap();
        let _ = m.record(Ok(sample()), monitor::now());

        let ctx = egui::Context::default();
        let p = apply_theme(&ctx, ThemeKind::from_id("edda"));
        apply_font(&ctx, true);
        // 820 de janela, menos o menu e as margens
        let width = 820.0 - 158.0 - 28.0;
        let input = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(width, 498.0))),
            ..Default::default()
        };
        let mut st = MonitorUi::default();
        for (tab, form) in [(0, false), (0, true), (1, false), (2, false), (3, false)] {
            st.subtab = tab;
            st.pausing = form;
            m.reference.begin(10);
            m.reference.finish(&10, Err("indisponível".into()));
            st.form = form.then(|| Form::edit(&m.store().alerts[0]));
            for _ in 0..2 {
                let _ = ctx.run(input(), |ctx| {
                    egui::CentralPanel::default().frame(egui::Frame::new()).show(ctx, |ui| {
                        render(ui, &p, &m, &mut st);
                        assert!(ui.min_rect().width() <= width + 0.5, "aba {tab}: {}", ui.min_rect().width());
                    });
                });
            }
        }
        // o nome da aba cabe no menu lateral
        let _ = ctx.run(input(), |ctx| {
            let w = ctx.fonts(|f| f.layout_no_wrap("Monitor de Preços".into(), egui::FontId::proportional(13.0), Color32::WHITE).size().x);
            assert!(30.0 + w <= 146.0, "menu: {w}");
        });
        let _ = std::fs::remove_dir_all(dir);
    }
}
