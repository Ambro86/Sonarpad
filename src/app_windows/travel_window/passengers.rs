use super::journey::{Query, country_name};
use super::*;
use chrono::{Datelike, Local, NaiveDate};
use std::collections::{BTreeSet, HashMap};
pub(super) fn countries(language: crate::settings::Language) -> Options {
    let mut items = COUNTRY_CODES
        .split_whitespace()
        .map(|c| (c.into(), country_name(c, language)))
        .collect::<Options>();
    items.sort_by(|a, b| a.1.cmp(&b.1));
    items
}
fn flatten<'a>(nodes: &'a Value, fields: &mut Vec<&'a Value>) {
    for v in list(nodes) {
        if let Some(name) = v["name"].as_str()
            && !name.contains(".saveToProfile")
            && !name.contains(".promotional")
        {
            fields.push(v);
        }
        flatten(&v["components"], fields);
    }
}
fn opts(node: &Value) -> Options {
    if let Some(arr) = node.as_array() {
        return arr
            .iter()
            .filter(|v| !v["value"].is_null() && !v["label"].is_null())
            .map(|v| (string(&v["value"]), plain(&v["label"])))
            .collect();
    }
    if let Some(obj) = node.as_object() {
        for child in obj.values() {
            let found = opts(child);
            if !found.is_empty() {
                return found;
            }
        }
    }
    vec![]
}
impl Flow {
    pub fn passengers(&mut self, q: &Query) -> TravelResult<()> {
        let schema = self.get("/v1/booking/form", &[])?;
        let mut fields = Vec::new();
        flatten(&schema["components"], &mut fields);
        if fields.is_empty() {
            return Err("unsupportedForm".into());
        }
        let mut states = HashMap::<String, Options>::new();
        let mut values = Values::new();
        let mut focus = String::new();
        let mut msg = String::new();
        let mut dependencies = BTreeSet::new();
        for f in &fields {
            let name = string(&f["name"]);
            let (idx, _) = name.split_once('.').ok_or("unsupportedForm")?;
            if idx.parse::<usize>().unwrap_or(usize::MAX) >= q.ages.len() {
                return Err("unsupportedForm".into());
            }
            if let Some(dep) = f["renderingOptions"]["visible"]["fieldNameToCondition"].as_str() {
                dependencies.insert(format!("{idx}.{dep}-0"));
            }
            if f["component"] == "CountryState" {
                dependencies.insert(format!("{idx}.addressCountry-0"));
            }
        }
        loop {
            let mut rows = Vec::new();
            let mut visible = Vec::new();
            let mut previous = String::new();
            if !msg.is_empty() {
                rows.push(Field::note(&msg));
                msg.clear();
            }
            for f in &fields {
                let name = string(&f["name"]);
                let (idx, key) = name.split_once('.').ok_or("unsupportedForm")?;
                let cond = &f["renderingOptions"]["visible"];
                if cond == false {
                    continue;
                }
                if cond.is_object() {
                    let dep = format!("{idx}.{}-0", string(&cond["fieldNameToCondition"]));
                    let val = values.get(&dep).cloned().unwrap_or_default();
                    if !list(&cond["condition"]["valueMatches"])
                        .iter()
                        .any(|v| v == &val)
                    {
                        continue;
                    }
                }
                if idx != previous {
                    rows.push(Field::note(&format!(
                        "{} {}",
                        self.t("passenger"),
                        idx.parse::<usize>().unwrap_or(0) + 1
                    )));
                    previous = idx.into();
                }
                let kind = f["component"].as_str().unwrap_or("Text");
                let mut options = opts(&f["options"]);
                let mut label = plain(&f["title"]);
                if label.is_empty() {
                    label = if options.is_empty() {
                        key.into()
                    } else {
                        options
                            .iter()
                            .map(|o| o.1.as_str())
                            .collect::<Vec<_>>()
                            .join(" / ")
                    }
                }
                let required = list(&f["validation"])
                    .iter()
                    .any(|r| r["type"] == "required");
                if required {
                    label.push_str(" *");
                }
                let value = values.get(&name).cloned().unwrap_or_default();
                let row = match kind {
                    "PhoneNumber" => {
                        let country = format!("{name}:country");
                        let prefix = format!("{name}:prefix");
                        rows.push(Field::combo(
                            &country,
                            self.t("phoneCountry"),
                            self.countries.clone(),
                            values.get(&country).unwrap_or(&q.country),
                        ));
                        rows.push(Field::edit(
                            &prefix,
                            self.t("phonePrefix"),
                            values.get(&prefix).map(String::as_str).unwrap_or(
                                match q.country.as_str() {
                                    "IT" => "+39",
                                    "US" | "CA" => "+1",
                                    "GB" => "+44",
                                    "FR" => "+33",
                                    "DE" => "+49",
                                    _ => "+",
                                },
                            ),
                        ));
                        Field::edit(&name, &label, &value)
                    }
                    "Date" => {
                        let last = Local::now().year();
                        for (part, min, max) in [
                            ("day", 1, 31),
                            ("month", 1, 12),
                            ("year", last - 120, last + 25),
                        ] {
                            let id = format!("{name}:{part}");
                            let mut choices = vec![(String::new(), self.t("chooseValue").into())];
                            choices.extend(numbers(min, max));
                            rows.push(Field::combo(
                                &id,
                                &format!("{label} — {}", self.t(part)),
                                choices,
                                values.get(&id).map(String::as_str).unwrap_or(""),
                            ));
                        }
                        visible.push((*f, label));
                        continue;
                    }
                    _ if !options.is_empty()
                        || matches!(kind, "Country" | "CountryOfResidence" | "CountryState") =>
                    {
                        let default = if matches!(kind, "Country" | "CountryOfResidence") {
                            &*q.country
                        } else {
                            ""
                        };
                        if kind == "CountryState" {
                            let country = values
                                .get(&format!("{idx}.addressCountry-0"))
                                .unwrap_or(&q.country);
                            if !country.is_empty() && !states.contains_key(country) {
                                let data = self
                                    .get("/v1/country-states", &[("country", country.clone())])?;
                                states.insert(country.clone(), opts(&data));
                            }
                            options = states.get(country).cloned().unwrap_or_default();
                        } else if options.is_empty() {
                            options = self.countries.clone();
                        }
                        options.insert(0, (String::new(), self.t("chooseValue").into()));
                        let selected = values.get(&name).map(String::as_str).unwrap_or(default);
                        Field::combo(&name, &label, options, selected)
                    }
                    "Text"
                    | "TextInput"
                    | "Input"
                    | "Email"
                    | "DiscountCard"
                    | "TravelDocumentNumber" => Field::edit(&name, &label, &value),
                    _ if !required => continue,
                    _ => return Err("unsupportedForm".into()),
                };
                rows.push(if dependencies.contains(&name) {
                    row.react()
                } else {
                    row
                });
                visible.push((*f, label));
            }
            rows.push(Field::note(self.t("checkData")));
            rows.push(Field::button("send", self.t("sendData")));
            rows.push(Field::button("edit", self.t("editData")));
            let a = self.page(self.t("passengerData"), rows, &focus, "send")?;
            values.extend(a.values);
            focus = a.action.clone();
            if focus == "edit" {
                return Err("edit".into());
            }
            if focus != "send" {
                if focus.ends_with(".addressCountry-0") {
                    let prefix = focus.split('.').next().unwrap_or("");
                    for f in &fields {
                        let name = string(&f["name"]);
                        if name.starts_with(&format!("{prefix}."))
                            && f["component"] == "CountryState"
                        {
                            values.remove(&name);
                        }
                    }
                }
                continue;
            }
            let mut answers = json!({});
            for (f, label) in visible {
                let name = string(&f["name"]);
                let (idx, key) = name.split_once('.').ok_or("unsupportedForm")?;
                let value = values.get(&name).map(|s| s.trim()).unwrap_or("");
                let mut target = name.clone();
                let mut valid = true;
                let data = match f["component"].as_str() {
                    Some("PhoneNumber") if !value.is_empty() => {
                        let prefix = &values[&format!("{name}:prefix")];
                        valid = prefix.strip_prefix('+').is_some_and(|s| {
                            !s.is_empty() && s.len() <= 4 && s.bytes().all(|c| c.is_ascii_digit())
                        }) && value.bytes().all(|v| v.is_ascii_digit());
                        json!({"countryDiallingCode":prefix,"nationalNumber":value,"countryIsoCode":values[&format!("{name}:country")]})
                    }
                    Some("Date") => {
                        target = format!("{name}:day");
                        let date = |p: &str| {
                            values
                                .get(&format!("{name}:{p}"))
                                .and_then(|v| v.parse::<u32>().ok())
                        };
                        let d = date("year").and_then(|y| {
                            NaiveDate::from_ymd_opt(y as i32, date("month")?, date("day")?)
                        });
                        if let Some(d) = d {
                            if key.starts_with("dateOfBirth") {
                                valid = q.departure.years_since(d)
                                    == Some(q.ages[idx.parse::<usize>().map_err(|_| "invalid")?]);
                            }
                            json!(d.to_string())
                        } else {
                            valid = ["day", "month", "year"].iter().all(|p| {
                                values
                                    .get(&format!("{name}:{p}"))
                                    .is_none_or(String::is_empty)
                            });
                            Value::Null
                        }
                    }
                    _ => json!(value),
                };
                let empty = data.is_null() || data == "";
                if !valid
                    || empty
                        && list(&f["validation"])
                            .iter()
                            .any(|v| v["type"] == "required")
                {
                    msg = format!("{} — {}", label, self.t("invalidField"));
                    focus = target;
                    break;
                }
                if !empty {
                    answers[idx][key] = data;
                }
            }
            if !msg.is_empty() {
                continue;
            }
            match self.post(
                "/v1/booking/passengers",
                json!({"confirm":true,"answers":answers}),
            ) {
                Ok(_) => break,
                Err(err) if err == "HTTP 422" => {
                    msg = self.t("invalidField").into();
                    focus.clear();
                }
                Err(e) if matches!(e.as_str(), "closed" | "rewind" | "edit") => return Err(e),
                Err(_) => {
                    self.ok(
                        self.t("passengerData"),
                        self.t("submitUncertain"),
                        self.t("statusRefresh"),
                    )?;
                    break;
                }
            }
        }
        let mut attempt = 0;
        loop {
            let res = match self.get("/v1/booking/status", &[]) {
                Ok(d) => d,
                Err(e) if matches!(e.as_str(), "closed" | "rewind" | "edit") => return Err(e),
                Err(_) => {
                    self.ok(
                        self.t("passengerData"),
                        self.t("bookingStillWaiting"),
                        self.t("statusRefresh"),
                    )?;
                    continue;
                }
            };
            if res["price_change_confirmation_required"] == true {
                let a = self.page(
                    self.t("ferryPriceChanged"),
                    vec![
                        Field::note(&money(&res["total"], &q.currency)),
                        Field::button("ok", self.t("ferryAcceptPrice")),
                        Field::button("edit", self.t("editData")),
                    ],
                    "ok",
                    "ok",
                )?;
                if a.action != "ok" {
                    return Err("edit".into());
                }
                self.post(
                    "/v1/booking/confirm-price",
                    json!({"confirm":true,"expected_total":res["total"]}),
                )?;
            } else if res["payment_ready"] == true {
                return self.payment();
            } else if matches!(
                res["status"].as_str(),
                Some("FAILED" | "CANCELLED" | "EXPIRED" | "TIMEOUT")
            ) || res["checkout_state"] == "unavailable"
            {
                return Err("bookingUnavailable".into());
            } else if attempt >= 25 || res["checkout_state"] == "manual" {
                self.ok(
                    self.t("passengerData"),
                    self.t("bookingStillWaiting"),
                    self.t("statusRefresh"),
                )?;
                attempt = 0;
            } else {
                std::thread::sleep(Duration::from_secs(
                    res["recovery"]["retry_after_seconds"]
                        .as_u64()
                        .unwrap_or(2 + attempt / 5)
                        .clamp(2, 8),
                ));
                attempt += 1;
            }
        }
    }
}
const COUNTRY_CODES: &str = "AD AE AF AG AI AL AM AO AR AS AT AU AW AX AZ BA BB BD BE BF BG BH BI BJ BL BM BN BO BQ BR BS BT BW BY BZ CA CC CD CF CG CH CI CK CL CM CN CO CR CU CV CW CX CY CZ DE DJ DK DM DO DZ EC EE EG ER ES ET FI FJ FK FM FO FR GA GB GD GE GF GG GH GI GL GM GN GP GQ GR GT GU GW GY HK HN HR HT HU ID IE IL IM IN IO IQ IR IS IT JE JM JO JP KE KG KH KI KM KN KP KR KW KY KZ LA LB LC LI LK LR LS LT LU LV LY MA MC MD ME MF MG MH MK ML MM MN MO MP MQ MR MS MT MU MV MW MX MY MZ NA NC NE NF NG NI NL NO NP NR NU NZ OM PA PE PF PG PH PK PL PM PN PR PS PT PW PY QA RE RO RS RU RW SA SB SC SD SE SG SH SI SJ SK SL SM SN SO SR SS ST SV SX SY SZ TC TD TG TH TJ TK TL TM TN TO TR TT TV TW TZ UA UG UM US UY UZ VA VC VE VG VI VN VU WF WS XK YE YT ZA ZM ZW";
