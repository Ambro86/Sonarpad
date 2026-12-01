use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex, OnceLock};

use windows::Win32::Foundation::HWND;

use crate::app_windows::interpreter_select_window;
use crate::app_windows::interpreter_select_window::{
    InterpreterContextAction, InterpreterSecondaryActionOptions, InterpreterSelectionResult,
};
use crate::settings::Language;
use crate::tools::sonarpad_audiodescrizioni::{CatalogItem, CatalogPage, CatalogRequest};
use crate::{show_error, with_state};

const NEXT: &str = "Vai alla pagina successiva";
const PREVIOUS: &str = "Vai alla pagina precedente";
const ALL: &str = "Tutte le audiodescrizioni Sonarpad";

struct CatalogView {
    request: CatalogRequest,
    title: String,
    pages: Vec<CatalogPage>,
    index: usize,
    selected: Option<String>,
}

impl CatalogView {
    fn open(request: CatalogRequest, title: String) -> Result<Self, String> {
        let page = request.load(0)?;
        Ok(Self {
            request,
            title,
            pages: vec![page],
            index: 0,
            selected: None,
        })
    }

    fn page(&self) -> &CatalogPage {
        &self.pages[self.index]
    }

    fn advance(&mut self, offset: usize) -> Result<(), String> {
        if self.index + 1 == self.pages.len() {
            self.pages.push(self.request.load(offset)?);
        }
        self.index += 1;
        self.selected = None;
        Ok(())
    }
}

struct SonarpadPlayerReturnContext {
    views: Vec<CatalogView>,
    stream_url: String,
}

static SONARPAD_PLAYER_RETURN_CONTEXT: OnceLock<Mutex<Option<SonarpadPlayerReturnContext>>> =
    OnceLock::new();

fn player_return_context() -> &'static Mutex<Option<SonarpadPlayerReturnContext>> {
    SONARPAD_PLAYER_RETURN_CONTEXT.get_or_init(|| Mutex::new(None))
}

fn remember_player_return_context(context: SonarpadPlayerReturnContext) {
    if let Ok(mut stored) = player_return_context().lock() {
        *stored = Some(context);
    }
}

fn clear_player_return_context() {
    if let Ok(mut stored) = player_return_context().lock() {
        *stored = None;
    }
}

pub(crate) fn restore_after_player_stop(parent: HWND, stopped_url: Option<&str>) -> bool {
    let Some(stopped_url) = stopped_url else {
        return false;
    };
    let context = player_return_context()
        .lock()
        .ok()
        .and_then(|mut stored| stored.take_if(|context| context.stream_url == stopped_url));
    let Some(context) = context else {
        return false;
    };

    let language = with_state(parent, |state| state.settings.language).unwrap_or_default();
    crate::enable_window_safe(parent, true);
    crate::set_foreground_window_safe(parent);
    browse_catalog(parent, language, context.views);
    true
}

pub fn open(parent: HWND) {
    let language = with_state(parent, |state| state.settings.language).unwrap_or_default();
    if language != Language::Italian {
        return;
    }
    if crate::settings::load_saved_rai_luce_code().is_none() {
        return;
    }
    crate::screen_reader_speak("Caricamento audiodescrizioni Sonarpad");
    match CatalogView::open(CatalogRequest::Recent, "Audiodescrizioni Sonarpad".into()) {
        Ok(view) => browse_catalog(parent, language, vec![view]),
        Err(error) => show_error(parent, language, &error),
    }
}

