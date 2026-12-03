use super::*;
fn normalized(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}
impl Flow {
    pub(super) fn contacts(&self, m: &Market, e: &Value) -> Result<(), String> {
        let directory: Value =
            serde_json::from_str(include_str!("../../../assets/concerts/contacts.json"))
                .map_err(|e| e.to_string())?;
        let profiles = list(&directory[&m.country]);
        let location = &e["typeAttributes"]["liveEntertainment"]["location"];
        let venue = normalized(s(&location["name"]));
        let city = normalized(s(&location["city"]));
        let mut selected = profiles.iter().position(|p| {
            list(&p["aliases"])
                .iter()
                .any(|a| normalized(s(a)) == venue)
                && list(&p["cities"]).iter().any(|c| normalized(s(c)) == city)
        });
        let mut organiser = String::new();
        if m.country == "IT" {
            self.waiting()?;
            self.session.go(s(&e["link"]))?;
            let value=self.session.js("location.origin === 'https://www.ticketone.it' ? document.querySelector('[data-qa=promoter-address]')?.innerText : ''")?;
            organiser = s(&value).to_owned();
            let name = normalized(organiser.split(',').next().unwrap_or(""));
            selected = profiles.iter().position(|p| {
                list(&p["aliases"]).iter().any(|alias| {
                    ["", "srl", "spa", "srls"]
                        .iter()
                        .any(|suffix| name == format!("{}{suffix}", normalized(s(alias))))
                })
            });
        }
        loop {
            let mut f = vec![
                Field::note(&event_label(e)),
                Field::note(self.t("disabilityHelp")),
                Field::note(self.t("disabilityConditions")),
            ];
            if selected.is_none() {
                f.push(Field::note(self.t(match m.country.as_str() {
                    "IT" => "disabilityUnknownOrganiser",
                    "DE" => "disabilityDeUnknown",
                    "AT" => "disabilityAtUnknown",
                    "FR" => "disabilityFrUnknown",
                    "ES" => "disabilityEsUnknown",
                    "GB" => "disabilityGbUnknown",
                    _ => "disabilityInternationalUnknown",
                })));
            }
            if !organiser.is_empty() {
                f.push(Field::note(&organiser))
            }
            let mut links = Vec::new();
            if let Some(p) = selected.and_then(|i| profiles.get(i)) {
                f.push(Field::note(s(&p["name"])));
                if p["name"] == "Vivo Concerti" {
                    f.push(Field::note(self.t("disabilityVivoHelp")));
                    f.push(Field::note(self.t("disabilityCalendarHelp")));
                    links.push((
                        self.t("disabilityCalendar").into(),
                        "https://www.mani-amiche.it/agenda.php".into(),
                    ));
                }
                if let Some(key) = p["guidance"].as_str() {
                    f.push(Field::note(self.t(key)))
                }
                links.push((
                    self.t("disabilityOfficialInstructions").to_owned(),
                    s(&p["instructions"]).to_owned(),
                ));
                for (k, scheme) in [("emails", "mailto"), ("phones", "tel")] {
                    for v in list(&p[k]) {
                        links.push((s(v).into(), format!("{scheme}:{}", s(v))))
                    }
                }
            }
            if m.country == "IT" {
                links.push((
                    self.t("disabilityDirectory").into(),
                    "https://www.ticketone.it/campaign/diversamente-abili/".into(),
                ));
            }
            for (i, (label, _)) in links.iter().enumerate() {
                f.push(Field::button(&format!("link{i}"), label));
            }
            f.push(Field::button("choose", self.t("disabilityChooseOrganiser")));
            f.push(Field::button(
                "event",
                self.t(if m.country == "IT" {
                    "disabilityReadOrganiser"
                } else {
                    "disabilityOpenEvent"
                }),
            ));
            f.push(Field::note(self.t("disabilityRequestNotice")));
            f.push(Field::button("escape", self.t("back")));
            let a = self.ask(self.t("disabilityTitle"), f, "choose", "choose")?;
            match a.action.as_str() {
                "escape" => return Ok(()),
                "event" => {
                    let url = s(&e["link"]);
                    if m.country == "IT" {
                        self.session.go(url)?;
                        self.session.website()?;
                    } else {
                        crate::audio_utils::open_url_in_browser(url)?
                    }
                }
                "choose" => {
                    let opts = profiles
                        .iter()
                        .enumerate()
                        .map(|(i, p)| (i.to_string(), s(&p["name"]).to_owned()))
                        .collect();
                    let a = self.ask(
                        self.t("disabilityChooseOrganiser"),
                        vec![
                            Field::combo(
                                "profile",
                                self.t("disabilityChooseOrganiser"),
                                opts,
                                &selected.unwrap_or(0).to_string(),
                            ),
                            Field::button("ok", "OK"),
                            Field::button("escape", self.t("back")),
                        ],
                        "profile",
                        "ok",
                    )?;
                    if a.action == "ok" {
                        selected = value(&a.values, "profile").parse().ok()
                    }
                }
                key => {
                    if let Some((_, url)) = key
                        .strip_prefix("link")
                        .and_then(|v| v.parse::<usize>().ok())
                        .and_then(|i| links.get(i))
                    {
                        crate::audio_utils::open_url_in_browser(url)?
                    }
                }
            }
        }
    }
}
