use reqwest::{Method, blocking::Client};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, time::Duration};
use windows::Win32::Foundation::HWND;
pub(super) mod dialog;
mod journey;
mod passengers;
mod payment;
const API: &str = "https://sonarpad.com/api/test_omio_sessione.php";

const STRINGS: &str = include_str!("../../assets/travel/strings.json");

#[derive(Deserialize, Clone, PartialEq)]
struct Request {
    route: String,
    #[serde(default)]
    query: BTreeMap<String, String>,
    body: Option<Value>,
}

struct TravelService {
    client: Client,
    token: String,
    session: Option<String>,
    checkout: Option<String>,
}

impl TravelService {
    fn new() -> Result<Self, String> {
        let client = Client::builder()
            .user_agent(concat!("Sonarpad/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(60))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| "network")?;
        Ok(Self {
            client,
            token: std::env::var("SONARPAD_ROUTE_CLIENT_TOKEN")
                .ok()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| super::route_service::ROUTE_API_CLIENT_TOKEN.into()),
            session: None,
            checkout: None,
        })
    }

    fn close(&mut self) {
        if let Some(session) = self.session.take() {
            let _response = self
                .client
                .delete(API)
                .query(&[("route", "/v1/session")])
                .timeout(Duration::from_secs(4))
                .header("Accept", "application/json")
                .header("X-Sonarpad-Route-Token", &self.token)
                .header("X-Sonarpad-Session", session)
                .send();
        }
        self.checkout = None;
    }

    fn call(&mut self, r: Request) -> Result<Value, String> {
        let method = match r.route.as_str() {
            "preferences" => {
                let path = crate::settings::settings_dir().join("travel_search.json");
                if let Some(body) = r.body {
                    crate::settings::write_settings_atomically(&path, body.to_string().as_bytes())
                        .map_err(|_| "storage")?;
                    return Ok(Value::Null);
                }
                return match std::fs::read(path) {
                    Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| "storage".into()),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
                    Err(_) => Err("storage".into()),
                };
            }
            "/v1/sessions" => {
                self.close();
                Method::POST
            }
            "/v1/search"
            | "/v1/search/selection"
            | "/v1/bookings"
            | "/v1/booking/passengers"
            | "/v1/booking/confirm-price"
            | "/v1/ferry/accommodations/preview" => Method::POST,
            "/v1/cities"
            | "/v1/search/results"
            | "/v1/search/inbounds"
            | "/v1/discount-cards"
            | "/v1/booking/form"
            | "/v1/booking/status"
            | "/v1/country-states"
            | "/v1/ferry/accommodations"
            | "/v1/ferry/vehicles"
            | "/v1/ferry/vehicle-models" => Method::GET,
            _ => return Err("route".into()),
        };
        if self.token.is_empty() {
            return Err("configuration".into());
        }
        let retry = method == Method::GET
            || matches!(
                r.route.as_str(),
                "/v1/sessions" | "/v1/search" | "/v1/search/selection"
            );
        let key = matches!(
            r.route.as_str(),
            "/v1/bookings" | "/v1/booking/passengers" | "/v1/booking/confirm-price"
        )
        .then(uuid::Uuid::new_v4);
        for attempt in 1..=3 {
            let mut req = self
                .client
                .request(method.clone(), API)
                .query(&[("route", &r.route)])
                .query(&r.query)
                .header("Accept", "application/json")
                .header("X-Sonarpad-Route-Token", &self.token);
            if let Some(session) = &self.session {
                req = req.header("X-Sonarpad-Session", session);
            }
            if let Some(body) = &r.body {
                req = req.json(body);
            }
            if let Some(key) = key {
                req = req.header("Idempotency-Key", key.to_string());
            }
            match req.send() {
                Ok(res) if res.status().is_success() => {
                    let mut data: Value = res.json().map_err(|_| "response")?;
                    if r.route == "/v1/sessions" {
                        self.session = Some(data["token"].as_str().ok_or("session")?.into());
                        return Ok(Value::Null);
                    }
                    if r.route == "/v1/bookings" {
                        self.checkout = None;
                        return Ok(Value::Null);
                    }
                    if r.route == "/v1/booking/status"
                        && let Some(address) = data["payment_url"].as_str()
                    {
                        let url = url::Url::parse(address).map_err(|_| "link")?;
                        if url.scheme() != "https"
                            || !matches!(url.host_str(), Some("www.omio.com" | "omio.com"))
                            || !url.username().is_empty()
                            || url.password().is_some()
                            || url.port().is_some()
                        {
                            return Err("link".into());
                        }
                        self.checkout = Some(url.into());
                        return Ok(json!({"payment_ready": true}));
                    }
                    if let Some(obj) = data.as_object_mut() {
                        obj.remove("diagnostic");
                    }
                    return Ok(data);
                }
                Ok(res)
                    if r.route == "/v1/search" && attempt > 1 && res.status().as_u16() == 409 =>
                {
                    return Ok(Value::Null);
                }
                Ok(res)
                    if !retry
                        || attempt == 3
                        || !matches!(res.status().as_u16(), 408 | 500 | 502 | 503 | 504) =>
                {
                    return Err(format!("HTTP {}", res.status().as_u16()));
                }
                Err(_) if !retry || attempt == 3 => return Err("network".into()),
                _ => std::thread::sleep(Duration::from_secs(attempt)),
            }
        }
        Err("network".into())
    }
}

