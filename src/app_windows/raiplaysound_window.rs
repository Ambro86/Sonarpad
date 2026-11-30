use std::collections::HashMap;
use std::sync::Arc;
use windows::Win32::Foundation::HWND;

use crate::app_windows::youtube_transcript_window::{
    self, MultilineSearchOptions, MultilineSelectionItem, MultilineSelectionResult,
};
use crate::settings::Language;
use crate::tools::raiplaysound::{self, BrowseItem, BrowseItemKind, BrowsePage};
use crate::{RaiAudioOrigin, show_error, with_state};

enum BrowseOutcome {
    Cancelled,
    AudioStarted,
}

pub fn open(parent: HWND) {
    let language = with_state(parent, |state| state.settings.language).unwrap_or_default();
    if language != Language::Italian {
        return;
    }
    if !crate::app_windows::rai_audiodescrizioni_window::ensure_rai_luce_access(parent, language) {
        return;
    }

    crate::screen_reader_speak("Caricamento generi RaiPlay Sound");
    let page = match raiplaysound::load_root_page() {
        Ok(page) => page,
        Err(err) => {
            show_error(parent, language, &err);
            return;
        }
    };
    with_state(parent, |state| {
        state.raiplaysound_navigation_stack.clear();
        state.last_raiplaysound_page_path = None;
        state.last_raiplaysound_item_id = None;
    });
    let _outcome = browse_page(parent, language, page, None, Vec::new());
}

pub fn reopen_last(parent: HWND) {
    let language = with_state(parent, |state| state.settings.language).unwrap_or_default();
    if language != Language::Italian {
        return;
    }
    if !crate::app_windows::rai_audiodescrizioni_window::ensure_rai_luce_access(parent, language) {
        return;
    }

    let (saved_stack, saved_page, saved_item_id) = with_state(parent, |state| {
        (
            state.raiplaysound_navigation_stack.clone(),
            state.last_raiplaysound_page_path.clone(),
            state.last_raiplaysound_item_id.clone(),
        )
    })
    .unwrap_or((Vec::new(), None, None));

    let page = match saved_page {
        Some(path) => raiplaysound::load_page(&path),
        None => raiplaysound::load_root_page(),
    };
    match page {
        Ok(page) => {
            crate::set_foreground_window_safe(parent);
            let _outcome = browse_page(parent, language, page, saved_item_id, saved_stack);
        }
        Err(err) => show_error(parent, language, &err),
    }
}

fn episode_context_actions(
    parent: HWND,
    language: Language,
    items: &[BrowseItem],
) -> Vec<crate::app_windows::interpreter_select_window::InterpreterContextAction> {
    let episodes: Arc<HashMap<_, _>> = Arc::new(
        items
            .iter()
            .filter(|item| item.kind == BrowseItemKind::Audio)
            .filter_map(|item| {
                let url = item.audio_url.as_deref()?.trim();
                (!url.is_empty()).then(|| (item.id.clone(), (url.to_owned(), item.title.clone())))
            })
            .collect(),
    );
    let action = |key: &str, run: fn(HWND, Language, String, Option<String>)| {
        let enabled = Arc::clone(&episodes);
        let selected = Arc::clone(&episodes);
        crate::app_windows::interpreter_select_window::InterpreterContextAction {
            label: crate::app_windows::rai_audiodescrizioni_window::context_menu_label(
                language, key,
            ),
            ctrl_c_shortcut: false,
            delete_shortcut: false,
            children: Vec::new(),
            enabled: Arc::new(move |id| enabled.contains_key(id)),
            handler: Arc::new(move |id| {
                let Some((url, title)) = selected.get(&id) else {
                    return;
                };
                match crate::tools::rai_audiodescrizioni::resolve_final_audio_url(url) {
                    Ok(url) => run(parent, language, url, Some(title.clone())),
                    Err(err) => show_error(parent, language, &err),
                }
            }),
        }
    };
    vec![
        action(
            "playback.download_episode",
            crate::save_rai_audio_description_context_media,
        ),
        action("playback.transcribe_current", |parent, _, url, title| {
            crate::start_whisper_transcription_for_raiplay_context(parent, url, title)
        }),
    ]
}