fn context_menu_label(language: Language, key: &str) -> String {
    crate::i18n::tr(language, key)
        .replace('&', "")
        .split('\t')
        .next()
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn catalog_context_actions(
    parent: HWND,
    language: Language,
    items_by_key: HashMap<String, CatalogItem>,
) -> Vec<InterpreterContextAction> {
    let items = Arc::new(items_by_key);
    let enabled_for = |items: Arc<HashMap<String, CatalogItem>>| {
        Arc::new(move |selected_key: &str| {
            items
                .get(selected_key)
                .map(|item| {
                    !item.download_url.trim().is_empty()
                        || item
                            .stream_url
                            .as_deref()
                            .is_some_and(|url| !url.trim().is_empty())
                })
                .unwrap_or(false)
        }) as Arc<dyn Fn(&str) -> bool + Send + Sync>
    };

    let save_items = Arc::clone(&items);
    let save_action = InterpreterContextAction {
        label: context_menu_label(language, "playback.download_episode"),
        ctrl_c_shortcut: false,
        delete_shortcut: false,
        enabled: enabled_for(Arc::clone(&items)),
        handler: Arc::new(move |selected_key: String| {
            let Some(item) = save_items.get(&selected_key) else {
                return;
            };
            let download_url = if !item.download_url.trim().is_empty() {
                item.download_url.trim().to_string()
            } else {
                item.stream_url
                    .as_deref()
                    .unwrap_or_default()
                    .trim()
                    .to_string()
            };
            if download_url.is_empty() {
                show_error(
                    parent,
                    language,
                    "Il contenuto selezionato non ha un URL di download disponibile.",
                );
                return;
            }
            crate::save_remote_media_url_direct(
                parent,
                language,
                download_url,
                item.suggested_download_name(),
            );
        }),
        children: Vec::new(),
    };

    let copy_items = Arc::clone(&items);
    let copy_action = InterpreterContextAction {
        label: "Copia URL audio (Ctrl+C)".to_string(),
        ctrl_c_shortcut: true,
        delete_shortcut: false,
        enabled: enabled_for(items),
        handler: Arc::new(move |selected_key: String| {
            let Some(item) = copy_items.get(&selected_key) else {
                return;
            };
            let url = item
                .stream_url
                .as_deref()
                .filter(|url| !url.trim().is_empty())
                .unwrap_or(item.download_url.as_str());
            if !url.trim().is_empty() {
                crate::app_windows::rai_audiodescrizioni_window::copy_text_to_clipboard(
                    parent, url,
                );
            }
        }),
        children: Vec::new(),
    };

    vec![save_action, copy_action]
}

type SearchRows = (Vec<String>, Vec<InterpreterContextAction>, Option<String>);

pub(super) struct CatalogSearch {
    pub(super) parent: HWND,
    language: Language,
    original_labels: Vec<String>,
    original_actions: Vec<InterpreterContextAction>,
    displayed: Rc<RefCell<Option<CatalogView>>>,
    pending: Option<Receiver<Result<CatalogView, String>>>,
    query: String,
}

impl CatalogSearch {
    pub(super) fn start(&mut self, query: &str) -> bool {
        self.query = query.to_string();
        self.pending = None;
        self.displayed.borrow_mut().take();
        if query.is_empty() {
            return false;
        }
        let query = query.to_owned();
        let (sender, receiver) = mpsc::channel();
        self.pending = Some(receiver);
        std::thread::spawn(move || {
            let title = format!("Risultati per {query}");
            let _delivered = sender.send(CatalogView::open(CatalogRequest::Search(query), title));
        });
        true
    }

    pub(super) fn poll(&mut self, current: &str) -> Option<SearchRows> {
        if current != self.query {
            return None;
        }
        if current.is_empty() {
            return Some((
                self.original_labels.clone(),
                self.original_actions.clone(),
                None,
            ));
        }
        let response = match self.pending.as_ref()?.try_recv() {
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("Ricerca interrotta.".into()),
            Ok(result) => result,
        };
        self.pending = None;
        match response {
            Ok(view) => {
                let page = view.page();
                let (entries, mut labels) = build_display_items(&page.items, false);
                if page.next_offset.is_some() {
                    labels.push(NEXT.into());
                }
                let actions = catalog_context_actions(
                    self.parent,
                    self.language,
                    entries.into_iter().collect(),
                );
                let message = page.total.map(|count| {
                    crate::i18n::tr_f(
                        self.language,
                        "interpreter_select.results_count",
                        &[("count", &count.to_string())],
                    )
                });
                *self.displayed.borrow_mut() = Some(view);
                Some((labels, actions, message))
            }
            Err(error) => Some((Vec::new(), Vec::new(), Some(error))),
        }
    }
}

fn browse_catalog(parent: HWND, language: Language, mut views: Vec<CatalogView>) {
    while let Some(view) = views.last_mut() {
        let recent = matches!(view.request, CatalogRequest::Recent);
        let page = view.page();
        let (entries, mut labels) = build_display_items(&page.items, recent);
        let next_offset = page.next_offset;
        if view.index > 0 {
            labels.insert(0, PREVIOUS.into());
        }
        if next_offset.is_some() {
            labels.push(NEXT.into());
        }
        let actions = catalog_context_actions(parent, language, entries.iter().cloned().collect());
        let displayed = Rc::new(RefCell::new(None));
        let selection = if recent {
            let search = CatalogSearch {
                parent,
                language,
                original_labels: labels.clone(),
                original_actions: actions.clone(),
                displayed: Rc::clone(&displayed),
                pending: None,
                query: String::new(),
            };
            interpreter_select_window::select_catalog_with_search(
                labels,
                language,
                view.title.clone(),
                InterpreterSecondaryActionOptions {
                    label: ALL.into(),
                    filter_label: Some(
                        "Cerca in tutte le audiodescrizioni per iniziale o per parola".into(),
                    ),
                },
                view.selected.clone(),
                actions,
                search,
            )
        } else {
            interpreter_select_window::select_interpreter_with_context_actions_and_back_navigation_without_parent_restore_on_accept(
                parent, labels, language, view.title.clone(), view.selected.clone(), actions,
            )
        };
        crate::enable_window_safe(parent, true);
        crate::set_foreground_window_safe(parent);
        let displayed_view = displayed.borrow_mut().take();
        if let Some(filtered) = displayed_view {
            match &selection {
                Some(InterpreterSelectionResult::Item(_)) => views.push(filtered),
                Some(InterpreterSelectionResult::Search(query))
                    if matches!(&filtered.request, CatalogRequest::Search(text) if text == query)
                        && !filtered.page().items.is_empty() =>
                {
                    views.push(filtered);
                    continue;
                }
                _ => {}
            }
        }
        let Some(view) = views.last_mut() else { break };
        let page = view.page();
        let next_offset = page.next_offset;
        let (request, title) = match selection {
            Some(InterpreterSelectionResult::Search(query)) => (
                CatalogRequest::Search(query.clone()),
                format!("Risultati per {query}"),
            ),
            Some(InterpreterSelectionResult::SecondaryAction) => {
                (CatalogRequest::Folder(String::new()), ALL.into())
            }
            Some(InterpreterSelectionResult::BackNavigation) => {
                views.pop();
                continue;
            }
            None => break,
            Some(InterpreterSelectionResult::Item(label)) => {
                view.selected = Some(label.clone());
                if label == NEXT
                    && let Some(offset) = next_offset
                {
                    if let Err(error) = view.advance(offset) {
                        show_error(parent, language, &error);
                    }
                    continue;
                }
                if label == PREVIOUS && view.index > 0 {
                    view.index -= 1;
                    view.selected = Some(NEXT.into());
                    continue;
                }
                let (entries, _) = build_display_items(
                    &view.page().items,
                    matches!(view.request, CatalogRequest::Recent),
                );
                let Some((_, item)) = entries.into_iter().find(|(key, _)| *key == label) else {
                    continue;
                };
                if !item.is_folder() {
                    open_item(parent, language, &item, views);
                    return;
                }
                (
                    CatalogRequest::Folder(item.path.trim_matches('/').into()),
                    item.title,
                )
            }
        };
        match CatalogView::open(request, title) {
            Ok(next) if next.page().items.is_empty() && next.page().next_offset.is_none() => {
                crate::show_info(parent, language, "Nessun risultato.")
            }
            Ok(next) => {
                if matches!(next.request, CatalogRequest::Search(_))
                    && let Some(count) = next.page().total
                {
                    crate::screen_reader_speak(&crate::i18n::tr_f(
                        language,
                        "interpreter_select.results_count",
                        &[("count", &count.to_string())],
                    ));
                }
                views.push(next);
            }
            Err(error) => show_error(parent, language, &error),
        }
    }
    crate::focus_editor(parent);
}

fn open_item(parent: HWND, language: Language, item: &CatalogItem, views: Vec<CatalogView>) {
    let Some(stream_url) = item
        .stream_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
    else {
        show_error(
            parent,
            language,
            "Il contenuto selezionato non ha un URL di riproduzione disponibile.",
        );
        return;
    };
    let title = item.title.trim();
    let title = (!title.is_empty()).then_some(title);
    remember_player_return_context(SonarpadPlayerReturnContext {
        views,
        stream_url: stream_url.to_string(),
    });
    if let Err(err) = crate::launch_stream_url_in_mpv(parent, stream_url, title, None, None, None) {
        clear_player_return_context();
        show_error(parent, language, &err);
        return;
    }
    crate::focus_editor(parent);
}

fn build_display_items(
    items: &[CatalogItem],
    show_date: bool,
) -> (Vec<(String, CatalogItem)>, Vec<String>) {
    let mut used = HashSet::from([NEXT.to_string(), PREVIOUS.to_string()]);
    let mut display_items = Vec::with_capacity(items.len());
    let mut labels = Vec::with_capacity(items.len());

    for item in items {
        let base_label = format_item_label(item, show_date);
        let unique_label = ensure_unique_label(base_label, item, &mut used);
        labels.push(unique_label.clone());
        display_items.push((unique_label, item.clone()));
    }

    (display_items, labels)
}

fn format_item_label(item: &CatalogItem, show_date: bool) -> String {
    let title = item.title.trim();
    let mut parts = vec![if title.is_empty() {
        "Audiodescrizione Sonarpad".to_string()
    } else {
        title.to_string()
    }];
    let plot = item.plot.trim();
    if !plot.is_empty() {
        parts.push(format!("Trama: {plot}"));
    }
    if show_date && let Some(date) = display_date(item) {
        parts.push(date);
    }
    parts.join(" - ")
}

fn display_date(item: &CatalogItem) -> Option<String> {
    let raw = item.modified_at.as_deref()?.trim();
    let date = raw.split('T').next().unwrap_or(raw);
    let mut parts = date.split('-');
    let year = parts.next()?;
    let month = parts.next()?;
    let day = parts.next()?;
    if year.len() == 4 && month.len() == 2 && day.len() == 2 {
        Some(format!("{day}/{month}/{year}"))
    } else {
        None
    }
}

fn ensure_unique_label(
    base_label: String,
    item: &CatalogItem,
    used: &mut HashSet<String>,
) -> String {
    if used.insert(base_label.clone()) {
        return base_label;
    }

    let parent = item.parent.trim();
    if !parent.is_empty() {
        let candidate = format!("{base_label} - {parent}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
    }

    let stable_key = item.stable_key();
    for suffix in 2.. {
        let candidate = format!("{base_label} ({suffix})");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        if suffix > 1000 {
            return format!("{base_label} - {stable_key}");
        }
    }
    unreachable!()
}
