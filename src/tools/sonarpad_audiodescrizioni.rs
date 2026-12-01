use serde::Deserialize;

const SONARPAD_AUDIO_DESCRIPTIONS_API_URL: &str =
    "https://www.nicofranca.it/index.php?api=sonarpad";
const PAGE_SIZE: usize = 50;

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct CatalogItem {
    #[serde(rename = "type", default)]
    pub(crate) item_type: String,
    #[serde(default)]
    pub(crate) title: String,
    #[serde(default)]
    pub(crate) path: String,
    #[serde(default)]
    pub(crate) modified_at: Option<String>,
    #[serde(default)]
    pub(crate) filename: String,
    #[serde(default)]
    pub(crate) download_filename: String,
    #[serde(default)]
    pub(crate) parent: String,
    #[serde(default)]
    pub(crate) plot: String,
    #[serde(default)]
    pub(crate) download_url: String,
    #[serde(default)]
    pub(crate) stream_url: Option<String>,
}

impl CatalogItem {
    pub(crate) fn is_folder(&self) -> bool {
        self.item_type.eq_ignore_ascii_case("folder")
    }

    pub(crate) fn is_playable_file(&self) -> bool {
        self.item_type.eq_ignore_ascii_case("file")
            && self
                .stream_url
                .as_deref()
                .is_some_and(|url| !url.trim().is_empty())
    }

    pub(crate) fn is_catalog_entry(&self) -> bool {
        self.is_folder() || self.is_playable_file()
    }

    pub(crate) fn stable_key(&self) -> String {
        if !self.path.trim().is_empty() {
            self.path.clone()
        } else if !self.download_url.trim().is_empty() {
            self.download_url.clone()
        } else {
            self.title.clone()
        }
    }

    pub(crate) fn suggested_download_name(&self) -> String {
        for candidate in [&self.download_filename, &self.filename] {
            let trimmed = candidate.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }

        let title = self.title.trim();
        if title.is_empty() {
            "audiodescrizione_sonarpad.mp3".to_string()
        } else {
            let mut safe = title
                .chars()
                .map(|ch| match ch {
                    '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
                    _ => ch,
                })
                .collect::<String>();
            safe = safe.trim().trim_matches('.').to_string();
            if safe.is_empty() {
                "audiodescrizione_sonarpad.mp3".to_string()
            } else if std::path::Path::new(&safe).extension().is_some() {
                safe
            } else {
                format!("{safe}.mp3")
            }
        }
    }
}

#[derive(Debug, Deserialize)]
struct ApiResponse {
    #[serde(default)]
    ok: bool,
    #[serde(default)]
    message: String,
    #[serde(default)]
    items: Vec<CatalogItem>,
    total: Option<usize>,
    offset: Option<usize>,
}

#[derive(Clone)]
pub(crate) enum CatalogRequest {
    Recent,
    Folder(String),
    Search(String),
}

pub(crate) struct CatalogPage {
    pub(crate) total: Option<usize>,
    pub(crate) items: Vec<CatalogItem>,
    pub(crate) next_offset: Option<usize>,
}

pub(crate) fn is_title_initial(query: &str) -> bool {
    let mut letters = query.trim().chars();
    letters.next().is_some_and(char::is_alphabetic) && letters.next().is_none()
}

impl CatalogRequest {
    fn body(&self, offset: usize) -> serde_json::Value {
        let mut body = serde_json::json!({
            "show_branding": false, "limit": PAGE_SIZE, "offset": offset, "sort": "alpha"
        });
        match self {
            Self::Recent => {
                body["action"] = "recent".into();
                body["sort"] = "recent".into();
                body["group_recent_folders"] = true.into();
            }
            Self::Folder(path) if path.is_empty() => body["action"] = "catalog".into(),
            Self::Folder(path) => {
                body["action"] = "folder".into();
                body["folder"] = path.as_str().into();
            }
            Self::Search(query) => {
                body["action"] = if is_title_initial(query) {
                    "title_prefix"
                } else {
                    "search"
                }
                .into();
                body["q"] = query.trim().into();
            }
        }
        body
    }