fn browse_page(
    parent: HWND,
    language: Language,
    mut page: BrowsePage,
    mut selected_id: Option<String>,
    mut history: Vec<(String, Option<String>)>,
) -> BrowseOutcome {
    let mut current_search_query = String::new();
    loop {
        if page.items.is_empty() {
            show_error(
                parent,
                language,
                "Nessun contenuto disponibile in RaiPlay Sound.",
            );
            return BrowseOutcome::Cancelled;
        }

        let selection_items = page
            .items
            .iter()
            .map(|item| MultilineSelectionItem {
                id: item.id.clone(),
                title: item.title.clone(),
                description: item.description.clone(),
            })
            .collect::<Vec<_>>();
        let context_items_for_copy_enabled = page.items.clone();
        let context_items_for_copy_handler = page.items.clone();
        let copy_context_action =
            crate::app_windows::interpreter_select_window::InterpreterContextAction {
                label: format!(
                    "{} (Ctrl+C)",
                    crate::i18n::tr(language, "rai_audiodescrizioni.copy_audio_url")
                ),
                ctrl_c_shortcut: true,
                delete_shortcut: false,
                children: Vec::new(),
                enabled: Arc::new(move |selected_id: &str| {
                    context_items_for_copy_enabled
                        .iter()
                        .find(|item| item.id == selected_id)
                        .map(|item| {
                            item.kind == BrowseItemKind::Audio
                                && item
                                    .audio_url
                                    .as_ref()
                                    .map(|url| !url.trim().is_empty())
                                    .unwrap_or(false)
                        })
                        .unwrap_or(false)
                }),
                handler: Arc::new(move |selected_id: String| {
                    if let Some(item) = context_items_for_copy_handler
                        .iter()
                        .find(|item| item.id == selected_id)
                        && let Some(audio_url) = item.audio_url.as_ref()
                    {
                        crate::app_windows::rai_audiodescrizioni_window::copy_text_to_clipboard(
                            parent,
                            &crate::app_windows::rai_audiodescrizioni_window::format_resolved_audio_url_clipboard_text(
                                language, &item.title, audio_url,
                            ),
                        );
                    }
                }),
            };
        let context_items_for_podcast_enabled = page.items.clone();
        let container_url = page.source.clone();
        let container_url_for_enabled = container_url.clone();
        let container_title = page.title.clone();
        let add_to_podcasts_context_action =
            crate::app_windows::interpreter_select_window::InterpreterContextAction {
                label: "Aggiungi ai podcast".to_string(),
                ctrl_c_shortcut: false,
                delete_shortcut: false,
                children: Vec::new(),
                enabled: Arc::new(move |selected_id: &str| {
                    if !raiplaysound::is_raiplaysound_url(&container_url_for_enabled) {
                        return false;
                    }
                    context_items_for_podcast_enabled
                        .iter()
                        .find(|item| item.id == selected_id)
                        .map(|item| {
                            item.kind == BrowseItemKind::Audio
                                && item
                                    .audio_url
                                    .as_ref()
                                    .map(|url| !url.trim().is_empty())
                                    .unwrap_or(false)
                        })
                        .unwrap_or(false)
                }),
                handler: Arc::new(move |selected_id: String| {
                    if selected_id.trim().is_empty() {
                        return;
                    }
                    if crate::app_windows::podcasts_window::add_podcast_source(
                        parent,
                        &container_url,
                        &container_title,
                    )
                    .is_some()
                    {
                        crate::screen_reader_speak(&crate::i18n::tr(language, "podcasts.added"));
                        crate::app_windows::podcasts_window::show_subscription_confirmation(
                            parent, language,
                        );
                    } else {
                        crate::screen_reader_speak("Podcast gia presente");
                    }
                }),
            };

        let mut context_actions = episode_context_actions(parent, language, &page.items);
        context_actions.extend([copy_context_action, add_to_podcasts_context_action]);
        let selection = youtube_transcript_window::select_multiline_items_with_search(
            parent,
            language,
            page.title.clone(),
            selection_items,
            selected_id.clone(),
            MultilineSearchOptions {
                initial_query: current_search_query.clone(),
                search_button_label: "Cerca".to_string(),
                show_search_edit: true,
                secondary_action_label: None,
                context_actions,
                right_arrow_accepts_selection: true,
                left_arrow_closes: true,
                escape_stops_active_player: false,
                refresh: None,
            },
        );
        let selected_item_id = match selection {
            MultilineSelectionResult::Selected(id) => id,
            MultilineSelectionResult::Search(query) => {
                let trimmed_query = query.trim();
                if trimmed_query.is_empty() {
                    continue;
                }
                crate::screen_reader_speak("Ricerca RaiPlay Sound in corso");
                match raiplaysound::search(trimmed_query) {
                    Ok(search_page) => {
                        history.push((page.source.clone(), selected_id.clone()));
                        page = search_page;
                        selected_id = None;
                        current_search_query = trimmed_query.to_string();
                        continue;
                    }
                    Err(err) => {
                        show_error(parent, language, &err);
                        continue;
                    }
                }
            }
            MultilineSelectionResult::SecondaryAction => {
                continue;
            }
            MultilineSelectionResult::Cancelled => {
                if crate::app_windows::raiplay_window::take_context_transcription_browser_exit(
                    parent,
                ) {
                    return BrowseOutcome::Cancelled;
                }
                if let Some((previous_page_path, previous_selected_id)) = history.pop() {
                    match raiplaysound::load_page(&previous_page_path) {
                        Ok(previous_page) => {
                            page = previous_page;
                            selected_id = previous_selected_id;
                            continue;
                        }
                        Err(err) => {
                            show_error(parent, language, &err);
                        }
                    }
                }
                return BrowseOutcome::Cancelled;
            }
        };

        let Some(selected_item) = page
            .items
            .iter()
            .find(|item| item.id == selected_item_id)
            .cloned()
        else {
            show_error(
                parent,
                language,
                "Impossibile aprire l'elemento selezionato.",
            );
            return BrowseOutcome::Cancelled;
        };

        selected_id = Some(selected_item.id.clone());
        current_search_query.clear();
        match selected_item.kind {
            BrowseItemKind::Page => {
                let Some(path_id) = selected_item.path_id.as_deref() else {
                    show_error(
                        parent,
                        language,
                        "La pagina RaiPlay Sound selezionata non ha un percorso valido.",
                    );
                    continue;
                };
                crate::screen_reader_speak("Caricamento contenuto RaiPlay Sound");
                match raiplaysound::load_page(path_id) {
                    Ok(next_page) => {
                        history.push((page.source.clone(), selected_id.clone()));
                        page = next_page;
                        selected_id = None;
                        continue;
                    }
                    Err(err) => show_error(parent, language, &err),
                }
            }
            BrowseItemKind::Audio => {
                if open_audio_item(parent, language, &page, &selected_item, &history) {
                    return BrowseOutcome::AudioStarted;
                }
            }
        }
    }
}

