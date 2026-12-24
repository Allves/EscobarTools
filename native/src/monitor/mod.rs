//! Monitor de Preços: consulta o mercado do Edda World no site e avisa quando um alerta bate.
//! Não lê a memória do jogo nem envia teclas. Sem alerta ativo, não faz consultas automáticas.
pub mod core;
pub mod net;

use self::core::{notice_text, rows, Alert, Market, Offer, Quiet, Row, Settings, Store, MAX_ALERTS, MINUTE};
use crate::win32::desktop::utc_offset_min;
use crate::win32::tray::SystemTray;
use net::{Failure, Found, Reference};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const FILE: &str = "price_monitor.json";
const ICON_DIR: &str = "price_monitor_icons";
/// 30 dias
pub const MAX_PAUSE_MIN: i64 = 43_200;

static MONITOR: OnceLock<Arc<Monitor>> = OnceLock::new();

pub fn get() -> Option<&'static Arc<Monitor>> {
    MONITOR.get()
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

/// Resultado de uma tarefa em segundo plano. Só a última pedida conta.
pub struct Job<K, V>(Mutex<Option<(K, Option<Result<V, String>>)>>);

impl<K: Clone + PartialEq + Send + 'static, V: Clone + Send + 'static> Job<K, V> {
    pub fn new() -> Self {
        Self(Mutex::new(None))
    }

    /// `None` = ainda não pedido; `Some(None)` = em andamento.
    pub fn get(&self, key: &K) -> Option<Option<Result<V, String>>> {
        self.0.lock().ok()?.as_ref().filter(|(k, _)| k == key).map(|(_, v)| v.clone())
    }

    pub fn begin(&self, key: K) {
        if let Ok(mut s) = self.0.lock() {
            *s = Some((key, None));
        }
    }

    pub fn finish(&self, key: &K, value: Result<V, String>) {
        if let Ok(mut s) = self.0.lock() {
            if let Some((k, v)) = s.as_mut() {
                if k == key {
                    *v = Some(value);
                }
            }
        }
    }
}

#[derive(Clone)]
pub enum IconState {
    Loading,
    Missing,
    Ready(Arc<Vec<u8>>),
}

pub struct Monitor {
    store: Mutex<Arc<Store>>,
    /// último mercado lido, para avaliar um alerta novo sem consultar de novo
    market: Mutex<Option<(i64, Market)>>,
    rows: Mutex<Option<(i64, Arc<Vec<Row>>)>>,
    file: PathBuf,
    checking: AtomicBool,
    shutdown: AtomicBool,
    pub search: Job<String, Found>,
    pub reference: Job<u64, Reference>,
    icons: Mutex<HashMap<u64, IconState>>,
    icon_queue: Mutex<Sender<u64>>,
    /// quantos alertas vieram do antigo Monitor Edda nesta abertura
    pub migrated: usize,
}

fn read_store(file: &Path) -> Option<Store> {
    let mut s: Store = serde_json::from_str(&fs::read_to_string(file).ok()?).ok()?;
    s.sanitize();
    Some(s)
}

/// Devolve os dados e quantos alertas foram trazidos do app antigo.
fn load(file: &Path, old_app: Option<&Path>) -> (Store, usize) {
    if file.exists() {
        return (
            read_store(file).unwrap_or_else(|| {
                // guarda o arquivo ilegível em vez de sobrescrevê-lo
                let _ = fs::rename(file, file.with_extension("ilegivel.json"));
                Store {
                    last_error: Some("Os alertas salvos não puderam ser lidos; uma cópia foi guardada na pasta do EscobarTools.".into()),
                    ..Default::default()
                }
            }),
            0,
        );
    }
    let old = old_app.and_then(read_store).unwrap_or_default();
    let count = old.alerts.len();
    (old, count)
}

fn old_app_file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("br.monitoredda.app").join("monitor.json"))
}

