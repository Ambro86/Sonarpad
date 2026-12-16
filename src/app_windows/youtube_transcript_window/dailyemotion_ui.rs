use super::super::interpreter_select_window::{
    InterpreterContextAction,
    select_interpreter_with_context_actions_without_parent_restore_on_accept,
};
use super::*;
use crate::dailyemotion;
use serde::{Deserialize, Serialize};

pub(super) const RECENT: &str = "dailyemotion:recent";
const RETURN_PREFIX: &str = "dailyemotion:return:";

#[derive(Clone, Serialize, Deserialize)]
struct Location {
    input: String,
    channels: bool,
    page: usize,
    selected: Option<String>,
}

impl Location {
    fn new(input: String, channels: bool) -> Self {
        Self {
            input,
            channels,
            page: 0,
            selected: None,
        }
    }
}

fn extractor_path() -> PathBuf {
    let local = settings_dir().join(YTDLP_EXE_NAME);
    if local.is_file() {
        local
    } else {
        find_ytdlp_in_path().unwrap_or(local)
    }
}

pub(super) fn video_actions(
    parent: HWND,
    language: Language,
    entries: Arc<Vec<StreamCollectionEntry>>,
) -> Vec<InterpreterContextAction> {
    youtube_video_context_actions(
        parent,
        language,
        Arc::new(extractor_path()),
        entries,
        PlaylistDownloadOptions {
            format: StreamOutputFormat::Auto,
            quality: StreamQualitySelection::Original,
        },
    )
}

pub(super) fn video_entry(url: &str, title: &str) -> StreamCollectionEntry {
    StreamCollectionEntry {
        url: url.into(),
        title: title.into(),
        label: title.into(),
        position: 0,
    }
}

fn play(parent: HWND, language: Language, id: &str, label: Option<&str>) -> Result<bool, String> {
    let url = format!("https://www.dailymotion.com/video/{id}");
    let options = crate::StreamMpvOptions {
        title: label,
        ytdlp_path: None,
        ytdl_format: None,
        ytdlp_credentials: None,
        user_agent: None,
        prefer_audio_description: false,
        allow_bookmark_resume: true,
        force_video: false,
        live_tv: false,
        configure_tv_tracks_async: false,
        playlist_previous: None,
    };
    let direct = stream_task_responsive(
        parent,
        "stream_audio.player_loading",
        "stream_audio.player_loading",
        || dailyemotion::resolve(id),
    );
    let direct = match direct {
        Ok(dailyemotion::VideoStatus::Deleted) => {
            show_error(
                parent,
                language,
                &i18n::tr(language, "dailyemotion.video_deleted"),
            );
            return Ok(false);
        }
        Ok(dailyemotion::VideoStatus::Available(media)) => Ok(media),
        Err(error) => Err(error),
    };
    let mut title = label.unwrap_or("DailyEmotion").to_owned();
    let result = direct.and_then(|media| {
        if !media.title.is_empty() {
            title = media.title;
        }
        crate::launch_stream_with_tracks(
            parent,
            &url,
            crate::StreamMpvOptions {
                title: Some(&title),
                ..options
            },
            Some(&media.video),
            media.audio.as_deref(),
            false,
        )
    });
    if let Err(error) = result {
        if error.contains("richiesta più recente") {
            return Err(error);
        }
        crate::log_debug("DailyEmotion: direct playback unavailable, retrying with yt-dlp");
        let path = extractor_path();
        let path = if path.is_file() {
            path
        } else {
            let Some(path) = ensure_ytdlp_available(parent, language, &labels(language), None)?
            else {
                return Ok(false);
            };
            path
        };
        if title == "DailyEmotion"
            && let Some(name) = probe_stream_media_title(&path, &url)
        {
            title = name;
        }
        crate::launch_stream_with_tracks(
            parent,
            &url,
            crate::StreamMpvOptions {
                ytdlp_path: Some(&path),
                title: Some(&title),
                ..options
            },
            None,
            None,
            false,
        )?;
    }
    set_active_stream_save_context(youtube_selection_save_context(
        parent,
        &extractor_path(),
        &video_entry(&url, &title),
        StreamOutputFormat::Auto,
        StreamQualitySelection::Original,
    ));
    crate::menu::update_playback_menu(parent, true);
    with_state(parent, |app| {
        let recent = &mut app.settings.dailyemotion_recent;
        recent.retain(|v| v.url != url);
        recent.insert(0, StreamFavorite { url, label: title });
        recent.truncate(100);
        save_settings(app.settings.clone());
    });
    Ok(true)
}

pub(crate) fn open(parent: HWND) {
    let language = with_state(parent, |s| s.settings.language).unwrap_or_default();
    let Some(input) = show_provider_dialog(parent, language, StreamOutputFormat::Auto, true) else {
        post_focus_editor(parent);
        return;
    };
    if let Some((favorite, index)) = input.favorite_media_action {
        restore_stream_parent_after_selection(parent);
        let actions = video_actions(
            parent,
            language,
            Arc::new(vec![video_entry(&favorite.url, &favorite.label)]),
        );
        if let Some(action) = actions.get(index) {
            (action.handler)(favorite.label);
            take_context_transcription_unwind(parent);
            take_context_audio_description_unwind(parent);
        }
        return;
    }
    let query = input.url.trim();
    if query.is_empty() {
        post_focus_editor(parent);
        return;
    }
    let result = if let Some(id) = dailyemotion::video_id(query) {
        crate::clear_active_youtube_return_context(parent);
        let favorite = with_state(parent, |s| {
            s.settings
                .dailyemotion_favorites
                .iter()
                .find(|f| f.url == query)
                .map(|f| f.label.clone())
        })
        .flatten();
        play(parent, language, &id, favorite.as_deref()).map(|_| ())
    } else if Url::parse(query).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
        && dailyemotion::channel_id(query).is_none()
    {
        Err(i18n::tr(language, "stream_audio.invalid_url"))
    } else {
        browse(
            parent,
            language,
            vec![Location::new(query.into(), input.search_type == 1)],
        )
    };
    if let Err(err) = result {
        show_error(parent, language, &err);
        post_focus_editor(parent);
    }
}