use dialog::{Answer, Event, Field, Options, Page, Values};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
type TravelResult<T> = Result<T, String>;
struct Flow {
    language: crate::settings::Language,
    countries: Options,
    history: std::cell::RefCell<history::History>,
    api: TravelService,
    locale: String,
    strings: Value,
    events: mpsc::Sender<Event>,
    answers: mpsc::Receiver<Answer>,
    closed: Arc<AtomicBool>,
}
fn string(v: &Value) -> String {
    v.as_str()
        .map(str::to_owned)
        .or_else(|| v.as_number().map(ToString::to_string))
        .unwrap_or_default()
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn plain(v: &Value) -> String {
    let raw = string(v);
    if raw.contains(['<', '&']) {
        scraper::Html::parse_fragment(&raw)
            .root_element()
            .text()
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        raw
    }
}
fn pairs(items: &str) -> Options {
    items
        .split_whitespace()
        .map(|x| (x.into(), x.into()))
        .collect()
}
fn numbers(start: i32, end: i32) -> Options {
    (start..=end)
        .map(|i| (i.to_string(), i.to_string()))
        .collect()
}
fn money(v: &Value, currency: &str) -> String {
    let cents = v
        .as_f64()
        .or_else(|| v["valueInCents"].as_f64())
        .or_else(|| v["lowestUnitValue"].as_f64());
    cents
        .map(|n| {
            format!(
                "{:.2} {}",
                n / 100.,
                v["currency"].as_str().unwrap_or(currency)
            )
        })
        .unwrap_or_default()
}
impl Flow {
    fn t<'a>(&'a self, key: &'a str) -> &'a str {
        self.strings[key].as_str().unwrap_or(key)
    }
    fn page(
        &self,
        title: &str,
        fields: Vec<Field>,
        focus: &str,
        submit: &str,
    ) -> TravelResult<Answer> {
        let mut fields = fields;
        if let Some(a) = self.history.borrow_mut().input(title, &mut fields) {
            return Ok(a);
        }
        let reactive = fields
            .iter()
            .filter(|f| f.is_reactive())
            .map(|f| f.key().to_owned())
            .collect::<Vec<_>>();
        self.events
            .send(Event::Page(Page {
                title: title.into(),
                fields,
                focus: focus.into(),
                submit: submit.into(),
            }))
            .map_err(|_| "closed")?;
        let a = self.answers.recv().map_err(|_| "closed")?;
        if a.action == "escape" {
            return Err(self.history.borrow_mut().back());
        }
        let mut history = self.history.borrow_mut();
        if history.active {
            history.answered(title, &a, !reactive.contains(&a.action))?;
        }
        Ok(a)
    }
    fn ok(&self, title: &str, msg: &str, button: &str) -> TravelResult<()> {
        self.page(
            title,
            vec![Field::note(msg), Field::button("ok", button)],
            "ok",
            "ok",
        )?;
        Ok(())
    }
    fn choose(
        &self,
        title: &str,
        opts: Options,
        extra: &[(&str, &str)],
        note: &str,
    ) -> TravelResult<String> {
        let mut fields = Vec::new();
        if !note.is_empty() {
            fields.push(Field::note(note));
        }
        if let Some((first, _)) = opts.first() {
            let first = first.clone();
            fields.push(Field::combo("item", title, opts, &first));
            fields.push(Field::button("ok", "OK"));
        }
        fields.extend(extra.iter().map(|(k, l)| Field::button(k, l)));
        if fields.is_empty() {
            return Err("empty".into());
        }
        let a = self.page(title, fields, "item", "ok")?;
        Ok(if a.action == "ok" {
            a.values["item"].clone()
        } else {
            a.action
        })
    }
    fn request(
        &mut self,
        route: &str,
        query: &[(&str, String)],
        body: Option<Value>,
    ) -> TravelResult<Value> {
        if self.closed.load(Ordering::Acquire) {
            return Err("closed".into());
        }
        let req = Request {
            route: route.into(),
            query: query
                .iter()
                .map(|(k, v)| (k.to_string(), v.clone()))
                .collect(),
            body,
        };
        if let Some(v) = self.history.borrow_mut().recall(&req) {
            return Ok(v);
        }
        if route != "preferences" {
            self.events.send(Event::Waiting).map_err(|_| "closed")?;
        }
        let reply = self.api.call(req.clone())?;
        let mut history = self.history.borrow_mut();
        if history.active {
            history.remember(req, reply.clone());
        }
        if self.answers.try_recv().is_ok() {
            return Err(history.back());
        }
        Ok(reply)
    }
    fn get(&mut self, r: &str, q: &[(&str, String)]) -> TravelResult<Value> {
        self.request(r, q, None)
    }
    fn post(&mut self, r: &str, b: Value) -> TravelResult<Value> {
        self.request(r, &[], Some(b))
    }
    fn options(&self, keys: &[&str]) -> Options {
        keys.iter()
            .map(|k| (k.to_string(), self.t(k).to_string()))
            .collect()
    }
}
pub fn open(parent: HWND) {
    let language = crate::with_state(parent, |s| s.settings.language).unwrap_or_default();
    let locale = crate::audio_description::language_code(language).to_owned();
    let strings: Value = serde_json::from_str::<Value>(STRINGS)
        .ok()
        .and_then(|v| v.get(&locale).or(v.get("en")).cloned())
        .unwrap_or_default();
    let working = strings["working"].as_str().unwrap_or("…").to_owned();
    let (tx, rx) = mpsc::channel();
    let (at, ar) = mpsc::channel();
    let closed = Arc::new(AtomicBool::new(false));
    let cancel = closed.clone();
    std::thread::spawn(move || {
        let result = TravelService::new().and_then(|api| {
            let mut f = Flow {
                language,
                countries: passengers::countries(language),
                history: Default::default(),
                api,
                locale,
                strings,
                events: tx.clone(),
                answers: ar,
                closed: cancel,
            };
            let result = f.journeys();
            f.api.close();
            result
        });
        let _sent = tx.send(Event::Done(result));
    });
    crate::watchdog::enter_modal_dialog();
    let result = dialog::run(parent, working, rx, at);
    closed.store(true, Ordering::Release);
    crate::watchdog::exit_modal_dialog();
    if let Err(e) = result
        && e != "closed"
        && e != "back"
    {
        crate::show_error(parent, language, &e);
    }
    if unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() } == parent {
        crate::focus_editor(parent);
    }
}
mod ferry;
mod history;
