//! Consultas ao site do Edda World.
use super::core::Market;
use crate::updater::{winhttp_get_bytes, HTTP_TIMEOUT};
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::Value;

const BASE: &str = "https://www.eddaworld.com.br";
const TIMEOUT_MS: i32 = 20_000;

pub enum Failure {
    /// o pedido nem chegou ao site
    Offline,
    /// o site recusou ou respondeu algo inesperado
    Refused(String),
}

fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            b => format!("%{b:02X}"),
        })
        .collect()
}

fn get<T: DeserializeOwned>(path: &str) -> Result<T, Failure> {
    let bytes = winhttp_get_bytes(&format!("{BASE}{path}"), TIMEOUT_MS, None, None).map_err(|e| {
        if e == HTTP_TIMEOUT {
            Failure::Refused("o site demorou demais para responder".into())
        } else if let Some(code) = e.strip_prefix("HTTP ") {
            Failure::Refused(format!("o site respondeu {code}"))
        } else {
            Failure::Offline
        }
    })?;
    serde_json::from_slice(&bytes).map_err(|_| Failure::Refused("o site mandou dados em um formato inesperado".into()))
}

pub fn market() -> Result<Market, Failure> {
    get("/api_proxy.php?endpoint=mercado2.php&a=all")
}

#[derive(Clone, Debug, Deserialize)]
pub struct Item {
    pub id: u64,
    #[serde(rename = "n")]
    pub name: String,
    #[serde(default, rename = "sl")]
    pub slots: u64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Found {
    pub total: u64,
    pub rows: Vec<Item>,
}

pub fn search(q: &str) -> Result<Found, Failure> {
    get(&format!("/db_api.php?tipo=itens&q={}&sort=id&p=1", encode(q)))
}

/// Referência de preço para decidir o valor de um alerta.
#[derive(Clone, Debug)]
pub struct Reference {
    pub kind: String,
    pub median: Option<f64>,
    pub sales: u64,
    pub last_price: Option<u64>,
    /// segundos desde a última venda
    pub last_ago: Option<u64>,
    pub cheapest: Option<u64>,
    pub offers: u64,
}

pub fn reference(id: u64) -> Result<Reference, Failure> {
    let d: Value = get(&format!("/api_proxy.php?endpoint=mercado2.php&a=item&id={id}"))?;
    let n = |path: &str| d.pointer(path).and_then(Value::as_u64);
    Ok(Reference {
        kind: d.pointer("/item/1").and_then(Value::as_str).unwrap_or_default().into(),
        median: d.pointer("/stats/m30").and_then(Value::as_f64),
        sales: n("/stats/n30").unwrap_or(0),
        last_price: n("/sales/0/p"),
        last_ago: n("/sales/0/ago"),
        cheapest: n("/now/min"),
        offers: n("/now/offers").unwrap_or(0),
    })
}

/// Imagem do item, só se for mesmo uma imagem pequena.
pub fn icon(id: u64) -> Option<Vec<u8>> {
    let bytes = winhttp_get_bytes(&format!("{BASE}/img/itens-cliente/{id}.png"), TIMEOUT_MS, None, None).ok()?;
    (bytes.len() < 200_000 && image::load_from_memory(&bytes).is_ok()).then_some(bytes)
}

#[cfg(test)]
mod tests {
    #[test]
    fn query_is_encoded() {
        assert_eq!(super::encode("poção & 1"), "po%C3%A7%C3%A3o%20%26%201");
    }
}
