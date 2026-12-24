//! Regras do Monitor de Preços, sem rede, relógio nem tela.
use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};

pub const MINUTE: i64 = 60_000;
/// A mesma oferta (vendedor, item e preço) só avisa de novo depois de sumir por este tempo.
const REPEAT_AFTER: i64 = 24 * 60 * MINUTE;
pub const MAX_ALERTS: usize = 100;
const HISTORY_LIMIT: usize = 100;

/// Anúncio como a API do mercado entrega.
#[derive(Clone, Debug, Deserialize)]
pub struct Listing {
    /// loja
    pub v: u64,
    /// item
    pub id: u64,
    /// quantidade
    pub q: u64,
    /// preço por unidade
    pub p: u64,
    /// refino
    #[serde(default)]
    pub r: i64,
    /// cartas e encantos
    #[serde(default)]
    pub c: Option<Vec<Option<i64>>>,
    /// opções aleatórias
    #[serde(default)]
    pub o: Option<i64>,
    /// forjado ou criado por alguém
    #[serde(default)]
    pub fg: Option<Value>,
}

impl Listing {
    fn has_card(&self, id: u64) -> bool { self.c.iter().flatten().any(|c| *c == Some(id as i64)) }
    /// sem refino, carta nem forja: dá para comparar com a mediana do item
    fn plain(&self) -> bool { self.r == 0 && self.cards() == 0 && self.fg.is_none() }
    fn vs_market(&self, price: Option<&Price>) -> Option<i64> {
        price.filter(|_| self.plain()).and_then(|p| p.target(0).and(p.m30)).map(|m| ((self.p as f64 / m - 1.0) * 100.0).round() as i64)
    }
    fn cards(&self) -> u64 { self.c.iter().flatten().filter(|c| c.unwrap_or(0) != 0).count() as u64 }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Shop {
    pub id: u64,
    #[serde(default)]
    pub t: String,
    #[serde(default)]
    pub s: String,
}

/// Preço de mercado: mediana e número de vendas em 30 dias.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Price {
    #[serde(default)]
    pub m30: Option<f64>,
    #[serde(default)]
    pub n30: u64,
}

impl Price {
    /// Com menos de duas vendas no mês, a mediana não diz nada (mesmo critério do site).
    pub fn target(&self, discount: u8) -> Option<u64> {
        self.m30.filter(|m| self.n30 >= 2 && *m > 0.0).map(|m| (m * f64::from(100 - discount) / 100.0) as u64)
    }
}

/// O PHP manda `[]` quando o mapa está vazio; uma entrada estranha não derruba a consulta inteira.
fn php_map<'de, D: Deserializer<'de>, T: DeserializeOwned>(d: D) -> Result<HashMap<u64, T>, D::Error> {
    Ok(match Value::deserialize(d)? {
        Value::Object(m) => m.into_iter().filter_map(|(k, v)| Some((k.parse().ok()?, serde_json::from_value(v).ok()?))).collect(),
        _ => HashMap::new(),
    })
}

#[derive(Clone, Debug, Deserialize)]
pub struct Market {
    pub shops: Vec<Shop>,
    pub list: Vec<Listing>,
    #[serde(default, deserialize_with = "php_map")]
    pub prices: HashMap<u64, Price>,
    /// nome, tipo, subtipo, slots, preço no NPC
    #[serde(default, deserialize_with = "php_map")]
    pub items: HashMap<u64, Vec<Value>>,
}