impl Monitor {
    pub fn new(base_dir: &Path, old_app: Option<&Path>) -> (Self, Receiver<u64>) {
        let file = base_dir.join(FILE);
        let (store, migrated) = load(&file, old_app);
        let (tx, rx) = channel();
        let m = Self {
            store: Mutex::new(Arc::new(store)),
            market: Mutex::new(None),
            rows: Mutex::new(None),
            file,
            checking: AtomicBool::new(false),
            shutdown: AtomicBool::new(false),
            search: Job::new(),
            reference: Job::new(),
            icons: Mutex::new(HashMap::new()),
            icon_queue: Mutex::new(tx),
            migrated,
        };
        if migrated > 0 {
            let _ = m.save(&m.store());
        }
        (m, rx)
    }

    pub fn start(base_dir: &Path) -> Arc<Self> {
        let (m, icon_requests) = Self::new(base_dir, old_app_file().as_deref());
        let m = Arc::new(m);
        let _ = MONITOR.set(m.clone());

        let me = m.clone();
        let _ = thread::Builder::new().name("escobar-monitor".into()).spawn(move || {
            while !me.shutdown.load(Ordering::Relaxed) {
                let s = me.store();
                if s.paused_until.is_some() && !s.paused(now()) {
                    let _ = me.change(|s| {
                        s.paused_until = None;
                        Ok(())
                    });
                }
                if me.store().next_check(now(), utc_offset_min()).is_some_and(|t| t <= now()) {
                    me.check();
                }
                thread::sleep(Duration::from_secs(5));
            }
        });

        let me = m.clone();
        let dir = base_dir.join(ICON_DIR);
        let _ = thread::Builder::new().name("escobar-monitor-icons".into()).spawn(move || {
            // um por vez, e guardados em disco, para não pesar no site
            for id in icon_requests {
                if me.shutdown.load(Ordering::Relaxed) {
                    return;
                }
                let state = load_icon(&dir, id).map_or(IconState::Missing, |b| IconState::Ready(Arc::new(b)));
                if let Ok(mut icons) = me.icons.lock() {
                    icons.insert(id, state);
                }
            }
        });
        m
    }

    pub fn stop(&self) {
        self.shutdown.store(true, Ordering::Relaxed);
    }