fn open_audio_item(
    parent: HWND,
    language: Language,
    page: &BrowsePage,
    item: &BrowseItem,
    history: &[(String, Option<String>)],
) -> bool {
    let Some(audio_url) = item
        .audio_url
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    else {
        show_error(
            parent,
            language,
            "Il contenuto selezionato non ha un URL audio disponibile.",
        );
        return false;
    };

    let title = item.title.trim();
    if let Err(error) = crate::launch_stream_url_in_mpv(
        parent,
        audio_url.trim(),
        (!title.is_empty()).then_some(title),
        None,
        None,
        None,
    ) {
        show_error(parent, language, &error);
        return false;
    }
    with_state(parent, |state| {
        state.raiplaysound_navigation_stack = history.to_vec();
        state.last_raiplaysound_page_path = Some(page.source.clone());
        state.last_raiplaysound_item_id = Some(item.id.clone());
        state.active_podcast_episode_from_rai = RaiAudioOrigin::RaiPlaySound;
        state.raiplay_live_audio_variants.clear();
    });
    crate::focus_editor(parent);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn context_menu_offers_save_and_transcribe_only_for_playable_episodes() {
        let item = |id: &str, kind, url: Option<&str>| BrowseItem {
            id: id.into(),
            title: id.into(),
            description: None,
            path_id: None,
            audio_url: url.map(String::from),
            kind,
        };
        let items = [
            item(
                "episode",
                BrowseItemKind::Audio,
                Some("https://example.org/episode.mp3"),
            ),
            item("page", BrowseItemKind::Page, None),
            item("empty", BrowseItemKind::Audio, Some(" ")),
        ];
        let actions = episode_context_actions(HWND(0), Language::Italian, &items);
        assert_eq!(actions.len(), 2);
        for (action, key) in actions
            .iter()
            .zip(["playback.download_episode", "playback.transcribe_current"])
        {
            assert_eq!(
                action.label,
                crate::app_windows::rai_audiodescrizioni_window::context_menu_label(
                    Language::Italian,
                    key
                )
            );
            assert!((action.enabled)("episode"));
            for id in ["page", "empty", "unknown"] {
                assert!(!(action.enabled)(id));
            }
        }
    }
}