    pub(crate) fn load(&self, offset: usize) -> Result<CatalogPage, String> {
        let code = crate::settings::load_saved_rai_luce_code()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            "Codice Sonarpad mancante: inseriscilo nelle opzioni prima di aprire le audiodescrizioni."
                .to_string()
        })?;

        let authorization = format!("X-Sonarpad-Password: {code}");
        let headers = [
            "Content-Type: application/json",
            "Accept: application/json",
            authorization.as_str(),
        ];
        let bytes = crate::curl_client::CurlClient::post_form_impersonated(
            SONARPAD_AUDIO_DESCRIPTIONS_API_URL,
            &self.body(offset).to_string(),
            &headers,
        )
        .map_err(|err| format!("Impossibile contattare il catalogo Sonarpad: {err}"))?;
        let page: ApiResponse = serde_json::from_slice(&bytes)
            .map_err(|err| format!("Risposta non valida dal catalogo Sonarpad: {err}"))?;
        page.into_page(offset)
    }
}

impl ApiResponse {
    fn into_page(self, offset: usize) -> Result<CatalogPage, String> {
        if !self.ok {
            return Err(if self.message.trim().is_empty() {
                "Il catalogo Sonarpad ha rifiutato la richiesta.".to_string()
            } else {
                self.message
            });
        }
        if self.offset.is_some_and(|value| value != offset) {
            return Err("Il catalogo Sonarpad ha restituito una pagina inattesa.".into());
        }
        let count = self.items.len();
        let end = offset + count;
        let has_more = count > 0 && self.total.map_or(count == PAGE_SIZE, |total| end < total);
        Ok(CatalogPage {
            total: self.total,
            items: self
                .items
                .into_iter()
                .filter(CatalogItem::is_catalog_entry)
                .collect(),
            next_offset: has_more.then_some(end),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_uses_title_prefix_only_for_a_single_letter() {
        for (query, action) in [
            ("P", "title_prefix"),
            (" \u{e8} ", "title_prefix"),
            ("paludi", "search"),
            ("3", "search"),
        ] {
            let body = CatalogRequest::Search(query.into()).body(50);
            assert_eq!(body["action"], action);
            assert_eq!(body["q"], query.trim());
            assert_eq!(body["offset"], 50);
        }
    }

    #[test]
    fn offsets_count_raw_entries_before_filtering() {
        let raw: ApiResponse = serde_json::from_value(serde_json::json!({"ok":true,"offset":50,"total":54,"items":[{},{"type":"folder","title":"Serie"}]})).expect("page");
        let page = raw.into_page(50).expect("valid offset");
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.next_offset, Some(52));
    }

    #[test]
    #[ignore = "Requires the live catalog and a configured Sonarpad code"]
    fn live_catalog_global_search_and_pagination() {
        let recent = CatalogRequest::Recent.load(0).expect("recent");
        assert_eq!(recent.items.len(), PAGE_SIZE);
        let search = CatalogRequest::Search("Le paludi della morte".into())
            .load(0)
            .expect("search");
        assert!(search.items.iter().any(|item| item.is_playable_file()
            && item.title.to_lowercase().contains("le paludi della morte")));
        for request in [
            CatalogRequest::Folder(String::new()),
            CatalogRequest::Search("stagione".into()),
        ] {
            let first = request.load(0).expect("first page");
            let second = request
                .load(first.next_offset.expect("another page"))
                .expect("second page");
            assert!(!second.items.is_empty());
            assert!(
                second
                    .items
                    .iter()
                    .all(|item| !first.items.iter().any(|other| other.path == item.path))
            );
        }
    }

    #[test]
    fn suggested_download_name_prefers_server_filename() {
        let item = CatalogItem {
            item_type: "file".to_string(),
            title: "Titolo".to_string(),
            path: String::new(),
            modified_at: None,
            filename: "origine.mp4".to_string(),
            download_filename: "film.mp4".to_string(),
            parent: String::new(),
            plot: String::new(),
            download_url: String::new(),
            stream_url: Some("https://example.invalid/stream".to_string()),
        };
        assert_eq!(item.suggested_download_name(), "film.mp4");
    }
}