impl Market {
    fn name(&self, id: u64) -> String { self.items.get(&id).and_then(|i| i.first()).and_then(Value::as_str).map_or_else(|| format!("Item {id}"), str::to_string) }
    fn slots(&self, id: u64) -> u64 { self.items.get(&id).and_then(|i| i.get(3)).and_then(Value::as_u64).unwrap_or(0) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Cards { #[default] Any, WithCard, FreeSlot }

fn yes() -> bool { true }
fn one() -> u64 { 1 }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Alert {
    pub id: String,
    pub item_id: u64,
    pub item_name: String,
    /// None (e sem desconto) = avisar sempre; senão, preço menor ou igual a este
    #[serde(default)]
    pub max_price: Option<u64>,
    /// avisar quando estiver esta % abaixo do preço de mercado; não se combina com max_price
    #[serde(default)]
    pub discount: Option<u8>,
    #[serde(default)]
    pub cards: Cards,
    /// item_id é uma carta: aceita também equipamentos que a tenham
    #[serde(default)]
    pub equipped: bool,
    #[serde(default)]
    pub min_refine: i64,
    #[serde(default = "one")]
    pub min_qty: u64,
    #[serde(default = "yes")]
    pub active: bool,
}

impl Alert {
    pub fn valid(&self) -> bool {
        let plain = self.min_refine == 0 && self.cards == Cards::Any && !self.equipped;
        !self.id.is_empty() && self.id.len() <= 64 && self.item_id > 0 && !self.item_name.is_empty() && self.item_name.len() <= 300
            && self.max_price != Some(0) && (0..=20).contains(&self.min_refine) && self.min_qty > 0
            && self.discount.is_none_or(|d| (1..=90).contains(&d) && self.max_price.is_none() && plain)
    }

    fn accepts(&self, l: &Listing, slots: u64, price: Option<&Price>) -> bool {
        self.active && (self.item_id == l.id || (self.equipped && l.has_card(self.item_id))) && l.r >= self.min_refine && l.q >= self.min_qty
            && self.max_price.is_none_or(|m| l.p <= m)
            && match self.cards { Cards::Any => true, Cards::WithCard => l.cards() > 0, Cards::FreeSlot => slots > l.cards() }
            // refino, carta e forja mudam o valor: a mediana do item comum não serve de comparação
            && self.discount.is_none_or(|d| l.plain() && price.and_then(|p| p.target(d)).is_some_and(|t| l.p <= t))
    }

    fn same_rule(&self, o: &Alert) -> bool {
        (self.item_id, self.max_price, self.discount, self.cards, self.equipped, self.min_refine, self.min_qty)
            == (o.item_id, o.max_price, o.discount, o.cards, o.equipped, o.min_refine, o.min_qty)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub alert_id: String,
    pub item_id: u64,
    pub item_name: String,
    pub price: u64,
    pub qty: u64,
    pub refine: i64,
    pub shop_id: u64,
    pub shop: String,
    pub seller: String,
    /// diferença para o preço de mercado, em %, quando a comparação é justa
    #[serde(default)]
    pub vs_market: Option<i64>,
    /// carta do alerta, quando ela está equipada no item à venda
    #[serde(default)]
    pub card: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Notice {
    pub at: i64,
    pub offers: Vec<Offer>,
}

/// Horário de silêncio, em minutos desde a meia-noite local; pode atravessar a meia-noite.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Quiet { pub from: i64, pub to: i64 }

impl Quiet {
    const DAY: i64 = 24 * 60;
    /// Minutos que faltam para o silêncio acabar, se `minute` estiver dentro dele.
    fn left(&self, minute: i64) -> Option<i64> {
        let since = (minute - self.from).rem_euclid(Self::DAY);
        let len = (self.to - self.from).rem_euclid(Self::DAY);
        (since < len).then_some(len - since)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub interval_min: i64,
    #[serde(default)]
    pub quiet: Option<Quiet>,
}

impl Settings {
    pub fn valid(&self) -> bool {
        let quiet_ok = self.quiet.is_none_or(|q| (0..Quiet::DAY).contains(&q.from) && (0..Quiet::DAY).contains(&q.to) && q.from != q.to);
        quiet_ok && matches!(self.interval_min, 15 | 30 | 60)
    }
}

/// Tudo o que fica gravado no aparelho.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Store {
    pub alerts: Vec<Alert>,
    pub settings: Settings,
    /// ofertas já avisadas e quando foram vistas pela última vez
    pub known: BTreeMap<String, i64>,
    /// preço de mercado dos itens com alerta
    pub prices: BTreeMap<u64, Price>,
    pub current: Vec<Offer>,
    pub history: Vec<Notice>,
    /// pausa geral: 0 = até retomar; senão, até este horário. None = funcionando
    pub paused_until: Option<i64>,
    pub last_success: Option<i64>,
    pub last_attempt: Option<i64>,
    /// recusas seguidas do site
    pub failures: u32,
    /// não houve conexão na última tentativa
    pub offline: bool,
    pub last_error: Option<String>,
}

impl Default for Store {
    fn default() -> Self {
        Store {
            alerts: vec![], settings: Settings { interval_min: 15, quiet: None }, known: BTreeMap::new(), prices: BTreeMap::new(), current: vec![],
            history: vec![], paused_until: None, last_success: None, last_attempt: None, failures: 0, offline: false, last_error: None,
        }
    }
}

/// Identifica a oferta. Usa o vendedor, porque o número da loja muda quando ela é reaberta,
/// e o preço: se ele mudar, é um novo aviso.
fn offer_key(l: &Listing, seller: &str) -> String {
    let cards: Vec<String> = l.c.iter().flatten().map(|c| c.unwrap_or(0).to_string()).collect();
    let who = if seller.is_empty() { format!("#{}", l.v) } else { seller.to_string() };
    format!("{}:{}:{}:{}:{}|{who}", l.id, l.p, l.r, cards.join(","), l.o.unwrap_or(0))
}

impl Store {
    /// Compara o mercado com os alertas, guarda o que está à venda e devolve só as ofertas ainda não avisadas.
    pub fn apply(&mut self, market: &Market, now: i64) -> Vec<Offer> {
        // mercado inteiro vazio é manutenção do jogo, não "todas as ofertas sumiram"
        if market.list.is_empty() {
            self.current.clear();
            return vec![];
        }
        let shops: HashMap<u64, &Shop> = market.shops.iter().map(|s| (s.id, s)).collect();
        self.prices = self.alerts.iter().filter_map(|a| Some((a.item_id, *market.prices.get(&a.item_id)?))).collect();
        self.known.retain(|_, seen| now - *seen < REPEAT_AFTER);
        // compara com o que era conhecido antes desta verificação
        let before = self.known.clone();
        let (mut listed, mut current, mut fresh, mut noticed) = (HashSet::new(), vec![], vec![], HashSet::new());
        for l in &market.list {
            let price = market.prices.get(&l.id);
            let shop = shops.get(&l.v);
            for a in self.alerts.iter().filter(|a| a.accepts(l, market.slots(l.id), price)) {
                let key = offer_key(l, shop.map_or("", |s| &s.s));
                if !listed.insert((a.id.clone(), key.clone())) { continue; }
                // o alerta é da carta, mas o que está à venda é o equipamento
                let in_gear = l.id != a.item_id;
                let vs_market = l.vs_market(price);
                let offer = Offer {
                    alert_id: a.id.clone(), item_id: l.id, item_name: if in_gear { market.name(l.id) } else { a.item_name.clone() }, card: in_gear.then(|| a.item_name.clone()), price: l.p, qty: l.q, refine: l.r,
                    shop_id: l.v, shop: shop.map(|s| s.t.clone()).unwrap_or_default(), seller: shop.map(|s| s.s.clone()).unwrap_or_default(), vs_market,
                };
                // dois alertas para o mesmo item não avisam duas vezes a mesma oferta
                if !before.contains_key(&key) && noticed.insert(key.clone()) { fresh.push(offer.clone()); }
                self.known.insert(key, now);
                current.push(offer);
            }
        }
        current.sort_by_key(|o| o.price);
        fresh.sort_by_key(|o| o.price);
        self.current = current;
        if !fresh.is_empty() {
            self.history.insert(0, Notice { at: now, offers: fresh.clone() });
            self.history.truncate(HISTORY_LIMIT);
        }
        fresh
    }

    /// Ajusta dados vindos de fora: o intervalo nunca fica abaixo de 15 minutos.
    pub fn sanitize(&mut self) {
        if !self.settings.valid() { self.settings = Settings { interval_min: if self.settings.interval_min >= 60 { 60 } else { 15 }, quiet: None }; }
        self.alerts.retain(Alert::valid);
        self.alerts.truncate(MAX_ALERTS);
    }

    /// Espera mínima entre duas consultas ao site.
    pub fn delay(&self) -> i64 {
        if self.offline { return 2 * MINUTE; }
        let back_off = match self.failures { 0 => 0, 1 => 30, _ => 60 };
        self.settings.interval_min.max(back_off) * MINUTE
    }

    pub fn paused(&self, now: i64) -> bool { self.paused_until.is_some_and(|t| t == 0 || t > now) }

    /// Junta alertas de outro aparelho; devolve quantos eram novos.
    pub fn import(&mut self, text: &str, new_id: impl Fn(usize) -> String) -> Result<usize, String> {
        let file: Exported = serde_json::from_str(text).map_err(|_| "Este arquivo não é uma exportação de alertas.".to_string())?;
        if file.alerts.iter().any(|a| !a.valid()) { return Err("O arquivo tem um alerta inválido. Nada foi importado.".into()); }
        let mut added = 0;
        for (i, mut a) in file.alerts.into_iter().enumerate() {
            if self.alerts.iter().any(|b| b.same_rule(&a)) { continue; }
            if self.alerts.len() >= MAX_ALERTS { return Err(format!("O limite é de {MAX_ALERTS} alertas. Nada foi importado.")); }
            a.id = new_id(i);
            self.alerts.push(a);
            added += 1;
        }
        Ok(added)
    }

    pub fn export(&self) -> Result<String, String> {
        serde_json::to_string_pretty(&Exported { version: 1, alerts: self.alerts.clone() }).map_err(|e| e.to_string())
    }

    /// Fim do silêncio, se `at` cair dentro dele. `offset` = diferença do horário local para UTC, em minutos.
    fn quiet_until(&self, at: i64, offset: i64) -> Option<i64> {
        let minute = at.div_euclid(MINUTE) + offset;
        self.settings.quiet?.left(minute.rem_euclid(Quiet::DAY)).map(|left| (at.div_euclid(MINUTE) + left) * MINUTE)
    }

    /// Quando consultar de novo; None se não houver alerta ativo ou se a pausa não tiver fim marcado.
    pub fn next_check(&self, now: i64, offset: i64) -> Option<i64> {
        if self.paused(now) && self.paused_until == Some(0) { return None; }
        if !self.alerts.iter().any(|a| a.active) { return None; }
        let due = match self.last_attempt {
            // relógio do PC foi atrasado: não ficar esperando um horário distante
            Some(t) if t <= now => t + self.delay(),
            _ => now,
        };
        let due = if self.paused(now) { due.max(self.paused_until.unwrap_or(0)) } else { due };
        // a verificação atrasada conta como "agora", que pode ser horário de silêncio
        let due = due.max(now);
        Some(self.quiet_until(due, offset).unwrap_or(due))
    }
}

#[derive(Serialize, Deserialize)]
struct Exported { version: u32, alerts: Vec<Alert> }

pub fn zeny(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 { out.push('.'); }
        out.push(c);
    }
    out + " z"
}

/// Título e texto do aviso; várias ofertas viram um aviso só.
pub fn notice_text(offers: &[Offer]) -> (String, String) {
    let name = |o: &Offer| {
        let base = if o.refine > 0 { format!("+{} {}", o.refine, o.item_name) } else { o.item_name.clone() };
        match &o.card { Some(c) => format!("{base} com {c}"), None => base }
    };
    if let [o] = offers {
        let deal = o.vs_market.filter(|d| *d <= -5).map(|d| format!(", {}% abaixo do mercado", -d)).unwrap_or_default();
        return (format!("{} por {}", name(o), zeny(o.price)), format!("{} à venda na loja de {}{deal}.", o.qty, o.seller));
    }
    let mut lines: Vec<String> = offers.iter().take(3).map(|o| format!("{}: {}", name(o), zeny(o.price))).collect();
    if offers.len() > 3 { lines.push(format!("e mais {}", offers.len() - 3)); }
    (format!("{} ofertas encontradas", offers.len()), lines.join("\n"))
}

#[derive(Clone, Debug)]
pub struct Card { pub name: String, pub key: String }

/// Uma linha da busca no mercado.
#[derive(Clone, Debug)]
pub struct Row {
    pub item_id: u64, pub name: String, /** nome sem acento, para a busca */ pub key: String, pub slots: u64, pub refine: i64, pub cards: Vec<Card>, pub price: u64, pub qty: u64, pub shop_id: u64, pub seller: String, pub vs_market: Option<i64>,
}

pub fn rows(m: &Market) -> Vec<Row> {
    let sellers: HashMap<u64, &str> = m.shops.iter().map(|s| (s.id, s.s.as_str())).collect();
    m.list.iter().map(|l| Row {
        item_id: l.id, name: m.name(l.id), key: fold(&m.name(l.id)), slots: m.slots(l.id), refine: l.r, price: l.p, qty: l.q, shop_id: l.v,
        cards: l.c.iter().flatten().filter_map(|c| u64::try_from((*c)?).ok().filter(|c| *c > 0)).map(|id| Card { name: m.name(id), key: fold(&m.name(id)) }).collect(),
        seller: sellers.get(&l.v).copied().unwrap_or_default().to_string(), vs_market: l.vs_market(m.prices.get(&l.id)),
    }).collect()
}

/// Minúsculas, sem acento e com espaços simples, para comparar buscas.
pub fn fold(s: &str) -> String {
    let plain: String = s.to_lowercase().chars().map(|c| match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a', 'é' | 'è' | 'ê' | 'ë' => 'e', 'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o', 'ú' | 'ù' | 'û' | 'ü' => 'u', 'ç' => 'c', 'ñ' => 'n', c => c,
    }).collect();
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// "500k", "1,5kk", "300.000" em zeny; None se não der para entender.
pub fn parse_price(text: &str) -> Option<u64> {
    let s: String = text.to_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
    let s = s.strip_suffix('z').unwrap_or(&s);
    let (num, unit) = s.split_at(s.find(|c: char| !matches!(c, '0'..='9' | '.' | ',')).unwrap_or(s.len()));
    let factor = match unit { "" => 1.0, "k" => 1e3, "kk" | "m" | "mi" => 1e6, "kkk" | "b" | "bi" => 1e9, _ => return None };
    let digits = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    let groups: Vec<&str> = num.split('.').collect();
    let thousands = groups.len() > 1 && digits(groups[0]) && groups[0].len() <= 3 && groups[1..].iter().all(|g| digits(g) && g.len() == 3);
    let parts: Vec<&str> = num.split(['.', ',']).collect();
    let plain = if thousands { num.replace('.', "") }
        else if !unit.is_empty() && parts.len() == 2 && parts.iter().all(|p| digits(p)) { num.replace(',', ".") }
        else if digits(num) { num.to_string() }
        else { return None };
    let value = (plain.parse::<f64>().ok()? * factor).round();
    (value > 0.0 && value <= 9_007_199_254_740_991.0).then_some(value as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn merge(base: Value, over: &Value) -> Value {
        let mut out = base;
        for (k, v) in over.as_object().unwrap() { out[k] = v.clone(); }
        out
    }
    fn alert(over: Value) -> Alert { serde_json::from_value(merge(json!({"id":"a","itemId":10,"itemName":"Item"}), &over)).unwrap() }
    fn listing(over: &Value) -> Listing { serde_json::from_value(merge(json!({"v":1,"id":10,"q":5,"p":1000,"r":0}), over)).unwrap() }
    fn market(list: Vec<Listing>, shops: &Value) -> Market { Market { shops: serde_json::from_value(shops.clone()).unwrap(), list, prices: HashMap::new(), items: HashMap::new() } }
    fn cases() -> Value { serde_json::from_str(include_str!("cases.json")).unwrap() }
    fn store(alerts: Vec<Alert>) -> Store { Store { alerts, ..Default::default() } }

    #[test]
    fn matching_cases() {
        for c in cases()["match"].as_array().unwrap() {
            let price: Option<Price> = serde_json::from_value(c["price"].clone()).unwrap();
            let got = alert(c["alert"].clone()).accepts(&listing(&c["offer"]), c["slots"].as_u64().unwrap_or(0), price.as_ref());
            assert_eq!(got, c["accepts"].as_bool().unwrap(), "{}", c["name"]);
        }
    }

    #[test]
    fn sequence_cases() {
        let all = &cases()["sequence"];
        let mut s = store(vec![alert(all["alert"].clone())]);
        for step in all["steps"].as_array().unwrap() {
            let list = step["offers"].as_array().unwrap().iter().map(listing).collect();
            let fresh = s.apply(&market(list, &all["shops"]), step["hour"].as_i64().unwrap() * 60 * MINUTE);
            assert_eq!(fresh.len() as u64, step["fresh"].as_u64().unwrap(), "{}", step["name"]);
        }
    }

    #[test]
    fn quiet_cases() {
        for c in cases()["quiet"].as_array().unwrap() {
            let q: Quiet = serde_json::from_value(c.clone()).unwrap();
            assert_eq!(q.left(c["now"].as_i64().unwrap()), c["until"].as_i64(), "{c}");
        }
    }

    #[test]
    fn two_alerts_same_offer_notify_once() {
        let mut s = store(vec![alert(json!({})), alert(json!({"id":"b","maxPrice":5000}))]);
        assert_eq!(s.apply(&market(vec![listing(&json!({}))], &json!([])), 0).len(), 1);
        assert_eq!(s.current.len(), 2);
    }

    #[test]
    fn schedule_and_back_off() {
        let mut s = Store::default();
        assert_eq!(s.next_check(0, 0), None);
        s.alerts.push(alert(json!({})));
        assert_eq!(s.next_check(7, 0), Some(7));
        s.last_attempt = Some(0);
        assert_eq!(s.next_check(1, 0), Some(15 * MINUTE));
        s.failures = 1;
        assert_eq!(s.next_check(1, 0), Some(30 * MINUTE));
        s.failures = 9;
        assert_eq!(s.next_check(1, 0), Some(60 * MINUTE));
        s.offline = true;
        assert_eq!(s.next_check(1, 0), Some(2 * MINUTE));
        s.last_attempt = Some(999 * MINUTE);
        assert_eq!(s.next_check(1, 0), Some(1), "relógio atrasado");
        s.alerts[0].active = false;
        assert_eq!(s.next_check(1, 0), None);
    }

    #[test]
    fn pause() {
        let mut s = Store { last_attempt: Some(0), paused_until: Some(0), ..store(vec![alert(json!({}))]) };
        assert!(s.paused(i64::MAX));
        assert_eq!(s.next_check(99 * MINUTE, 0), None, "sem fim marcado");
        s.paused_until = Some(60 * MINUTE);
        assert_eq!(s.next_check(20 * MINUTE, 0), Some(60 * MINUTE), "só depois da pausa");
        assert_eq!(s.next_check(60 * MINUTE, 0), Some(60 * MINUTE), "acabou a pausa");
        s.paused_until = Some(5 * MINUTE);
        assert_eq!(s.next_check(MINUTE, 0), Some(15 * MINUTE), "pausa curta não antecipa a consulta");
    }

    #[test]
    fn quiet_delays_the_check() {
        // silêncio das 23h às 7h, em UTC-3
        let settings = Settings { interval_min: 15, quiet: Some(Quiet { from: 1380, to: 420 }) };
        let mut s = Store { settings, ..store(vec![alert(json!({}))]) };
        let utc = |h: i64, m: i64| (h * 60 + m) * MINUTE;
        s.last_attempt = Some(utc(25, 50)); // 22h50 no local
        assert_eq!(s.next_check(utc(25, 51), -180), Some(utc(34, 0)), "23h05 vira 7h");
        assert_eq!(s.next_check(utc(30, 0) + 5, -180), Some(utc(34, 0)), "atrasada no meio da noite espera");
        assert_eq!(s.next_check(utc(34, 0), -180), Some(utc(34, 0)), "às 7h, vai");
    }

    #[test]
    fn settings_limits() {
        let ok = |interval_min, quiet| Settings { interval_min, quiet }.valid();
        assert!(ok(15, None) && ok(60, Some(Quiet { from: 1380, to: 420 })));
        assert!(!ok(5, None) && !ok(10, None) && !ok(0, None));
        assert!(!ok(15, Some(Quiet { from: 60, to: 60 })) && !ok(15, Some(Quiet { from: 0, to: 1440 })));
        let mut s = Store { settings: Settings { interval_min: 5, quiet: None }, ..store(vec![alert(json!({})), alert(json!({"itemId":0}))]) };
        s.sanitize();
        assert_eq!((s.settings.interval_min, s.alerts.len()), (15, 1));
    }

    #[test]
    fn alert_limits() {
        assert!(alert(json!({"discount":20})).valid() && alert(json!({"maxPrice":1,"minRefine":20,"cards":"freeSlot"})).valid());
        for bad in [json!({"maxPrice":0}), json!({"minRefine":21}), json!({"minQty":0}), json!({"discount":0}), json!({"discount":91}),
            json!({"discount":20,"maxPrice":5}), json!({"discount":20,"minRefine":4}), json!({"discount":20,"cards":"withCard"}), json!({"itemId":0})] {
            assert!(!alert(bad.clone()).valid(), "{bad}");
        }
    }

    #[test]
    fn export_and_import() {
        let text = store(vec![alert(json!({"maxPrice":5})), alert(json!({"id":"b","discount":20}))]).export().unwrap();
        let mut other = store(vec![alert(json!({"id":"x","maxPrice":5}))]);
        assert_eq!(other.import(&text, |i| format!("n{i}")), Ok(1), "o alerta igual não duplica");
        assert_eq!(other.alerts[1].id, "n1");
        assert_eq!(other.import(&text, |i| format!("m{i}")), Ok(0));
        assert!(other.import("{}", |_| String::new()).is_err());
        assert!(other.import(&text.replace("\"discount\": 20", "\"discount\": 99"), |_| String::new()).is_err());
        assert_eq!(other.alerts.len(), 2);
    }

    #[test]
    fn reads_file_from_first_version() {
        let old = json!({"alerts":[{"id":"a","itemId":10,"itemName":"Item","maxPrice":500000,"minRefine":0,"minQty":1,"active":true}],
            "settings":{"intervalMin":30,"advanced":false},"seen":["a|1:10:5:0::0"],"history":[{"at":1,"offers":[{"alertId":"a","itemId":10,"itemName":"Item","price":5,"qty":1,"refine":0,"shopId":1,"shop":"L","seller":"V"}]}],
            "current":[],"pausedUntil":null,"lastSuccess":1,"lastAttempt":1,"failures":0,"offline":false,"lastError":null});
        let s: Store = serde_json::from_value(old).unwrap();
        assert_eq!((s.alerts.len(), s.settings.interval_min, s.history.len()), (1, 30, 1));
    }

    #[test]
    fn php_empty_maps_and_market_price() {
        let m: Market = serde_json::from_value(json!({"shops":[],"list":[],"prices":[],"items":[]})).unwrap();
        assert!(m.prices.is_empty());
        let m: Market = serde_json::from_value(json!({"shops":[],"list":[{"v":1,"id":10,"q":1,"p":400,"r":0}],"prices":{"10":{"m30":500.5,"n30":3},"11":{"m30":null,"n30":0}},"items":{"10":["Item","etc","",2,0]}})).unwrap();
        let mut s = store(vec![alert(json!({}))]);
        assert_eq!(s.apply(&m, 0)[0].vs_market, Some(-20));
        assert_eq!((s.prices[&10].n30, m.slots(10)), (3, 2));
    }

    #[test]
    fn equipped_card_shows_the_gear() {
        let m: Market = serde_json::from_value(json!({"shops":[{"id":1,"s":"Ana"}],"list":[{"v":1,"id":77,"q":1,"p":900,"r":7,"c":[10,0,0,0]}],
            "items":{"77":["Armadura","arm","",1,0],"10":["Carta PecoPeco","carta","armadura",0,0]}})).unwrap();
        let mut s = store(vec![alert(json!({"itemName":"Carta PecoPeco","equipped":true}))]);
        let got = s.apply(&m, 0);
        assert_eq!((got[0].item_id, got[0].card.as_deref()), (77, Some("Carta PecoPeco")));
        assert_eq!(notice_text(&got).0, "+7 Armadura com Carta PecoPeco por 900 z");
        assert_eq!(rows(&m)[0].cards[0].name, "Carta PecoPeco");
        assert!(!alert(json!({"equipped":true,"discount":20})).valid());
    }

    #[test]
    fn prices_typed_by_the_player() {
        for (text, value) in [("500k", Some(500_000)), ("500 K", Some(500_000)), ("1,5kk", Some(1_500_000)), ("1.5kk", Some(1_500_000)), ("2kkk", Some(2_000_000_000)),
            ("3mi", Some(3_000_000)), ("300.000", Some(300_000)), ("1.250.000 z", Some(1_250_000)), ("450000", Some(450_000)),
            ("", None), ("0", None), ("abc", None), ("1,5", None), ("-5k", None), ("1.2.3", None)] {
            assert_eq!(parse_price(text), value, "{text}");
        }
        assert_eq!(fold("  Poção  Âmago "), "pocao amago");
    }

    #[test]
    fn texts() { assert_eq!(zeny(1234567), "1.234.567 z"); assert_eq!(zeny(500), "500 z"); }
}
