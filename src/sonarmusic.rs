//! SonarMusic catalog client and native/PHP/yt-dlp search routing.
use serde_json::Value;
use std::collections::HashSet;
use std::sync::OnceLock;
use std::time::Duration;

pub const ENDPOINT: &str = "https://sonarpad.com/api/youtube_music_resolve.php";
pub const TYPES: &[&str] = &["all", "song", "album", "artist", "playlist", "video"];

pub fn search_type_index(saved: &str) -> usize {
    TYPES.iter().position(|kind| *kind == saved).unwrap_or(0)
}

pub fn label(locale: &str, key: &str) -> String {
    static LABELS: OnceLock<Value> = OnceLock::new();
    let data = LABELS.get_or_init(|| {
        serde_json::from_str(include_str!("sonarmusic_labels.json")).unwrap_or(Value::Null)
    });
    data[locale][key]
        .as_str()
        .or_else(|| data["en"][key].as_str())
        .unwrap_or(key)
        .to_owned()
}
fn string(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or_default().trim().to_owned()
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub kind: String,
    pub id: String,
    pub title: String,
    pub video_id: String,
    pub browse_id: String,
    pub params: String,
    pub artist: String,
    pub duration: String,
    pub subtitle: String,
    pub views: String,
    pub available: bool,
}
impl Item {
    pub fn parse(v: &Value) -> Option<Self> {
        let video_id = string(v, "video_id");
        let id = string(v, "id");
        let id = if id.is_empty() { video_id.clone() } else { id };
        if id.is_empty() {
            return None;
        }
        let title = string(v, "title");
        Some(Self {
            kind: string(v, "kind"),
            title: if title.is_empty() { id.clone() } else { title },
            id,
            video_id,
            browse_id: string(v, "browse_id"),
            params: string(v, "browse_params"),
            artist: string(v, "artist"),
            duration: string(v, "duration"),
            subtitle: string(v, "subtitle"),
            views: v
                .get("views")
                .or_else(|| v.get("view_count"))
                .map(|v| {
                    v.as_str()
                        .map(str::to_owned)
                        .or_else(|| v.as_u64().map(|n| n.to_string()))
                        .unwrap_or_default()
                })
                .unwrap_or_default(),
            available: v["available"] != false,
        })
    }
    pub fn playable(&self) -> bool {
        self.available
            && matches!(self.kind.as_str(), "song" | "video" | "episode")
            && valid_video_id(&self.video_id)
    }
    pub fn watch_url(&self) -> Option<String> {
        self.playable()
            .then(|| format!("https://www.youtube.com/watch?v={}", self.video_id))
    }
    /// Public share link for a song, album, artist or playlist.
    pub fn share_url(&self) -> Option<String> {
        if let Some(url) = self.watch_url() {
            return Some(url);
        }
        let Request::Browse { id, .. } = self.browse_request()? else {
            return None;
        };
        if id.is_empty()
            || !id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return None;
        }
        if let Some(list) = id.strip_prefix("VL") {
            if list.is_empty() {
                return None;
            }
            return Some(format!("https://music.youtube.com/playlist?list={list}"));
        }
        if id.starts_with("UC") {
            return Some(format!("https://music.youtube.com/channel/{id}"));
        }
        Some(format!("https://music.youtube.com/browse/{id}"))
    }

    pub fn browse_request(&self) -> Option<Request> {
        if !self.available
            || !matches!(
                self.kind.as_str(),
                "album" | "artist" | "playlist" | "collection" | "podcast"
            )
        {
            return None;
        }
        let id = if self.browse_id.is_empty() {
            &self.id
        } else {
            &self.browse_id
        };
        Some(Request::Browse {
            id: normalize_browse_id(id),
            params: self.params.clone(),
        })
    }
    /// Apply the selected search filter when opening a saved artist.
    /// Individual albums and tracks retain their normal open action.
    pub fn favorite_search(&self, kind: &str) -> Option<Request> {
        if self.available && self.kind == "artist" && kind != "all" {
            Request::search(&self.title, kind).ok()
        } else {
            None
        }
    }
    pub fn display(&self, locale: &str) -> String {
        if self.kind == "collection" && self.params == "albums" {
            return label(locale, "all_albums");
        }
        let language =
            serde_json::from_value::<crate::settings::Language>(serde_json::json!(locale))
                .unwrap_or(crate::settings::Language::English);
        let kind = label(locale, &self.kind);
        let metadata: Vec<_> = self
            .subtitle
            .split(['•', '·'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        let clock = if !self.duration.is_empty() {
            self.duration.as_str()
        } else {
            metadata
                .iter()
                .copied()
                .find(|s| crate::result_labels::clock_seconds(s).is_some())
                .unwrap_or_default()
        };
        let mut parts = Vec::new();
        let mut seen = HashSet::new();
        let mut append = |value: String| {
            let value = value.trim();
            if !value.is_empty() && seen.insert(value.to_lowercase()) {
                parts.push(value.to_owned());
            }
        };
        append(self.title.clone());
        if TYPES.contains(&self.kind.as_str()) {
            append(kind.clone());
        }
        append(self.artist.clone());
        if !clock.is_empty() {
            append(format!(
                "{} {}",
                crate::i18n::tr(language, "stream_audio.duration_label"),
                crate::result_labels::media_duration(clock, language)
            ));
        }
        for piece in metadata {
            if piece == clock
                || crate::result_labels::clock_seconds(piece).is_some()
                || piece.eq_ignore_ascii_case(&kind)
                || music_kind_descriptor(&self.kind, piece)
            {
                continue;
            }
            append(piece.into());
        }
        if !self.views.trim().is_empty() {
            let views = if self.views.parse::<u64>().is_ok() {
                format!(
                    "{} {}",
                    crate::i18n::tr(language, "stream_audio.views_label"),
                    self.views
                )
            } else {
                self.views.clone()
            };
            append(views);
        }
        parts.join(" — ")
    }

    fn key(&self) -> String {
        format!("{}:{}:{}", self.kind, self.id, self.params)
    }
}
fn valid_video_id(id: &str) -> bool {
    id.len() == 11
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}
fn normalize_browse_id(id: &str) -> String {
    if ["VL", "MPRE", "MPAD", "UC", "MPSP", "MPED"]
        .iter()
        .any(|p| id.starts_with(p))
    {
        id.into()
    } else {
        format!("VL{id}")
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    Search { query: String, kind: String },
    Browse { id: String, params: String },
}
impl Request {
    pub fn search(query: &str, kind: &str) -> Result<Self, String> {
        if query.trim().is_empty() {
            return Err("Empty search".into());
        }
        if !TYPES.contains(&kind) {
            return Err("Invalid search type".into());
        }
        Ok(Self::Search {
            query: query.trim().into(),
            kind: kind.into(),
        })
    }
    pub fn collection(&self) -> bool {
        matches!(self,Self::Browse{id,..} if id.starts_with("MPRE") || id.starts_with("VL"))
    }
    pub fn parameters(&self, token: Option<&str>, page: usize) -> Vec<(String, String)> {
        let mut p = match self {
            Self::Search { query, kind } => {
                vec![("q".into(), query.clone()), ("type".into(), kind.clone())]
            }
            Self::Browse { id, params } => {
                let mut p = vec![("browse".into(), id.clone())];
                if !params.is_empty() {
                    p.push(("params".into(), params.clone()));
                }
                p
            }
        };
        p.push(("page".into(), page.max(1).to_string()));
        if let Some(token) = token.filter(|t| !t.is_empty()) {
            p.push(("token".into(), token.into()));
        }
        p
    }
}
#[derive(Clone, Debug, Default)]
pub struct Page {
    pub items: Vec<Item>,
    pub next: Option<String>,
}
impl Page {
    pub fn parse(data: &Value, collection: bool) -> Result<Self, String> {
        if data["ok"] != true {
            return Err(format!("SonarMusic: {}", string(data, "error")));
        }
        let mut items = Vec::new();
        let mut seen = HashSet::new();
        let mut add = |v: &Value| {
            if let Some(rows) = v.as_array() {
                for row in rows {
                    if let Some(item) = Item::parse(row)
                        && seen.insert(item.key())
                    {
                        items.push(item);
                    }
                }
            }
        };
        add(&data["items"]);
        // Album recommendations must never become the selected album's tracks.
        if !collection && let Some(sections) = data["sections"].as_array() {
            for section in sections {
                add(&section["items"]);
            }
        }
        let next = string(data, "next_token");
        Ok(Self {
            items,
            next: (!next.is_empty()).then_some(next),
        })
    }
    #[cfg(test)]
    pub fn append(&mut self, other: Self) {
        let mut seen: HashSet<_> = self.items.iter().map(Item::key).collect();
        self.items
            .extend(other.items.into_iter().filter(|i| seen.insert(i.key())));
        // A broken server returning the same continuation must not loop forever.
        self.next = if self.next == other.next {
            None
        } else {
            other.next
        };
    }
}
#[derive(Clone, Default)]
pub struct Pagination {
    previous: Vec<Page>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum ResultRow {
    Previous,
    Item(usize),
    Next,
}
impl Pagination {
    pub fn can_return(&self, suggestions: bool, parent_list: bool) -> bool {
        suggestions || self.has_previous() || parent_list
    }
    pub fn has_previous(&self) -> bool {
        !self.previous.is_empty()
    }
    pub fn row(&self, page: &Page, index: usize) -> Option<ResultRow> {
        if !self.previous.is_empty() && index == 0 {
            return Some(ResultRow::Previous);
        }
        let index = index.checked_sub(usize::from(!self.previous.is_empty()))?;
        if index < page.items.len() {
            Some(ResultRow::Item(index))
        } else if index == page.items.len() && page.next.is_some() {
            Some(ResultRow::Next)
        } else {
            None
        }
    }
    pub fn labels(&self, page: &Page, locale: &str) -> Vec<String> {
        let mut rows = Vec::new();
        if !self.previous.is_empty() {
            rows.push(label(locale, "previous_results"));
        }
        rows.extend(page.items.iter().map(|i| i.display(locale)));
        if page.next.is_some() {
            rows.push(label(locale, "next_results"));
        }
        rows
    }
    pub fn advance(&mut self, current: &mut Page, mut next: Page) {
        if next.next == current.next {
            next.next = None;
        }
        self.previous.push(std::mem::replace(current, next));
    }
    pub fn back(&mut self, current: &mut Page) -> bool {
        if let Some(previous) = self.previous.pop() {
            *current = previous;
            true
        } else {
            false
        }
    }
}
#[derive(Clone)]
pub struct Client {
    http: reqwest::blocking::Client,
    endpoint: String,
    token: String,
    locale: String,
}
impl Client {
    pub fn new(locale: &str, token: &str) -> Result<Self, String> {
        Ok(Self {
            http: reqwest::blocking::Client::builder()
                .timeout(Duration::from_secs(40))
                .user_agent("Mozilla/5.0 Sonarpad/1.0")
                .build()
                .map_err(|e| e.to_string())?,
            endpoint: ENDPOINT.into(),
            token: token.into(),
            locale: locale.into(),
        })
    }
    fn get(&self, mut params: Vec<(String, String)>) -> Result<Value, String> {
        let (hl, gl) = locale_pair(&self.locale);
        params.extend([
            ("format".into(), "json".into()),
            ("hl".into(), hl.into()),
            ("gl".into(), gl.into()),
        ]);
        let response = self
            .http
            .get(&self.endpoint)
            .query(&params)
            .header("Accept", "application/json")
            .header("X-Sonarpad-Route-Token", &self.token)
            .send()
            .map_err(|_| "SonarMusic: connection failed".to_string())?;
        if !response.status().is_success() {
            return Err(format!("SonarMusic HTTP {}", response.status().as_u16()));
        }
        let data: Value = response
            .json()
            .map_err(|_| "SonarMusic: invalid response".to_string())?;
        if data["ok"] != true {
            return Err(format!("SonarMusic: {}", string(&data, "error")));
        }
        Ok(data)
    }
    pub fn load(
        &self,
        request: &Request,
        token: Option<&str>,
        page: usize,
    ) -> Result<Page, String> {
        load_catalog(
            request,
            token,
            page,
            |cursor| crate::direct_catalog::music(request, cursor, &self.locale),
            |cursor, index| self.get(request.parameters(cursor, index)),
            |index| crate::direct_catalog::music_ytdlp(request, index),
        )
    }
    pub fn suggestions(&self, query: &str) -> Result<Vec<String>, String> {
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }
        let data = self.get(vec![("suggest".into(), query.trim().into())])?;
        let mut seen = HashSet::new();
        Ok(data["suggestions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty() && seen.insert(s.to_lowercase()))
            .map(str::to_owned)
            .collect())
    }
}
fn load_catalog(
    request: &Request,
    token: Option<&str>,
    page: usize,
    mut native: impl FnMut(Option<&str>) -> Result<Value, String>,
    mut php: impl FnMut(Option<&str>, usize) -> Result<Value, String>,
    mut ytdlp: impl FnMut(usize) -> Result<Value, String>,
) -> Result<Page, String> {
    // A continuation belongs to its provider. When switching to PHP,
    // replay its earlier pages instead of submitting an internal cursor.
    if token.is_none() || token.is_some_and(|t| t.starts_with("native:")) {
        let raw = token.and_then(|t| t.strip_prefix("native:"));
        if let Ok(data) = native(raw) {
            let mut result = Page::parse(&data, request.collection())?;
            result.next = result.next.map(|t| format!("native:{t}"));
            return Ok(result);
        }
    }
    if !token.is_some_and(|t| t.starts_with("ytdlp:")) {
        let php_result = (|| {
            let mut previous = token
                .and_then(|t| t.strip_prefix("php:"))
                .map(str::to_owned);
            let replay = token.is_some_and(|t| t.starts_with("native:"));
            let start = if replay { 1 } else { page.max(1) };
            for index in start..=page.max(1) {
                let mut result =
                    Page::parse(&php(previous.as_deref(), index)?, request.collection())?;
                if index == page.max(1) {
                    result.next = result.next.map(|t| format!("php:{t}"));
                    return Ok(result);
                }
                previous = Some(
                    result
                        .next
                        .ok_or_else(|| "PHP pagination exhausted".to_string())?,
                );
            }
            Err("PHP pagination unavailable".to_string())
        })();
        if let Ok(result) = php_result {
            return Ok(result);
        }
    }
    Page::parse(&ytdlp(page)?, request.collection())
}
pub fn locale_pair(locale: &str) -> (&str, &str) {
    match locale {
        "it" => ("it", "IT"),
        "cs" => ("cs", "CZ"),
        "de" => ("de", "DE"),
        "es" => ("es", "ES"),
        "fr" => ("fr", "FR"),
        "pt" => ("pt", "PT"),
        "pt-BR" | "pt_br" => ("pt", "BR"),
        "pl" => ("pl", "PL"),
        "tr" => ("tr", "TR"),
        "ro" => ("ro", "RO"),
        "uk" => ("uk", "UA"),
        "zh" | "zh-CN" | "zh_cn" => ("zh-CN", "CN"),
        "id" => ("id", "ID"),
        "ru" => ("ru", "RU"),
        "hi" => ("hi", "IN"),
        "sv" => ("sv", "SE"),
        "vi" => ("vi", "VN"),
        "sr" => ("sr", "RS"),
        "lt" => ("lt", "LT"),
        _ => ("en", "US"),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::json;
    fn song() -> Value {
        json!({"id":"LX5Z7R6rt_I","video_id":"LX5Z7R6rt_I","kind":"song","title":"Wish You Were Here","artist":"Pink Floyd","duration":"5:35"})
    }
    fn item() -> Item {
        Item::parse(&song()).unwrap()
    }
    fn catalog_page(title: &str, next: Option<&str>) -> Page {
        let mut track = item();
        track.title = title.into();
        Page {
            items: vec![track],
            next: next.map(str::to_owned),
        }
    }
    #[test]
    fn saved_search_type_restores_all_choices_and_defaults_unknown_values() {
        for (index, kind) in TYPES.iter().enumerate() {
            assert_eq!(search_type_index(kind), index);
        }
        assert_eq!(search_type_index(""), 0);
        assert_eq!(search_type_index("not-a-type"), 0);
    }
    #[test]
    fn escape_returns_from_second_search_page_without_an_album_parent() {
        let mut navigation = Pagination::default();
        let mut page = catalog_page("first", Some("one"));
        assert!(!navigation.can_return(false, false));
        navigation.advance(&mut page, catalog_page("second", None));
        assert!(navigation.can_return(false, false));
        assert!(navigation.back(&mut page));
        assert_eq!(page.items[0].title, "first");
        assert!(!navigation.can_return(false, false));
        assert!(navigation.can_return(false, true));
        assert!(navigation.can_return(true, false));
    }
    #[test]
    fn pagination_first_page_has_track_then_next() {
        let nav = Pagination::default();
        let page = catalog_page("first", Some("token"));
        assert_eq!(nav.row(&page, 0), Some(ResultRow::Item(0)));
        assert_eq!(nav.row(&page, 1), Some(ResultRow::Next));
        assert_eq!(nav.row(&page, 2), None);
    }
    #[test]
    fn pagination_second_page_replaces_tracks_and_offsets_selection() {
        let mut nav = Pagination::default();
        let mut page = catalog_page("first", Some("one"));
        nav.advance(&mut page, catalog_page("second", Some("two")));
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].title, "second");
        assert_eq!(nav.row(&page, 0), Some(ResultRow::Previous));
        assert_eq!(nav.row(&page, 1), Some(ResultRow::Item(0)));
        assert_eq!(nav.row(&page, 2), Some(ResultRow::Next));
    }
    #[test]
    fn pagination_last_page_has_no_next() {
        let mut nav = Pagination::default();
        let mut page = catalog_page("first", Some("one"));
        nav.advance(&mut page, catalog_page("last", None));
        assert_eq!(nav.row(&page, 0), Some(ResultRow::Previous));
        assert_eq!(nav.row(&page, 2), None);
    }
    #[test]
    fn pagination_back_restores_cached_page_and_continuation() {
        let mut nav = Pagination::default();
        let mut page = catalog_page("first", Some("one"));
        nav.advance(&mut page, catalog_page("second", Some("two")));
        nav.advance(&mut page, catalog_page("third", None));
        assert!(nav.back(&mut page));
        assert_eq!(page.items[0].title, "second");
        assert_eq!(page.next.as_deref(), Some("two"));
        assert!(nav.back(&mut page));
        assert_eq!(page.items[0].title, "first");
        assert_eq!(nav.row(&page, 0), Some(ResultRow::Item(0)));
        assert!(!nav.back(&mut page));
    }
    #[test]
    fn pagination_empty_page_still_allows_return() {
        let mut nav = Pagination::default();
        let mut page = catalog_page("first", Some("one"));
        nav.advance(&mut page, Page::default());
        assert_eq!(nav.row(&page, 0), Some(ResultRow::Previous));
        assert_eq!(nav.row(&page, 1), None);
    }
    #[test]
    fn pagination_repeated_token_does_not_offer_endless_next() {
        let mut nav = Pagination::default();
        let mut page = catalog_page("first", Some("one"));
        nav.advance(&mut page, catalog_page("second", Some("one")));
        assert!(page.next.is_none());
    }
    #[test]
    fn pagination_rows_use_localized_navigation_labels() {
        let mut nav = Pagination::default();
        let mut page = catalog_page("first", Some("one"));
        nav.advance(&mut page, catalog_page("second", Some("two")));
        let rows = nav.labels(&page, "it");
        assert_eq!(rows.first().unwrap(), "Vai ai risultati precedenti");
        assert_eq!(rows.last().unwrap(), "Vai ai risultati successivi");
        assert_eq!(rows.len(), 3);
    }
    #[test]
    #[ignore = "Requires network and SONARMUSIC_LIVE_TOKEN"]
    fn live_catalog_search_suggest_browse_and_next_page() {
        let token = std::env::var("SONARMUSIC_LIVE_TOKEN").unwrap();
        let client = Client::new("it", &token).unwrap();
        let suggestions = client.suggestions("pink floyd").unwrap();
        assert!(!suggestions.is_empty());
        println!("LIVE suggestions: {}", suggestions.len());
        let mut first_album = None;
        for kind in TYPES {
            let request = Request::search("Pink Floyd", kind).unwrap();
            let page = client.load(&request, None, 1).unwrap();
            assert!(!page.items.is_empty(), "No results for {kind}");
            println!("LIVE search {kind}: {}", page.items.len());
            if *kind == "album" {
                first_album = page.items.iter().find_map(Item::browse_request);
                if let Some(token) = &page.next {
                    let next = client.load(&request, Some(token), 2).unwrap();
                    println!("LIVE album page 2: {}", next.items.len());
                    assert!(!next.items.is_empty());
                }
            }
        }
        let album = first_album.unwrap();
        let tracks = client.load(&album, None, 1).unwrap();
        assert!(tracks.items.iter().any(Item::playable));
        assert!(
            tracks
                .items
                .iter()
                .all(|i| matches!(i.kind.as_str(), "song" | "video" | "episode"))
        );
        println!("LIVE album tracks: {}", tracks.items.len());
    }

    #[test]
    fn song_has_safe_playback_url() {
        assert_eq!(
            item().watch_url().unwrap(),
            "https://www.youtube.com/watch?v=LX5Z7R6rt_I"
        );
    }
    #[test]
    fn unavailable_song_cannot_play() {
        let mut v = song();
        v["available"] = json!(false);
        assert!(!Item::parse(&v).unwrap().playable());
    }
    #[test]
    fn malformed_video_id_is_not_a_url() {
        let mut v = song();
        v["video_id"] = json!("https://evil.test");
        assert!(Item::parse(&v).unwrap().watch_url().is_none());
    }
    #[test]
    fn missing_id_uses_video_id() {
        let mut v = song();
        v.as_object_mut().unwrap().remove("id");
        assert_eq!(Item::parse(&v).unwrap().id, "LX5Z7R6rt_I");
    }
    #[test]
    fn empty_rows_are_ignored() {
        assert!(Item::parse(&json!({})).is_none());
        assert!(Item::parse(&Value::Null).is_none());
    }
    #[test]
    fn missing_title_uses_id() {
        let mut v = song();
        v["title"] = json!(" ");
        assert_eq!(Item::parse(&v).unwrap().title, "LX5Z7R6rt_I");
    }
    #[test]
    fn album_is_browsable_not_playable() {
        let i = Item::parse(&json!({"id":"MPRE123","kind":"album"})).unwrap();
        assert!(!i.playable());
        assert!(i.browse_request().unwrap().collection());
    }
    #[test]
    fn sonarmusic_share_links_support_tracks_albums_and_playlists() {
        assert_eq!(
            item().share_url(),
            Some("https://www.youtube.com/watch?v=LX5Z7R6rt_I".into())
        );
        let album = Item::parse(&json!({"id":"MPRE123","kind":"album"})).unwrap();
        assert_eq!(
            album.share_url(),
            Some("https://music.youtube.com/browse/MPRE123".into())
        );
        let playlist = Item::parse(&json!({"id":"PLabc123","kind":"playlist"})).unwrap();
        assert_eq!(
            playlist.share_url(),
            Some("https://music.youtube.com/playlist?list=PLabc123".into())
        );
        let artist = Item::parse(&json!({"id":"UCabc123","kind":"artist"})).unwrap();
        assert_eq!(
            artist.share_url(),
            Some("https://music.youtube.com/channel/UCabc123".into())
        );
        let bad = Item::parse(&json!({"id":"PLbad?tag=1","kind":"playlist"})).unwrap();
        assert_eq!(bad.share_url(), None);
    }

    #[test]
    fn playlist_prefix_is_normalized() {
        assert_eq!(normalize_browse_id("PL123"), "VLPL123");
        assert_eq!(normalize_browse_id("VLPL123"), "VLPL123");
    }
    #[test]
    fn artist_keeps_browse_id() {
        assert_eq!(normalize_browse_id("UC123"), "UC123");
        assert!(
            !Request::Browse {
                id: "UC123".into(),
                params: String::new()
            }
            .collection()
        );
    }
    #[test]
    fn full_album_link_has_explicit_label_without_changing_navigation() {
        let link = Item::parse(&json!({"id":"MPAD123", "kind":"collection",
            "title":"Album", "browse_params":"albums"}))
        .unwrap();
        assert_eq!(link.display("it"), "Tutti gli album");
        assert_eq!(link.title, "Album");
        assert!(
            link.browse_request()
                .unwrap()
                .parameters(None, 1)
                .contains(&("params".into(), "albums".into()))
        );
        let album = Item::parse(&json!({"id":"MPRE123", "kind":"album", "title":"Album"})).unwrap();
        assert!(!album.display("it").contains("Tutti"));
    }
    #[test]
    fn discography_params_are_retained() {
        let i = Item::parse(&json!({"id":"MPAD123","kind":"collection","browse_params":"albums"}))
            .unwrap();
        assert!(
            i.browse_request()
                .unwrap()
                .parameters(None, 1)
                .contains(&("params".into(), "albums".into()))
        );
    }
    #[test]
    fn request_search_trims_query() {
        assert_eq!(
            Request::search("  Pink Floyd  ", "album")
                .unwrap()
                .parameters(None, 1)[0],
            ("q".into(), "Pink Floyd".into())
        );
    }
    #[test]
    fn hls_audio_matches_content_id_even_with_identical_languages() {
        let base = reqwest::Url::parse("https://manifest.googlevideo.com/master").unwrap();
        let playlist = r#"#EXTM3U
#EXT-X-MEDIA:TYPE=AUDIO,LANGUAGE="en",YT-EXT-AUDIO-CONTENT-ID="en.4",URI="original"
#EXT-X-MEDIA:TYPE=AUDIO,LANGUAGE="en",NAME="English, descriptive",YT-EXT-AUDIO-CONTENT-ID="en.2",URI="descriptive"
#EXT-X-MEDIA:TYPE=AUDIO,LANGUAGE="en",URI="unidentified"
#EXT-X-MEDIA:TYPE=AUDIO,YT-EXT-AUDIO-CONTENT-ID="en.9",URI="https://example.org/untrusted""#;
        let tracks = super::youtube_hls_audio_urls(&base, playlist);
        assert_eq!(tracks.len(), 2);
        assert!(tracks["en.2"].ends_with("/descriptive"));
        assert!(tracks["en.4"].ends_with("/original"));
    }

    #[test]
    fn empty_search_rejected() {
        assert!(Request::search(" \n ", "all").is_err());
    }
    #[test]
    fn unknown_search_type_rejected() {
        assert!(Request::search("Pink", "invalid").is_err());
    }
    #[test]
    fn all_six_types_supported() {
        for t in TYPES {
            assert!(Request::search("music", t).is_ok());
        }
        assert_eq!(TYPES.len(), 6);
    }
    #[test]
    fn continuation_is_opaque_not_decoded() {
        let p = Request::search("a", "all")
            .unwrap()
            .parameters(Some("a%2Fb+=&"), 2);
        assert!(p.contains(&("token".into(), "a%2Fb+=&".into())));
        assert!(p.contains(&("page".into(), "2".into())));
    }
    #[test]
    fn initial_request_omits_empty_token() {
        let p = Request::search("a", "all").unwrap().parameters(Some(""), 0);
        assert!(!p.iter().any(|(k, _)| k == "token"));
        assert!(p.contains(&("page".into(), "1".into())));
    }
    #[test]
    fn server_errors_are_not_empty_success() {
        assert!(Page::parse(&json!({"ok":false,"error":"unauthorized"}), false).is_err());
    }
    #[test]
    fn top_results_deduplicate_sections() {
        let p = Page::parse(
            &json!({"ok":true,"items":[song()],"sections":[{"items":[song()]}]}),
            false,
        )
        .unwrap();
        assert_eq!(p.items.len(), 1);
    }
    #[test]
    fn album_never_imports_recommendations() {
        let p = Page::parse(
            &json!({"ok":true,"items":[],"sections":[{"items":[song()]}],"next_token":"next"}),
            true,
        )
        .unwrap();
        assert!(p.items.is_empty());
        assert_eq!(p.next.as_deref(), Some("next"));
    }
    #[test]
    fn search_includes_section_results() {
        let p = Page::parse(&json!({"ok":true,"sections":[{"items":[song()]}]}), false).unwrap();
        assert_eq!(p.items.len(), 1);
    }
    #[test]
    fn append_keeps_order_and_deduplicates() {
        let mut p = Page {
            items: vec![item()],
            next: Some("one".into()),
        };
        let mut second = item();
        second.id = "other".into();
        p.append(Page {
            items: vec![item(), second],
            next: Some("two".into()),
        });
        assert_eq!(p.items.len(), 2);
        assert_eq!(p.items[0].title, "Wish You Were Here");
        assert_eq!(p.next.as_deref(), Some("two"));
    }
    #[test]
    fn repeated_continuation_stops_pagination() {
        let mut p = Page {
            items: vec![],
            next: Some("one".into()),
        };
        p.append(Page {
            items: vec![],
            next: Some("one".into()),
        });
        assert!(p.next.is_none());
    }
    #[test]
    fn no_continuation_means_last_page() {
        assert!(
            Page::parse(&json!({"ok":true,"next_token":""}), false)
                .unwrap()
                .next
                .is_none()
        );
    }
    #[test]
    fn display_includes_artist_and_duration() {
        let label = item().display("it");
        assert!(label.contains("Pink Floyd"));
        assert!(label.contains("5 minuti e 35 secondi"));
        assert!(label.contains("Brani"));
    }
    #[test]
    fn locale_and_fallback_are_deterministic() {
        assert_eq!(locale_pair("pt-BR"), ("pt", "BR"));
        assert_eq!(locale_pair("it"), ("it", "IT"));
        assert_eq!(locale_pair("unknown"), ("en", "US"));
        assert_eq!(label("unknown", "song"), label("en", "song"));
    }
    #[test]
    fn every_bundled_language_has_complete_labels() {
        let labels: Value = serde_json::from_str(include_str!("sonarmusic_labels.json")).unwrap();
        for language in labels.as_object().unwrap().values() {
            for key in [
                "query", "suggest", "search", "type", "results", "more", "open", "back", "close",
                "loading", "empty",
            ] {
                assert!(!language[key].as_str().unwrap().is_empty());
            }
        }
    }
}

/// Resolve only progressive video+audio streams. Other formats keep the existing
/// yt-dlp path; never hand a video-only stream to the player.
#[derive(Clone)]
pub struct YoutubeAudioTrack {
    pub title: String,
    pub language: String,
    pub url: String,
    pub hls_url: Option<String>,
}

const PLAYER_ENDPOINT: &str = "https://www.youtube.com/youtubei/v1/player?prettyPrint=false&key=AIzaSyA8eiZmM1FaDVjRy-df2KTyQ_vfUWA8808";
// Pass the result of the playback lookup to the background track discovery.
static LAST_AUDIO_VISITOR: std::sync::Mutex<Option<(String, Option<String>)>> =
    std::sync::Mutex::new(None);

fn audio_track_visitor(data: &Value) -> Option<String> {
    let formats = data["streamingData"]["adaptiveFormats"].as_array()?;
    let mut ids = formats
        .iter()
        .filter_map(|f| f["audioTrack"]["id"].as_str());
    let first = ids.next()?;
    if ids.any(|id| id != first) {
        data["responseContext"]["visitorData"]
            .as_str()
            .map(str::to_owned)
    } else {
        None
    }
}

pub fn youtube_audio_tracks(id: &str, lang: &str) -> Option<Vec<YoutubeAudioTrack>> {
    if !valid_video_id(id) {
        return None;
    }
    let cached = LAST_AUDIO_VISITOR.lock().ok().and_then(|mut last| {
        if last.as_ref().is_some_and(|(video, _)| video == id) {
            last.take()
        } else {
            None
        }
    });
    let visitor = match cached {
        Some((_, visitor)) => visitor?,
        None => audio_track_visitor(&android_player(id, None).ok()?)?,
    };
    vision_audio_tracks(id, lang, &visitor).or_else(|| {
        crate::log_debug("YouTube alternate audio lookup failed; retrying with fresh visitor data");
        let visitor = audio_track_visitor(&android_player(id, None).ok()?)?;
        vision_audio_tracks(id, lang, &visitor)
    })
}

fn vision_player(id: &str, lang: &str, visitor: &str) -> Result<Value, reqwest::Error> {
    const UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15";
    static CLIENT: OnceLock<reqwest::blocking::Client> = OnceLock::new();
    let client = CLIENT.get_or_init(reqwest::blocking::Client::new);
    client.post(PLAYER_ENDPOINT)
        .timeout(Duration::from_secs(10)).header("User-Agent", UA)
        .json(&serde_json::json!({"context":{"client":{"hl":lang,"gl":"US","visitorData":visitor,"clientName":"VISIONOS","clientVersion":"1.02",
            "deviceMake":"Apple","deviceModel":"RealityDevice17,1","userAgent":UA,"osName":"visionOS","osVersion":"26.5.23O471"}},
            "videoId":id,"playbackContext":{"contentPlaybackContext":{"html5Preference":"HTML5_PREF_WANTS"}},"contentCheckOk":true,"racyCheckOk":true}))
        .send()?.error_for_status()?.json()
}

fn vision_audio_tracks(id: &str, lang: &str, visitor: &str) -> Option<Vec<YoutubeAudioTrack>> {
    static CLIENT: OnceLock<reqwest::blocking::Client> = OnceLock::new();
    let client = CLIENT.get_or_init(reqwest::blocking::Client::new);
    let data = vision_player(id, lang, visitor).ok()?;
    let hls_tracks = data["streamingData"]["hlsManifestUrl"]
        .as_str()
        .and_then(|url| reqwest::Url::parse(url).ok())
        .filter(is_youtube_media_url)
        .and_then(|master| {
            let playlist = client
                .get(master.clone())
                .timeout(Duration::from_secs(10))
                .send()
                .ok()?
                .error_for_status()
                .ok()?
                .text()
                .ok()?;
            Some(youtube_hls_audio_urls(&master, &playlist))
        })
        .unwrap_or_default();
    let mut seen = HashSet::new();
    let mut tracks = Vec::new();
    for f in data["streamingData"]["adaptiveFormats"].as_array()? {
        let t = &f["audioTrack"];
        let Some((id, url)) = t["id"].as_str().zip(f["url"].as_str()) else {
            continue;
        };
        if !f["mimeType"]
            .as_str()
            .is_some_and(|mime| mime.starts_with("audio/"))
            || !reqwest::Url::parse(url).is_ok_and(|url| is_youtube_media_url(&url))
            || !seen.insert(id)
        {
            continue;
        }
        let language = id.split('.').next().unwrap_or(id).to_owned();
        tracks.push(YoutubeAudioTrack {
            title: t["displayName"].as_str().unwrap_or(&language).to_owned(),
            language,
            url: url.to_owned(),
            hls_url: hls_tracks.get(id).cloned(),
        });
    }
    (tracks.len() > 1).then_some(tracks)
}

fn is_youtube_media_url(url: &reqwest::Url) -> bool {
    url.scheme() == "https"
        && url
            .host_str()
            .is_some_and(|h| h.ends_with(".googlevideo.com"))
}

fn youtube_hls_audio_urls(
    master: &reqwest::Url,
    playlist: &str,
) -> std::collections::HashMap<String, String> {
    use crate::ffmpeg_export::{hls_attribute, parse_hls_attributes};
    let mut tracks = std::collections::HashMap::new();
    for line in playlist
        .lines()
        .filter_map(|line| line.trim().strip_prefix("#EXT-X-MEDIA:"))
    {
        let attrs = parse_hls_attributes(line);
        if hls_attribute(&attrs, "TYPE") != Some("AUDIO") {
            continue;
        }
        let (Some(id), Some(uri)) = (
            hls_attribute(&attrs, "YT-EXT-AUDIO-CONTENT-ID"),
            hls_attribute(&attrs, "URI"),
        ) else {
            continue;
        };
        if !uri.is_empty()
            && let Ok(url) = master.join(uri)
            && is_youtube_media_url(&url)
        {
            tracks
                .entry(id.to_owned())
                .or_insert_with(|| url.to_string());
        }
    }
    tracks
}

pub fn resolve_playback(watch_url: &str, video: bool) -> Result<(String, Option<String>), String> {
    resolve_playback_with_title(watch_url, video).map(|(url, audio, _)| (url, audio))
}

pub fn resolve_playback_with_title(
    watch_url: &str,
    video: bool,
) -> Result<(String, Option<String>, String), String> {
    let (data, (url, audio)) =
        player_for_watch_url(watch_url, |data| native_playback_streams(data, video))?;
    crate::log_debug(&format!(
        "YouTube direct tracks: video={video} external_audio={}",
        audio.is_some()
    ));
    Ok((url, audio, string(&data["videoDetails"], "title")))
}

fn player_for_watch_url<T>(
    watch_url: &str,
    resolve: impl Fn(&mut Value) -> Result<T, String>,
) -> Result<(Value, T), String> {
    let url = reqwest::Url::parse(watch_url).map_err(|_| "Invalid watch URL")?;
    if url.host_str() != Some("www.youtube.com") || url.path() != "/watch" {
        return Err("Unsupported watch URL".into());
    }
    let id = url
        .query_pairs()
        .find(|(key, _)| key == "v")
        .map(|(_, value)| value.into_owned())
        .filter(|id| valid_video_id(id))
        .ok_or("Invalid video ID")?;
    let (data, streams) = player_response(&id, true, resolve)?;
    if let Ok(mut last) = LAST_AUDIO_VISITOR.lock() {
        *last = Some((id, audio_track_visitor(&data)));
    }
    Ok((data, streams))
}

pub fn resolve_download(
    watch_url: &str,
    video: bool,
    max_height: Option<u64>,
    webm: bool,
) -> Result<(String, Option<String>), String> {
    let (_, streams) = player_for_watch_url(watch_url, |data| {
        if webm {
            data["streamingData"]["hlsManifestUrl"] = Value::Null;
            for key in ["formats", "adaptiveFormats"] {
                if let Some(formats) = data["streamingData"][key].as_array_mut() {
                    formats.retain(|f| {
                        f["mimeType"].as_str().is_some_and(|mime| {
                            mime.starts_with("video/webm") || mime.starts_with("audio/webm")
                        })
                    });
                }
            }
        }
        native_streams(data, video, max_height, false)
    })?;
    Ok(streams)
}

pub(crate) fn is_youtube_copyright_block(reason: &str) -> bool {
    let lower = reason.to_ascii_lowercase();
    lower.contains("claimed content")
        || lower.contains("copyright claim")
        || (lower.contains("contains content from") && lower.contains("blocked"))
}

fn youtube_copyright_player_error(data: &Value) -> Option<String> {
    if data["playabilityStatus"]["status"] == "OK" {
        return None;
    }
    let reason = data["playabilityStatus"]["reason"].as_str()?;
    is_youtube_copyright_block(reason).then(|| reason.to_owned())
}

fn android_player(id: &str, video: Option<bool>) -> Result<Value, String> {
    player_response(id, video.is_some(), |data| match video {
        Some(video) => playback_streams(data, video).map(|_| ()),
        None => Ok(()),
    })
    .map(|(data, ())| data)
}

pub(crate) fn youtube_caption_player(id: &str) -> Result<Value, String> {
    // Captions can be available even when the player offers no media formats.
    player_response(id, true, |data| {
        if data["captions"]["playerCaptionsTracklistRenderer"]["captionTracks"]
            .as_array()
            .is_some_and(|tracks| {
                tracks.iter().any(|track| {
                    track["languageCode"]
                        .as_str()
                        .is_some_and(|code| !code.is_empty() && code != "live_chat")
                        && track["baseUrl"].as_str().is_some_and(|url| !url.is_empty())
                })
            })
        {
            Ok(())
        } else {
            Err("No caption tracks".to_owned())
        }
    })
    .map(|(data, ())| data)
}

fn vision_attempts<T>(
    mut request: impl FnMut(&str) -> Result<Value, reqwest::Error>,
    validate: &impl Fn(&mut Value) -> Result<T, String>,
) -> Result<Option<(Value, T)>, String> {
    let mut visitor = String::new();
    for attempt in 1..=2 {
        let mut data = match request(&visitor) {
            Ok(data) => data,
            Err(error) => {
                let kind = if error.is_timeout() {
                    "timeout"
                } else if error.is_decode() {
                    "invalid JSON"
                } else if error.is_status() {
                    "HTTP"
                } else {
                    "network"
                };
                crate::log_debug(&format!(
                    "YouTube VISIONOS attempt={attempt} error={kind} status={:?}",
                    error.status()
                ));
                continue;
            }
        };
        if let Some(reason) = youtube_copyright_player_error(&data) {
            crate::log_debug(&format!(
                "YouTube VISIONOS attempt={attempt} copyright block"
            ));
            return Err(reason);
        }
        let status = data["playabilityStatus"]["status"]
            .as_str()
            .unwrap_or("unknown");
        let next = data["responseContext"]["visitorData"]
            .as_str()
            .unwrap_or_default();
        crate::log_debug(&format!(
            "YouTube VISIONOS attempt={attempt} status={status} visitor_sent={} visitor_received={} hls={}",
            !visitor.is_empty(),
            !next.is_empty(),
            data["streamingData"]["hlsManifestUrl"].is_string()
        ));
        visitor = next.to_owned();
        if status == "OK" {
            match validate(&mut data) {
                Ok(result) => {
                    crate::log_debug("YouTube direct player client: VISIONOS 1.02");
                    return Ok(Some((data, result)));
                }
                Err(error) => crate::log_debug(&format!(
                    "YouTube VISIONOS attempt={attempt} failed: {error}"
                )),
            }
        }
    }
    Ok(None)
}

fn player_response<T>(
    id: &str,
    try_vision: bool,
    validate: impl Fn(&mut Value) -> Result<T, String>,
) -> Result<(Value, T), String> {
    static HTTP: OnceLock<reqwest::blocking::Client> = OnceLock::new();
    let client = HTTP.get_or_init(reqwest::blocking::Client::new);
    if try_vision {
        if let Some(result) =
            vision_attempts(|visitor| vision_player(id, "en", visitor), &validate)?
        {
            return Ok(result);
        }
        crate::log_debug("YouTube direct player VISIONOS failed; trying Android fallbacks");
    }
    let clients = [
        (
            "ANDROID",
            "21.49.128",
            "3",
            "com.google.android.youtube/21.49.128 (Linux; U; Android 15; en_US; SM-S928B Build/AP3A.240905.015.A2) gzip",
            serde_json::json!({"androidSdkVersion":35,"osName":"Android","osVersion":"15","platform":"MOBILE"}),
        ),
        (
            "ANDROID_VR",
            "1.65.10",
            "28",
            "com.google.android.apps.youtube.vr.oculus/1.65.10 (Linux; U; Android 12; en_US; Oculus Quest 3; Build/SQ3A.220605.009.A1; Cronet/132.0.6808.3)",
            serde_json::json!({"deviceMake":"Oculus","deviceModel":"Quest 3","androidSdkVersion":32,"osName":"Android","osVersion":"12"}),
        ),
        (
            "IOS_PRODUCER",
            "0.147.945",
            "92",
            "com.google.ios.youtubeproducer/0.147.945 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)",
            serde_json::json!({"deviceMake":"Apple","deviceModel":"iPhone16,2","osName":"iPhone","osVersion":"18.3.2.22D82","userAgent":"com.google.ios.youtubeproducer/0.147.945 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)"}),
        ),
    ];
    let mut last_error = "Direct playback unavailable".to_owned();
    for (name, version, client_id, user_agent, mut context) in clients {
        context["hl"] = Value::from("en");
        context["gl"] = Value::from("US");
        context["clientName"] = Value::from(name);
        context["clientVersion"] = Value::from(version);
        let response = client
            .post(PLAYER_ENDPOINT)
            // Playback must reach the next client promptly if this one stalls.
            .timeout(Duration::from_secs(if try_vision { 3 } else { 25 }))
            .header("User-Agent", user_agent)
            .header("X-YouTube-Client-Name", client_id)
            .header("X-YouTube-Client-Version", version)
            .json(&serde_json::json!({"context":{"client":context},"videoId":id,"playbackContext":{"contentPlaybackContext":{"html5Preference":"HTML5_PREF_WANTS"}},"contentCheckOk":true,"racyCheckOk":true}))
            .send()
            .map_err(|_| "Direct resolver network failure")
            .and_then(|response| response.error_for_status().map_err(|_| "Direct resolver HTTP failure"))
            .and_then(|response| response.json::<Value>().map_err(|_| "Direct resolver invalid response"));
        match response {
            Ok(mut data) => {
                if let Some(reason) = youtube_copyright_player_error(&data) {
                    return Err(reason);
                }
                let usable = if data["playabilityStatus"]["status"] != "OK" {
                    Err("Direct playback unavailable".to_owned())
                } else {
                    validate(&mut data)
                };
                match usable {
                    Ok(result) => {
                        crate::log_debug(&format!(
                            "YouTube direct player client: {name} {version}"
                        ));
                        return Ok((data, result));
                    }
                    Err(error) => last_error = error,
                }
            }
            Err(error) => last_error = error.to_owned(),
        }
        crate::log_debug(&format!(
            "YouTube direct player {name} failed: {last_error}"
        ));
    }
    Err(last_error)
}

fn playback_url(data: &Value) -> Result<String, String> {
    if data["playabilityStatus"]["status"] != "OK" || data["videoDetails"]["isLiveContent"] == true
    {
        return Err("Direct playback unavailable".into());
    }
    let formats = data["streamingData"]["formats"]
        .as_array()
        .ok_or("No progressive formats")?;
    let valid = |f: &&Value| {
        f["audioQuality"].is_string()
            && f["mimeType"]
                .as_str()
                .is_some_and(|mime| mime.starts_with("video/"))
            && f["url"].as_str().is_some_and(|url| {
                reqwest::Url::parse(url).is_ok_and(|u| {
                    u.scheme() == "https"
                        && u.host_str()
                            .is_some_and(|host| host.ends_with(".googlevideo.com"))
                })
            })
    };
    formats
        .iter()
        .filter(valid)
        .find(|f| f["itag"] == 18)
        .or_else(|| {
            formats
                .iter()
                .filter(valid)
                .filter(|f| f["height"].as_u64().unwrap_or(u64::MAX) <= 480)
                .max_by_key(|f| f["height"].as_u64().unwrap_or(0))
        })
        .and_then(|f| f["url"].as_str())
        .map(str::to_owned)
        .ok_or("No compatible direct stream".into())
}

fn original_audio_track_id(data: &Value) -> Option<&str> {
    data["streamingData"]["adaptiveFormats"]
        .as_array()?
        .iter()
        .filter_map(|format| format.get("audioTrack"))
        .filter(|track| track["id"].is_string())
        .max_by_key(|track| {
            (
                track["displayName"]
                    .as_str()
                    .is_some_and(|name| name.to_ascii_lowercase().contains("original")),
                !track["isAutoDubbed"].as_bool().unwrap_or(false),
                track["audioIsDefault"].as_bool().unwrap_or(false),
            )
        })
        .and_then(|track| track["id"].as_str())
}

fn native_playback_streams(data: &Value, video: bool) -> Result<(String, Option<String>), String> {
    native_streams(data, video, Some(480), true)
}

fn native_streams(
    data: &Value,
    video: bool,
    max_height: Option<u64>,
    prefer_progressive: bool,
) -> Result<(String, Option<String>), String> {
    if data["videoDetails"]["isLiveContent"] == true {
        return Err("Direct playback unavailable".to_owned());
    }
    if let Some(id) = original_audio_track_id(data) {
        crate::log_debug(&format!("YouTube original audio track: {id}"));
    }
    if let Some(master) = data["streamingData"]["hlsManifestUrl"]
        .as_str()
        .and_then(|url| reqwest::Url::parse(url).ok())
        .filter(is_youtube_media_url)
    {
        static HTTP: OnceLock<reqwest::blocking::Client> = OnceLock::new();
        let playlist = HTTP
            .get_or_init(reqwest::blocking::Client::new)
            .get(master.clone())
            .timeout(Duration::from_secs(10))
            .send()
            .and_then(reqwest::blocking::Response::error_for_status)
            .and_then(reqwest::blocking::Response::text);
        if let Err(error) = &playlist {
            crate::log_debug(&format!(
                "YouTube HLS manifest failed: status={:?} timeout={}",
                error.status(),
                error.is_timeout()
            ));
        }
        if let Ok(playlist) = &playlist
            && let Some(streams) = youtube_hls_playback_urls(
                &master,
                playlist,
                video,
                max_height,
                original_audio_track_id(data),
            )
        {
            crate::log_debug("YouTube direct transport: matched HLS video/audio playlists");
            return Ok(streams);
        } else if playlist.is_ok() {
            crate::log_debug("YouTube HLS manifest has no matching tracks");
        }
    }
    adaptive_streams(data, video, max_height, prefer_progressive)
}

/// Resolve the AUDIO group referenced by the chosen video rendition. Passing
/// the master to mpv can select a video program without selecting its audio.
fn youtube_hls_playback_urls(
    master: &reqwest::Url,
    playlist: &str,
    video: bool,
    max_height: Option<u64>,
    preferred_audio_id: Option<&str>,
) -> Option<(String, Option<String>)> {
    use crate::ffmpeg_export::{hls_attribute, parse_hls_attributes};
    let mut audio_groups = std::collections::HashMap::new();
    let mut renditions = Vec::new();
    let mut lines = playlist.lines().map(str::trim).peekable();
    while let Some(line) = lines.next() {
        if let Some(attrs) = line.strip_prefix("#EXT-X-MEDIA:") {
            let attrs = parse_hls_attributes(attrs);
            if hls_attribute(&attrs, "TYPE") != Some("AUDIO") {
                continue;
            }
            if let (Some(group), Some(uri)) = (
                hls_attribute(&attrs, "GROUP-ID"),
                hls_attribute(&attrs, "URI"),
            ) && let Ok(url) = master.join(uri)
                && is_youtube_media_url(&url)
            {
                let rank = (
                    preferred_audio_id.is_some_and(|id| {
                        hls_attribute(&attrs, "YT-EXT-AUDIO-CONTENT-ID") == Some(id)
                    }),
                    hls_attribute(&attrs, "NAME")
                        .is_some_and(|name| name.to_ascii_lowercase().contains("original")),
                    hls_attribute(&attrs, "DEFAULT") == Some("YES"),
                );
                let entry = audio_groups
                    .entry(group.to_owned())
                    .or_insert((rank, url.to_string()));
                if rank > entry.0 {
                    *entry = (rank, url.to_string());
                }
            }
        } else if let Some(attrs) = line.strip_prefix("#EXT-X-STREAM-INF:") {
            let attrs = parse_hls_attributes(attrs);
            let group = hls_attribute(&attrs, "AUDIO");
            let height = hls_attribute(&attrs, "RESOLUTION")
                .and_then(|r| r.split_once('x'))
                .and_then(|(_, h)| h.parse::<u64>().ok());
            if let (Some(group), Some(height), Some(uri)) = (group, height, lines.next())
                && let Ok(url) = master.join(uri)
                && is_youtube_media_url(&url)
            {
                let avc = hls_attribute(&attrs, "CODECS").is_some_and(|c| c.contains("avc1"));
                let bitrate = hls_attribute(&attrs, "BANDWIDTH")
                    .and_then(|b| b.parse::<u64>().ok())
                    .unwrap_or(0);
                renditions.push((
                    (
                        max_height.is_none_or(|limit| height <= limit),
                        avc,
                        if max_height.is_none_or(|limit| height <= limit) {
                            height
                        } else {
                            u64::MAX - height
                        },
                        bitrate,
                    ),
                    url.to_string(),
                    group.to_owned(),
                ));
            }
        }
    }
    let (_, video_url, audio_url) = renditions
        .into_iter()
        .filter_map(|(rank, url, group)| {
            audio_groups
                .get(&group)
                .map(|(_, audio)| (rank, url, audio.clone()))
        })
        .max_by_key(|(rank, _, _)| *rank)?;
    Some(if video {
        (video_url, Some(audio_url))
    } else {
        (audio_url, None)
    })
}

/// Reuse complete renditions when showing video; adaptive audio can play alone
/// or accompany a video-only rendition through mpv's existing external-audio path.
fn playback_streams(data: &Value, video: bool) -> Result<(String, Option<String>), String> {
    adaptive_streams(data, video, Some(480), true)
}

fn adaptive_streams(
    data: &Value,
    video: bool,
    max_height: Option<u64>,
    prefer_progressive: bool,
) -> Result<(String, Option<String>), String> {
    if data["playabilityStatus"]["status"] != "OK" || data["videoDetails"]["isLiveContent"] == true
    {
        return Err("Direct playback unavailable".into());
    }
    if video
        && prefer_progressive
        && let Ok(url) = playback_url(data)
    {
        return Ok((url, None));
    }
    let formats = data["streamingData"]["adaptiveFormats"].as_array();
    let valid = |f: &&Value| {
        f["url"]
            .as_str()
            .is_some_and(|url| reqwest::Url::parse(url).is_ok_and(|url| is_youtube_media_url(&url)))
    };
    let preferred_audio_id = original_audio_track_id(data);
    let audio = formats
        .into_iter()
        .flatten()
        .filter(valid)
        .filter(|f| {
            f["mimeType"]
                .as_str()
                .is_some_and(|mime| mime.starts_with("audio/"))
        })
        .max_by_key(|f| {
            (
                preferred_audio_id.is_some_and(|id| f["audioTrack"]["id"].as_str() == Some(id)),
                f["audioTrack"]["audioIsDefault"].as_bool().unwrap_or(false),
                f["mimeType"]
                    .as_str()
                    .is_some_and(|mime| mime.starts_with("audio/mp4")),
                f["bitrate"].as_u64().unwrap_or(0),
            )
        })
        .and_then(|f| f["url"].as_str());
    if !video {
        return audio
            .map(|url| (url.to_owned(), None))
            .or_else(|| playback_url(data).ok().map(|url| (url, None)))
            .ok_or_else(|| "No compatible direct audio stream".into());
    }
    let video_url = formats
        .into_iter()
        .flatten()
        .filter(valid)
        .filter(|f| {
            f["mimeType"]
                .as_str()
                .is_some_and(|mime| mime.starts_with("video/"))
        })
        .max_by_key(|f| {
            let height = f["height"].as_u64().unwrap_or(u64::MAX);
            (
                max_height.is_none_or(|limit| height <= limit),
                f["mimeType"]
                    .as_str()
                    .is_some_and(|mime| mime.starts_with("video/mp4")),
                if max_height.is_none_or(|limit| height <= limit) {
                    height
                } else {
                    u64::MAX - height
                },
                f["bitrate"].as_u64().unwrap_or(0),
            )
        })
        .and_then(|f| f["url"].as_str());
    video_url
        .zip(audio)
        .map(|(video, audio)| (video.to_owned(), Some(audio.to_owned())))
        .or_else(|| playback_url(data).ok().map(|url| (url, None)))
        .ok_or_else(|| "No compatible direct video and audio streams".into())
}

#[cfg(test)]
mod playback_tests {
    use super::*;
    use serde_json::json;
    fn data() -> Value {
        json!({"playabilityStatus":{"status":"OK"},"streamingData":{"formats":[{"itag":18,"height":360,"audioQuality":"AUDIO_QUALITY_MEDIUM","mimeType":"video/mp4","url":"https://rr1.googlevideo.com/videoplayback?test=1"}]}})
    }
    #[test]
    fn copyright_claim_is_preserved_without_rejecting_client_specific_failures() {
        let reason = "It was blocked due to the claimed content by Outnow 1.";
        let blocked = json!({"playabilityStatus":{"status":"UNPLAYABLE","reason":reason}});
        assert_eq!(
            youtube_copyright_player_error(&blocked).as_deref(),
            Some(reason)
        );
        assert!(youtube_copyright_player_error(&json!({"playabilityStatus":{"status":"UNPLAYABLE","reason":"This video is not available"}})).is_none());
        assert!(
            youtube_copyright_player_error(
                &json!({"playabilityStatus":{"status":"OK","reason":reason}})
            )
            .is_none()
        );
    }

    #[test]
    fn progressive_stream() {
        assert!(playback_url(&data()).is_ok());
    }
    #[test]
    fn unavailable() {
        let mut d = data();
        d["playabilityStatus"]["status"] = json!("ERROR");
        assert!(playback_url(&d).is_err());
    }
    #[test]
    fn live_uses_fallback() {
        let mut d = data();
        d["videoDetails"] = json!({"isLiveContent":true});
        assert!(playback_url(&d).is_err());
    }
    #[test]
    fn cipher_uses_fallback() {
        let mut d = data();
        d["streamingData"]["formats"][0]["url"] = Value::Null;
        assert!(playback_url(&d).is_err());
    }
    #[test]
    fn video_only_uses_fallback() {
        let mut d = data();
        d["streamingData"]["formats"][0]["audioQuality"] = Value::Null;
        assert!(playback_url(&d).is_err());
    }
    #[test]
    fn reject_untrusted_url() {
        let mut d = data();
        d["streamingData"]["formats"][0]["url"] = json!("https://googlevideo.com.evil.test/a");
        assert!(playback_url(&d).is_err());
    }
    #[test]
    fn reject_plain_http() {
        let mut d = data();
        d["streamingData"]["formats"][0]["url"] = json!("http://rr1.googlevideo.com/a");
        assert!(playback_url(&d).is_err());
    }
    #[test]
    fn adaptive_only_uses_fallback() {
        assert!(
            playback_url(
                &json!({"playabilityStatus":{"status":"OK"},"streamingData":{"adaptiveFormats":[]}})
            )
            .is_err()
        );
    }
    fn adaptive_data() -> Value {
        json!({"playabilityStatus":{"status":"OK"},"streamingData":{"adaptiveFormats":[
            {"itag":140,"mimeType":"audio/mp4","bitrate":128000,"url":"https://rr1.googlevideo.com/audio"},
            {"itag":135,"mimeType":"video/mp4","height":480,"url":"https://rr1.googlevideo.com/video"}
        ]}})
    }
    #[test]
    fn vision_retries_once_with_or_without_visitor() {
        for token in [Value::Null, json!("test-visitor")] {
            let mut attempts = 0;
            let result = vision_attempts(
                |visitor| {
                    attempts += 1;
                    if attempts == 1 {
                        assert!(visitor.is_empty());
                        return Ok(json!({"playabilityStatus":{"status":"LOGIN_REQUIRED"},
                        "responseContext":{"visitorData":token}}));
                    }
                    assert_eq!(visitor, token.as_str().unwrap_or_default());
                    Ok(adaptive_data())
                },
                &|data| native_playback_streams(data, true),
            )
            .unwrap();
            assert_eq!(attempts, 2);
            let (_, (_, audio)) = result.unwrap();
            assert!(audio.is_some());
        }
    }

    #[test]
    fn vision_stops_after_two_unusable_responses() {
        let mut attempts = 0;
        let result = vision_attempts(
            |_| {
                attempts += 1;
                Ok(json!({"playabilityStatus":{"status":"OK"},
                "streamingData":{"hlsManifestUrl":"https://googlevideo.com.evil.test/master"}}))
            },
            &|data| native_playback_streams(data, true),
        )
        .unwrap();
        assert!(result.is_none());
        assert_eq!(attempts, 2);
    }

    #[test]
    #[ignore = "Checks the real VisionOS manifest without downloading media"]
    fn real_vision_hls_only() -> Result<(), String> {
        let id = std::env::var("SONARPAD_TEST_VIDEO_ID").map_err(|e| e.to_string())?;
        let result = vision_attempts(|visitor| vision_player(&id, "en", visitor), &|data| {
            data["streamingData"]["formats"] = Value::Null;
            data["streamingData"]["adaptiveFormats"] = Value::Null;
            native_streams(data, true, None, false)
        })?;
        let (_, (_, audio)) = result.ok_or("No usable VisionOS HLS manifest")?;
        assert!(audio.is_some());
        Ok(())
    }

    #[test]
    fn adaptive_audio_plays_without_video() {
        let (url, audio) = playback_streams(&adaptive_data(), false).unwrap();
        assert_eq!(url, "https://rr1.googlevideo.com/audio");
        assert!(audio.is_none());
    }
    #[test]
    fn adaptive_video_keeps_external_audio() {
        let (url, audio) = playback_streams(&adaptive_data(), true).unwrap();
        assert_eq!(url, "https://rr1.googlevideo.com/video");
        assert_eq!(audio.as_deref(), Some("https://rr1.googlevideo.com/audio"));
    }
    #[test]
    fn adaptive_video_requires_both_tracks() {
        let mut d = adaptive_data();
        d["streamingData"]["adaptiveFormats"][0]["url"] = Value::Null;
        assert!(playback_streams(&d, true).is_err());
        assert!(playback_streams(&d, false).is_err());
    }
    #[test]
    fn audio_only_does_not_require_a_video_format() {
        let mut d = adaptive_data();
        d["streamingData"]["adaptiveFormats"]
            .as_array_mut()
            .unwrap()
            .pop();
        assert!(playback_streams(&d, false).is_ok());
        assert!(playback_streams(&d, true).is_err());
    }
    #[test]
    fn adaptive_streams_reject_untrusted_urls_and_live() {
        let mut d = adaptive_data();
        d["streamingData"]["adaptiveFormats"][0]["url"] =
            json!("https://googlevideo.com.evil.test/audio");
        assert!(playback_streams(&d, false).is_err());
        assert!(playback_streams(&d, true).is_err());
        d = adaptive_data();
        d["videoDetails"]["isLiveContent"] = json!(true);
        assert!(playback_streams(&d, false).is_err());
        assert!(playback_streams(&d, true).is_err());
    }
    #[test]
    fn native_hls_matches_audio_group_and_plays_audio_alone() {
        let master = reqwest::Url::parse("https://manifest.googlevideo.com/master.m3u8").unwrap();
        let playlist = r#"#EXTM3U
#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID="low",DEFAULT=YES,URI="https://rr1.googlevideo.com/low-audio.m3u8"
#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID="high",DEFAULT=YES,URI="https://rr1.googlevideo.com/high-audio.m3u8"
#EXT-X-STREAM-INF:BANDWIDTH=200000,CODECS="avc1,mp4a",RESOLUTION=320x240,AUDIO="low"
https://rr1.googlevideo.com/240.m3u8
#EXT-X-STREAM-INF:BANDWIDTH=500000,CODECS="avc1,mp4a",RESOLUTION=480x360,AUDIO="high"
https://rr1.googlevideo.com/360.m3u8
"#;
        let (url, audio) =
            youtube_hls_playback_urls(&master, playlist, true, Some(480), None).unwrap();
        assert_eq!(url, "https://rr1.googlevideo.com/360.m3u8");
        assert_eq!(
            audio.as_deref(),
            Some("https://rr1.googlevideo.com/high-audio.m3u8")
        );
        let (url, audio) =
            youtube_hls_playback_urls(&master, playlist, false, Some(480), None).unwrap();
        assert_eq!(url, "https://rr1.googlevideo.com/high-audio.m3u8");
        assert!(audio.is_none());
        assert!(
            youtube_hls_playback_urls(
                &master,
                &playlist
                    .replace(
                        "https://rr1.googlevideo.com/high-audio.m3u8",
                        "https://evil.test/audio.m3u8"
                    )
                    .replace(
                        "https://rr1.googlevideo.com/low-audio.m3u8",
                        "http://rr1.googlevideo.com/audio.m3u8"
                    ),
                true,
                Some(480),
                None
            )
            .is_none()
        );
    }
    #[test]
    fn download_resolution_keeps_full_quality_or_requested_limit() {
        let master = reqwest::Url::parse("https://manifest.googlevideo.com/master.m3u8").unwrap();
        let playlist = r#"#EXTM3U
#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID="a",DEFAULT=YES,URI="https://rr1.googlevideo.com/audio.m3u8"
#EXT-X-STREAM-INF:BANDWIDTH=200000,CODECS="avc1,mp4a",RESOLUTION=640x360,AUDIO="a"
https://rr1.googlevideo.com/360.m3u8
#EXT-X-STREAM-INF:BANDWIDTH=500000,CODECS="avc1,mp4a",RESOLUTION=1920x1080,AUDIO="a"
https://rr1.googlevideo.com/1080.m3u8
"#;
        assert!(
            youtube_hls_playback_urls(&master, playlist, true, None, None)
                .unwrap()
                .0
                .ends_with("1080.m3u8")
        );
        assert!(
            youtube_hls_playback_urls(&master, playlist, true, Some(720), None)
                .unwrap()
                .0
                .ends_with("360.m3u8")
        );
        let mut d = adaptive_data();
        d["streamingData"]["adaptiveFormats"].as_array_mut().unwrap().push(json!({"mimeType":"video/mp4","height":1080,"url":"https://rr1.googlevideo.com/1080"}));
        assert!(
            adaptive_streams(&d, true, None, false)
                .unwrap()
                .0
                .ends_with("1080")
        );
        assert_eq!(
            adaptive_streams(&d, true, Some(480), false).unwrap().0,
            "https://rr1.googlevideo.com/video"
        );
    }
    #[test]
    fn original_audio_wins_over_first_or_default_auto_dub() {
        let master = reqwest::Url::parse("https://manifest.googlevideo.com/master.m3u8").unwrap();
        let playlist = r#"#EXTM3U
#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID="234",LANGUAGE="en-US",NAME="English - dubbed-auto",YT-EXT-AUDIO-CONTENT-ID="en-US.10",DEFAULT=NO,URI="https://rr1.googlevideo.com/english.m3u8"
#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID="234",LANGUAGE="it",NAME="Italiano - original",YT-EXT-AUDIO-CONTENT-ID="it.4",DEFAULT=NO,URI="https://rr1.googlevideo.com/italian.m3u8"
#EXT-X-STREAM-INF:BANDWIDTH=500000,CODECS="avc1,mp4a",RESOLUTION=640x360,AUDIO="234"
https://rr1.googlevideo.com/video.m3u8
"#;
        let mut data = adaptive_data();
        data["streamingData"]["adaptiveFormats"] = json!([
            {"mimeType":"audio/mp4", "url":"https://rr1.googlevideo.com/english", "audioTrack":{"id":"en-US.10","displayName":"English (US)","isAutoDubbed":true,"audioIsDefault":true}},
            {"mimeType":"audio/mp4", "url":"https://rr1.googlevideo.com/italian", "audioTrack":{"id":"it.4","displayName":"Italian original","audioIsDefault":false}}
        ]);
        assert_eq!(original_audio_track_id(&data), Some("it.4"));
        assert_eq!(
            adaptive_streams(&data, false, None, false).unwrap().0,
            "https://rr1.googlevideo.com/italian"
        );
        for video in [false, true] {
            let (url, audio) = youtube_hls_playback_urls(
                &master,
                playlist,
                video,
                None,
                original_audio_track_id(&data),
            )
            .unwrap();
            assert_eq!(
                audio.as_deref().unwrap_or(&url),
                "https://rr1.googlevideo.com/italian.m3u8"
            );
        }
        // Metadata ID still wins if the localized playlist label has no 'original' suffix.
        let localized = playlist.replace("Italiano - original", "Italiano");
        assert_eq!(
            youtube_hls_playback_urls(&master, &localized, false, None, Some("it.4"))
                .unwrap()
                .0,
            "https://rr1.googlevideo.com/italian.m3u8"
        );
        let english_original = playlist
            .replace("English - dubbed-auto", "English - original")
            .replace("Italiano - original", "Italiano - dubbed-auto");
        assert_eq!(
            youtube_hls_playback_urls(&master, &english_original, false, None, Some("en-US.10"))
                .unwrap()
                .0,
            "https://rr1.googlevideo.com/english.m3u8"
        );
    }
    #[test]
    fn complete_video_remains_supported() {
        let (url, audio) = playback_streams(&data(), true).unwrap();
        assert!(url.contains("videoplayback"));
        assert!(audio.is_none());
    }
    #[test]
    #[ignore = "Uses the real resolver, mpv startup check and audio clock with null outputs"]
    fn real_adaptive_playback() -> Result<(), Box<dyn std::error::Error>> {
        let mpv = std::env::var("SONARPAD_TEST_MPV")?;
        let id = std::env::var("SONARPAD_TEST_VIDEO_ID").unwrap_or_else(|_| "udaZrQJk014".into());
        let start = std::env::var("SONARPAD_TEST_VIDEO_START").unwrap_or_else(|_| "0".into());
        let resolve_started = std::time::Instant::now();
        let data = android_player(&id, Some(true))?;
        println!(
            "Native player lookup: {} ms",
            resolve_started.elapsed().as_millis()
        );
        let directory =
            std::env::temp_dir().join(format!("sonarpad-adaptive-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&directory)?;
        for video in [false, true] {
            let (url, audio) = native_playback_streams(&data, video)?;
            assert_eq!(audio.is_some(), video);
            let log = directory.join(if video { "video.log" } else { "audio.log" });
            let mut command = std::process::Command::new(&mpv);
            command
                .args([
                    "--no-config",
                    "--no-terminal",
                    "--ytdl=no",
                    "--vo=null",
                    "--ao=null",
                    "--length=3",
                    "--network-timeout=15",
                    "--msg-level=cplayer=debug",
                ])
                .arg(format!("--log-file={}", log.display()))
                .arg(url);
            command
                .arg(format!("--start={start}"))
                .arg("--hls-bitrate=3000000");
            if !video {
                command.arg("--no-video");
            }
            if let Some(audio) = audio {
                command.arg(format!("--audio-file={audio}"));
            }
            let ipc = std::path::PathBuf::from(format!(
                r"\\.\pipe\sonarpad-native-test-{}",
                uuid::Uuid::new_v4()
            ));
            command.arg(format!("--input-ipc-server={}", ipc.display()));
            let mut child = command.spawn()?;
            if let Err(error) = crate::wait_for_youtube_mpv_file_loaded(
                &mut child,
                &ipc,
                Some(&log),
                crate::settings::Language::English,
                true,
            ) {
                if let Err(cleanup_error) = child.kill() {
                    eprintln!("Test process cleanup failed: {cleanup_error}");
                }
                if let Err(cleanup_error) = child.wait() {
                    eprintln!("Test process wait failed: {cleanup_error}");
                }
                return Err(format!(
                    "Production startup check failed: {error}; diagnostics: {}",
                    log.display()
                )
                .into());
            }
            std::thread::sleep(Duration::from_secs(1));
            {
                let mut pipe = crate::open_mpv_ipc_pipe(&ipc)?;
                let audio_position = crate::send_mpv_ipc_request_with_id(
                    &ipc,
                    &mut pipe,
                    r#"{"command":["get_property","audio-pts"]}"#,
                    900_000,
                )?;
                assert!(
                    audio_position["data"]
                        .as_f64()
                        .is_some_and(|position| position > start.parse::<f64>().unwrap() + 0.5),
                    "Audio clock did not advance: {audio_position}; diagnostics: {}",
                    log.display()
                );
            }
            let started = std::time::Instant::now();
            let status = loop {
                if let Some(status) = child.try_wait()? {
                    break status;
                }
                if started.elapsed() > Duration::from_secs(45) {
                    child.kill()?;
                    child.wait()?;
                    return Err(format!("mpv timeout; diagnostics: {}", log.display()).into());
                }
                std::thread::sleep(Duration::from_millis(100));
            };
            assert!(
                status.success(),
                "mpv failed; diagnostics: {}",
                log.display()
            );
            let diagnostic = std::fs::read_to_string(&log)?;
            assert!(
                diagnostic.contains("AO: [null]"),
                "No decoded audio output: {}",
                log.display()
            );
            if video {
                assert!(
                    diagnostic.contains("VO: [null]"),
                    "No video output: {}",
                    log.display()
                );
            }
            println!("Native playback video={video}: 3 seconds played");
        }
        Ok(())
    }
    #[test]
    #[ignore = "Checks the reported Italian video and real mpv audio switching with null output"]
    fn real_original_audio_and_hls_track_switching() -> Result<(), Box<dyn std::error::Error>> {
        use crate::ffmpeg_export::{hls_attribute, parse_hls_attributes};
        let mpv = std::env::var("SONARPAD_TEST_MPV")?;
        let id = "EvA7-0XpGxM";
        let data = android_player(id, Some(false))?;
        let original_id =
            original_audio_track_id(&data).ok_or("Missing original audio metadata")?;
        assert_eq!(original_id, "it.4");
        let master = reqwest::Url::parse(
            data["streamingData"]["hlsManifestUrl"]
                .as_str()
                .ok_or("Missing HLS")?,
        )?;
        let playlist = reqwest::blocking::get(master.clone())?
            .error_for_status()?
            .text()?;
        let (initial, _) =
            youtube_hls_playback_urls(&master, &playlist, false, Some(480), Some(original_id))
                .ok_or("Missing original HLS selection")?;
        let selected_id = playlist
            .lines()
            .filter_map(|line| line.strip_prefix("#EXT-X-MEDIA:"))
            .find_map(|line| {
                let attrs = parse_hls_attributes(line);
                let uri = master.join(hls_attribute(&attrs, "URI")?).ok()?;
                (uri.as_str() == initial)
                    .then(|| hls_attribute(&attrs, "YT-EXT-AUDIO-CONTENT-ID").map(str::to_owned))
                    .flatten()
            });
        assert_eq!(selected_id.as_deref(), Some("it.4"));
        let visitor = data["responseContext"]["visitorData"]
            .as_str()
            .ok_or("Missing visitor")?;
        let tracks = vision_audio_tracks(id, "it", visitor).ok_or("Missing alternate tracks")?;
        let directory = std::env::temp_dir().join(format!(
            "sonarpad-original-track-test-{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::create_dir_all(&directory)?;
        let log = directory.join("mpv.log");
        let ipc = std::path::PathBuf::from(format!(
            r"\\.\pipe\sonarpad-original-audio-{}",
            uuid::Uuid::new_v4()
        ));
        let mut command = std::process::Command::new(&mpv);
        command.arg("--no-config");
        let config = std::path::Path::new(&mpv).with_file_name("mpv.conf");
        if config.is_file() {
            command.arg(format!("--include={}", config.display()));
        }
        let mut child = command
            .args([
                "--no-terminal",
                "--ytdl=no",
                "--ao=null",
                "--vo=null",
                "--idle=yes",
                "--network-timeout=12",
                "--msg-level=cplayer=debug",
            ])
            .arg(format!("--input-ipc-server={}", ipc.display()))
            .arg(format!("--log-file={}", log.display()))
            .arg(initial)
            .spawn()?;
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            crate::wait_for_youtube_mpv_file_loaded(
                &mut child,
                &ipc,
                Some(&log),
                crate::settings::Language::Italian,
                true,
            )?;
            let property = |name: &str| -> Result<Value, String> {
                let mut pipe = crate::open_mpv_ipc_pipe(&ipc)?;
                let response = crate::send_mpv_ipc_request_with_id(
                    &ipc,
                    &mut pipe,
                    &serde_json::json!({"command":["get_property",name]}).to_string(),
                    1,
                )?;
                Ok(response["data"].clone())
            };
            for language in ["en-US", "it", "en-US"] {
                let mut track = tracks
                    .iter()
                    .find(|track| track.language == language)
                    .ok_or("Missing requested language")?
                    .clone();
                let hls = track.hls_url.clone().ok_or("Missing alternate HLS URL")?;
                // A direct MP4 failure must not prevent switching through HLS.
                track.url = "http://127.0.0.1:1/unavailable".into();
                let before = property("time-pos")?
                    .as_f64()
                    .ok_or("Missing playback position")?;
                crate::switch_youtube_audio_track(&ipc, &track, &property("track-list")?)?;
                let started = std::time::Instant::now();
                loop {
                    let list = property("track-list")?;
                    let selected = list.as_array().is_some_and(|list| {
                        list.iter().any(|entry| {
                            entry["type"] == "audio"
                                && entry["selected"] == true
                                && entry["external-filename"].as_str() == Some(hls.as_str())
                        })
                    });
                    if selected
                        && property("audio-params")?["samplerate"]
                            .as_u64()
                            .unwrap_or(0)
                            > 0
                    {
                        break;
                    }
                    if started.elapsed() > Duration::from_secs(15) {
                        return Err(format!(
                            "Track switch failed for {language}; {}",
                            log.display()
                        )
                        .into());
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
                assert!(property("time-pos")?.as_f64().unwrap() >= before - 0.5);
                let playing = property("time-pos")?.as_f64().unwrap();
                std::thread::sleep(Duration::from_secs(1));
                assert!(property("time-pos")?.as_f64().unwrap() > playing + 0.5);
                println!("HLS audio switched to {language}; playback advancing");
            }
            println!("Original audio confirmed: Italian (it.4)");
            Ok(())
        })();
        if let Err(error) = child.kill() {
            eprintln!("Test process cleanup failed: {error}");
        }
        if let Err(error) = child.wait() {
            eprintln!("Test process wait failed: {error}");
        }
        result
    }
    #[test]
    #[ignore = "Downloads a small adaptive rendition and joins it using installed FFmpeg DLLs"]
    fn real_adaptive_mp4_mux() -> Result<(), Box<dyn std::error::Error>> {
        let initial = android_player("dQw4w9WgXcQ", None)?;
        let visitor = initial["responseContext"]["visitorData"]
            .as_str()
            .ok_or("Missing visitor data")?;
        let mut data = vision_player("dQw4w9WgXcQ", "en", visitor)?;
        data["streamingData"]["hlsManifestUrl"] = Value::Null;
        data["streamingData"]["formats"] = json!([]);
        data["streamingData"]["adaptiveFormats"]
            .as_array_mut()
            .ok_or("Missing adaptive formats")?
            .retain(|f| {
                f["mimeType"]
                    .as_str()
                    .is_some_and(|mime| mime.starts_with("audio/"))
                    || f["height"].as_u64().is_some_and(|height| height <= 144)
            });
        let (video, audio) = playback_streams(&data, true)?;
        let directory =
            std::env::temp_dir().join(format!("sonarpad-adaptive-mux-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&directory)?;
        let client = reqwest::blocking::Client::new();
        for (url, name) in [
            (video, "video.mp4"),
            (audio.ok_or("Missing audio")?, "audio.m4a"),
        ] {
            let mut response = client
                .get(url)
                .header("Range", "bytes=0-")
                .timeout(Duration::from_secs(90))
                .send()?
                .error_for_status()?;
            std::io::copy(
                &mut response,
                &mut std::fs::File::create(directory.join(name))?,
            )?;
        }
        let output = directory.join("result.mp4");
        crate::ffmpeg_export::remux_media_file_to_mp4_with_external_audio_stream(
            &directory.join("video.mp4"),
            &directory.join("audio.m4a"),
            &output,
            None,
            None,
        )?;
        assert!(crate::ffmpeg_source::has_real_video_stream(&output)?);
        assert_eq!(crate::ffmpeg_source::list_audio_streams(&output)?.len(), 1);
        println!(
            "MP4 with video and audio joined by DLLs: {}",
            output.display()
        );
        Ok(())
    }
    #[test]
    fn invalid_watch_url() {
        assert!(resolve_playback("https://example.org/watch?v=4K6cvc27_CE", true).is_err());
    }
}
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod catalog_fallback_tests {
    use super::*;
    use serde_json::json;
    fn result() -> Value {
        json!({"ok":true,"items":[{"kind":"song","id":"4K6cvc27_CE","video_id":"4K6cvc27_CE"}],"next_token":"next"})
    }
    fn request() -> Request {
        Request::search("Pink Floyd", "song").unwrap()
    }
    #[test]
    fn native_success_does_not_contact_other_providers() {
        let p = load_catalog(
            &request(),
            None,
            1,
            |t| {
                assert!(t.is_none());
                Ok(result())
            },
            |_, _| panic!(),
            |_| panic!(),
        )
        .unwrap();
        assert_eq!(p.next.as_deref(), Some("native:next"));
    }
    #[test]
    fn native_failure_uses_php() {
        let p = load_catalog(
            &request(),
            None,
            1,
            |_| Err("offline".into()),
            |t, p| {
                assert!(t.is_none());
                assert_eq!(p, 1);
                Ok(result())
            },
            |_| panic!(),
        )
        .unwrap();
        assert_eq!(p.next.as_deref(), Some("php:next"));
    }
    #[test]
    fn both_failures_use_ytdlp() {
        let p = load_catalog(
            &request(),
            None,
            1,
            |_| Err("offline".into()),
            |_, _| Err("offline".into()),
            |p| {
                assert_eq!(p, 1);
                Ok(result())
            },
        )
        .unwrap();
        assert_eq!(p.items.len(), 1);
    }
    #[test]
    fn php_cursor_never_reaches_native() {
        load_catalog(
            &request(),
            Some("php:opaque"),
            2,
            |_| panic!(),
            |t, p| {
                assert_eq!(t, Some("opaque"));
                assert_eq!(p, 2);
                Ok(result())
            },
            |_| panic!(),
        )
        .unwrap();
    }
    #[test]
    fn native_failure_replays_php_without_native_cursor() {
        let mut calls = 0;
        load_catalog(
            &request(),
            Some("native:albums:private"),
            3,
            |t| {
                assert_eq!(t, Some("albums:private"));
                Err("offline".into())
            },
            |t, p| {
                calls += 1;
                assert_eq!(p, calls);
                assert_eq!(t, if p == 1 { None } else { Some("next") });
                Ok(result())
            },
            |_| panic!(),
        )
        .unwrap();
        assert_eq!(calls, 3);
    }
    #[test]
    fn ytdlp_cursor_stays_with_ytdlp() {
        load_catalog(
            &request(),
            Some("ytdlp:2"),
            2,
            |_| panic!(),
            |_, _| panic!(),
            |p| {
                assert_eq!(p, 2);
                Ok(result())
            },
        )
        .unwrap();
    }
    #[test]
    fn all_failed_returns_error() {
        assert!(
            load_catalog(
                &request(),
                None,
                1,
                |_| Err("offline".into()),
                |_, _| Err("offline".into()),
                |_| Err("offline".into())
            )
            .is_err()
        );
    }
}

/// Persist the original catalog fields, not the UI label or a temporary media URL.
pub fn favorite_value(item: &Item) -> Value {
    serde_json::json!({"kind":item.kind,"id":item.id,"title":item.title,
        "video_id":item.video_id,"browse_id":item.browse_id,"browse_params":item.params,
        "artist":item.artist,"duration":item.duration,"subtitle":item.subtitle,"views":item.views,"available":item.available})
}
pub fn favorite_items(values: &[Value]) -> Vec<Item> {
    values
        .iter()
        .filter_map(Item::parse)
        .filter(|item| item.playable() || item.browse_request().is_some())
        .collect()
}
pub fn same_favorite(left: &Item, right: &Item) -> bool {
    if let (Some(a), Some(b)) = (left.watch_url(), right.watch_url()) {
        return a == b;
    }
    left.kind == right.kind
        && left.browse_request().is_some()
        && left.browse_request() == right.browse_request()
}
pub fn add_favorite(values: &mut Vec<Value>, item: &Item) -> bool {
    if (!item.playable() && item.browse_request().is_none())
        || favorite_items(values)
            .iter()
            .any(|saved| same_favorite(saved, item))
    {
        return false;
    }
    values.push(favorite_value(item));
    true
}
pub fn remove_favorite(values: &mut Vec<Value>, item: &Item) {
    values.retain(|value| !Item::parse(value).is_some_and(|saved| same_favorite(&saved, item)));
}
#[cfg(test)]
mod favorite_tests {
    use super::*;
    #[test]
    fn saved_artist_uses_selected_filter_but_albums_and_songs_keep_their_action() {
        let mut item = Item::parse(&serde_json::json!({
            "kind": "artist", "id": "UCartist", "title": "Gigi D'Alessio"
        }))
        .unwrap();
        for kind in TYPES.iter().copied().filter(|kind| *kind != "all") {
            assert_eq!(
                item.favorite_search(kind),
                Request::search("Gigi D'Alessio", kind).ok()
            );
        }
        assert!(item.favorite_search("all").is_none());
        assert!(item.favorite_search("invalid").is_none());
        for kind in ["album", "song", "playlist", "video"] {
            item.kind = kind.into();
            assert!(item.favorite_search("album").is_none());
        }
    }

    #[test]
    fn track_round_trip_and_duplicate_identity() {
        let a = Item::parse(
            &serde_json::json!({"kind":"song","id":"a","video_id":"abcdefghijk","title":"Same"}),
        )
        .unwrap();
        let mut favorites = Vec::new();
        assert!(add_favorite(&mut favorites, &a));
        let saved = serde_json::to_string(&favorites).unwrap();
        let mut restored: Vec<Value> = serde_json::from_str(&saved).unwrap();
        assert_eq!(favorite_items(&restored), vec![a.clone()]);
        let mut renamed = a.clone();
        renamed.title = "New title".into();
        assert!(!add_favorite(&mut restored, &renamed));
        remove_favorite(&mut restored, &renamed);
        assert!(restored.is_empty());
    }
    #[test]
    fn albums_keep_browse_parameters_and_same_titles_stay_distinct() {
        let a=Item::parse(&serde_json::json!({"kind":"album","id":"MPREone","title":"Same","browse_params":"special"})).unwrap();
        let mut b = a.clone();
        b.id = "MPREtwo".into();
        let mut saved = Vec::new();
        assert!(add_favorite(&mut saved, &a));
        assert!(add_favorite(&mut saved, &b));
        let restored = favorite_items(&saved);
        assert_eq!(restored.len(), 2);
        assert_eq!(restored[0].browse_request(), a.browse_request());
        remove_favorite(&mut saved, &a);
        assert_eq!(favorite_items(&saved), vec![b]);
    }
    #[test]
    fn damaged_and_unavailable_entries_are_not_opened() {
        assert!(
            favorite_items(&[
                Value::Null,
                serde_json::json!({"id":"x","kind":"song","available":false})
            ])
            .is_empty()
        );
    }
}

fn music_kind_descriptor(kind: &str, text: &str) -> bool {
    let values: &[&str] = match kind {
        "song" => &[
            "brano",
            "brani",
            "canzone",
            "canzoni",
            "song",
            "songs",
            "track",
            "tracks",
            "titre",
            "titres",
            "canción",
            "canciones",
            "música",
            "musica",
            "músicas",
            "utwór",
            "utwory",
            "skladba",
            "skladby",
            "пісня",
            "пісні",
            "melodie",
            "melodii",
            "歌曲",
        ],
        "video" => &[
            "video",
            "videos",
            "vídeo",
            "vídeos",
            "video musicali",
            "music video",
            "music videos",
            "videoclip",
            "videoclipuri",
            "musikvideo",
            "musikvideos",
            "clip",
            "clips",
        ],
        "artist" => &[
            "artista",
            "artisti",
            "artist",
            "artists",
            "artiste",
            "artistes",
            "artistas",
            "künstler",
            "umělec",
            "umělci",
            "виконавець",
            "виконавці",
            "艺人",
        ],
        "album" => &[
            "album",
            "albums",
            "álbum",
            "álbumes",
            "alben",
            "álbuns",
            "albumy",
            "alba",
            "альбом",
            "альбоми",
            "专辑",
        ],
        "playlist" => &[
            "playlist",
            "playlists",
            "playlisty",
            "liste",
            "список відтворення",
            "плейлисти",
            "播放列表",
        ],
        _ => &[],
    };
    values.contains(&text.to_lowercase().as_str())
}

#[cfg(test)]
mod media_result_tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn metadata_duration_views_and_kind_are_not_repeated() {
        let item = Item::parse(&json!({"id":"4K6cvc27_CE", "kind":"video", "title":"Example", "artist":"Singer", "subtitle":"Video • Singer • 5:34 • 12 mila visualizzazioni"})).unwrap();
        let text = item.display("it");
        assert_eq!(text.matches("Singer").count(), 1);
        assert_eq!(text.matches("Video").count(), 1);
        assert!(text.contains("5 minuti e 34 secondi"));
        assert!(!text.contains("5:34"));
        assert!(text.contains("12 mila visualizzazioni"));
        assert_eq!(Item::parse(&favorite_value(&item)).unwrap(), item);
    }
    #[test]
    fn dedicated_duration_takes_priority_over_subtitle_clock() {
        let item = Item::parse(&json!({"id":"4K6cvc27_CE","kind":"song","title":"Example","duration":"5:35","subtitle":"Singer • 5:34"})).unwrap();
        let label = item.display("it");
        assert!(label.contains("5 minuti e 35 secondi"));
        assert!(!label.contains("5:34"));
    }

    #[test]
    #[ignore = "Requires access to the live YouTube Music catalog"]
    fn live_song_and_video_search_rows_show_duration() {
        let client = Client::new("it", "").unwrap();
        for kind in ["song", "video"] {
            let page = client
                .load(
                    &Request::search("Pink Floyd Wish You Were Here", kind).unwrap(),
                    None,
                    1,
                )
                .unwrap();
            let item = page
                .items
                .iter()
                .find(|item| {
                    item.kind == kind
                        && crate::result_labels::clock_seconds(&item.duration).is_some()
                })
                .unwrap();
            let label = item.display("it");
            println!("{kind}: {label}");
            assert!(label.contains(&crate::result_labels::media_duration(
                &item.duration,
                crate::settings::Language::Italian
            )));
        }
    }
    #[test]
    fn album_playlist_artist_have_types_without_fake_durations() {
        for kind in ["album", "playlist", "artist"] {
            let item =
                Item::parse(&json!({"id":"collection", "kind":kind, "title":"Example"})).unwrap();
            assert!(item.display("it").contains(&label("it", kind)));
            assert!(!item.display("it").contains("0 secondi"));
        }
    }
}