pub(super) fn reopen(parent: HWND, context: &crate::YouTubeReturnContext) -> bool {
    let Some(encoded) = context
        .input
        .as_deref()
        .and_then(|v| v.strip_prefix(RETURN_PREFIX))
    else {
        return false;
    };
    let language = with_state(parent, |s| s.settings.language).unwrap_or_default();
    if let Ok(stack) = serde_json::from_str(encoded)
        && let Err(e) = browse(parent, language, stack)
    {
        show_error(parent, language, &e);
    }
    true
}

fn browse(parent: HWND, language: Language, mut stack: Vec<Location>) -> Result<(), String> {
    let previous = i18n::tr(language, STREAM_SELECTION_PREVIOUS_KEY);
    let next = i18n::tr(language, STREAM_SELECTION_LOAD_MORE_KEY);
    while let Some(location) = stack.last_mut() {
        let (data, more) = if location.input == RECENT {
            let items =
                with_state(parent, |s| s.settings.dailyemotion_recent.clone()).unwrap_or_default();
            (
                items
                    .into_iter()
                    .map(|f| serde_json::json!({"url":f.url,"title":f.label}))
                    .collect(),
                false,
            )
        } else {
            stream_task_responsive(parent, "podcasts.loading", "podcasts.loading", || {
                dailyemotion::page(&location.input, location.channels, location.page)
            })?
        };
        let entries = Arc::new(collect_stream_collection_entries(&data, language, false));
        if entries.is_empty() {
            show_error(
                parent,
                language,
                &i18n::tr(language, "stream_audio.no_matching_videos"),
            );
            stack.pop();
            continue;
        }
        let mut items = Vec::new();
        if location.page > 0 {
            items.push(previous.clone());
        }
        items.extend(entries.iter().map(|e| e.label.clone()));
        if more {
            items.push(next.clone());
        }
        let mut actions = video_actions(parent, language, entries.clone());
        for favorite in [true, false] {
            let available = entries.clone();
            let source = entries.clone();
            actions.push(InterpreterContextAction {
                label: if favorite {
                    i18n::tr(language, "stream_audio.add_to_favorites")
                } else {
                    format!("{} (Ctrl+C)", i18n::tr(language, "stream_audio.copy_link"))
                },
                ctrl_c_shortcut: !favorite,
                delete_shortcut: false,
                children: Vec::new(),
                enabled: Arc::new(move |label| available.iter().any(|e| e.label == label)),
                handler: Arc::new(move |label| {
                    let Some(entry) = source.iter().find(|e| e.label == label) else {
                        return;
                    };
                    if favorite {
                        with_state(parent, |s| {
                            let favorites = &mut s.settings.dailyemotion_favorites;
                            if !favorites.iter().any(|f| f.url == entry.url) {
                                favorites.insert(
                                    0,
                                    StreamFavorite {
                                        url: entry.url.clone(),
                                        label: entry.title.clone(),
                                    },
                                );
                                save_settings(s.settings.clone());
                            }
                        });
                    } else {
                        super::super::rai_audiodescrizioni_window::copy_text_to_clipboard(
                            parent, &entry.url,
                        );
                    }
                }),
            });
        }
        let choice = select_interpreter_with_context_actions_without_parent_restore_on_accept(
            parent,
            items,
            language,
            "DailyEmotion".into(),
            location.selected.clone(),
            actions,
        );
        if take_context_transcription_unwind(parent)
            || take_context_audio_description_unwind(parent)
        {
            return Ok(());
        }
        restore_stream_parent_after_selection(parent);
        let Some(choice) = choice else {
            if location.page > 0 {
                location.page -= 1;
                location.selected = None;
            } else {
                stack.pop();
            }
            continue;
        };
        if choice == previous && location.page > 0 {
            location.page -= 1;
            location.selected = None;
            continue;
        }
        if choice == next && more {
            location.page += 1;
            location.selected = None;
            continue;
        }
        let Some(entry) = entries.iter().find(|v| v.label == choice) else {
            continue;
        };
        location.selected = Some(choice);
        if dailyemotion::channel_id(&entry.url).is_some() {
            stack.push(Location::new(entry.url.clone(), false));
            continue;
        }
        if let Some(id) = dailyemotion::video_id(&entry.url) {
            let return_to = format!(
                "{RETURN_PREFIX}{}",
                serde_json::to_string(&stack).map_err(|e| e.to_string())?
            );
            if play(parent, language, &id, Some(&entry.title))? {
                crate::set_active_youtube_return_context(parent, Some(return_to), None);
                return Ok(());
            }
        }
    }
    post_focus_editor(parent);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dailyemotion_media_actions_target_only_video_rows() {
        let entries = Arc::new(vec![
            video_entry("https://www.dailymotion.com/video/x123", "Video"),
            video_entry("https://www.dailymotion.com/user/test", "Channel"),
        ]);
        let actions = video_actions(HWND(0), Language::Italian, entries);
        for (action, key) in actions.iter().zip([
            "playback.download_episode",
            "playback.transcribe_current",
            "menu.create_audio_description",
        ]) {
            assert_eq!(
                action.label,
                youtube_context_menu_label(Language::Italian, key)
            );
            assert!((action.enabled)("Video"));
            assert!(!(action.enabled)("Channel"));
            assert!(!(action.enabled)("Next page"));
        }
        assert_eq!(actions.len(), 3);
    }
}
