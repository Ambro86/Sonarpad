use super::journey::Query;
use super::*;
impl Flow {
    fn model(&mut self) -> TravelResult<Value> {
        let mut term = String::new();
        'search: loop {
            let a = self.page(
                self.t("ferryModels"),
                vec![
                    Field::edit("q", self.t("ferryModelHelp"), &term),
                    Field::button("search", self.t("search")),
                ],
                "q",
                "search",
            )?;
            term = a.values["q"].trim().to_owned();
            let mut n = 1;
            loop {
                let data = self.get(
                    "/v1/ferry/vehicle-models",
                    &[("q", term.clone()), ("page", n.to_string())],
                )?;
                let items = list(&data["items"]);
                let opts = items
                    .iter()
                    .enumerate()
                    .map(|(i, m)| {
                        (
                            i.to_string(),
                            format!(
                                "{} — {} × {} cm",
                                model_name(m),
                                string(&m["dimensions"]["length"]),
                                string(&m["dimensions"]["height"])
                            ),
                        )
                    })
                    .collect();
                let mut actions = vec![("search", self.t("search"))];
                if n > 1 {
                    actions.push(("prev", self.t("previous")));
                }
                if n < data["pagination"]["totalPages"].as_u64().unwrap_or(1) {
                    actions.push(("next", self.t("next")));
                }
                let choice = self.choose(self.t("ferryModels"), opts, &actions, "")?;
                match choice.as_str() {
                    "search" => continue 'search,
                    "prev" => n -= 1,
                    "next" => n += 1,
                    k => {
                        return items
                            .get(k.parse::<usize>().map_err(|_| "invalid")?)
                            .cloned()
                            .ok_or("invalid".into());
                    }
                }
            }
        }
    }
    pub fn ferry(&mut self, offer: &str, q: &Query) -> TravelResult<Option<Value>> {
        let args = [("offer_choice", offer.to_owned())];
        let data = self.get("/v1/ferry/accommodations", &args)?;
        let v = self.get("/v1/ferry/vehicles", &args)?;
        let available = list(&v["vehicles"]["vehicleClasses"])
            .iter()
            .any(|v| v["type"] == "CAR" && v["isSoldOut"] != true);
        let seating = &data["seatingOption"];
        let mut opts = Vec::new();
        for c in list(&seating["seatingCategories"]) {
            for item in list(&c["options"]) {
                if item["key"] != "any"
                    && !item["key"].is_null()
                    && item["isSoldOut"] != true
                    && item["maxQuantity"].as_u64().unwrap_or(0) > 0
                {
                    opts.push((
                        item,
                        format!(
                            "{} — {} — {}",
                            string(&c["name"]),
                            string(&item["name"]),
                            money(&item["price"], &q.currency)
                        ),
                    ));
                }
            }
        }
        let mut values = Values::new();
        let mut model = Value::Null;
        let mut focus = String::new();
        let mut warning = String::new();
        loop {
            let mut rows = vec![Field::note(self.t("ferryAllocation"))];
            if !warning.is_empty() {
                rows.push(Field::note(&warning));
                warning.clear();
            }
            for (opt, label) in &opts {
                let key = string(&opt["key"]);
                rows.push(Field::combo(
                    &key,
                    label,
                    numbers(
                        0,
                        opt["maxQuantity"]
                            .as_u64()
                            .unwrap_or(0)
                            .min(q.ages.len() as u64) as i32,
                    ),
                    values.get(&key).map(String::as_str).unwrap_or("0"),
                ));
            }
            if !data["fareTerms"].is_null() {
                rows.push(Field::note(&plain(&data["fareTerms"])));
            }
            let car = values.get("car").is_some_and(|v| v == "1");
            if available {
                rows.push(Field::check("car", self.t("ferryCar"), car).react());
            }
            if car {
                rows.push(Field::button(
                    "model",
                    if model.is_null() {
                        self.t("ferryModels").into()
                    } else {
                        format!(
                            "{} — {} × {} cm",
                            model_name(&model),
                            string(&model["dimensions"]["length"]),
                            string(&model["dimensions"]["height"])
                        )
                    }
                    .as_str(),
                ));
                rows.push(Field::edit(
                    "plate",
                    self.t("ferryPlate"),
                    values.get("plate").map(String::as_str).unwrap_or(""),
                ));
                rows.push(Field::check(
                    "confirm",
                    self.t("ferryDimensions"),
                    values.get("confirm").is_some_and(|v| v == "1"),
                ));
            }
            rows.push(Field::button("preview", self.t("ferryPreview")));
            rows.push(Field::button("edit", self.t("editData")));
            let a = self.page(self.t("ferryAccommodation"), rows, &focus, "preview")?;
            values.extend(a.values);
            focus = a.action.clone();
            match a.action.as_str() {
                "edit" => return Err("edit".into()),
                "car" => continue,
                "model" => {
                    model = self.model()?;
                    values.remove("confirm");
                    continue;
                }
                _ => {}
            }
            let items = opts
                .iter()
                .filter_map(|(o, _)| {
                    let k = string(&o["key"]);
                    let n = values.get(&k)?.parse::<usize>().ok()?;
                    (n > 0).then(|| json!({"id":k,"quantity":n}))
                })
                .collect::<Vec<_>>();
            if items.is_empty() && seating["required"] != true && !car {
                return Ok(None);
            }
            if (seating["required"] == true || !items.is_empty())
                && (items
                    .iter()
                    .map(|v| v["quantity"].as_u64().unwrap_or(0))
                    .sum::<u64>()
                    != q.ages.len() as u64
                    || seating["singleOptionSelection"] == true && items.len() != 1)
            {
                warning = self.t("ferrySelectionHelp").into();
                continue;
            }
            let mut body = json!({"offer_choice":offer,"items":items});
            if car {
                let plate = values["plate"].trim();
                if model.is_null()
                    || values["confirm"] != "1"
                    || !(2..=20).contains(&plate.len())
                    || !plate
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b' ' | b'-'))
                {
                    warning = self.t("ferrySelectionHelp").into();
                    continue;
                }
                body["vehicle"] = json!({"model_id":model["id"],"registration_plate":plate,"confirm_dimensions":true});
            }
            loop {
                let preview = self.post("/v1/ferry/accommodations/preview", body.clone())?;
                if preview["needs_vehicle_category"] == true {
                    let cat = self.pick("ferryCar", list(&preview["vehicle_options"]), |v| {
                        format!(
                            "{} — {} — {}",
                            string(&v["classLabel"]),
                            string(&v["dimensionsLabel"]),
                            money(&v["price"], &q.currency)
                        )
                    })?;
                    body["vehicle"]["category"] = cat["externalCode"].clone();
                    continue;
                }
                let token = preview["selection_token"].clone();
                if token.is_null() {
                    return Err("invalid".into());
                }
                let mut summary = Vec::new();
                for item in list(&preview["quote"]["selected_items"]) {
                    let label = opts
                        .iter()
                        .find(|(o, _)| o["key"] == item["id"])
                        .map(|(o, _)| string(&o["name"]))
                        .unwrap_or_default();
                    summary.push(format!(
                        "{} × {} — {}",
                        string(&item["quantity"]),
                        label,
                        money(&item["price"], &q.currency)
                    ));
                }
                for (k, l) in [
                    ("seating_price", "ferrySupplement"),
                    ("vehicle_price", "ferryCar"),
                ] {
                    if let Some(v) = preview["quote"].get(k) {
                        summary.push(format!("{} — {}", self.t(l), money(v, &q.currency)));
                    }
                }
                summary.push(self.t("ferryPriceNotice").into());
                self.ok(
                    self.t("ferryReview"),
                    &summary.join("\n"),
                    self.t("ferryConfirm"),
                )?;
                return Ok(Some(token));
            }
        }
    }
}
fn model_name(v: &Value) -> String {
    ["brand", "model", "year"].map(|k| string(&v[k])).join(" ")
}
