use super::*;
use chrono::{Datelike, Local, NaiveDate};
use serde::Serialize;

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Query {
    from: String,
    to: String,
    pub country: String,
    pub currency: String,
    mode: String,
    pub departure: NaiveDate,
    pub return_date: Option<NaiveDate>,
    pub ages: Vec<u32>,
    cards: bool,
    outbound_time: String,
    inbound_time: String,
}
impl Query {
    fn new(locale: &str) -> Self {
        let country = match locale {
            "en" => "US",
            "pt-BR" => "BR",
            "uk" => "UA",
            "sv" => "SE",
            "cs" => "CZ",
            "zh" => "CN",
            "sr" => "RS",
            "hi" => "IN",
            _ => locale,
        }
        .to_uppercase();
        let currency = match country.as_str() {
            "BR" => "BRL",
            "US" => "USD",
            "CZ" => "CZK",
            "PL" => "PLN",
            "SE" => "SEK",
            _ => "EUR",
        };
        Self {
            country,
            currency: currency.into(),
            from: String::new(),
            to: String::new(),
            mode: "train".into(),
            departure: Local::now().date_naive(),
            return_date: None,
            ages: vec![40],
            cards: false,
            outbound_time: "all".into(),
            inbound_time: "all".into(),
        }
    }
}
pub(super) fn country_name(code: &str, language: crate::settings::Language) -> String {
    let key = format!("options.podcast_country.{}", code.to_ascii_lowercase());
    let name = crate::i18n::tr(language, &key);
    if name != key {
        return name;
    }
    // Some supported Windows releases lack icu.dll. Keep the ISO code usable there.
    use libloading::os::windows::Library;
    use std::{ffi::CString, sync::OnceLock};
    use windows::Win32::System::LibraryLoader::LOAD_LIBRARY_SEARCH_SYSTEM32;
    static ICU: OnceLock<Option<Library>> = OnceLock::new();
    let lib = ICU.get_or_init(|| unsafe {
        Library::load_with_flags("icu.dll", LOAD_LIBRARY_SEARCH_SYSTEM32.0).ok()
    });
    type DisplayCountry =
        unsafe extern "C" fn(*const i8, *const i8, *mut u16, i32, *mut i32) -> i32;
    if let Some(lib) = lib
        && let Ok(fun) = unsafe { lib.get::<DisplayCountry>(b"uloc_getDisplayCountry\0") }
        && let Ok(region) = CString::new(format!("und_{code}"))
        && let Ok(locale) = CString::new(crate::audio_description::language_code(language))
    {
        let mut buf = [0u16; 160];
        let mut status = 0;
        let n = unsafe {
            fun(
                region.as_ptr(),
                locale.as_ptr(),
                buf.as_mut_ptr(),
                buf.len() as i32,
                &mut status,
            )
        };
        if status <= 0 && n > 0 && n <= buf.len() as i32 {
            return String::from_utf16_lossy(&buf[..n as usize]);
        }
    }
    code.into()
}
fn date_value(v: &Values, key: &str) -> Option<NaiveDate> {
    let val = |p: &str| v.get(&format!("{key}_{p}"))?.parse::<u32>().ok();
    let y = val("year")? as i32;
    let m = val("month")?;
    let d = val("day")?;
    (1..=d).rev().find_map(|i| NaiveDate::from_ymd_opt(y, m, i))
}
fn date_fields(f: &Flow, fields: &mut Vec<Field>, key: &str, d: NaiveDate) {
    let last = (28..=31)
        .rev()
        .find(|i| d.with_day(*i).is_some())
        .unwrap_or(28);
    for (p, num, opts) in [
        ("day", d.day(), numbers(1, last as i32)),
        ("month", d.month(), numbers(1, 12)),
        (
            "year",
            d.year() as u32,
            numbers(Local::now().year(), Local::now().year() + 2),
        ),
    ] {
        let mut field = Field::combo(
            &format!("{key}_{p}"),
            &format!("{} — {}", f.t(key), f.t(p)),
            opts,
            &num.to_string(),
        );
        if p != "day" {
            field = field.react()
        }
        fields.push(field);
    }
}
impl Flow {
    pub fn journeys(&mut self) -> TravelResult<()> {
        let mut prefs = self.get("preferences", &[])?;
        if prefs["accepted"] != true {
            let a = self.page(
                self.t("title"),
                vec![
                    Field::read_only_text(
                        "notice",
                        &["welcome1", "welcome2", "welcome3", "welcome4", "welcome5"]
                            .map(|k| self.t(k)),
                    ),
                    Field::button("accept", self.t("accept")),
                    Field::button("decline", self.t("decline")),
                ],
                "notice",
                "accept",
            )?;
            if a.action == "decline" {
                return Ok(());
            }
            prefs["accepted"] = json!(true);
            self.post("preferences", prefs.clone())?;
        }
        let mut q: Query = serde_json::from_value(prefs["last"].clone())
            .unwrap_or_else(|_| Query::new(&self.locale));
        let mut focus = "from".to_string();
        let mut warning = String::new();
        loop {
            let today = Local::now().date_naive();
            if q.departure < today {
                q.departure = today;
                q.return_date = None;
            }
            let mut rows = vec![
                Field::edit("from", self.t("from"), &q.from),
                Field::edit("to", self.t("to"), &q.to),
                Field::button("swap", self.t("swapCities")),
                Field::combo(
                    "mode",
                    self.t("mode"),
                    self.options(&["train", "flight", "bus", "ferry"]),
                    &q.mode,
                )
                .react(),
            ];
            date_fields(self, &mut rows, "outbound", q.departure);
            rows.push(Field::check("round", self.t("roundtrip"), q.return_date.is_some()).react());
            if let Some(d) = q.return_date {
                date_fields(self, &mut rows, "return", d);
            }
            rows.push(
                Field::combo(
                    "passengers",
                    self.t("passengers"),
                    numbers(1, 9),
                    &q.ages.len().to_string(),
                )
                .react(),
            );
            for (i, age) in q.ages.iter().enumerate() {
                rows.push(Field::combo(
                    &format!("age{i}"),
                    &format!("{} {}", self.t("age"), i + 1),
                    numbers(0, 110),
                    &age.to_string(),
                ));
            }
            if ["train", "bus"].contains(&q.mode.as_str()) {
                rows.push(Field::check("cards", self.t("useDiscountCards"), q.cards));
            }
            let times: Options = ["all", "morning", "afternoon", "evening", "night"]
                .iter()
                .map(|k| (k.to_string(), self.t(&format!("time_{k}")).to_owned()))
                .collect();
            rows.push(Field::combo(
                "outTime",
                self.t("departureTimeFilter"),
                times.clone(),
                &q.outbound_time,
            ));
            if q.return_date.is_some() {
                rows.push(Field::combo(
                    "inTime",
                    &format!("{} — {}", self.t("return"), self.t("departureTimeFilter")),
                    times,
                    &q.inbound_time,
                ));
            }
            rows.push(Field::combo(
                "country",
                self.t("country"),
                self.countries.clone(),
                &q.country,
            ));
            rows.push(Field::combo(
                "currency",
                self.t("currency"),
                pairs("EUR USD GBP CHF CAD AUD NZD SEK NOK DKK PLN CZK HUF RON BGN BRL MXN"),
                &q.currency,
            ));
            if !warning.is_empty() {
                rows.insert(0, Field::note(&warning));
                warning.clear();
            }
            rows.push(Field::button("search", self.t("search")));
            rows.push(Field::button("recent", self.t("recent")));
            let a = self.page(self.t("title"), rows, &focus, "search")?;
            let v = &a.values;
            q.from = v["from"].trim().into();
            q.to = v["to"].trim().into();
            q.mode = v["mode"].clone();
            q.country = v["country"].clone();
            q.currency = v["currency"].clone();
            q.cards = v.get("cards").is_some_and(|x| x == "1");
            q.departure = date_value(v, "outbound").unwrap_or(today);
            q.return_date =
                (v["round"] == "1").then(|| date_value(v, "return").unwrap_or(q.departure));
            q.ages = (0..v["passengers"].parse::<usize>().unwrap_or(1))
                .map(|i| {
                    v.get(&format!("age{i}"))
                        .and_then(|x| x.parse().ok())
                        .unwrap_or(40)
                })
                .collect();
            q.outbound_time = v["outTime"].clone();
            q.inbound_time = v.get("inTime").cloned().unwrap_or_else(|| "all".into());
            focus = a.action.clone();
            match a.action.as_str() {
                "swap" => {
                    std::mem::swap(&mut q.from, &mut q.to);
                    focus = "from".into();
                }
                "recent" => {
                    let items = list(&prefs["recent"]);
                    let opts = items
                        .iter()
                        .enumerate()
                        .map(|(i, j)| {
                            (
                                i.to_string(),
                                format!(
                                    "{} — {} — {}",
                                    string(&j["from"]),
                                    string(&j["to"]),
                                    string(&j["departure"])
                                ),
                            )
                        })
                        .collect();
                    let mut actions = vec![("back", self.t("seatBack"))];
                    if !items.is_empty() {
                        actions.push(("clear", self.t("clear")));
                    }
                    let choice = match self.choose(
                        self.t("recent"),
                        opts,
                        &actions,
                        if items.is_empty() {
                            self.t("noRecent")
                        } else {
                            ""
                        },
                    ) {
                        Err(e) if e == "back" => continue,
                        r => r?,
                    };
                    if choice == "clear" {
                        prefs["recent"] = json!([]);
                        self.post("preferences", prefs.clone())?;
                    } else if let Ok(i) = choice.parse::<usize>()
                        && let Some(j) = items.get(i)
                        && let Ok(saved) = serde_json::from_value(j.clone())
                    {
                        q = saved;
                    }
                    focus = "from".into();
                }
                "search" => {
                    if q.from.chars().count() < 2
                        || q.to.chars().count() < 2
                        || q.departure < today
                        || q.return_date.is_some_and(|d| d < q.departure)
                    {
                        warning = self.t("invalid").into();
                        focus = "from".into();
                        continue;
                    }
                    self.history.borrow_mut().start();
                    let result = loop {
                        match self.search(&q, &mut prefs) {
                            Err(e) if e == "rewind" => continue,
                            r => break r,
                        }
                    };
                    *self.history.borrow_mut() = Default::default();
                    match result {
                        Ok(()) => return Ok(()),
                        Err(e) if e == "closed" => return Err(e),
                        Err(e) => {
                            warning = if e == "edit" {
                                String::new()
                            } else {
                                self.t(&e).into()
                            };
                            focus = "from".into();
                        }
                    }
                }
                _ => {}
            }
        }
    }
    fn city(&mut self, term: &str, country: &str, key: &str) -> TravelResult<Value> {
        let res = self.get("/v1/cities", &[("q", term.into())])?;
        let mut cities = list(&res["items"]).to_vec();
        cities.sort_by_key(|v| v["country"] != country);
        if cities.is_empty() {
            return Err("noCity".into());
        }
        if cities.len() == 1 {
            return Ok(cities.remove(0));
        }
        self.pick(key, &cities, |v| {
            [
                string(&v["name"]),
                string(&v["region"]),
                country_name(&string(&v["country"]), self.language),
            ]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" — ")
        })
    }
    pub fn pick(
        &self,
        key: &str,
        items: &[Value],
        label: impl Fn(&Value) -> String,
    ) -> TravelResult<Value> {
        let opts = items
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), label(v)))
            .collect();
        let id = self.choose(self.t(key), opts, &[("edit", self.t("editData"))], "")?;
        id.parse::<usize>()
            .ok()
            .and_then(|i| items.get(i))
            .cloned()
            .ok_or_else(|| "edit".into())
    }
    fn results(&mut self, q: &Query, out: Option<&Value>) -> TravelResult<Value> {
        let mut page = 1;
        let mut band = if out.is_some() {
            &*q.inbound_time
        } else {
            &*q.outbound_time
        };
        loop {
            let route = if out.is_some() {
                "/v1/search/inbounds"
            } else {
                "/v1/search/results"
            };
            let mut n = if band == "all" { page } else { 1 };
            let mut items = Vec::new();
            let mut polls = 0;
            let (more, status) = loop {
                let mut args = vec![("page", n.to_string())];
                if let Some(o) = out {
                    args.push(("outbound_choice", string(&o["choice_id"])));
                }
                let data = self.get(route, &args)?;
                let more = data["has_next"] == true;
                let status = string(&data["status"]);
                if polls < 19 && n == 1 && status != "complete" && list(&data["items"]).is_empty() {
                    polls += 1;
                    std::thread::sleep(Duration::from_secs(2));
                    continue;
                }
                items.extend(
                    list(&data["items"])
                        .iter()
                        .filter(|v| {
                            let h = v["departureTime"]
                                .as_str()
                                .and_then(|t| t.get(11..13))
                                .and_then(|s| s.parse::<u8>().ok())
                                .unwrap_or(0);
                            band == "all"
                                || band
                                    == match h {
                                        0..6 => "night",
                                        6..12 => "morning",
                                        12..18 => "afternoon",
                                        _ => "evening",
                                    }
                        })
                        .cloned(),
                );
                if band == "all" || !more {
                    break (more, status);
                }
                n += 1;
            };
            let mut more = more;
            if band != "all" {
                let mut seen = std::collections::BTreeSet::new();
                items.retain(|v| seen.insert(string(&v["choice_id"])));
                more = items.len() > page * 20;
                items = items.into_iter().skip((page - 1) * 20).take(20).collect();
            }
            let opts = items
                .iter()
                .enumerate()
                .map(|(i, v)| (i.to_string(), journey_label(v, q, self.t("changes"))))
                .collect();
            let mut actions = vec![];
            if page > 1 {
                actions.push(("prev", self.t("previous")));
            }
            if more {
                actions.push(("next", self.t("next")));
            }
            if status != "complete" {
                actions.push(("refresh", self.t("refresh")));
            }
            if band != "all" {
                actions.push(("all", self.t("showAllDay")));
            }
            actions.push(("edit", self.t("editData")));
            let title = format!(
                "{} — {} — {} {page}",
                self.t("results"),
                self.t(if out.is_some() { "return" } else { "outbound" }),
                self.t("page")
            );
            match self
                .choose(
                    &title,
                    opts,
                    &actions,
                    if items.is_empty() {
                        self.t("empty")
                    } else {
                        ""
                    },
                )?
                .as_str()
            {
                "edit" => return Err("edit".into()),
                "refresh" => (),
                "next" => page += 1,
                "prev" => page -= 1,
                "all" => {
                    band = "all";
                    page = 1;
                }
                s => {
                    return items
                        .get(s.parse::<usize>().map_err(|_| "invalid")?)
                        .cloned()
                        .ok_or("invalid".into());
                }
            }
        }
    }
    fn search(&mut self, q: &Query, prefs: &mut Value) -> TravelResult<()> {
        self.post(
            "/v1/sessions",
            json!({"locale":self.locale,"currency":q.currency}),
        )?;
        let from = self.city(&q.from, &q.country, "chooseFrom")?;
        let to = self.city(&q.to, &q.country, "chooseTo")?;
        if from["id"] == to["id"] {
            return Err("sameCity".into());
        }
        let mut body = json!({"departure_id":string(&from["id"]),"arrival_id":string(&to["id"]),"outbound_date":q.departure.to_string(),"return_date":q.return_date.map(|d|d.to_string()),"mode":q.mode,"ages":q.ages});
        if q.cards && ["train", "bus"].contains(&q.mode.as_str()) {
            let data = self.get(
                "/v1/discount-cards",
                &[
                    ("departure_id", string(&from["id"])),
                    ("arrival_id", string(&to["id"])),
                    ("mode", q.mode.clone()),
                ],
            )?;
            let mut cards = Vec::new();
            for (i, &age) in q.ages.iter().enumerate() {
                let eligible = list(&data["items"])
                    .iter()
                    .filter(|v| {
                        u64::from(age) >= v["min_age"].as_u64().unwrap_or(0)
                            && u64::from(age) <= v["max_age"].as_u64().unwrap_or(110)
                    })
                    .collect::<Vec<_>>();
                let mut opts = vec![("none".into(), self.t("noDiscountCard").into())];
                opts.extend(eligible.iter().enumerate().map(|(i, v)| {
                    (
                        i.to_string(),
                        format!("{} — {}", string(&v["operator"]), string(&v["name"])),
                    )
                }));
                let key = self.choose(
                    &format!(
                        "{} — {} {}",
                        self.t("discountCards"),
                        self.t("passenger"),
                        i + 1
                    ),
                    opts,
                    &[],
                    self.t("discountCardNotice"),
                )?;
                if let Ok(id) = key.parse::<usize>() {
                    let c = eligible[id];
                    cards.push(
                        json!({"passenger_index":i,"provider":c["provider"],"code":c["code"]}),
                    );
                }
            }
            if !cards.is_empty() {
                body["discount_cards"] = json!(cards);
            }
        }
        self.post("/v1/search", body)?;
        let saved = serde_json::to_value(q).map_err(|_| "invalid")?;
        let mut recent = vec![saved.clone()];
        recent.extend(
            list(&prefs["recent"])
                .iter()
                .filter(|j| *j != &saved)
                .take(19)
                .cloned(),
        );
        prefs["last"] = saved;
        prefs["recent"] = json!(recent);
        self.post("preferences", prefs.clone())?;
        let out = self.results(q, None)?;
        let mut selection = json!({"outbound_choice":out["choice_id"]});
        let mut summary = journey_label(&out, q, self.t("changes"));
        if q.return_date.is_some() {
            let back = self.results(q, Some(&out))?;
            selection["inbound_choice"] = back["choice_id"].clone();
            summary.push_str(&format!("\n{}", journey_label(&back, q, self.t("changes"))));
        }
        let data = self.post("/v1/search/selection", selection)?;
        if list(&data["groups"]).is_empty() {
            return Err("empty".into());
        }
        let mut offers = vec![];
        let mut accommodations = json!({});
        for g in list(&data["groups"]) {
            let label = |v: &Value| {
                format!(
                    "{} — {}",
                    list(&v["fare"])
                        .iter()
                        .map(|f| plain(&f["title"]))
                        .collect::<Vec<_>>()
                        .join(", "),
                    money(&v["price"], &q.currency)
                )
            };
            let offer = self.pick("fares", list(&g["offers"]), label)?;
            summary.push_str(&format!("\n{}", label(&offer)));
            let id = string(&offer["offer_choice"]);
            if q.mode == "ferry"
                && let Some(token) = self.ferry(&id, q)?
            {
                accommodations[&id] = token;
            }
            offers.push(id);
        }
        let a = self.page(
            self.t("fares"),
            vec![
                Field::note(&summary),
                Field::button("continue", self.t("continue")),
                Field::button("edit", self.t("editData")),
            ],
            "continue",
            "continue",
        )?;
        if a.action == "edit" {
            return Err("edit".into());
        }
        let mut b = json!({"confirm":true,"offers":offers});
        if q.mode == "ferry" {
            b["accommodations"] = accommodations;
        }
        self.post("/v1/bookings", b)?;
        self.passengers(q)
    }
}
fn journey_label(v: &Value, q: &Query, changes: &str) -> String {
    let val = |k: &str| string(&v[k]);
    let time = |k: &str| {
        val(k)
            .chars()
            .take(16)
            .collect::<String>()
            .replace('T', " ")
    };
    let price = v
        .get("totalPrice")
        .filter(|p| !p.is_null())
        .unwrap_or(&v["price"]);
    format!(
        "{} – {}. {} – {}. {}. {} — {} {}",
        time("departureTime"),
        time("arrivalTime"),
        val("departureStationName"),
        val("arrivalStationName"),
        val("carrierCode"),
        money(price, &q.currency),
        changes,
        val("stops")
    )
}
