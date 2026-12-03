use super::*;
impl Flow {
    pub(super) fn cart(&self) -> Result<(), String> {
        self.waiting()?;
        self.session.go("https://www.ticketone.it/")?;
        let cart = self.read_cart()?;
        let text = format!(
            "{}\n{}: {}\n{}: {:.2} EUR",
            self.t(if cart["authenticated"] == true {
                "signedIn"
            } else {
                "signedOut"
            }),
            self.t("tickets"),
            cart["count"],
            self.t("total"),
            cart["amountMilli"].as_i64().unwrap_or(0) as f64 / 1000.
        );
        if cart["count"].as_u64().unwrap_or(0) > 0 {
            let a = self.ask(
                self.t("cart"),
                vec![
                    Field::note(&text),
                    Field::button("checkout", self.t("checkout")),
                    Field::button("escape", self.t("back")),
                ],
                "escape",
                "checkout",
            )?;
            if a.action == "checkout" {
                return self.ticket(
                    "https://www.ticketone.it/checkout.html?affiliate=ITT&doc=cart&language=it",
                );
            };
            Ok(())
        } else {
            self.notice(&text)
        }
    }
    fn read_cart(&self) -> Result<Value, String> {
        self.session
            .js(include_str!("../../../assets/concerts/ticketone_cart.js"))?;
        for _ in 0..45 {
            let data = self.session.js("window.__sonarpadCart")?;
            if data["status"] == "ok" {
                return Ok(data);
            }
            if !data.is_null() {
                break;
            }
            self.session.wait_ms(200)
        }
        Err(self.t("unavailable").into())
    }
    pub(super) fn ticket(&self, url: &str) -> Result<(), String> {
        self.ticket_for_event(url, None)
    }
    pub(super) fn ticket_for_event(
        &self,
        url: &str,
        mut selected_event: Option<&str>,
    ) -> Result<(), String> {
        self.waiting()?;
        let mut native_login = url == "https://www.ticketone.it/dashboard/login";
        if native_login {
            // Enter through the same sign-in link as a visitor to the event.
            // TicketOne supplies the current identity-provider destination.
            self.session
                .go(selected_event.unwrap_or("https://www.ticketone.it/"))?;
            if self.read_cart().is_ok_and(|v| v["authenticated"] == true) {
                if selected_event.take().is_none() {
                    return self.notice(self.t("signedIn"));
                }
                native_login = false;
            } else {
                let mut opened = false;
                for _ in 0..15 {
                    if self.session.js(r#"location.origin === 'https://www.ticketone.it' && (() => {
                        const link = Array.from(document.querySelectorAll('a[href]')).find(a =>
                            ['https://www.ticketone.it','https://auth.ticketone.it'].includes(a.origin) &&
                            [a.textContent, a.getAttribute('aria-label'), a.title].some(t => t?.trim().toLowerCase() === 'accedi'));
                        if (!link) return false;
                        link.click(); return true;
                    })()"#)? == true {
                        opened = true;
                        break;
                    }
                    self.session.wait_ms(200);
                }
                if !opened {
                    self.session.go(url)?;
                }
            }
        } else {
            self.session.go(url)?;
        }
        let mut initial_quantity = true;
        let mut protection_default_applied = false;
        loop {
            let mut model = Value::Null;
            let mut checked_account = false;
            for _ in 0..45 {
                let raw = self.session.js(include_str!(
                    "../../../assets/concerts/ticketone_snapshot.js"
                ))?;
                model = serde_json::from_str(s(&raw)).unwrap_or_default();
                if model["status"] == "waiting"
                    && model["diagnostics"]["page"] == "account"
                    && !checked_account
                {
                    checked_account = true;
                    if self.read_cart().is_ok_and(|v| v["authenticated"] == true) {
                        if let Some(event) = selected_event.take() {
                            self.waiting()?;
                            self.session.go(event)?;
                            native_login = false;
                            continue;
                        }
                        return self.notice(self.t("signedIn"));
                    }
                    // A signed-out dashboard can still be redirecting to the
                    // identity provider. Read the new document before prompting.
                }
                if !matches!(s(&model["status"]), "" | "waiting") {
                    break;
                }
                self.session.wait_ms(250)
            }
            if model["status"] != "ready" {
                crate::log_debug(&format!(
                    "TicketOne accessible view: status={} page={} reason={}",
                    s(&model["status"]),
                    s(&model["diagnostics"]["page"]),
                    s(&model["diagnostics"]["reason"])
                ));
                if model["status"] == "security-check" {
                    self.session.observe_security_check();
                }
                let msg = self.t(match s(&model["status"]) {
                    "security-check" => "nativeUnavailable",
                    "access-denied" => "accessDenied",
                    _ => "nativeUnavailable",
                });
                let mut choices = vec![Field::note(msg), Field::button("refresh", self.t("retry"))];
                if !native_login {
                    choices.push(Field::button("site", self.t("websiteTitle")));
                }
                choices.push(Field::button("escape", self.t("back")));
                let a = self.ask("TicketOne", choices, "escape", "refresh")?;
                match a.action.as_str() {
                    "escape" => return Ok(()),
                    "site" => self.session.website()?,
                    _ => (),
                }
                continue;
            }
            if initial_quantity && model["stage"] == "event" {
                initial_quantity = false;
                if model["quantity"]["value"].as_i64().is_some_and(|v| v > 1)
                    && model["quantity"]["min"].as_i64() == Some(1)
                {
                    let req =
                        json!({"revision":model["revision"],"action":"quantity","quantity":1});
                    self.act(&req)?;
                    self.session.wait_ms(350);
                    continue;
                }
            }
            if let Some(id) = model["withoutProtection"]
                .as_str()
                .filter(|_| !protection_default_applied)
            {
                protection_default_applied = true;
                let req =
                    json!({"revision":model["revision"],"action":"change","values":{(id):true}});
                self.act(&req)?;
                self.session.wait_ms(350);
                continue;
            }
            let mut fields = Vec::new();
            let digit_names = [
                "first digit",
                "second digit",
                "third digit",
                "fourth digit",
                "fifth digit",
                "sixth digit",
            ];
            let otp: Vec<_> = digit_names
                .iter()
                .filter_map(|n| {
                    list(&model["fields"])
                        .iter()
                        .find(|f| f["secret"] == true && s(&f["label"]).eq_ignore_ascii_case(n))
                        .map(|f| s(&f["id"]))
                })
                .collect();
            if model["stage"] == "event" {
                fields.push(Field::note(self.t("bestSeatHelp")));
            }
            for item in list(&model["unavailableCategories"]) {
                fields.push(Field::note(&format!(
                    "{} — {}",
                    s(&item["category"]),
                    s(&item["message"])
                )));
            }
            for key in ["errors", "summary", "notices", "unavailableCategories"] {
                for msg in list(&model[key]) {
                    if let Some(text) = msg.as_str() {
                        fields.push(Field::note(text))
                    }
                }
            }
            for f in list(&model["fields"])
                .iter()
                .filter(|f| f["enabled"] == true)
            {
                let (id, label) = (s(&f["id"]), s(&f["label"]));
                if otp.len() == 6 && otp.contains(&id) {
                    if id == otp[0] {
                        fields.push(Field::secret("otp", self.t("otpHeading")))
                    }
                    continue;
                }
                fields.push(match s(&f["kind"]) {
                    "checkbox" | "radio" => Field::check(id, label, f["value"] == true).react(),
                    "select" => Field::combo(
                        id,
                        label,
                        list(&f["options"])
                            .iter()
                            .map(|o| (s(&o["value"]).into(), s(&o["label"]).into()))
                            .collect(),
                        s(&f["value"]),
                    )
                    .react(),
                    _ if f["secret"] == true => Field::secret(id, label),
                    _ => Field::edit(id, label, s(&f["value"])),
                });
            }
            if let (Some(min), Some(max)) = (
                model["quantity"]["min"].as_i64(),
                model["quantity"]["max"].as_i64(),
            ) {
                let opts: Options = (min..=max.min(100))
                    .map(|n| (n.to_string(), n.to_string()))
                    .collect();
                fields.push(
                    Field::combo(
                        "quantity",
                        self.t("tickets"),
                        opts,
                        &model["quantity"]["value"].to_string(),
                    )
                    .react(),
                );
            }
            let mut submit = "";
            for act in list(&model["actions"])
                .iter()
                .filter(|a| a["enabled"] == true)
            {
                let id = s(&act["id"]);
                if submit.is_empty() && act["submit"] == true {
                    submit = id
                }
                fields.push(Field::button(id, s(&act["label"])));
            }
            let cookies=self.session.js("[...document.querySelectorAll('#cmpbox,#onetrust-banner-sdk,#CybotCookiebotDialog')].some(e=>e.getClientRects().length && getComputedStyle(e).visibility!=='hidden' && !e.closest('[hidden],.hidden'))")?==true;
            if cookies {
                fields.push(Field::check("cookies", self.t("acceptCookies"), true));
            }
            fields.push(Field::button("refresh", self.t("retry")));
            fields.push(Field::button("escape", self.t("back")));
            if matches!(s(&model["stage"]), "event" | "review" | "error") {
                fields.push(Field::note(self.t("help")));
            }
            if !native_login && model["stage"] != "login" {
                fields.push(Field::button(
                    "site",
                    self.t(if model["paypal"] == true {
                        "paypalContinue"
                    } else {
                        "websiteTitle"
                    }),
                ));
            }
            let heading = if model["stage"] == "event" && !s(&model["eventTitle"]).is_empty() {
                s(&model["eventTitle"])
            } else {
                s(&model["title"])
            };
            let focus = if otp.len() == 6 { "otp" } else { "" };
            let a = self.ask(heading, fields, focus, submit)?;
            if a.action == "site" {
                self.session.website()?;
                continue;
            }
            if a.action == "escape" {
                return Ok(());
            }
            if a.action == "refresh" {
                continue;
            }
            let mut values = serde_json::Map::new();
            for f in list(&model["fields"]) {
                let id = s(&f["id"]);
                if let Some(v) = a.values.get(id) {
                    let val = if matches!(s(&f["kind"]), "checkbox" | "radio") {
                        json!(v == "1")
                    } else {
                        json!(v)
                    };
                    if val != f["value"] {
                        values.insert(id.into(), val);
                    }
                }
            }
            if let Some(code) = a.values.get("otp").filter(|v| !v.is_empty()) {
                if code.len() != 6 || !code.bytes().all(|b| b.is_ascii_digit()) {
                    self.notice(self.t("otpHeading"))?;
                    continue;
                }
                for (id, digit) in otp.iter().zip(code.chars()) {
                    values.insert((*id).into(), json!(digit.to_string()));
                }
            }
            let action = if list(&model["fields"]).iter().any(|f| f["id"] == a.action) {
                "change"
            } else {
                &a.action
            };
            let req = json!({"revision":model["revision"],"action":action,"values":values,"quantity":value(&a.values,"quantity").parse::<i64>().ok(),"acceptCookies":value(&a.values,"cookies")=="1"});
            self.waiting()?;
            let adding = list(&model["actions"])
                .iter()
                .any(|act| act["id"] == a.action && act["cart"] == true);
            let before = if adding {
                self.read_cart().ok().and_then(|v| v["count"].as_u64())
            } else {
                None
            };
            self.act(&req)?;
            self.session.wait_ms(1700);
            let reply = self.session.js("window.__sonarpadReply")?;
            if adding
                && reply.as_str().is_none_or(|status| status == "submitted")
                && self
                    .session
                    .js("location.origin === 'https://www.ticketone.it'")?
                    == true
            {
                // Check the outcome before interpreting a transient site overlay.
                // Returning from the official page only reads the cart; it never
                // resubmits the selected tickets.
                loop {
                    let mut confirmed = None;
                    let mut last_count = None;
                    for attempt in 0..4 {
                        if let Ok(cart) = self.read_cart()
                            && let Some(count) = cart["count"].as_u64()
                        {
                            last_count = Some(count);
                            if before.is_some_and(|n| count > n) {
                                confirmed =
                                    Some((count, cart["amountMilli"].as_i64().unwrap_or(0)));
                                break;
                            }
                        }
                        if attempt < 3 {
                            self.session.wait_ms(500);
                        }
                    }
                    if let Some((count, amount)) = confirmed {
                        let a = self.ask(
                            self.t("cart"),
                            vec![
                                Field::note(&format!(
                                    "{}: {} — {}: {:.2} EUR",
                                    self.t("tickets"),
                                    count,
                                    self.t("total"),
                                    amount as f64 / 1000.
                                )),
                                Field::button("checkout", self.t("checkout")),
                                Field::button("escape", self.t("back")),
                            ],
                            "escape",
                            "checkout",
                        )?;
                        if a.action != "checkout" {
                            return Ok(());
                        }
                        self.session.go("https://www.ticketone.it/checkout.html?affiliate=ITT&doc=cart&language=it")?;
                        break;
                    }
                    if self.session.js("location.pathname.startsWith('/event/')")? != true {
                        break;
                    }
                    let mut status = self.t("actionUncertain").to_owned();
                    if let Some(count) = last_count {
                        status.push_str(&format!("\n{}: {}", self.t("tickets"), count));
                    }
                    let a = self.ask(
                        "TicketOne",
                        vec![
                            Field::note(&status),
                            Field::button("refresh", self.t("cart")),
                            Field::button("site", self.t("websiteTitle")),
                            Field::button("escape", self.t("back")),
                        ],
                        "site",
                        "site",
                    )?;
                    match a.action.as_str() {
                        "escape" => return Ok(()),
                        "site" => self.session.website()?,
                        _ => (),
                    }
                }
            }
            if let Some(status) = reply.as_str()
                && !matches!(status, "submitted" | "changed")
            {
                self.notice(&format!("TicketOne — {status}"))?
            }
        }
    }
    fn act(&self, req: &Value) -> Result<(), String> {
        let script = format!(
            "if (['https://www.ticketone.it','https://auth.ticketone.it'].includes(location.origin)) {{window.__sonarpadReply=null;window.__sonarpadTicketOneUi?.run({req}).then(v=>window.__sonarpadReply=v.status)}}"
        );
        self.session.js(&script)?;
        Ok(())
    }
}