    pub fn store(&self) -> Arc<Store> {
        self.store.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn is_paused(&self) -> bool {
        self.store().paused(now())
    }

    pub fn is_checking(&self) -> bool {
        self.checking.load(Ordering::Relaxed)
    }

    pub fn next_check(&self) -> Option<i64> {
        self.store().next_check(now(), utc_offset_min())
    }

    /// Ofertas do último mercado lido.
    pub fn rows(&self) -> Option<(i64, Arc<Vec<Row>>)> {
        self.rows.lock().ok()?.clone()
    }

    pub fn icon(&self, id: u64) -> IconState {
        let Ok(mut icons) = self.icons.lock() else { return IconState::Missing };
        if let Some(s) = icons.get(&id) {
            return s.clone();
        }
        let sent = self.icon_queue.lock().is_ok_and(|q| q.send(id).is_ok());
        icons.insert(id, if sent { IconState::Loading } else { IconState::Missing });
        IconState::Loading
    }

    fn save(&self, store: &Store) -> Result<(), String> {
        let tmp = self.file.with_extension("tmp");
        let text = serde_json::to_string(store).map_err(|e| e.to_string())?;
        fs::write(&tmp, text)
            .and_then(|_| fs::rename(&tmp, &self.file))
            .map_err(|e| format!("Não foi possível salvar os alertas: {e}"))
    }

    /// Uma consulta ao mercado, seguida de comparação e aviso.
    fn check(&self) {
        if self.checking.swap(true, Ordering::SeqCst) {
            return;
        }
        let result = net::market();
        let fresh = self.record(result, now());
        self.checking.store(false, Ordering::SeqCst);
        announce(&fresh);
    }

    pub fn record(&self, result: Result<Market, Failure>, at: i64) -> Vec<Offer> {
        let Ok(mut guard) = self.store.lock() else { return vec![] };
        let mut s = (**guard).clone();
        s.last_attempt = Some(at);
        let fresh = match &result {
            Ok(market) => {
                (s.failures, s.offline, s.last_error, s.last_success) = (0, false, None, Some(at));
                // pausado enquanto a resposta chegava: não avisa
                if s.paused(at) { vec![] } else { s.apply(market, at) }
            }
            Err(Failure::Offline) => {
                (s.offline, s.last_error) = (true, Some("Sem conexão com o site. Nova tentativa em 2 minutos.".into()));
                vec![]
            }
            Err(Failure::Refused(why)) => {
                s.failures = s.failures.saturating_add(1);
                (s.offline, s.last_error) = (false, Some(format!("A verificação falhou: {why}. O intervalo foi aumentado.")));
                vec![]
            }
        };
        if let Err(e) = self.save(&s) {
            s.last_error = Some(e);
        }
        *guard = Arc::new(s);
        drop(guard);
        if let Ok(market) = result {
            if let Ok(mut r) = self.rows.lock() {
                *r = Some((at, Arc::new(rows(&market))));
            }
            if let Ok(mut m) = self.market.lock() {
                *m = Some((at, market));
            }
        }
        fresh
    }

    /// Muda os dados, grava, e já compara com o último mercado lido se ele ainda for recente.
    fn change(&self, f: impl FnOnce(&mut Store) -> Result<(), String>) -> Result<(), String> {
        let fresh = {
            let mut guard = self.store.lock().map_err(|e| e.to_string())?;
            let mut draft = (**guard).clone();
            f(&mut draft)?;
            let market = self.market.lock().map_err(|e| e.to_string())?;
            let fresh = match &*market {
                Some((at, market)) if !draft.paused(now()) && now() - at < draft.settings.interval_min * MINUTE => {
                    draft.apply(market, now())
                }
                _ => vec![],
            };
            self.save(&draft)?;
            *guard = Arc::new(draft);
            fresh
        };
        announce(&fresh);
        Ok(())
    }

    pub fn save_alert(&self, alert: Alert) -> Result<(), String> {
        if !alert.valid() {
            return Err("Confira os dados do alerta.".into());
        }
        self.change(|s| {
            match s.alerts.iter().position(|a| a.id == alert.id) {
                Some(i) => s.alerts[i] = alert,
                None if s.alerts.len() >= MAX_ALERTS => return Err(format!("O limite é de {MAX_ALERTS} alertas.")),
                None => s.alerts.insert(0, alert),
            }
            Ok(())
        })
    }

    pub fn delete_alert(&self, id: &str) -> Result<(), String> {
        self.change(|s| {
            s.alerts.retain(|a| a.id != id);
            s.current.retain(|o| o.alert_id != id);
            Ok(())
        })
    }

    pub fn set_settings(&self, interval_min: i64, quiet: Option<Quiet>) -> Result<(), String> {
        let settings = Settings { interval_min, quiet };
        if !settings.valid() {
            return Err("O início e o fim do silêncio precisam ser diferentes.".into());
        }
        self.change(|s| {
            s.settings = settings;
            Ok(())
        })
    }

    /// Pausa tudo: sem consultas automáticas nem avisos. `None` = até retomar.
    pub fn pause(&self, minutes: Option<i64>) -> Result<(), String> {
        self.change(|s| {
            s.paused_until = Some(minutes.map_or(0, |m| now() + m.clamp(1, MAX_PAUSE_MIN) * MINUTE));
            Ok(())
        })
    }

    pub fn resume(&self) -> Result<(), String> {
        self.change(|s| {
            s.paused_until = None;
            Ok(())
        })
    }

    /// Espera mínima antes de outra consulta pedida pelo jogador: 1 minuto, ou mais se o site recusou.
    fn wait_left(&self, at: i64) -> i64 {
        let s = self.store();
        let wait = if s.failures > 0 { s.delay() } else { MINUTE };
        s.last_attempt.filter(|t| *t <= at).map_or(0, |t| (t + wait - at).max(0))
    }

    pub fn check_now(self: &Arc<Self>) -> Result<(), String> {
        if self.is_paused() {
            return Err("O monitor está pausado. Retome antes de verificar.".into());
        }
        let left = self.wait_left(now());
        if left > 0 {
            return Err(format!("Espere {} min para verificar de novo.", (left + MINUTE - 1) / MINUTE));
        }
        self.check_in_background();
        Ok(())
    }

    /// Lê o mercado para a busca, só se o que temos já passou do intervalo.
    pub fn refresh_rows_if_old(self: &Arc<Self>) {
        let max_age = self.store().settings.interval_min * MINUTE;
        let recent = self.rows().is_some_and(|(at, _)| now() - at < max_age);
        if !recent && !self.is_checking() && self.wait_left(now()) == 0 {
            self.check_in_background();
        }
    }

    fn check_in_background(self: &Arc<Self>) {
        let me = self.clone();
        let _ = thread::Builder::new().name("escobar-monitor-check".into()).spawn(move || me.check());
    }

    pub fn start_search(self: &Arc<Self>, q: String) {
        self.search.begin(q.clone());
        let me = self.clone();
        thread::spawn(move || {
            let found = net::search(&q).map_err(|e| match e {
                Failure::Offline => "Sem conexão com o site.".to_string(),
                Failure::Refused(why) => format!("A busca falhou: {why}."),
            });
            me.search.finish(&q, found);
        });
    }

    pub fn start_reference(self: &Arc<Self>, id: u64) {
        self.reference.begin(id);
        let me = self.clone();
        thread::spawn(move || {
            let r = net::reference(id).map_err(|_| "Não foi possível ver o preço de mercado agora.".to_string());
            me.reference.finish(&id, r);
        });
    }

    /// Grava em Downloads e devolve o caminho.
    pub fn export(&self) -> Result<PathBuf, String> {
        let dir = std::env::var_os("USERPROFILE")
            .map(|h| PathBuf::from(h).join("Downloads"))
            .filter(|d| d.is_dir())
            .or_else(|| self.file.parent().map(Path::to_path_buf))
            .ok_or("Pasta de destino não encontrada.")?;
        let file = dir.join(format!("alertas-edda-{}.json", now() / 1000));
        fs::write(&file, self.store().export()?).map_err(|e| format!("Não foi possível salvar o arquivo: {e}"))?;
        Ok(file)
    }

    pub fn import_file(&self, path: &Path) -> Result<usize, String> {
        if fs::metadata(path).map_err(|e| e.to_string())?.len() > 1_000_000 {
            return Err("Este arquivo é grande demais para ser uma exportação de alertas.".into());
        }
        let text = fs::read_to_string(path).map_err(|_| "Não foi possível ler o arquivo.".to_string())?;
        let (stamp, mut added) = (now(), 0);
        self.change(|s| {
            added = s.import(&text, |i| format!("imp-{stamp}-{i}"))?;
            Ok(())
        })?;
        Ok(added)
    }
}

fn load_icon(dir: &Path, id: u64) -> Option<Vec<u8>> {
    let file = dir.join(format!("{id}.png"));
    if let Ok(bytes) = fs::read(&file) {
        return Some(bytes);
    }
    let bytes = net::icon(id)?;
    let _ = fs::create_dir_all(dir);
    let _ = fs::write(&file, &bytes);
    Some(bytes)
}

fn announce(offers: &[Offer]) {
    // a primeira é a mais barata
    let Some(first) = offers.first() else { return };
    let (title, body) = notice_text(offers);
    let command = shop_command(first.shop_id);
    // o Windows corta em 255 caracteres; o texto cede espaço para a instrução
    let body: String = body.chars().take(200).collect();
    SystemTray::show_notice(&title, &format!("{body}\nClique para copiar {command}"), Some(command));
}

pub fn shop_command(id: u64) -> String {
    format!("@abrirloja {id}")
}

pub fn test_notice() {
    let command = shop_command(1);
    SystemTray::show_notice(
        "Teste do Monitor de Preços",
        &format!("Os avisos vão aparecer assim.\nClique para copiar {command}"),
        Some(command),
    );
}

/// Hora local, com o dia quando pedido: "24/12 16:05".
pub fn clock(ms: i64, with_day: bool) -> String {
    clock_at(ms, utc_offset_min(), with_day)
}

fn clock_at(ms: i64, offset: i64, with_day: bool) -> String {
    let minutes = ms.div_euclid(MINUTE) + offset;
    let (days, m) = (minutes.div_euclid(1440), minutes.rem_euclid(1440));
    let time = format!("{:02}:{:02}", m / 60, m % 60);
    if !with_day {
        return time;
    }
    // dias desde 1970 para dia e mês do calendário gregoriano
    let z = days + 719_468;
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{day:02}/{month:02} {time}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn alert() -> Alert {
        serde_json::from_value(json!({"id":"a","itemId":10,"itemName":"Item","maxPrice":500})).unwrap()
    }
    fn market(price: u64) -> Market {
        serde_json::from_value(json!({"shops":[{"id":1,"s":"Ana"}],"list":[{"v":1,"id":10,"q":1,"p":price}]})).unwrap()
    }

    #[test]
    fn brings_alerts_from_the_old_app_once() {
        let d = dir("escobar_test_monitor_old");
        let old = d.join("old.json");
        let data = json!({"alerts":[alert()],"settings":{"intervalMin":5,"advanced":true},"known":{"k":1}});
        fs::write(&old, data.to_string()).unwrap();
        let (m, _rx) = Monitor::new(&d, Some(&old));
        assert_eq!((m.migrated, m.store().alerts.len(), m.store().settings.interval_min), (1, 1, 15));
        m.delete_alert("a").unwrap();
        let (again, _rx) = Monitor::new(&d, Some(&old));
        assert_eq!((again.migrated, again.store().alerts.len()), (0, 0));
        assert!(old.exists(), "o arquivo do app antigo não é tocado");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn unreadable_file_is_kept_aside() {
        let d = dir("escobar_test_monitor_bad");
        fs::write(d.join(FILE), "{quebrado").unwrap();
        let (m, _rx) = Monitor::new(&d, None);
        assert!(m.store().last_error.is_some());
        assert!(d.join("price_monitor.ilegivel.json").exists());
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn check_results_and_manual_limits() {
        let d = dir("escobar_test_monitor_check");
        let (m, _rx) = Monitor::new(&d, None);
        assert_eq!(m.next_check(), None, "sem alerta, não consulta");
        m.save_alert(alert()).unwrap();
        let at = now();
        assert_eq!(m.record(Ok(market(400)), at).len(), 1);
        assert_eq!(m.record(Ok(market(400)), at).len(), 0, "não repete");
        assert_eq!(m.wait_left(at + 1), MINUTE - 1);
        assert_eq!(m.rows().unwrap().1.len(), 1);
        m.record(Err(Failure::Refused("HTTP 503".into())), at);
        assert_eq!(m.wait_left(at), 30 * MINUTE, "o site recusou: espera mais");
        m.pause(None).unwrap();
        assert!(m.is_paused());
        assert!(m.record(Ok(market(300)), at).is_empty(), "pausado não avisa");
        let (saved, _rx) = Monitor::new(&d, None);
        assert_eq!(saved.store().alerts.len(), 1);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn local_clock() {
        // 24/12/2026 19:05 UTC
        assert_eq!(clock_at(1_798_139_100_000, -180, true), "24/12 16:05");
        assert_eq!(clock_at(0, -180, true), "31/12 21:00");
        assert_eq!(clock_at(951_782_400_000, 0, true), "29/02 00:00");
    }

    /// Fala com o site de verdade: `-- --ignored live_site`.
    #[test]
    #[ignore]
    fn live_site() {
        let ok = |r: Result<usize, Failure>| match r {
            Ok(n) => n,
            Err(Failure::Offline) => panic!("offline"),
            Err(Failure::Refused(w)) => panic!("{w}"),
        };
        assert!(ok(net::market().map(|m| rows(&m).len())) > 0);
        assert!(ok(net::search("poção vermelha").map(|f| f.rows.len())) > 0);
        assert!(ok(net::reference(4041).map(|r| r.kind.len())) > 0);
        assert!(net::icon(4041).is_some());
    }
}
