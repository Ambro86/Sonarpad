use super::travel_window::dialog::{self, Answer, Event, Field, Options, Page, Values};
use chrono::{Datelike, Local, NaiveDate};
use reqwest::Url;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::mpsc;
use windows::Win32::Foundation::HWND;
mod contacts;
mod session;
pub(super) use session::open_la7_episode;
mod ticket;
use session::Session;
#[derive(Deserialize)]
struct Market {
    country: String,
    host: String,
    web: String,
    partner: String,
    language: String,
    category: String,
    categories: Vec<String>,
}
struct Flow {
    locale: String,
    strings: Value,
    english: Value,
    events: mpsc::Sender<Event>,
    answers: mpsc::Receiver<Answer>,
    session: Session,
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn value<'a>(v: &'a Values, k: &str) -> &'a str {
    v.get(k).map(String::as_str).unwrap_or("")
}
impl Flow {
    fn t<'a>(&'a self, k: &'a str) -> &'a str {
        self.strings[k]
            .as_str()
            .or(self.english[k].as_str())
            .unwrap_or(k)
    }
    fn ask(
        &self,
        title: &str,
        fields: Vec<Field>,
        focus: &str,
        submit: &str,
    ) -> Result<Answer, String> {
        self.events
            .send(Event::Page(Page {
                title: title.into(),
                fields,
                focus: focus.into(),
                submit: submit.into(),
            }))
            .map_err(|_| "closed")?;
        session::receive(&self.answers, None)
    }
    fn notice(&self, msg: &str) -> Result<(), String> {
        self.ask(
            self.t("concertsTitle"),
            vec![Field::note(msg), Field::button("ok", "OK")],
            "ok",
            "ok",
        )?;
        Ok(())
    }
    fn waiting(&self) -> Result<(), String> {
        self.events
            .send(Event::Waiting)
            .map_err(|_| "closed".into())
    }
    fn run(&self) -> Result<(), String> {
        let markets: Vec<Market> =
            serde_json::from_str(include_str!("../../assets/concerts/markets.json"))
                .map_err(|e| e.to_string())?;
        let consent = crate::settings::settings_dir().join("concerts_notice_v1");
        if !consent.exists() {
            let paragraphs = [
                "concertWelcome1",
                "concertWelcome2",
                "concertWelcome3",
                "concertWelcome4",
                "concertWelcome5",
            ]
            .map(|k| self.t(k));
            let f = vec![
                Field::read_only_text("notice", &paragraphs),
                Field::button("accept", self.t("accept")),
                Field::button("escape", self.t("decline")),
            ];
            if self
                .ask(self.t("concertsTitle"), f, "notice", "accept")?
                .action
                != "accept"
            {
                return Ok(());
            }
            crate::settings::write_settings_atomically(&consent, b"1")
                .map_err(|_| self.t("welcomeSaveError"))?;
        }
        let prefs = crate::settings::settings_dir().join("concerts_search.json");
        let mut vals: Values = std::fs::read(&prefs)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        vals.entry("country".into()).or_insert_with(|| {
            markets
                .iter()
                .find(|m| m.language == self.locale)
                .unwrap_or(&markets[0])
                .country
                .clone()
        });
        loop {
            let m = markets
                .iter()
                .find(|m| m.country == value(&vals, "country"))
                .unwrap_or(&markets[0]);
            let countries = markets
                .iter()
                .map(|m| {
                    let key = format!(
                        "radioCountryOption{}{}",
                        &m.country[..1],
                        m.country[1..].to_lowercase()
                    );
                    (
                        m.country.clone(),
                        self.strings[&key].as_str().unwrap_or(&m.country).into(),
                    )
                })
                .collect();
            let mut cats = vec![(String::new(), self.t("concertsAllEvents").into())];
            cats.extend(m.categories.iter().map(|k| (k.clone(), k.clone())));
            let cat = vals
                .get("category")
                .map_or(m.category.as_str(), String::as_str);
            let mut fields = vec![
                Field::combo("country", self.t("searchCountry"), countries, &m.country).react(),
                Field::edit("term", self.t("concertsArtist"), value(&vals, "term")),
                Field::edit("city", self.t("radioCity"), value(&vals, "city")),
                Field::combo("category", self.t("concertsCategory"), cats, cat),
                Field::check(
                    "dates",
                    self.t("concertsDates"),
                    value(&vals, "dates") == "1",
                )
                .react(),
            ];
            if value(&vals, "dates") == "1" {
                let today = Local::now().date_naive();
                for (key, label) in [("from", "concertsFrom"), ("to", "concertsTo")] {
                    let now = if key == "to" {
                        today
                            .checked_add_months(chrono::Months::new(1))
                            .unwrap_or(today)
                    } else {
                        today
                    };
                    for (part, title, min, max, default) in [
                        ("d", "concertsDay", 1, 31, now.day() as i32),
                        ("m", "concertsMonth", 1, 12, now.month() as i32),
                        ("y", "concertsYear", now.year(), now.year() + 5, now.year()),
                    ] {
                        let k = format!("{key}{part}");
                        fields.push(Field::combo(
                            &k,
                            &format!("{} – {}", self.t(label), self.t(title)),
                            (min..=max)
                                .map(|i| (i.to_string(), i.to_string()))
                                .collect(),
                            vals.get(&k)
                                .cloned()
                                .unwrap_or(default.to_string())
                                .as_str(),
                        ));
                    }
                }
            }
            fields.push(Field::button("search", self.t("search")));
            if m.country == "IT" {
                fields.push(Field::button("login", self.t("concertsTicketOneLogin")));
                fields.push(Field::button(
                    "register",
                    self.t("concertsTicketOneRegister"),
                ));
                fields.push(Field::button("cart", self.t("cart")));
            }
            fields.push(Field::button("escape", self.t("back")));
            let a = self.ask(
                self.t("concertsTitle"),
                fields,
                vals.get("focus").map_or("country", String::as_str),
                "search",
            )?;
            vals.extend(a.values);
            vals.insert("focus".into(), a.action.clone());
            if a.action == "country" {
                vals.remove("category");
                vals.remove("chosenCity");
            }
            if a.action == "country" {
                save_search(&vals);
            }
            match a.action.as_str() {
                "escape" => return Ok(()),
                "country" | "dates" => continue,
                k => {
                    self.waiting()?;
                    let result = match k {
                        "cart" => self.cart(),
                        "login" => self.ticket("https://www.ticketone.it/dashboard/login"),
                        "register" => {
                            self.ticket("https://www.ticketone.it/dashboard/login/register")
                        }
                        _ => self.search(m, &mut vals),
                    };
                    if let Err(e) = result {
                        if e == "closed" {
                            return Err(e);
                        }
                        self.notice(&e)?;
                    }
                }
            }
        }
    }
    fn query(
        &self,
        m: &Market,
        endpoint: &str,
        params: &[(&str, String)],
        page: u64,
    ) -> Result<Value, String> {
        let mut u = Url::parse(&format!(
            "https://public-api.eventim.com/websearch/search/api/exploration/v1/{endpoint}"
        ))
        .map_err(|e| e.to_string())?;
        u.query_pairs_mut()
            .extend_pairs([
                ("webId", m.web.as_str()),
                ("retail_partner", &m.partner),
                ("language", &m.language),
                ("page_size", "20"),
            ])
            .append_pair("page", &page.to_string())
            .extend_pairs(params.iter().map(|(k, v)| (*k, v.as_str())));
        self.waiting()?;
        self.session.catalog(&u)
    }
    fn pick(
        &self,
        m: &Market,
        endpoint: &str,
        params: &[(&str, String)],
        mut select: impl FnMut(&Value) -> Result<bool, String>,
    ) -> Result<(), String> {
        let mut page = 1;
        let mut selected = String::from("0");
        loop {
            let data = match self.query(m, endpoint, params, page) {
                Ok(data) => data,
                Err(error) if error == "closed" => return Err(error),
                Err(error) => {
                    let a = self.ask(
                        self.t("concertsTitle"),
                        vec![
                            Field::note(&error),
                            Field::button("retry", self.t("retry")),
                            Field::button("escape", self.t("back")),
                        ],
                        "retry",
                        "retry",
                    )?;
                    if a.action == "escape" {
                        return Ok(());
                    }
                    continue;
                }
            };
            let items = list(
                &data[if endpoint == "cities" {
                    "cities"
                } else {
                    "products"
                }],
            );
            if items.is_empty() {
                return self.notice(self.t("concertsEmpty"));
            }
            loop {
                let opts = items
                    .iter()
                    .enumerate()
                    .map(|(i, e)| (i.to_string(), event_label(e)))
                    .collect();
                let mut f = vec![
                    Field::combo(
                        "result",
                        self.t(if endpoint == "cities" {
                            "radioCity"
                        } else {
                            "searchResults"
                        }),
                        opts,
                        &selected,
                    ),
                    Field::button("ok", "OK"),
                ];
                if page > 1 {
                    f.push(Field::button("prev", self.t("radioPreviousPage")))
                }
                if page < data["totalPages"].as_u64().unwrap_or(1) {
                    f.push(Field::button("next", self.t("radioNextPage")))
                }
                f.push(Field::button("escape", self.t("back")));
                let title = format!(
                    "{} — {}/{}",
                    self.t(if endpoint == "cities" {
                        "radioCity"
                    } else {
                        "searchResults"
                    }),
                    page,
                    data["totalPages"].as_u64().unwrap_or(page)
                );
                let a = self.ask(&title, f, "result", "ok")?;
                selected = value(&a.values, "result").into();
                match a.action.as_str() {
                    "escape" => return Ok(()),
                    "prev" => {
                        page -= 1;
                        break;
                    }
                    "next" => {
                        page += 1;
                        break;
                    }
                    _ => {
                        if let Some(e) = selected.parse::<usize>().ok().and_then(|i| items.get(i))
                            && select(e)?
                        {
                            return Ok(());
                        }
                    }
                }
            }
            selected = "0".into();
        }
    }
    fn search(&self, m: &Market, v: &mut Values) -> Result<(), String> {
        let city = value(v, "city").trim().to_owned();
        let mut chosen = city.clone();
        if !city.is_empty() && city != value(v, "chosenCity") {
            chosen.clear();
            self.pick(m, "cities", &[("search_term", city)], |e| {
                chosen = s(&e["name"]).into();
                Ok(true)
            })?;
            if chosen.is_empty() {
                return Ok(());
            }
        }
        v.insert("city".into(), chosen.clone());
        v.insert("chosenCity".into(), chosen.clone());
        save_search(v);
        let now = Local::now().date_naive();
        let date = |k: &str| {
            let n = |p: &str| value(v, &format!("{k}{p}")).parse::<u32>().ok();
            NaiveDate::from_ymd_opt(n("y")? as i32, n("m")?, n("d")?)
        };
        let mut params = vec![("sort", "DateAsc".into())];
        let from = if value(v, "dates") == "1" {
            let from = date("from").ok_or(self.t("concertsFrom"))?.max(now);
            let to = date("to")
                .filter(|d| *d >= from)
                .ok_or(self.t("concertsTo"))?;
            params.push(("date_to", to.to_string()));
            from
        } else {
            now
        };
        params.push(("date_from", from.to_string()));
        let term = value(v, "term").trim();
        let cat = value(v, "category");
        if !cat.is_empty() {
            params.push(("categories", cat.into()))
        } else if chosen.is_empty() && term.is_empty() {
            if m.categories.len() > 10 {
                return Err(self.t("concertsQueryRequired").into());
            }
            params.push(("categories", m.categories.join(",")))
        }
        if !chosen.is_empty() {
            params.push(("city_names", chosen))
        }
        if !term.is_empty() {
            params.push(("search_term", term.into()))
        }
        self.pick(m, "products", &params, |e| {
            let label = event_label(e);
            let url = Url::parse(s(&e["link"])).map_err(|e| e.to_string())?;
            if url.scheme() != "https"
                || url.host_str() != Some(&m.host)
                || !url.username().is_empty()
                || url.password().is_some()
                || url.port().is_some()
            {
                return Err("URL Eventim".into());
            }
            loop {
                let mut f = vec![Field::note(&label)];
                let desc = scraper::Html::parse_fragment(s(&e["description"]))
                    .root_element()
                    .text()
                    .collect::<Vec<_>>()
                    .join(" ");
                if !desc.trim().is_empty() {
                    f.push(Field::note(desc.trim()))
                }
                if let Some(notice) = self.strings["concertsInitialText"].as_str() {
                    f.push(Field::note(notice));
                }
                f.push(Field::button("access", self.t("disabilityTitle")));
                if m.country == "IT" {
                    f.push(Field::button("login", self.t("concertsTicketOneLogin")));
                    f.push(Field::button(
                        "register",
                        self.t("concertsTicketOneRegister"),
                    ));
                }
                f.push(Field::button("open", self.t("concertsBuyTickets")));
                f.push(Field::button("escape", self.t("back")));
                let a = self.ask(&label, f, "open", "open")?;
                if a.action == "escape" {
                    return Ok(false);
                }
                if a.action == "access" {
                    self.contacts(m, e)?;
                    continue;
                }
                if m.country == "IT" {
                    match a.action.as_str() {
                        "login" => self.ticket_for_event(
                            "https://www.ticketone.it/dashboard/login",
                            Some(url.as_str()),
                        )?,
                        "register" => self.ticket_for_event(
                            "https://www.ticketone.it/dashboard/login/register",
                            Some(url.as_str()),
                        )?,
                        _ => self.ticket(url.as_str())?,
                    }
                } else {
                    crate::audio_utils::open_url_in_browser(url.as_str())?
                }
            }
        })
    }
}
fn save_search(v: &Values) {
    let saved: Values = v
        .iter()
        .filter(|(k, _)| {
            matches!(
                k.as_str(),
                "country" | "city" | "chosenCity" | "category" | "term"
            )
        })
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    if let Ok(bytes) = serde_json::to_vec(&saved) {
        let _saved = crate::settings::write_settings_atomically(
            &crate::settings::settings_dir().join("concerts_search.json"),
            &bytes,
        );
    }
}
fn event_label(e: &Value) -> String {
    let info = &e["typeAttributes"]["liveEntertainment"];
    [
        s(&e["name"]),
        s(&info["startDate"])
            .get(..16)
            .unwrap_or("")
            .replace('T', " ")
            .as_str(),
        s(&info["location"]["city"]),
        s(&info["location"]["name"]),
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" — ")
}
pub fn open(parent: HWND) {
    let language = crate::with_state(parent, |s| s.settings.language).unwrap_or_default();
    let all: Value = serde_json::from_str(include_str!("../../assets/concerts/strings.json"))
        .unwrap_or_default();
    let locale = crate::audio_description::language_code(language);
    let ticket: Value =
        serde_json::from_str(include_str!("../../assets/concerts/ticket_strings.json"))
            .unwrap_or_default();
    let merge = |locale: &str| {
        let mut table = all[locale].as_object().cloned().unwrap_or_default();
        if let Some(extra) = ticket
            .get(locale)
            .or(ticket.get("en"))
            .and_then(Value::as_object)
        {
            table.extend(extra.clone());
        }
        Value::Object(table)
    };
    let localized = locale.to_owned();
    let strings = merge(locale);
    let english = merge("en");
    let working = strings["loading"].as_str().unwrap_or("…").to_owned();
    let (tx, rx) = mpsc::channel();
    let (at, ar) = mpsc::channel();
    std::thread::spawn(move || {
        let result = Session::new().and_then(|session| {
            Flow {
                locale: localized,
                session,
                strings,
                english,
                events: tx.clone(),
                answers: ar,
            }
            .run()
        });
        let _sent = tx.send(Event::Done(result));
    });
    crate::watchdog::enter_modal_dialog();
    let result = dialog::run(parent, working, rx, at);
    crate::watchdog::exit_modal_dialog();
    if let Err(e) = result
        && e != "closed"
    {
        crate::show_error(parent, language, &e)
    }
    crate::focus_editor(parent);
}
