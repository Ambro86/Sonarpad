use crate::direct_catalog::comments::YoutubeComment;
use std::cmp::Ordering as CmpOrdering;
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use encoding_rs::WINDOWS_1252;
use windows::Win32::Foundation::{BOOL, HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, COLOR_HIGHLIGHT, COLOR_WINDOW, DEFAULT_GUI_FONT, DT_CALCRECT, DT_NOPREFIX,
    DT_WORDBREAK, DrawTextW, EndPaint, FillRect, GetDC, HBRUSH, HFONT, HGDIOBJ, InvalidateRect,
    PAINTSTRUCT, ReleaseDC, SelectObject, SetBkMode, TRANSPARENT,
};
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL,
};
use windows::Win32::UI::Accessibility::NotifyWinEvent;
use windows::Win32::UI::Controls::RichEdit::{CHARRANGE, EM_EXSETSEL};
use windows::Win32::UI::Controls::{
    BST_CHECKED, EM_SCROLLCARET, EM_SETSEL, LIST_VIEW_ITEM_STATE_FLAGS, LVCF_WIDTH, LVCOLUMNW,
    LVIF_TEXT, LVIS_FOCUSED, LVIS_SELECTED, LVIS_STATEIMAGEMASK, LVITEMW, LVM_ENSUREVISIBLE,
    LVM_GETITEMCOUNT, LVM_GETITEMSTATE, LVM_INSERTCOLUMNW, LVM_INSERTITEMW,
    LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETITEMSTATE, LVN_ITEMCHANGED, NMLISTVIEW, SetScrollInfo,
    ShowScrollBar, WC_BUTTON, WC_COMBOBOXW, WC_LISTBOXW, WC_STATIC,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetFocus, GetKeyState, IsWindowEnabled, SetFocus, VK_BACK, VK_CONTROL, VK_DELETE,
    VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LEFT, VK_NEXT, VK_PRIOR, VK_RETURN, VK_RIGHT, VK_TAB,
    VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX, BS_DEFPUSHBUTTON, CB_ADDSTRING,
    CB_GETCURSEL, CB_RESETCONTENT, CB_SETCURSEL, CBN_SELCHANGE, CBS_DROPDOWNLIST, CREATESTRUCTW,
    CW_USEDEFAULT, CreatePopupMenu, CreateWindowExW, DLGC_WANTARROWS, DefWindowProcW, DestroyMenu,
    DispatchMessageW, EN_CHANGE, ES_AUTOHSCROLL, ES_MULTILINE, ES_READONLY, GWLP_USERDATA,
    GetCursorPos, GetForegroundWindow, GetParent, GetScrollInfo, GetWindowLongPtrW,
    GetWindowThreadProcessId, HMENU, HWND_TOP, HWND_TOPMOST, IDC_ARROW, IDYES, IsChild,
    IsDialogMessageW, IsWindow, KillTimer, LB_ADDSTRING, LB_GETCURSEL, LB_RESETCONTENT,
    LB_SETCURSEL, LBN_SELCHANGE, LBS_HASSTRINGS, LBS_NOTIFY, LoadCursorW, MB_ICONQUESTION,
    MB_YESNO, MF_STRING, MSG, PM_REMOVE, PeekMessageW, PostMessageW, RegisterClassW, SB_BOTTOM,
    SB_LINEDOWN, SB_LINEUP, SB_PAGEDOWN, SB_PAGEUP, SB_THUMBPOSITION, SB_THUMBTRACK, SB_TOP,
    SB_VERT, SCROLLINFO, SIF_PAGE, SIF_POS, SIF_RANGE, SIF_TRACKPOS, SW_HIDE, SW_SHOW, SWP_NOMOVE,
    SWP_NOSIZE, SWP_SHOWWINDOW, SendMessageW, SetForegroundWindow, SetTimer, SetWindowLongPtrW,
    SetWindowPos, SetWindowTextW, ShowWindow, TPM_NONOTIFY, TPM_RETURNCMD, TrackPopupMenu,
    TranslateMessage, WINDOW_STYLE, WM_APP, WM_CLOSE, WM_COMMAND, WM_CONTEXTMENU, WM_CREATE,
    WM_DESTROY, WM_GETDLGCODE, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEWHEEL, WM_NCDESTROY,
    WM_NEXTDLGCTL, WM_NOTIFY, WM_PAINT, WM_SETFOCUS, WM_SETFONT, WM_SIZE, WM_TIMER, WM_VSCROLL,
    WS_CAPTION, WS_CHILD, WS_EX_CLIENTEDGE, WS_EX_CONTROLPARENT, WS_EX_DLGMODALFRAME, WS_SYSMENU,
    WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
};
use windows::core::{PCWSTR, PWSTR, w};

use crate::accessibility::{
    EM_REPLACESEL, PlayerCommand, handle_player_keyboard, screen_reader_speak, to_wide,
    to_wide_normalized,
};
use crate::app_windows::prompt_window;
use crate::editor_manager::get_edit_text;
use crate::i18n;
use crate::settings::{
    Language, StreamFavorite, clear_ytdlp_site_credentials, confirm_title,
    get_ytdlp_site_credentials, save_settings, set_ytdlp_site_credentials, settings_dir,
};
use crate::with_state;
use crate::{WM_FOCUS_EDITOR, get_active_edit, show_error};
use url::Url;

const YT_IMPORT_CLASS_NAME: &str = "SonarpadYouTubeTranscript";
const YT_ID_URL: usize = 9301;
const YT_ID_LOAD: usize = 9302;
const YT_ID_LANG: usize = 9303;
const YT_ID_TIMESTAMP: usize = 9304;
const YT_ID_OK: usize = 9305;
const YT_ID_CANCEL: usize = 9306;
const STREAM_ID_URL: usize = 9311;
const STREAM_ID_OK: usize = 9313;
const STREAM_ID_CANCEL: usize = 9314;
const STREAM_ID_FAVORITES: usize = 9316;
const STREAM_ID_OPEN_COMMENTS: usize = 9317;

#[inline]
fn ignore_bool(_value: bool) {}
const STREAM_TRACK_ID_COMBO: usize = 9321;
const STREAM_TRACK_ID_OK: usize = 9322;
const STREAM_TRACK_ID_CANCEL: usize = 9323;
const PLAYLIST_DOWNLOAD_SELECT_ID_LIST: usize = 9341;
const PLAYLIST_DOWNLOAD_SELECT_ID_ALL: usize = 9342;
const PLAYLIST_DOWNLOAD_SELECT_ID_NONE: usize = 9343;
const PLAYLIST_DOWNLOAD_SELECT_ID_DOWNLOAD: usize = 9344;
const PLAYLIST_DOWNLOAD_SELECT_ID_CANCEL: usize = 9345;
const PLAYLIST_DOWNLOAD_SELECT_ID_COUNT: usize = 9346;
const PLAYLIST_DOWNLOAD_SELECT_ID_FORMAT: usize = 9347;
const PLAYLIST_DOWNLOAD_SELECT_ID_QUALITY: usize = 9348;
const STREAM_SAVE_OPTIONS_ID_FORMAT: usize = 9351;
const STREAM_SAVE_OPTIONS_ID_QUALITY: usize = 9352;
const STREAM_SAVE_OPTIONS_ID_SAVE: usize = 9353;
const STREAM_SAVE_OPTIONS_ID_CANCEL: usize = 9354;
const PLAYLIST_DOWNLOAD_MAX_ATTEMPTS: usize = 3;
const STREAM_DIALOG_CLASS_NAME: &str = "SonarpadStreamAudio";
const STREAM_TRACK_DIALOG_CLASS_NAME: &str = "SonarpadStreamAudioTrack";
const PLAYLIST_DOWNLOAD_SELECT_CLASS_NAME: &str = "SonarpadPlaylistDownloadSelect";
const STREAM_SAVE_OPTIONS_CLASS_NAME: &str = "SonarpadStreamSaveOptions";
const YOUTUBE_COMMENTS_DIALOG_CLASS_NAME: &str = "SonarpadYouTubeComments";
const YOUTUBE_COMMENTS_VIEW_CLASS_NAME: &str = "SonarpadYouTubeCommentsView";
const YOUTUBE_COMMENTS_INITIAL_PARENT_LIMIT: usize = 50;
const YOUTUBE_COMMENTS_ID_VIEW: usize = 9331;
const YOUTUBE_COMMENTS_ID_ACCESSIBILITY_PROXY: usize = 9332;
const YOUTUBE_COMMENTS_ID_CLOSE: usize = 9333;
const YOUTUBE_COMMENTS_ID_SEARCH_EDIT: usize = 9334;
const YOUTUBE_COMMENTS_ID_SEARCH_BUTTON: usize = 9335;
const YOUTUBE_COMMENTS_ID_SECONDARY_BUTTON: usize = 9336;
const YOUTUBE_COMMENTS_ID_SEARCH_LABEL: usize = 9336;
const WM_YT_LOAD_COMPLETE: u32 = WM_APP + 40;
const WM_YT_TEXT_COMPLETE: u32 = WM_APP + 41;
const WM_YT_LOAD_CANCEL: u32 = WM_APP + 42;
const WM_YT_TEXT_CANCEL: u32 = WM_APP + 43;
const WM_YT_REFOCUS_FLAT_LIST: u32 = WM_APP + 44;
const YOUTUBE_COMMENTS_REFRESH_TIMER_ID: usize = 9337;

// When a TV channel or recording is playing, its selection list remains alive
// but hidden behind the visible mpv surface. Esc stops mpv and restores this list.
static ACTIVE_PLAYER_RETURN_FLAT_LIST: AtomicIsize = AtomicIsize::new(0);
static ACTIVE_PLAYER_RETURN_PARENT: AtomicIsize = AtomicIsize::new(0);
static ACTIVE_MULTILINE_SELECT_WINDOWS: Mutex<Vec<(isize, isize)>> = Mutex::new(Vec::new());

fn register_active_multiline_select(dialog: HWND, parent: HWND) {
    let mut windows = ACTIVE_MULTILINE_SELECT_WINDOWS
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    windows.retain(|(active_dialog, _)| *active_dialog != dialog.0);
    windows.push((dialog.0, parent.0));
}

fn unregister_active_multiline_select(dialog: HWND) {
    let mut windows = ACTIVE_MULTILINE_SELECT_WINDOWS
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    windows.retain(|(active_dialog, _)| *active_dialog != dialog.0);
}

fn active_multiline_select_for_parent(parent: HWND) -> Option<HWND> {
    let mut windows = ACTIVE_MULTILINE_SELECT_WINDOWS
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    windows.retain(|(dialog, _)| crate::is_window_handle_valid(HWND(*dialog)));
    windows
        .iter()
        .rev()
        .find(|(_, registered_parent)| *registered_parent == parent.0)
        .map(|(dialog, _)| HWND(*dialog))
}

pub(crate) fn has_active_media_context_list(parent: HWND) -> bool {
    crate::app_windows::interpreter_select_window::has_active_interpreter_select_for_parent(parent)
        || active_multiline_select_for_parent(parent).is_some()
}

pub(crate) fn restore_active_media_context_list(parent: HWND) -> bool {
    if crate::app_windows::interpreter_select_window::restore_active_interpreter_select_for_parent(
        parent,
    ) {
        return true;
    }
    let Some(dialog) = active_multiline_select_for_parent(parent) else {
        return false;
    };
    crate::log_debug(&format!(
        "Restoring active multiline selector after media action dialog={:?} parent={:?}",
        dialog, parent
    ));
    crate::enable_window_safe(parent, false);
    restore_youtube_comments_dialog_focus(dialog);
    true
}

pub(crate) fn dismiss_active_media_context_lists_for_editor(parent: HWND) -> bool {
    let mut closed =
        crate::app_windows::interpreter_select_window::close_active_interpreter_selects_for_parent(
            parent,
        );
    let dialogs = {
        let mut windows = ACTIVE_MULTILINE_SELECT_WINDOWS
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        windows.retain(|(dialog, _)| crate::is_window_handle_valid(HWND(*dialog)));
        windows
            .iter()
            .filter(|(_, registered_parent)| *registered_parent == parent.0)
            .map(|(dialog, _)| HWND(*dialog))
            .collect::<Vec<_>>()
    };
    for dialog in dialogs.into_iter().rev() {
        crate::log_debug(&format!(
            "Closing active multiline selector for transcription result dialog={:?} parent={:?}",
            dialog, parent
        ));
        crate::log_if_err!(crate::destroy_window_safe(dialog));
        closed = true;
    }
    if closed {
        crate::enable_window_safe(parent, true);
        crate::log_debug(&format!(
            "Transcription result dismissed media context lists and re-enabled editor parent={:?}",
            parent
        ));
    }
    closed
}
const EVENT_OBJECT_FOCUS: u32 = 0x8005;
const EVENT_OBJECT_VALUECHANGE: u32 = 0x800E;
const OBJID_CLIENT: i32 = -4;
const CHILDID_SELF: i32 = 0;
const YTDLP_EXE_NAME: &str = "yt-dlp.exe";
const YTDLP_DOWNLOAD_URL: &str =
    "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe";
const YTDLP_LATEST_API_URL: &str = "https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest";
const YTDLP_USER_AGENT: &str = "Sonarpad/yt-dlp";
const YTDLP_SOCKET_TIMEOUT_SECS: &str = "10";
const YTDLP_PROGRESS_TEMPLATE_PREFIX: &str = "SONARPAD_PROGRESS";
const FORCE_YTDLP_AUTH_PROMPT_FOR_TESTING: bool = false;
const STREAM_DOWNLOAD_STALL_SECS: u64 = 180;
const STREAM_POST_100_GRACE_SECS: u64 = 25;
const STREAM_RETRY_TIMEOUT_SECS: u64 = 120;
static YTDLP_UPDATE_CHECKED: AtomicBool = AtomicBool::new(false);
static YOUTUBE_CONTEXT_TRANSCRIPTION_UNWIND_PARENT: AtomicIsize = AtomicIsize::new(0);
static YOUTUBE_CONTEXT_TRANSCRIPTION_ACTIVE_PARENT: AtomicIsize = AtomicIsize::new(0);
static YOUTUBE_CONTEXT_AUDIO_DESCRIPTION_UNWIND_PARENT: AtomicIsize = AtomicIsize::new(0);
static YOUTUBE_CONTEXT_AUDIO_DESCRIPTION_FOCUS_PARENT: AtomicIsize = AtomicIsize::new(0);
static PENDING_STREAM_REOPEN_CONTEXT: Mutex<Option<crate::YouTubeReturnContext>> = Mutex::new(None);
static ACTIVE_STREAM_SAVE_CONTEXT: Mutex<Option<StreamSaveContext>> = Mutex::new(None);

pub(crate) fn mark_context_transcription_started(parent: HWND) {
    YOUTUBE_CONTEXT_TRANSCRIPTION_UNWIND_PARENT.store(parent.0, Ordering::SeqCst);
    YOUTUBE_CONTEXT_TRANSCRIPTION_ACTIVE_PARENT.store(parent.0, Ordering::SeqCst);
    crate::log_debug(&format!(
        "YouTube context transcription started: suppressing selector return and editor focus parent={:?}",
        parent
    ));
}

pub(crate) fn context_transcription_keeps_progress_foreground(parent: HWND) -> bool {
    YOUTUBE_CONTEXT_TRANSCRIPTION_ACTIVE_PARENT.load(Ordering::SeqCst) == parent.0
}

pub(crate) fn finish_context_transcription(parent: HWND) {
    if YOUTUBE_CONTEXT_TRANSCRIPTION_ACTIVE_PARENT
        .compare_exchange(parent.0, 0, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
    {
        crate::log_debug(&format!(
            "YouTube context transcription finished: editor focus suppression cleared parent={:?}",
            parent
        ));
    }
}

fn take_context_transcription_unwind(parent: HWND) -> bool {
    if YOUTUBE_CONTEXT_TRANSCRIPTION_UNWIND_PARENT
        .compare_exchange(parent.0, 0, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return false;
    }
    if let Ok(mut pending) = PENDING_STREAM_REOPEN_CONTEXT.lock() {
        *pending = None;
    }
    crate::clear_active_youtube_return_context(parent);
    crate::log_debug(&format!(
        "YouTube context transcription: closing streaming selection without focusing empty editor parent={:?}",
        parent
    ));
    true
}

pub(crate) fn mark_context_audio_description_started(parent: HWND) {
    YOUTUBE_CONTEXT_AUDIO_DESCRIPTION_UNWIND_PARENT.store(parent.0, Ordering::SeqCst);
    YOUTUBE_CONTEXT_AUDIO_DESCRIPTION_FOCUS_PARENT.store(parent.0, Ordering::SeqCst);
    crate::log_debug(&format!(
        "YouTube context audio description: suppressing selector return and editor focus parent={:?}",
        parent
    ));
}

pub(crate) fn context_audio_description_keeps_window_foreground(parent: HWND) -> bool {
    YOUTUBE_CONTEXT_AUDIO_DESCRIPTION_FOCUS_PARENT.load(Ordering::SeqCst) == parent.0
}

fn context_stream_selector_unwind_pending(parent: HWND) -> bool {
    YOUTUBE_CONTEXT_TRANSCRIPTION_UNWIND_PARENT.load(Ordering::SeqCst) == parent.0
        || YOUTUBE_CONTEXT_AUDIO_DESCRIPTION_UNWIND_PARENT.load(Ordering::SeqCst) == parent.0
}

pub(crate) fn finish_context_audio_description(parent: HWND) {
    if YOUTUBE_CONTEXT_AUDIO_DESCRIPTION_FOCUS_PARENT
        .compare_exchange(parent.0, 0, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
    {
        crate::log_debug(&format!(
            "YouTube context audio description: focus protection cleared parent={:?}",
            parent
        ));
    }
}

fn take_context_audio_description_unwind(parent: HWND) -> bool {
    if YOUTUBE_CONTEXT_AUDIO_DESCRIPTION_UNWIND_PARENT
        .compare_exchange(parent.0, 0, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return false;
    }
    if let Ok(mut pending) = PENDING_STREAM_REOPEN_CONTEXT.lock() {
        *pending = None;
    }
    crate::clear_active_youtube_return_context(parent);
    crate::enable_window_safe(parent, true);
    crate::log_debug(&format!(
        "YouTube context audio description: streaming selector closed without restoring empty editor parent={:?}",
        parent
    ));
    true
}

#[derive(Clone)]
struct ImportResult {
    text: String,
    include_timestamps: bool,
}

struct ImportInit {
    parent: HWND,
    language: Language,
    include_timestamps: bool,
    result: Arc<Mutex<Option<ImportResult>>>, // Corrected from `лық>` to `>`
}

struct ImportState {
    parent: HWND,
    language: Language,
    url_edit: HWND,
    load_button: HWND,
    lang_combo: HWND,
    timestamp_check: HWND,
    ok_button: HWND,
    status_label: HWND,
    loading: bool,
    cancelled: Arc<AtomicBool>,
    transcripts: Vec<YtSubtitleOption>,
    result: Arc<Mutex<Option<ImportResult>>>, // Corrected from `лық>` to `>`
}

struct Labels {
    title: String,
    url: String,
    load: String,
    language: String,
    include_timestamps: String,
    loading_languages: String,
    loading_transcript: String,
    ok: String,
    cancel: String,
    auto: String,
    invalid_url: String,
    no_transcript: String,
    rate_limited: String,
    import_error: String,
    no_document: String,
    ytdlp_prompt_download: String,
    ytdlp_download_failed: String,
    ytdlp_update_failed: String,
    ytdlp_found_in_path: String,
    ytdlp_path_update_download_local: String,
    ytdlp_path_update_keep_system: String,
}

#[derive(Clone)]
struct YtSubtitleOption {
    language: String,
    code: String,
    caption_url: Option<reqwest::Url>,
    is_generated: bool,
}

fn labels(language: Language) -> Labels {
    let rate_limited = i18n::tr(language, "youtube.rate_limited");
    Labels {
        title: i18n::tr(language, "youtube.title"),
        url: i18n::tr(language, "youtube.url"),
        load: i18n::tr(language, "youtube.load"),
        language: i18n::tr(language, "youtube.language"),
        include_timestamps: i18n::tr(language, "youtube.include_timestamps"),
        loading_languages: i18n::tr(language, "youtube.loading_languages"),
        loading_transcript: i18n::tr(language, "youtube.loading_transcript"),
        ok: i18n::tr(language, "youtube.ok"),
        cancel: i18n::tr(language, "youtube.cancel"),
        auto: i18n::tr(language, "youtube.auto"),
        invalid_url: i18n::tr(language, "youtube.invalid_url"),
        no_transcript: i18n::tr(language, "youtube.no_transcript"),
        rate_limited: if rate_limited == "youtube.rate_limited" {
            i18n::tr(language, "youtube.import_error")
        } else {
            rate_limited
        },
        import_error: i18n::tr(language, "youtube.import_error"),
        no_document: i18n::tr(language, "youtube.no_document"),
        ytdlp_prompt_download: i18n::tr(language, "youtube.ytdlp_prompt_download"),
        ytdlp_download_failed: i18n::tr(language, "youtube.ytdlp_download_failed"),
        ytdlp_update_failed: i18n::tr(language, "youtube.ytdlp_update_failed"),
        ytdlp_found_in_path: i18n::tr(language, "youtube.ytdlp_found_in_path"),
        ytdlp_path_update_download_local: i18n::tr(
            language,
            "youtube.ytdlp_path_update_download_local",
        ),
        ytdlp_path_update_keep_system: i18n::tr(language, "youtube.ytdlp_path_update_keep_system"),
    }
}

pub(crate) fn play_youtube_video_in_mpv(
    parent: HWND,
    url: &str,
    title: &str,
) -> Result<(), String> {
    play_youtube_video(parent, url, title, false)
}

pub(crate) fn play_cinema_trailer(parent: HWND, url: &str, title: &str) -> Result<(), String> {
    play_youtube_video(parent, url, title, true)
}

const CINEMA_TRAILER_FORMAT: &str =
    "18/best[height<=480]/bestvideo[height<=720]+bestaudio/bestvideo+bestaudio/best";

fn play_youtube_video(parent: HWND, url: &str, title: &str, trailer: bool) -> Result<(), String> {
    let language = with_state(parent, |state| state.settings.language).unwrap_or_default();
    let normalized = normalize_youtube_input_for_download(url)
        .ok_or_else(|| i18n::tr(language, "youtube.invalid_url"))?;
    if !is_youtube_stream_url(&normalized) {
        return Err(i18n::tr(language, "youtube.invalid_url"));
    }

    let labels_data = labels(language);
    let Some(ytdlp_path) = ensure_ytdlp_available(parent, language, &labels_data, None)? else {
        return Ok(());
    };

    if !trailer
        && let Err(error) = probe_youtube_stream_playable(&ytdlp_path, &normalized)
        && youtube_cookie_browser(&normalized).is_none()
    {
        crate::log_debug(&format!("YouTube video preflight failed: {error}"));
    }

    crate::launch_video_stream_in_mpv(
        parent,
        &normalized,
        title,
        Some(&ytdlp_path),
        Some(if trailer {
            CINEMA_TRAILER_FORMAT
        } else {
            YOUTUBE_MPV_STREAM_FORMAT
        }),
        None,
        trailer,
        true,
    )
    .map_err(|error| match (trailer, error.as_str()) {
        (true, "geo restricted") => i18n::tr(language, "cinema.trailer_region"),
        (true, "requested format is not available" | "no video formats found") => {
            i18n::tr(language, "cinema.trailer_format")
        }
        _ => error,
    })
}

/// SonarMusic uses the same download, transcription and AD pipelines as YouTube.
pub(crate) fn sonarmusic_action(
    parent: HWND,
    url: &str,
    title: &str,
    action: usize,
) -> Result<(), String> {
    let language = with_state(parent, |state| state.settings.language).unwrap_or_default();
    let action_started = std::time::Instant::now();
    let local_ytdlp = settings_dir().join(YTDLP_EXE_NAME);
    // An installed extractor needs no version/network probe for direct playback.
    // Keep the first-install flow so the playback menu retains working downloads.
    let installed_ytdlp = if local_ytdlp.is_file() {
        Some(local_ytdlp)
    } else {
        find_ytdlp_in_path()
    };
    let mut ytdlp = if action == 0 && installed_ytdlp.is_some() {
        installed_ytdlp.unwrap_or_default()
    } else {
        let Some(path) = ensure_ytdlp_available(parent, language, &labels(language), None)? else {
            return Ok(());
        };
        path
    };
    crate::log_debug(&format!(
        "SonarMusic preparation: {} ms",
        action_started.elapsed().as_millis()
    ));
    let entry = StreamCollectionEntry {
        label: title.into(),
        title: title.into(),
        url: url.into(),
        position: 0,
    };
    if action == 0 {
        if !crate::try_launch_sonarmusic_direct_in_mpv(parent, url, title, &ytdlp)? {
            let fallback_started = std::time::Instant::now();
            let Some(path) = ensure_ytdlp_available(parent, language, &labels(language), None)?
            else {
                return Ok(());
            };
            ytdlp = path;
            crate::log_debug(&format!(
                "SonarMusic fallback preparation: {} ms",
                fallback_started.elapsed().as_millis()
            ));
            crate::launch_video_stream_in_mpv(
                parent,
                url,
                title,
                Some(&ytdlp),
                Some(YOUTUBE_MPV_STREAM_FORMAT),
                None,
                false,
                with_state(parent, |state| state.settings.show_video_during_playback)
                    .unwrap_or(false),
            )?;
        }
        let context = youtube_selection_save_context(
            parent,
            &ytdlp,
            &entry,
            StreamOutputFormat::Auto,
            StreamQualitySelection::Original,
        );
        crate::log_debug(&format!(
            "SonarMusic opening complete: {} ms",
            action_started.elapsed().as_millis()
        ));
        set_active_stream_save_context(context);
        crate::mark_sonarmusic_stream(parent, url);
        crate::menu::update_playback_menu(parent, true);
    } else {
        let actions = youtube_video_context_actions(
            parent,
            language,
            Arc::new(ytdlp),
            Arc::new(vec![entry]),
            PlaylistDownloadOptions {
                format: StreamOutputFormat::Auto,
                quality: StreamQualitySelection::Original,
            },
        );
        if let Some(action) = actions.get(action - 1) {
            (action.handler)(title.into());
        }
    }
    Ok(())
}

fn ytdlp_command(path: &Path) -> Command {
    const BELOW_NORMAL_PRIORITY_CLASS_FLAG: u32 = 0x0000_4000;
    let mut cmd = Command::new(path);
    // yt-dlp otherwise writes human-readable fields using the active Windows
    // code page.  The captured bytes are then ambiguous (for example CP1250
    // Polish text can be mistaken for CP1252), corrupting both UI titles and
    // the filenames Sonarpad derives from them.
    cmd.arg("--encoding").arg("utf-8");
    cmd.stdin(Stdio::null());
    // yt-dlp may launch FFmpeg for merging/conversion.  Keep the whole child
    // process tree below the UI priority so older PCs continue servicing the
    // Sonarpad message loop and screen readers do not report "not responding".
    cmd.creation_flags(CREATE_NO_WINDOW.0 | BELOW_NORMAL_PRIORITY_CLASS_FLAG);
    cmd
}

const YOUTUBE_STANDARD_PLAYER_EXTRACTOR_ARGS: &str = "youtube:player_client=android";

static YOUTUBE_FIREFOX_COOKIES: AtomicBool = AtomicBool::new(false);

pub(crate) fn set_youtube_firefox_cookies(enabled: bool) {
    YOUTUBE_FIREFOX_COOKIES.store(enabled, Ordering::Relaxed);
    crate::log_debug(&format!("YouTube cookies: firefox_enabled={enabled}"));
}

fn browser_for_video(url: &str, enabled: bool) -> Option<&'static str> {
    (enabled && is_explicit_youtube_video_url(url)).then_some("firefox")
}

pub(crate) fn youtube_cookie_browser(url: &str) -> Option<&'static str> {
    browser_for_video(url, YOUTUBE_FIREFOX_COOKIES.load(Ordering::Relaxed))
}

// Only emit fixed labels. Neither the command line nor the browser output is safe to log.
pub(crate) struct YoutubeCookieLog {
    browser: Option<&'static str>,
    operation: &'static str,
    pub(crate) outcome: &'static str,
}

fn cookie_read_error(output: &str) -> bool {
    output.lines().any(|line| {
        let line = line.to_ascii_lowercase();
        (line.contains("error:") || line.contains("warning:"))
            && (line.contains("cookie database")
                || line.contains("cookies database")
                || line.contains("failed to decrypt")
                || line.contains("could not decrypt")
                || line.contains("unable to decrypt")
                || line.contains("failed to extract cookies")
                || line.contains("could not find cookies")
                || line.contains("failed to load cookies"))
    })
}

impl YoutubeCookieLog {
    pub(crate) fn start(browser: Option<&'static str>, operation: &'static str) -> Self {
        if let Some(browser) = browser {
            crate::log_debug(&format!(
                "YouTube cookies: operation={operation} browser={browser} requested"
            ));
        }
        Self {
            browser,
            operation,
            outcome: "failed",
        }
    }

    fn command(cmd: &Command, operation: &'static str) -> Self {
        Self::start(Self::browser_arg(cmd), operation)
    }

    fn browser_arg(cmd: &Command) -> Option<&'static str> {
        let mut args = cmd.get_args().take_while(|arg| *arg != "--");
        args.find(|arg| *arg == "--cookies-from-browser")
            .and_then(|_| args.next())
            .filter(|name| *name == "firefox")
            .map(|_| "firefox")
    }

    fn check_errors(&self, output: &str) {
        if let Some(browser) = self.browser
            && cookie_read_error(output)
        {
            crate::log_debug(&format!(
                "YouTube cookies: operation={} browser={browser} cookie_read_error",
                self.operation
            ));
        }
    }

    fn output(&mut self, cmd: &mut Command) -> std::io::Result<std::process::Output> {
        let output = cmd.output()?;
        if self.browser.is_some() {
            self.check_errors(&String::from_utf8_lossy(&output.stderr));
        }
        Ok(output)
    }
}

impl Drop for YoutubeCookieLog {
    fn drop(&mut self) {
        if let Some(browser) = self.browser {
            crate::log_debug(&format!(
                "YouTube cookies: operation={} browser={browser} result={}",
                self.operation, self.outcome
            ));
        }
    }
}

fn configure_ytdlp_youtube_client(cmd: &mut Command, url: &str, use_android: bool) {
    configure_youtube_args(cmd, url, use_android, youtube_cookie_browser(url));
    if is_explicit_youtube_video_url(url)
        && let Some(runtime) = js_runtime::argument(HWND(0))
    {
        cmd.args(["--js-runtimes", runtime]);
    }
}

fn configure_youtube_args(cmd: &mut Command, url: &str, use_android: bool, browser: Option<&str>) {
    if let Some(browser) = browser {
        // Let yt-dlp choose a client compatible with the user's signed-in session.
        cmd.args(["--ignore-config", "--cookies-from-browser", browser]);
    } else if use_android && is_youtube_stream_url(url) {
        // Do not let yt-dlp automatically select android_vr: its signed media
        // URLs can return HTTP 403 even when the same public video works with
        // the regular Android client.
        cmd.arg("--extractor-args")
            .arg(YOUTUBE_STANDARD_PLAYER_EXTRACTOR_ARGS);
    }
}

#[cfg(test)]
mod ytdlp_command_tests {
    use super::{
        StreamDialogResult, StreamOutputFormat, StreamQualitySelection,
        configure_ytdlp_stream_download_command, is_usable_youtube_navigation_entry,
        is_youtube_stream_url, stream_entry_url, unique_stream_media_path, ytdlp_command,
    };
    use std::path::Path;

    #[test]
    fn cookie_errors_are_distinct_from_login_requests() {
        for line in [
            "ERROR: Could not copy Chrome cookie database",
            "ERROR: could not find firefox cookies database in a profile",
            "WARNING: Failed to decrypt with DPAPI",
        ] {
            assert!(super::cookie_read_error(line));
        }
        assert!(!super::cookie_read_error(
            "ERROR: Sign in. Use --cookies-from-browser or --cookies"
        ));
        assert!(!super::cookie_read_error("[Cookies] Extracted 123 cookies"));
    }

    #[test]
    fn diagnostic_browser_is_limited_to_supported_options() {
        let mut cmd = ytdlp_command(Path::new("yt-dlp.exe"));
        super::configure_youtube_args(&mut cmd, "", false, Some("firefox"));
        assert_eq!(super::YoutubeCookieLog::browser_arg(&cmd), Some("firefox"));
        for args in [
            &["--cookies-from-browser", "firefox:private-profile"][..],
            &["--", "--cookies-from-browser", "firefox"][..],
            &["--cookies-from-browser", "chrome"][..],
        ] {
            let mut cmd = ytdlp_command(Path::new("yt-dlp.exe"));
            cmd.args(args);
            assert_eq!(super::YoutubeCookieLog::browser_arg(&cmd), None);
        }
        assert_eq!(
            super::truncate_debug_text(
                "ERROR: Could not copy Chrome cookie database in private-profile",
                100
            ),
            "cookie_read_error"
        );
    }

    fn dialog(format: StreamOutputFormat) -> StreamDialogResult {
        StreamDialogResult {
            favorite_media_action: None,
            url: String::new(),
            format,
            quality: StreamQualitySelection::Original,
            direct_play: true,
            search_type: 0,
            reopen_collection_page: None,
            reopen_selected_label: None,
            previous_input: None,
            previous_collection_page: None,
            previous_selected_label: None,
        }
    }

    fn configured_selector(prefer_video: bool) -> Option<String> {
        let mut command = ytdlp_command(Path::new("yt-dlp.exe"));
        configure_ytdlp_stream_download_command(
            &mut command,
            "https://www.youtube.com/watch?v=test",
            Path::new("output.%(ext)s"),
            &dialog(StreamOutputFormat::Auto),
            None,
            prefer_video,
            None,
        );
        let args = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        args.windows(2)
            .find(|pair| pair.first().map(String::as_str) == Some("-f"))
            .and_then(|pair| pair.get(1).cloned())
    }

    fn configured_args(url: &str) -> Vec<String> {
        let mut command = ytdlp_command(Path::new("yt-dlp.exe"));
        configure_ytdlp_stream_download_command(
            &mut command,
            url,
            Path::new("output.%(ext)s"),
            &dialog(StreamOutputFormat::Auto),
            None,
            false,
            None,
        );
        command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn forces_utf8_for_captured_ytdlp_output() {
        let command = ytdlp_command(Path::new("yt-dlp.exe"));
        let args = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect::<Vec<_>>();

        assert_eq!(&args[..2], ["--encoding", "utf-8"]);
    }

    #[test]
    fn download_diagnostics_preserve_progress_and_report_transfer_metrics() {
        let line = "SONARPAD_PROGRESS:500:1000:NA:250.5:2:1.5:http-720:mp4:720:https:avc1:mp4a:3:6:downloading";
        assert_eq!(super::parse_ytdlp_progress_pct(line), Some(50));
        let diagnostic = super::ytdlp_download_diagnostics(line).expect("transfer sample");
        for field in [
            "downloaded_bytes=500",
            "total_bytes=1000",
            "speed_bytes_per_sec=250.5",
            "eta_sec=2",
            "format_id=http-720",
            "height=720",
            "fragments=6",
        ] {
            assert!(diagnostic.contains(field), "missing {field}");
        }
        assert!(super::ytdlp_download_diagnostics("unrelated output").is_none());
        assert!(super::ytdlp_download_diagnostics("SONARPAD_PROGRESS:500:1000:NA").is_none());
    }

    #[test]
    fn hls_download_progress_ignores_the_initial_manifest_size_estimate() {
        let samples = [
            (
                "SONARPAD_PROGRESS:712:NA:712:248.59:NA:0:616:mp4:1080:m3u8_native:vp09:none:0:38:downloading",
                0,
            ),
            (
                "SONARPAD_PROGRESS:33233874:NA:70158238.8888889:0:NA:66.72:616:mp4:1080:m3u8_native:vp09:none:17:38:downloading",
                44,
            ),
            (
                "SONARPAD_PROGRESS:41384392:NA:71480362.9090909:0:NA:87.87:616:mp4:1080:m3u8_native:vp09:none:21:38:downloading",
                55,
            ),
            (
                "SONARPAD_PROGRESS:80000000:80000000:NA:0:0:120:616:mp4:1080:m3u8_native:vp09:none:38:38:finished",
                100,
            ),
        ];
        for (line, expected) in samples {
            assert_eq!(super::parse_ytdlp_progress_pct(line), Some(expected));
        }
        // Non-fragmented downloads retain byte progress, including decimal estimates.
        assert_eq!(
            super::parse_ytdlp_progress_pct("SONARPAD_PROGRESS:500:NA:1000.5"),
            Some(50)
        );
        assert_eq!(
            super::parse_ytdlp_progress_pct("SONARPAD_PROGRESS:500:NA:NaN"),
            None
        );
    }

    #[test]
    fn download_diagnostics_handle_unknown_totals_and_finished_status() {
        let line = "SONARPAD_PROGRESS:500:NA:1000:NA:NA:2:mp4:mp4:NA:https:NA:NA:NA:NA:finished";
        assert_eq!(super::parse_ytdlp_progress_pct(line), Some(50));
        let diagnostic = super::ytdlp_download_diagnostics(line).expect("final sample");
        assert!(diagnostic.contains("speed_bytes_per_sec=NA"));
        assert!(diagnostic.ends_with("status=finished"));
    }

    #[test]
    fn automatic_video_save_joins_separate_tracks_for_youtube_and_dailyemotion() {
        assert_eq!(
            configured_selector(true).as_deref(),
            Some("(bestvideo,bestaudio)/best")
        );
        let arguments = |url: &str| {
            let mut command = ytdlp_command(Path::new("yt-dlp.exe"));
            configure_ytdlp_stream_download_command(
                &mut command,
                url,
                Path::new("output.%(ext)s"),
                &dialog(StreamOutputFormat::Auto),
                Some("audio-track-chosen-for-playback"),
                true,
                None,
            );
            command
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
        };
        let url = "https://www.youtube.com/watch?v=BIohoYmtZXg";
        let args = arguments(url);
        assert!(args.contains(&url.to_string()));
        assert!(
            !args
                .iter()
                .any(|arg| matches!(arg.as_str(), "--merge-output-format" | "--extractor-args"))
        );
        assert!(
            args.windows(2)
                .any(|pair| pair == ["-f", "(bestvideo,audio-track-chosen-for-playback)/best"])
        );
        assert!(args.iter().any(|arg| arg.ends_with("no-external-tools")));

        let daily = arguments("https://www.dailymotion.com/video/example");
        assert!(
            daily
                .windows(2)
                .any(|pair| pair == ["-f", "best/(bestvideo,bestaudio)"])
        );
        assert!(daily.iter().any(|arg| arg == "--ffmpeg-location"));
    }

    #[test]
    fn automatic_original_is_offered_persisted_and_uses_real_file_extension() {
        assert!(super::youtube_save_media_formats().contains(&StreamOutputFormat::Auto));
        assert_eq!(
            super::normalized_stream_save_format(StreamOutputFormat::Auto, true),
            StreamOutputFormat::Auto
        );
        assert_eq!(
            StreamOutputFormat::from_settings_value("auto"),
            StreamOutputFormat::Auto
        );
        assert_eq!(StreamOutputFormat::Auto.settings_value(), "auto");
        let items = super::stream_save_format_items(crate::settings::Language::Italian);
        assert_eq!(
            items.first().map(|(_, fmt)| *fmt),
            Some(StreamOutputFormat::Auto)
        );
        assert_eq!(
            super::stream_save_target_ext(StreamOutputFormat::Auto),
            "mp4"
        );
        assert_eq!(
            super::stream_save_final_target_path(
                std::path::PathBuf::from("name.mp4"),
                Path::new("download.webm"),
                StreamOutputFormat::Auto
            ),
            std::path::PathBuf::from("name.webm")
        );
    }

    #[test]
    fn native_ytdlp_download_only_accepts_complete_media_not_unmerged_tracks() {
        let dir =
            std::env::temp_dir().join(format!("sonarpad_format_parts_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("test.f137.mp4"), b"video only").unwrap();
        std::fs::write(dir.join("test.f140.m4a"), b"audio only").unwrap();
        std::fs::write(dir.join("testother.mp4"), b"unrelated job").unwrap();
        assert!(super::find_latest_downloaded_stream_file(&dir, "test").is_none());
        let final_path = dir.join("test.mkv");
        std::fs::write(&final_path, b"completed output").unwrap();
        assert_eq!(
            super::find_latest_downloaded_stream_file(&dir, "test"),
            Some(final_path)
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn omni_port_automatic_audio_workflow_remains_audio_only() {
        assert_eq!(
            configured_selector(false).as_deref(),
            Some("bestaudio/best")
        );
    }

    #[test]
    fn browser_choice_is_opt_in_and_limited_to_youtube_videos() {
        let video = "https://www.youtube.com/watch?v=abcdefghijk";
        assert_eq!(super::browser_for_video(video, false), None);
        for url in [
            video,
            "https://music.youtube.com/watch?v=abcdefghijk",
            "https://youtu.be/abcdefghijk",
        ] {
            let selected = super::browser_for_video(url, true);
            assert_eq!(selected, Some("firefox"));
            for android in [true, false] {
                let mut cmd = std::process::Command::new("yt-dlp.exe");
                super::configure_youtube_args(&mut cmd, url, android, selected);
                assert!(cmd.get_args().eq([
                    "--ignore-config",
                    "--cookies-from-browser",
                    "firefox"
                ]));
            }
        }
        for url in [
            "https://example.org/?url=https://youtube.com/watch?v=abcdefghijk",
            "https://notyoutube.com/watch?v=abcdefghijk",
        ] {
            assert_eq!(super::browser_for_video(url, true), None);
        }
    }

    #[test]
    fn automatic_youtube_video_does_not_force_an_extractor_client() {
        let mut command = ytdlp_command(Path::new("yt-dlp.exe"));
        configure_ytdlp_stream_download_command(
            &mut command,
            "https://www.youtube.com/watch?v=test",
            Path::new("output.%(ext)s"),
            &dialog(StreamOutputFormat::Auto),
            None,
            true,
            None,
        );
        let args: Vec<_> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert!(!args.iter().any(|arg| arg == "--extractor-args"));
    }

    #[test]
    fn youtube_download_forces_standard_android_client() {
        let args = configured_args("https://www.youtube.com/watch?v=test");
        assert!(
            args.windows(2)
                .any(|pair| { pair == ["--extractor-args", "youtube:player_client=android"] })
        );
    }

    #[test]
    fn non_youtube_download_does_not_receive_youtube_client_options() {
        let args = configured_args("https://example.com/media.webm");
        assert!(!args.iter().any(|arg| arg.contains("player_client=")));
    }

    #[test]
    fn omni_port_audio_description_shortcut_accepts_only_youtube_urls() {
        assert!(is_youtube_stream_url(
            "https://www.youtube.com/watch?v=example"
        ));
        assert!(is_youtube_stream_url("https://youtu.be/example"));
        assert!(!is_youtube_stream_url("https://example.com/video.webm"));
    }

    #[test]
    fn audio_description_video_moves_without_overwriting() -> Result<(), Box<dyn std::error::Error>>
    {
        let folder = tempfile::tempdir()?;
        let source = folder.path().join("download.mkv");
        let existing = folder.path().join("Video.mkv");
        std::fs::write(&source, b"downloaded")?;
        std::fs::write(&existing, b"original")?;
        let target = super::save_audio_description_video(&source, folder.path(), "Video")?;
        assert_eq!(target, folder.path().join("Video (2).mkv"));
        assert!(!source.exists());
        assert_eq!(std::fs::read(target)?, b"downloaded");
        assert_eq!(std::fs::read(existing)?, b"original");
        Ok(())
    }

    #[test]
    fn omni_port_audio_description_download_does_not_overwrite_media_files() {
        let folder = std::env::temp_dir().join(format!(
            "sonarpad_audio_description_target_test_{}",
            std::process::id()
        ));
        assert!(std::fs::create_dir_all(&folder).is_ok());
        let existing = folder.join("Video.webm");
        assert!(std::fs::write(&existing, b"test").is_ok());
        assert_eq!(
            unique_stream_media_path(&folder, "Video", "webm"),
            folder.join("Video (2).webm")
        );
        if let Err(error) = std::fs::remove_file(existing) {
            crate::log_debug(&format!(
                "YouTube transcript test cleanup file failed: {error}"
            ));
        }
        if let Err(error) = std::fs::remove_dir(folder) {
            crate::log_debug(&format!(
                "YouTube transcript test cleanup folder failed: {error}"
            ));
        }
    }

    #[test]
    fn youtube_download_retry_distinguishes_temporary_errors_from_restrictions() {
        for error in [
            "HTTP Error 502",
            "HTTP Error 503",
            "HTTP Error 504",
            "Read timed out",
            "ERROR: unable to download video data: HTTPSConnectionPool(host='manifest.googlevideo.com', port=443): Read timed out. (read timeout=10.0)",
        ] {
            assert!(super::should_retry_youtube_download_failure(error, false));
        }
        assert!(super::should_retry_youtube_download_failure(
            "HTTP Error 403",
            false
        ));
        assert!(super::should_retry_youtube_download_failure(
            "HTTP Error 500",
            false
        ));
        assert!(super::should_retry_youtube_download_failure(
            "requested format is not available",
            false
        ));
        assert!(super::should_retry_youtube_download_failure(
            "network stalled",
            true
        ));
        assert!(!super::should_retry_youtube_download_failure(
            "members-only content",
            true
        ));
        assert!(!super::should_retry_youtube_download_failure(
            "private video",
            true
        ));
    }

    #[test]
    fn playlist_client_fallback_preserves_formats_and_changes_only_extractor() {
        for format in [
            StreamOutputFormat::Mp3,
            StreamOutputFormat::Mp4,
            StreamOutputFormat::Webm,
        ] {
            let mut normal = ytdlp_command(Path::new("yt-dlp.exe"));
            let mut fallback = ytdlp_command(Path::new("yt-dlp.exe"));
            for (command, automatic) in [(&mut normal, false), (&mut fallback, true)] {
                super::configure_ytdlp_stream_download_command_with_client(
                    command,
                    "https://www.youtube.com/watch?v=4qUccV3MB0k",
                    Path::new("output.%(ext)s"),
                    &dialog(format),
                    None,
                    format != StreamOutputFormat::Mp3,
                    None,
                    automatic,
                );
            }
            let args = |command: &std::process::Command| {
                command
                    .get_args()
                    .map(|arg| arg.to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
            };
            let mut expected = args(&normal);
            if let Some(index) = expected.iter().position(|arg| arg == "--extractor-args") {
                expected.drain(index..index + 2);
            }
            assert_eq!(args(&fallback), expected);
        }
    }

    #[test]
    fn youtube_save_reuses_only_the_matching_playback_title() {
        let url = "https://www.youtube.com/watch?v=BIohoYmtZXg";
        let title = Some("Gönül Dağı 234. Bölüm @trt1");
        assert_eq!(
            super::youtube_playback_title_for_save(
                url,
                Some("https://youtu.be/BIohoYmtZXg"),
                title
            ),
            title
        );
        assert_eq!(
            super::youtube_playback_title_for_save(
                url,
                Some("https://youtu.be/d0soZ5-zzfk"),
                title
            ),
            None
        );
        for placeholder in [
            "",
            url,
            "BIohoYmtZXg",
            "youtube_BIohoYmtZXg",
            "yt-dlp-BIohoYmtZXg",
        ] {
            assert_eq!(
                super::youtube_playback_title_for_save(url, Some(url), Some(placeholder)),
                None
            );
        }
        assert_eq!(
            super::usable_youtube_save_title(Some("yt-dlp tutorial"), url),
            Some("yt-dlp tutorial")
        );
    }

    #[test]
    fn youtube_verification_suggests_retry_without_prompting_for_credentials() {
        let lang = crate::settings::Language::English;
        let error = "ERROR: [youtube] d0soZ5-zzfk: Sign in to confirm you’re not a bot.";
        assert!(super::should_retry_audio_description_download(error, false));
        assert!(!super::should_retry_audio_description_download(
            "private video",
            false
        ));
        let retry = crate::i18n::tr(lang, "stream_audio.youtube_verification_retry");
        assert!(retry.contains("Try again"));
        assert_eq!(super::stream_download_error_message(lang, error), retry);
        assert_eq!(
            super::youtube_mpv_playback_error_message(lang, "youtube verification"),
            retry
        );
        assert!(!super::is_login_required_stream_error(error));
        assert_eq!(
            super::youtube_mpv_playback_error_message(lang, "login required"),
            crate::i18n::tr(lang, "stream_audio.youtube_sign_in_required")
        );
    }

    #[test]
    fn playlist_youtube_verification_tries_one_other_client_then_stops() {
        for error in [
            "ERROR: [youtube] abc: Please sign in. This helps protect our community. Use --cookies-from-browser or --cookies for the authentication.",
            "ERROR: [youtube] RBtFQkG1nog: Please sign in. Use --cookies-from-browser or --cookies for the authentication.",
        ] {
            assert!(super::is_youtube_sign_in_verification_error(error));
            assert!(super::playlist_download_error_is_permanent(error));
            assert!(!super::should_retry_youtube_download_failure(error, false));
            assert!(!super::should_retry_youtube_download_failure(error, true));
        }
        assert!(!super::is_youtube_sign_in_verification_error(
            "HTTP Error 503"
        ));
        let mut normal = ytdlp_command(Path::new("yt-dlp.exe"));
        let mut fallback = ytdlp_command(Path::new("yt-dlp.exe"));
        let url = "https://www.youtube.com/watch?v=4qUccV3MB0k";
        for (command, alternate) in [(&mut normal, false), (&mut fallback, true)] {
            super::configure_ytdlp_stream_download_command_with_client(
                command,
                url,
                Path::new("output.%(ext)s"),
                &dialog(StreamOutputFormat::Auto),
                None,
                true,
                None,
                alternate,
            );
        }
        let args = |cmd: &std::process::Command| {
            cmd.get_args()
                .map(|a| a.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
        };
        assert!(
            !args(&normal)
                .iter()
                .any(|a| a == "youtube:player_client=android")
        );
        assert!(
            args(&fallback)
                .iter()
                .any(|a| a == "youtube:player_client=android")
        );
    }

    #[test]
    fn youtube_navigation_filters_video_without_view_count() {
        let entry = serde_json::json!({
            "url": "abcdefghijk",
            "title": "Members only",
            "view_count": null
        });
        let url = stream_entry_url(&entry).expect("video URL");
        assert!(!is_usable_youtube_navigation_entry(&entry, &url));
    }

    #[test]
    fn youtube_navigation_keeps_video_with_zero_views() {
        let entry = serde_json::json!({
            "url": "abcdefghijk",
            "title": "Public video",
            "view_count": 0
        });
        let url = stream_entry_url(&entry).expect("video URL");
        assert!(is_usable_youtube_navigation_entry(&entry, &url));
    }

    #[test]
    fn youtube_navigation_keeps_collections_without_view_count() {
        let entry = serde_json::json!({
            "url": "https://www.youtube.com/playlist?list=PL123",
            "title": "Playlist"
        });
        let url = stream_entry_url(&entry).expect("playlist URL");
        assert!(is_usable_youtube_navigation_entry(&entry, &url));
    }
}

fn youtube_ui_language_code(language: Language) -> &'static str {
    match language {
        Language::Italian => "it",
        Language::German => "de",
        Language::English => "en",
        Language::Spanish => "es",
        Language::Portuguese | Language::PortugueseBrazilian => "pt",
        Language::Swedish => "sv",
        Language::Vietnamese => "vi",
        Language::Czech => "cs",
        Language::Polish => "pl",
        Language::French => "fr",
        Language::Serbian => "sr",
        Language::Ukrainian => "uk",
        Language::Lithuanian => "lt",
        Language::Russian => "ru",
        Language::Chinese => "zh",
        Language::Hindi => "hi",
        Language::Indonesian => "id",
        Language::Turkish => "tr",
    }
}

fn youtube_flat_playlist_extractor_args(language: Language) -> String {
    format!(
        "youtube:player_client=android;lang={};youtubetab:approximate_date",
        youtube_ui_language_code(language)
    )
}

fn ytdlp_debug_enabled() -> bool {
    std::env::var("SONARPAD_YTDLP_DEBUG")
        .map(|v| {
            let v = v.trim().to_ascii_lowercase();
            v == "1" || v == "true" || v == "yes" || v == "on"
        })
        .unwrap_or(false)
}

fn post_focus_editor(parent: HWND) {
    crate::log_debug(&format!(
        "post_focus_editor: parent={:?} foreground_before={:?} focus_before={:?}",
        parent,
        crate::get_foreground_window_safe(),
        crate::get_focus_safe()
    ));
    crate::clear_active_youtube_return_context(parent);
    unsafe {
        if let Err(e) = PostMessageW(parent, WM_FOCUS_EDITOR, WPARAM(0), LPARAM(0)) {
            crate::log_debug(&format!("Failed to post WM_FOCUS_EDITOR: {}", e));
        }
    }
}

pub fn import_youtube_transcript(parent: HWND) {
    let (language, include_timestamps) = {
        with_state(parent, |state| {
            (
                state.settings.language,
                state.settings.youtube_include_timestamps,
            )
        })
        .unwrap_or((Language::Italian, true))
    };
    let Some(result) = show_import_dialog(parent, language, include_timestamps) else {
        post_focus_editor(parent);
        return;
    };
    {
        if with_state(parent, |state| {
            state.settings.youtube_include_timestamps = result.include_timestamps;
            save_settings(state.settings.clone());
        })
        .is_none()
        {
            crate::log_debug("Failed to update YouTube settings state");
        }
    }

    let text = result.text;

    unsafe {
        let Some(hwnd_edit) = get_active_edit(parent) else {
            show_error(parent, language, &labels(language).no_document);
            post_focus_editor(parent);
            return;
        };
        SetFocus(hwnd_edit);
        let existing = get_edit_text(hwnd_edit);
        let combined = if existing.is_empty() {
            text
        } else {
            format!("{text}\n\n{existing}")
        };
        let wide = to_wide_normalized(&combined);
        SendMessageW(hwnd_edit, EM_SETSEL, WPARAM(0), LPARAM(-1));
        SendMessageW(
            hwnd_edit,
            EM_REPLACESEL,
            WPARAM(1),
            LPARAM(wide.as_ptr() as isize),
        );
        let end = combined.len() as i32;
        SendMessageW(
            hwnd_edit,
            EM_SETSEL,
            WPARAM(end as usize),
            LPARAM(end as isize),
        );
        let cr = CHARRANGE { cpMin: 0, cpMax: 0 };
        SendMessageW(
            hwnd_edit,
            EM_EXSETSEL,
            WPARAM(0),
            LPARAM(&cr as *const _ as isize),
        );
        SendMessageW(hwnd_edit, EM_SETSEL, WPARAM(0), LPARAM(0));
        SendMessageW(hwnd_edit, EM_SCROLLCARET, WPARAM(0), LPARAM(0));
        NotifyWinEvent(
            EVENT_OBJECT_VALUECHANGE,
            hwnd_edit,
            OBJID_CLIENT,
            CHILDID_SELF,
        );
        NotifyWinEvent(EVENT_OBJECT_FOCUS, hwnd_edit, OBJID_CLIENT, CHILDID_SELF);
        post_focus_editor(parent);
    }
}

fn show_import_dialog(
    parent: HWND,
    language: Language,
    include_timestamps: bool,
) -> Option<ImportResult> {
    let hinstance = HINSTANCE(crate::get_module_handle_raw_default());
    let class_name = to_wide(YT_IMPORT_CLASS_NAME);
    let wc = windows::Win32::UI::WindowsAndMessaging::WNDCLASSW {
        hCursor: windows::Win32::UI::WindowsAndMessaging::HCURSOR(unsafe {
            LoadCursorW(None, IDC_ARROW).unwrap_or_default().0
        }),
        hInstance: hinstance,
        lpszClassName: PCWSTR(class_name.as_ptr()),
        lpfnWndProc: Some(import_wndproc),
        hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as isize),
        ..Default::default()
    };
    crate::register_class_w_safe(&wc);

    let result = Arc::new(Mutex::new(None));
    let init = Box::new(ImportInit {
        parent,
        language,
        include_timestamps,
        result: result.clone(),
    });
    let labels = labels(language);
    let title = to_wide(&labels.title);

    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_CONTROLPARENT | WS_EX_DLGMODALFRAME,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            520,
            240,
            parent,
            HMENU(0),
            hinstance,
            Some(Box::into_raw(init) as *const _),
        )
    };

    if hwnd.0 == 0 {
        return None;
    }

    unsafe {
        EnableWindow(parent, false);
        SetForegroundWindow(hwnd);
    }

    let mut msg = MSG::default();
    crate::watchdog::enter_modal_dialog();
    loop {
        if !crate::is_window_handle_valid(hwnd) {
            break;
        }
        let res = crate::get_message_w_safe(&mut msg, HWND(0), 0, 0);
        if res.0 == 0 || res.0 == -1 {
            break;
        }
        unsafe {
            if msg.message == WM_KEYDOWN && msg.wParam.0 as u32 == VK_ESCAPE.0 as u32 {
                if let Err(_e) = PostMessageW(hwnd, WM_COMMAND, WPARAM(YT_ID_CANCEL), LPARAM(0)) {
                    crate::log_debug(&format!("Error: {:?}", _e));
                }
                continue;
            }
            if msg.message == WM_KEYDOWN && msg.wParam.0 as u32 == VK_RETURN.0 as u32 {
                let ok = with_import_state(hwnd, |state| state.ok_button).unwrap_or(HWND(0));
                if GetFocus() == ok {
                    if let Err(_e) = PostMessageW(hwnd, WM_COMMAND, WPARAM(YT_ID_OK), LPARAM(0)) {
                        crate::log_debug(&format!("Error: {:?}", _e));
                    }
                    continue;
                }
            }
            if crate::handle_focused_edit_shortcut(&msg) {
                continue;
            }
            if IsDialogMessageW(hwnd, &msg).as_bool() {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    unsafe {
        EnableWindow(parent, true);
        SetForegroundWindow(parent);
    }

    result.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

unsafe extern "system" fn import_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        crate::panic_guard::guard(
            "import_wndproc",
            || DefWindowProcW(hwnd, msg, wparam, lparam),
            || import_wndproc_inner(hwnd, msg, wparam, lparam),
        )
    }
}

fn import_wndproc_inner(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_CREATE => {
                let create_struct = lparam.0 as *const CREATESTRUCTW;
                let init_ptr = (*create_struct).lpCreateParams as *mut ImportInit;
                if init_ptr.is_null() {
                    return LRESULT(0);
                }
                let init = Box::from_raw(init_ptr);
                let labels = labels(init.language);
                let hfont = with_state(init.parent, |state| state.hfont).unwrap_or(HFONT(0));

                let label_url = CreateWindowExW(
                    Default::default(),
                    WC_STATIC,
                    PCWSTR(to_wide(&labels.url).as_ptr()),
                    WS_CHILD | WS_VISIBLE,
                    16,
                    18,
                    90,
                    20,
                    hwnd,
                    HMENU(0),
                    HINSTANCE(0),
                    None,
                );

                let url_edit = CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    w!("EDIT"),
                    PCWSTR::null(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                    110,
                    16,
                    290,
                    22,
                    hwnd,
                    HMENU(YT_ID_URL as isize),
                    HINSTANCE(0),
                    None,
                );

                let load_button = CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(to_wide(&labels.load).as_ptr()),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                    410,
                    15,
                    90,
                    26,
                    hwnd,
                    HMENU(YT_ID_LOAD as isize),
                    HINSTANCE(0),
                    None,
                );

                let label_lang = CreateWindowExW(
                    Default::default(),
                    WC_STATIC,
                    PCWSTR(to_wide(&labels.language).as_ptr()),
                    WS_CHILD | WS_VISIBLE,
                    16,
                    60,
                    90,
                    20,
                    hwnd,
                    HMENU(0),
                    HINSTANCE(0),
                    None,
                );

                let lang_combo = CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    WC_COMBOBOXW,
                    PCWSTR::null(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
                    110,
                    58,
                    290,
                    140,
                    hwnd,
                    HMENU(YT_ID_LANG as isize),
                    HINSTANCE(0),
                    None,
                );

                let status_label = CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    w!("EDIT"),
                    PCWSTR::null(),
                    WS_CHILD | WINDOW_STYLE((ES_READONLY | ES_MULTILINE) as u32),
                    110,
                    86,
                    390,
                    32,
                    hwnd,
                    HMENU(0),
                    HINSTANCE(0),
                    None,
                );

                let timestamp_check = CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(to_wide(&labels.include_timestamps).as_ptr()),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
                    110,
                    112,
                    260,
                    22,
                    hwnd,
                    HMENU(YT_ID_TIMESTAMP as isize),
                    HINSTANCE(0),
                    None,
                );

                let ok_button = CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(to_wide(&labels.ok).as_ptr()),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_DEFPUSHBUTTON as u32),
                    310,
                    154,
                    90,
                    28,
                    hwnd,
                    HMENU(YT_ID_OK as isize),
                    HINSTANCE(0),
                    None,
                );

                let cancel_button = CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(to_wide(&labels.cancel).as_ptr()),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                    410,
                    154,
                    90,
                    28,
                    hwnd,
                    HMENU(YT_ID_CANCEL as isize),
                    HINSTANCE(0),
                    None,
                );

                for control in [
                    label_url,
                    url_edit,
                    load_button,
                    label_lang,
                    lang_combo,
                    status_label,
                    timestamp_check,
                    ok_button,
                    cancel_button,
                ] {
                    if control.0 != 0 && hfont.0 != 0 {
                        SendMessageW(control, WM_SETFONT, WPARAM(hfont.0 as usize), LPARAM(1));
                    }
                }
                ShowWindow(status_label, SW_HIDE);

                let state = Box::new(ImportState {
                    parent: init.parent,
                    language: init.language,
                    url_edit,
                    load_button,
                    lang_combo,
                    timestamp_check,
                    ok_button,
                    status_label,
                    loading: false,
                    cancelled: Arc::new(AtomicBool::new(false)),
                    transcripts: Vec::new(),
                    result: init.result.clone(),
                });
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);

                let initial_check = if init.include_timestamps {
                    BST_CHECKED.0
                } else {
                    0
                };
                SendMessageW(
                    timestamp_check,
                    BM_SETCHECK,
                    WPARAM(initial_check as usize),
                    LPARAM(0),
                );
                SetFocus(url_edit);
                LRESULT(0)
            }
            WM_SETFOCUS => {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ImportState;
                if ptr.is_null() {
                    return LRESULT(0);
                }
                let state = &mut *ptr;
                SetFocus(state.url_edit);
                LRESULT(0)
            }
            WM_COMMAND => {
                let cmd_id = wparam.0 & 0xffff;
                let notification = ((wparam.0 >> 16) & 0xffff) as u16;
                if cmd_id == YT_ID_LOAD {
                    start_load_languages(hwnd);
                    LRESULT(0)
                } else if cmd_id == YT_ID_OK {
                    if with_import_state(hwnd, |state| {
                        if state.loading {
                            return;
                        }
                        if state.transcripts.is_empty() {
                            if !start_load_languages(hwnd) {
                                crate::log_debug("Failed to start load languages");
                            }
                            return;
                        }
                        let idx =
                            SendMessageW(state.lang_combo, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
                        if idx < 0 || idx as usize >= state.transcripts.len() {
                            return;
                        }
                        let include_timestamps =
                            SendMessageW(state.timestamp_check, BM_GETCHECK, WPARAM(0), LPARAM(0))
                                .0
                                == BST_CHECKED.0 as isize;

                        let transcript = state.transcripts[idx as usize].clone();
                        let url = read_edit_text(state.url_edit);
                        // Start loading text instead of closing immediately
                        if !start_load_transcript_text(hwnd, transcript, include_timestamps, url) {
                            crate::log_debug("Failed to start load transcript text");
                        }
                    })
                    .is_none()
                    {
                        crate::log_debug("Failed to access import state");
                    }
                    LRESULT(0)
                } else if cmd_id == YT_ID_CANCEL {
                    if with_import_state(hwnd, |state| {
                        state.cancelled.store(true, Ordering::SeqCst);
                        *state.result.lock().unwrap_or_else(|e| e.into_inner()) = None;
                    })
                    .is_none()
                    {
                        crate::log_debug("Failed to access import state");
                    }
                    if let Err(_e) = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)) {
                        crate::log_debug(&format!("Error: {:?}", _e));
                    }
                    LRESULT(0)
                } else if cmd_id == YT_ID_URL && notification as u32 == EN_CHANGE {
                    if with_import_state(hwnd, |state| {
                        if state.loading {
                            return;
                        }
                        state.transcripts.clear();
                        SendMessageW(state.lang_combo, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
                    })
                    .is_none()
                    {
                        crate::log_debug("Failed to access import state");
                    }
                    LRESULT(0)
                } else {
                    DefWindowProcW(hwnd, msg, wparam, lparam)
                }
            }
            WM_YT_LOAD_COMPLETE => {
                let result = Box::from_raw(lparam.0 as *mut LoadResult);
                finish_load_languages(hwnd, *result);
                LRESULT(0)
            }
            WM_YT_LOAD_CANCEL => {
                reset_languages_loading_state(hwnd);
                LRESULT(0)
            }
            WM_YT_TEXT_COMPLETE => {
                let result = Box::from_raw(lparam.0 as *mut TextLoadResult);
                finish_load_text(hwnd, *result);
                LRESULT(0)
            }
            WM_YT_TEXT_CANCEL => {
                reset_text_loading_state(hwnd);
                LRESULT(0)
            }
            WM_KEYDOWN => {
                if wparam.0 as u32 == VK_ESCAPE.0 as u32 {
                    if let Err(_e) = PostMessageW(hwnd, WM_COMMAND, WPARAM(YT_ID_CANCEL), LPARAM(0))
                    {
                        crate::log_debug(&format!("Error: {:?}", _e));
                    }
                    return LRESULT(0);
                }
                if wparam.0 as u32 == VK_RETURN.0 as u32 {
                    let focus = GetFocus();
                    let url_edit =
                        with_import_state(hwnd, |state| state.url_edit).unwrap_or(HWND(0));
                    if focus == url_edit {
                        if let Err(_e) =
                            PostMessageW(hwnd, WM_COMMAND, WPARAM(YT_ID_LOAD), LPARAM(0))
                        {
                            crate::log_debug(&format!("Error: {:?}", _e));
                        }
                        return LRESULT(0);
                    }
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_CLOSE => {
                crate::log_if_err!(crate::destroy_window_safe(hwnd));
                LRESULT(0)
            }
            WM_DESTROY => {
                if with_import_state(hwnd, |state| {
                    EnableWindow(state.parent, true);
                    SetForegroundWindow(state.parent);
                    // Only focus editor if not in player mode (audiobook)
                    if !crate::editor_manager::is_current_audiobook(state.parent) {
                        if let Err(e) =
                            PostMessageW(state.parent, crate::WM_FOCUS_EDITOR, WPARAM(0), LPARAM(0))
                        {
                            crate::log_debug(&format!("Failed to post WM_FOCUS_EDITOR: {}", e));
                        }
                        if let Some(hwnd_edit) = get_active_edit(state.parent) {
                            NotifyWinEvent(
                                EVENT_OBJECT_FOCUS,
                                hwnd_edit,
                                OBJID_CLIENT,
                                CHILDID_SELF,
                            );
                        }
                    }
                })
                .is_none()
                {
                    crate::log_debug("Failed to access import state");
                }
                LRESULT(0)
            }
            WM_NCDESTROY => {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ImportState;
                if !ptr.is_null() {
                    let _unused_box = Box::from_raw(ptr);
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn with_import_state<F, R>(hwnd: HWND, f: F) -> Option<R>
where
    F: FnOnce(&mut ImportState) -> R,
{
    let ptr = crate::get_window_long_ptr_w_safe(hwnd, GWLP_USERDATA) as *mut ImportState;
    crate::with_raw_mut_ptr_safe(ptr, f)
}

struct LoadResult {
    transcripts: Vec<YtSubtitleOption>,
    error: Option<ImportError>,
}

struct TextLoadResult {
    text: String,
    include_timestamps: bool,
    error: Option<ImportError>,
}

fn start_load_languages(hwnd: HWND) -> bool {
    let mut language = Language::English;
    let mut url = String::new();
    let mut edit = HWND(0);
    let mut ok_button = HWND(0);
    let mut load_button = HWND(0);
    let mut combo = HWND(0);
    let mut timestamp = HWND(0);
    let mut status = HWND(0);
    let mut already_loading = false;
    let mut cancelled_flag: Option<Arc<AtomicBool>> = None;

    if with_import_state(hwnd, |state| {
        edit = state.url_edit;
        ok_button = state.ok_button;
        load_button = state.load_button;
        combo = state.lang_combo;
        timestamp = state.timestamp_check;
        status = state.status_label;
        language = state.language;
        url = read_edit_text(state.url_edit);
        already_loading = state.loading;
        state.loading = true;
        state.cancelled.store(false, Ordering::SeqCst);
        cancelled_flag = Some(state.cancelled.clone());
    })
    .is_none()
    {
        crate::log_debug("Failed to access import state at L641");
    }
    if already_loading {
        return false;
    }

    let labels_data = labels(language);
    unsafe {
        if let Err(e) = SetWindowTextW(
            status,
            PCWSTR(to_wide(&labels_data.loading_languages).as_ptr()),
        ) {
            crate::log_debug(&format!("Failed to set status text: {}", e));
        }
        ShowWindow(status, SW_SHOW);
        SetFocus(status);
        EnableWindow(edit, false);
        EnableWindow(load_button, false);
        EnableWindow(combo, false);
        EnableWindow(timestamp, false);
        EnableWindow(ok_button, false);
    }

    let cancelled = cancelled_flag.unwrap_or_else(|| Arc::new(AtomicBool::new(false)));

    std::thread::spawn(move || {
        let result = std::panic::catch_unwind(|| {
            if cancelled.load(Ordering::Relaxed) {
                return LoadResult {
                    transcripts: Vec::new(),
                    error: None,
                };
            }

            let download_url = match normalize_youtube_input_for_download(&url) {
                Some(value) => value,
                None => {
                    return LoadResult {
                        transcripts: Vec::new(),
                        error: Some(ImportError::InvalidUrl),
                    };
                }
            };

            // Extract video ID for InnerTube API
            let video_id = extract_video_id(&url);

            // Try InnerTube API first (faster and cleaner)
            if let Some(ref vid) = video_id {
                if cancelled.load(Ordering::Relaxed) {
                    return LoadResult {
                        transcripts: Vec::new(),
                        error: None,
                    };
                }
                crate::log_debug("Trying InnerTube API for transcript list...");
                if let Some(transcripts) = fetch_transcript_list_innertube(vid)
                    && !transcripts.is_empty()
                {
                    crate::log_debug(&format!(
                        "InnerTube API success: found {} transcripts",
                        transcripts.len()
                    ));
                    return LoadResult {
                        transcripts,
                        error: None,
                    };
                }
                crate::log_debug("InnerTube API failed, falling back to yt-dlp...");
            }

            // Fallback to yt-dlp
            let ytdlp_path = match ensure_ytdlp_available(hwnd, language, &labels_data, None) {
                Ok(Some(path)) => path,
                Ok(None) => {
                    return LoadResult {
                        transcripts: Vec::new(),
                        error: None,
                    };
                }
                Err(err) => {
                    crate::log_debug(&format!("yt-dlp download failed: {}", err));
                    show_error(hwnd, language, &labels_data.ytdlp_download_failed);
                    return LoadResult {
                        transcripts: Vec::new(),
                        error: None,
                    };
                }
            };

            let fetch_result =
                fetch_transcript_list_with_retry(&ytdlp_path, &download_url, &cancelled);

            if cancelled.load(Ordering::Relaxed) {
                return LoadResult {
                    transcripts: Vec::new(),
                    error: None,
                };
            }
            match fetch_result {
                Ok(transcripts) => {
                    if transcripts.is_empty() {
                        LoadResult {
                            transcripts: Vec::new(),
                            error: Some(ImportError::NoTranscript),
                        }
                    } else {
                        LoadResult {
                            transcripts,
                            error: None,
                        }
                    }
                }
                Err(err) => LoadResult {
                    transcripts: Vec::new(),
                    error: Some(err),
                },
            }
        })
        .unwrap_or_else(|e| {
            crate::log_debug(&format!("YouTube transcript thread panicked: {:?}", e));
            LoadResult {
                transcripts: Vec::new(),
                error: Some(ImportError::Other("Thread panicked".to_string())),
            }
        });

        if cancelled.load(Ordering::Relaxed) {
            return;
        }

        unsafe {
            if !IsWindow(hwnd).as_bool() {
                return;
            }
            if result.error.is_none() && result.transcripts.is_empty() {
                if let Err(e) = PostMessageW(hwnd, WM_YT_LOAD_CANCEL, WPARAM(0), LPARAM(0)) {
                    crate::log_debug(&format!("Failed to post WM_YT_LOAD_CANCEL: {}", e));
                }
            } else if let Err(e) = PostMessageW(
                hwnd,
                WM_YT_LOAD_COMPLETE,
                WPARAM(0),
                LPARAM(Box::into_raw(Box::new(result)) as isize),
            ) {
                crate::log_debug(&format!("Failed to post WM_YT_LOAD_COMPLETE: {}", e));
            }
        }
    });
    true
}

fn finish_load_languages(hwnd: HWND, result: LoadResult) {
    let mut language = Language::English;
    let mut parent = HWND(0);
    let mut edit = HWND(0);
    let mut ok_button = HWND(0);
    let mut load_button = HWND(0);
    let mut combo = HWND(0);
    let mut timestamp = HWND(0);
    let mut status = HWND(0);

    let state_ok = with_import_state(hwnd, |state| {
        parent = state.parent;
        edit = state.url_edit;
        ok_button = state.ok_button;
        load_button = state.load_button;
        combo = state.lang_combo;
        timestamp = state.timestamp_check;
        status = state.status_label;
        language = state.language;
        state.loading = false;
    })
    .is_some();

    if !state_ok {
        crate::log_debug("Failed to access import state in finish_load_languages");
        return;
    }

    let labels_data = labels(language);
    unsafe {
        if let Err(_e) = SetWindowTextW(status, PCWSTR(to_wide("").as_ptr())) {
            crate::log_debug(&format!("Failed to set status text: {:?}", _e));
        }
        EnableWindow(edit, true);
        EnableWindow(load_button, true);
        EnableWindow(combo, true);
        EnableWindow(timestamp, true);
        EnableWindow(ok_button, true);
    }

    if let Some(err) = result.error {
        crate::log_debug(&format!("YouTube transcript error: {:?}", err));
        unsafe {
            let owner = if parent.0 != 0 { parent } else { hwnd };
            show_error(owner, language, &error_message(language, &err));
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
            if edit.0 != 0 {
                SetFocus(edit);
            }
        }
        return;
    }

    let ui_language_code = youtube_ui_language_code(language);
    let default_selection = result
        .transcripts
        .iter()
        .position(|transcript| transcript.code.ends_with("-orig"))
        .or_else(|| {
            result
                .transcripts
                .iter()
                .position(|transcript| transcript.code == ui_language_code)
        })
        .unwrap_or(0);

    unsafe {
        SendMessageW(combo, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
        for transcript in result.transcripts.iter() {
            let mut label = format!("{} ({})", transcript.language, transcript.code);
            if transcript.is_generated {
                label.push_str(&format!(" - {}", labels_data.auto));
            }
            let wide = to_wide(&label);
            SendMessageW(
                combo,
                CB_ADDSTRING,
                WPARAM(0),
                LPARAM(wide.as_ptr() as isize),
            );
        }
        SendMessageW(combo, CB_SETCURSEL, WPARAM(default_selection), LPARAM(0));
        SetFocus(combo);
    }

    if with_import_state(hwnd, |state| {
        state.transcripts = result.transcripts;
    })
    .is_none()
    {
        crate::log_debug("Failed to access import state at L786");
    }
}

fn reset_languages_loading_state(hwnd: HWND) {
    let mut language = Language::English;
    let mut edit = HWND(0);
    let mut ok_button = HWND(0);
    let mut load_button = HWND(0);
    let mut combo = HWND(0);
    let mut timestamp = HWND(0);
    let mut status = HWND(0);

    let state_ok = with_import_state(hwnd, |state| {
        edit = state.url_edit;
        ok_button = state.ok_button;
        load_button = state.load_button;
        combo = state.lang_combo;
        timestamp = state.timestamp_check;
        status = state.status_label;
        language = state.language;
        state.loading = false;
    })
    .is_some();

    if !state_ok {
        crate::log_debug("Failed to access import state in reset_languages_loading_state");
        return;
    }

    unsafe {
        if let Err(_e) = SetWindowTextW(status, PCWSTR(to_wide("").as_ptr())) {
            crate::log_debug(&format!("Failed to set status text: {:?}", _e));
        }
        ShowWindow(status, SW_HIDE);
        EnableWindow(edit, true);
        EnableWindow(load_button, true);
        EnableWindow(combo, true);
        EnableWindow(timestamp, true);
        EnableWindow(ok_button, true);
        if edit.0 != 0 {
            SetFocus(edit);
        }
    }
}

fn reset_text_loading_state(hwnd: HWND) {
    let mut edit = HWND(0);
    let mut ok_button = HWND(0);
    let mut load_button = HWND(0);
    let mut combo = HWND(0);
    let mut timestamp = HWND(0);
    let mut status = HWND(0);

    let state_ok = with_import_state(hwnd, |state| {
        edit = state.url_edit;
        ok_button = state.ok_button;
        load_button = state.load_button;
        combo = state.lang_combo;
        timestamp = state.timestamp_check;
        status = state.status_label;
        state.loading = false;
    })
    .is_some();

    if !state_ok {
        crate::log_debug("Failed to access import state in reset_text_loading_state");
        return;
    }

    unsafe {
        if let Err(_e) = SetWindowTextW(status, PCWSTR(to_wide("").as_ptr())) {
            crate::log_debug(&format!("Failed to set status text: {:?}", _e));
        }
        ShowWindow(status, SW_HIDE);
        EnableWindow(edit, true);
        EnableWindow(load_button, true);
        EnableWindow(combo, true);
        EnableWindow(timestamp, true);
        EnableWindow(ok_button, true);
    }
}

fn start_load_transcript_text(
    hwnd: HWND,
    transcript: YtSubtitleOption,
    include_timestamps: bool,
    url: String,
) -> bool {
    let mut language = Language::English;
    let mut edit = HWND(0);
    let mut ok_button = HWND(0);
    let mut load_button = HWND(0);
    let mut combo = HWND(0);
    let mut timestamp = HWND(0);
    let mut status = HWND(0);
    let mut already_loading = false;
    let mut cancelled_flag: Option<Arc<AtomicBool>> = None;

    if with_import_state(hwnd, |state| {
        edit = state.url_edit;
        ok_button = state.ok_button;
        load_button = state.load_button;
        combo = state.lang_combo;
        timestamp = state.timestamp_check;
        status = state.status_label;
        language = state.language;
        already_loading = state.loading;
        state.loading = true;
        state.cancelled.store(false, Ordering::SeqCst);
        cancelled_flag = Some(state.cancelled.clone());
    })
    .is_none()
    {
        crate::log_debug("Failed to access import state at start_load_transcript_text");
    }
    if already_loading {
        return false;
    }

    let labels_data = labels(language);
    unsafe {
        if let Err(e) = SetWindowTextW(
            status,
            PCWSTR(to_wide(&labels_data.loading_transcript).as_ptr()),
        ) {
            crate::log_debug(&format!("Failed to set status text: {}", e));
        }
        ShowWindow(status, SW_SHOW);
        SetFocus(status);
        EnableWindow(edit, false);
        EnableWindow(load_button, false);
        EnableWindow(combo, false);
        EnableWindow(timestamp, false);
        EnableWindow(ok_button, false);
    }

    let cancelled = cancelled_flag.unwrap_or_else(|| Arc::new(AtomicBool::new(false)));
    let download_url = match normalize_youtube_input_for_download(&url) {
        Some(value) => value,
        None => {
            finish_load_text(
                hwnd,
                TextLoadResult {
                    text: String::new(),
                    include_timestamps,
                    error: Some(ImportError::InvalidUrl),
                },
            );
            return false;
        }
    };

    std::thread::spawn(move || {
        let result = std::panic::catch_unwind(|| {
            if cancelled.load(Ordering::Relaxed) {
                return TextLoadResult {
                    text: String::new(),
                    include_timestamps,
                    error: None,
                };
            }

            let mut fetch_result = fetch_transcript_text_with_retry(
                &transcript,
                include_timestamps,
                &cancelled,
                None,
                Some(&download_url),
            );
            if matches!(fetch_result, Err(ImportError::YtdlpUnavailable)) {
                let ytdlp_path = match ensure_ytdlp_available(hwnd, language, &labels_data, None) {
                    Ok(Some(path)) => path,
                    Ok(None) => {
                        return TextLoadResult {
                            text: String::new(),
                            include_timestamps,
                            error: None,
                        };
                    }
                    Err(err) => {
                        crate::log_debug(&format!("yt-dlp download failed: {}", err));
                        show_error(hwnd, language, &labels_data.ytdlp_download_failed);
                        return TextLoadResult {
                            text: String::new(),
                            include_timestamps,
                            error: None,
                        };
                    }
                };
                fetch_result = fetch_transcript_text_with_retry(
                    &transcript,
                    include_timestamps,
                    &cancelled,
                    Some(&ytdlp_path),
                    Some(&download_url),
                );
            }

            if cancelled.load(Ordering::Relaxed) {
                return TextLoadResult {
                    text: String::new(),
                    include_timestamps,
                    error: None,
                };
            }

            match fetch_result {
                Ok(text) => TextLoadResult {
                    text,
                    include_timestamps,
                    error: None,
                },
                Err(err) => TextLoadResult {
                    text: String::new(),
                    include_timestamps,
                    error: Some(err),
                },
            }
        })
        .unwrap_or_else(|e| {
            crate::log_debug(&format!("YouTube transcript text thread panicked: {:?}", e));
            TextLoadResult {
                text: String::new(),
                include_timestamps,
                error: Some(ImportError::Other("Thread panicked".to_string())),
            }
        });

        if cancelled.load(Ordering::Relaxed) {
            return;
        }

        unsafe {
            if !IsWindow(hwnd).as_bool() {
                return;
            }
            if result.error.is_none() && result.text.is_empty() {
                if let Err(e) = PostMessageW(hwnd, WM_YT_TEXT_CANCEL, WPARAM(0), LPARAM(0)) {
                    crate::log_debug(&format!("Failed to post WM_YT_TEXT_CANCEL: {}", e));
                }
            } else if let Err(e) = PostMessageW(
                hwnd,
                WM_YT_TEXT_COMPLETE,
                WPARAM(0),
                LPARAM(Box::into_raw(Box::new(result)) as isize),
            ) {
                crate::log_debug(&format!("Failed to post WM_YT_TEXT_COMPLETE: {}", e));
            }
        }
    });
    true
}

fn finish_load_text(hwnd: HWND, result: TextLoadResult) {
    let mut language = Language::English;
    let mut parent = HWND(0);
    let mut edit = HWND(0);
    let mut ok_button = HWND(0);
    let mut load_button = HWND(0);
    let mut combo = HWND(0);
    let mut timestamp = HWND(0);
    let mut status = HWND(0);

    let state_ok = with_import_state(hwnd, |state| {
        parent = state.parent;
        edit = state.url_edit;
        ok_button = state.ok_button;
        load_button = state.load_button;
        combo = state.lang_combo;
        timestamp = state.timestamp_check;
        status = state.status_label;
        language = state.language;
        state.loading = false;
    })
    .is_some();

    if !state_ok {
        crate::log_debug("Failed to access import state in finish_load_text");
        return;
    }

    unsafe {
        if let Err(_e) = SetWindowTextW(status, PCWSTR(to_wide("").as_ptr())) {
            crate::log_debug(&format!("Failed to set status text: {:?}", _e));
        }
        ShowWindow(status, SW_HIDE);
        EnableWindow(edit, true);
        EnableWindow(load_button, true);
        EnableWindow(combo, true);
        EnableWindow(timestamp, true);
        EnableWindow(ok_button, true);
    }

    if let Some(err) = result.error {
        crate::log_debug(&format!("YouTube transcript text error: {:?}", err));
        unsafe {
            let owner = if parent.0 != 0 { parent } else { hwnd };
            show_error(owner, language, &error_message(language, &err));
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
            if edit.0 != 0 {
                SetFocus(edit);
            } else if combo.0 != 0 {
                SetFocus(combo);
            }
        }
        return;
    }

    if with_import_state(hwnd, |state| {
        *state.result.lock().unwrap_or_else(|e| e.into_inner()) = Some(ImportResult {
            text: result.text,
            include_timestamps: result.include_timestamps,
        });
    })
    .is_none()
    {
        crate::log_debug("Failed to access import state at finish_load_text");
    }

    unsafe {
        if let Err(_e) = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)) {
            crate::log_debug(&format!("Error closing window: {:?}", _e));
        }
    }
}

fn read_edit_text(hwnd: HWND) -> String {
    if hwnd.0 == 0 {
        return String::new();
    }
    let len = unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowTextLengthW(hwnd) };
    if len == 0 {
        return String::new();
    }
    let mut buf = vec![0u16; (len + 1) as usize];
    unsafe {
        windows::Win32::UI::WindowsAndMessaging::GetWindowTextW(hwnd, &mut buf);
    }
    String::from_utf16_lossy(&buf[..len as usize])
}

fn tr_or(language: Language, key: &str, fallback: &str) -> String {
    let translated = i18n::tr(language, key);
    if translated == key {
        fallback.to_string()
    } else {
        translated
    }
}

fn load_stream_favorites(parent: HWND) -> Vec<StreamFavorite> {
    with_state(parent, |state| state.settings.stream_favorites.clone()).unwrap_or_default()
}

fn refill_stream_favorites_combo(state: &StreamDialogState, selection: Option<usize>) {
    unsafe {
        SendMessageW(state.favorites_combo, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
        for display in crate::result_labels::accessible_result_labels(
            state
                .favorites
                .iter()
                .map(|favorite| {
                    if favorite.label.trim().is_empty() {
                        favorite.url.clone()
                    } else {
                        favorite.label.clone()
                    }
                })
                .collect(),
        ) {
            let wide = to_wide(&display);
            SendMessageW(
                state.favorites_combo,
                CB_ADDSTRING,
                WPARAM(0),
                LPARAM(wide.as_ptr() as isize),
            );
        }
        if !state.favorites.is_empty() {
            let max_index = state.favorites.len() - 1;
            let selected = selection.unwrap_or(0).min(max_index);
            SendMessageW(
                state.favorites_combo,
                CB_SETCURSEL,
                WPARAM(selected),
                LPARAM(0),
            );
        }
    }
}

fn add_stream_favorite(parent: HWND, label: String, url: String) {
    let normalized_url = normalize_youtube_collection_url(&url).unwrap_or(url);
    if !is_youtube_collection_url(&normalized_url) {
        return;
    }
    let favorite = StreamFavorite {
        label: label.trim().to_string(),
        url: normalized_url,
    };
    if favorite.url.is_empty() {
        return;
    }
    if with_state(parent, |state| {
        state
            .settings
            .stream_favorites
            .retain(|existing| !existing.url.eq_ignore_ascii_case(&favorite.url));
        state.settings.stream_favorites.insert(0, favorite);
        save_settings(state.settings.clone());
    })
    .is_none()
    {
        crate::log_debug("Failed to save stream favorite");
    }
}

fn remove_stream_favorite(parent: HWND, url: &str) {
    if with_state(parent, |state| {
        let before_cloud_delete = state.settings.clone();
        state
            .settings
            .stream_favorites
            .retain(|favorite| !favorite.url.eq_ignore_ascii_case(url));
        crate::settings::record_explicit_cloud_deletions(&before_cloud_delete, &state.settings);
        save_settings(state.settings.clone());
    })
    .is_none()
    {
        crate::log_debug("Failed to remove stream favorite");
    }
}

fn extract_video_id(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.len() == 11
        && trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Some(trimmed.to_string());
    }

    let candidate = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let url = Url::parse(&candidate).ok()?;
    let host = url.host_str()?.to_lowercase();

    if host.ends_with("youtu.be") {
        let path = url.path().trim_matches('/');
        if !path.is_empty() {
            return Some(path.split('/').next()?.to_string());
        }
    }

    if host.contains("youtube.com") {
        if let Some((_, value)) = url.query_pairs().find(|(key, _)| key == "v") {
            return Some(value.to_string());
        }
        let path = url.path().trim_matches('/');
        if let Some(id) = path
            .strip_prefix("shorts/")
            .or_else(|| path.strip_prefix("embed/"))
            .or_else(|| path.strip_prefix("live/"))
        {
            let id = id.split('/').next().unwrap_or("");
            if !id.is_empty() {
                return Some(id.to_string());
            }
        }
    }

    None
}

fn normalize_youtube_input_for_download(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }

    // URL field: treat input as URL and strip hidden/newline whitespace that may split long links.
    let compact: String = trimmed.chars().filter(|ch| !ch.is_whitespace()).collect();

    let normalized = compact
        .replace("&amp;", "&")
        .replace("\\?", "?")
        .replace("\\=", "=")
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .to_string();
    if normalized.is_empty() {
        return None;
    }

    // Unwrap common redirect/wrapper query params first (q=, url=, u=).
    if let Ok(url) = Url::parse(&normalized) {
        for (key, value) in url.query_pairs() {
            let k = key.as_ref();
            if k.eq_ignore_ascii_case("url")
                || k.eq_ignore_ascii_case("u")
                || k.eq_ignore_ascii_case("q")
            {
                let v = value.trim();
                if v.starts_with("http://") || v.starts_with("https://") {
                    if let Some(unwrapped) = normalize_youtube_input_for_download(v) {
                        return Some(unwrapped);
                    }
                } else if v.starts_with('/') {
                    // e.g. youtube attribution links: u=/watch?v=...
                    let joined = format!("https://www.youtube.com{v}");
                    if let Some(unwrapped) = normalize_youtube_input_for_download(&joined) {
                        return Some(unwrapped);
                    }
                }
            }
        }
    }

    // Only normalize to watch?v= for actual YouTube hosts.
    if let Ok(url) = Url::parse(&normalized)
        && let Some(host) = url.host_str()
        && (host.eq_ignore_ascii_case("youtu.be")
            || host.eq_ignore_ascii_case("youtube.com")
            || host.ends_with(".youtube.com"))
        && let Some(id) = extract_video_id(&normalized)
    {
        return Some(format!("https://www.youtube.com/watch?v={id}"));
    }
    if normalized.starts_with("http://") || normalized.starts_with("https://") {
        Some(normalized)
    } else {
        Some(format!("https://{normalized}"))
    }
}

fn normalize_youtube_playlist_url_from_input(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }

    let compact: String = trimmed.chars().filter(|ch| !ch.is_whitespace()).collect();
    let normalized = compact
        .replace("&amp;", "&")
        .replace("\\?", "?")
        .replace("\\=", "=")
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .to_string();
    if normalized.is_empty() {
        return None;
    }

    let candidate = if normalized.starts_with("http://") || normalized.starts_with("https://") {
        normalized
    } else {
        format!("https://{normalized}")
    };
    let url = Url::parse(&candidate).ok()?;
    for (key, value) in url.query_pairs() {
        let k = key.as_ref();
        if k.eq_ignore_ascii_case("url")
            || k.eq_ignore_ascii_case("u")
            || k.eq_ignore_ascii_case("q")
        {
            let v = value.trim();
            if v.starts_with("http://") || v.starts_with("https://") {
                if let Some(unwrapped) = normalize_youtube_playlist_url_from_input(v) {
                    return Some(unwrapped);
                }
            } else if v.starts_with('/') {
                let joined = format!("https://www.youtube.com{v}");
                if let Some(unwrapped) = normalize_youtube_playlist_url_from_input(&joined) {
                    return Some(unwrapped);
                }
            }
        }
    }

    let host = url.host_str()?;
    if !(host.eq_ignore_ascii_case("youtu.be")
        || host.eq_ignore_ascii_case("youtube.com")
        || host.ends_with(".youtube.com"))
    {
        return None;
    }

    let list_id = url
        .query_pairs()
        .find(|(key, value)| key == "list" && !value.trim().is_empty())
        .map(|(_, value)| value.into_owned())?;
    let mut playlist_url = Url::parse("https://www.youtube.com/playlist").ok()?;
    playlist_url.query_pairs_mut().append_pair("list", &list_id);
    if list_id.starts_with("RD")
        && let Some((_, seed)) = url.query_pairs().find(|(k, v)| k == "v" && v.len() == 11)
    {
        playlist_url.query_pairs_mut().append_pair("v", &seed);
    }
    Some(playlist_url.to_string())
}

fn normalize_youtube_collection_url(input: &str) -> Option<String> {
    if let Some(playlist_url) = normalize_youtube_playlist_url_from_input(input) {
        return Some(playlist_url);
    }
    let normalized = normalize_youtube_input_for_download(input)?;
    let Ok(mut url) = Url::parse(&normalized) else {
        return Some(normalized);
    };
    let Some(host) = url.host_str() else {
        return Some(normalized);
    };
    if !(host.eq_ignore_ascii_case("youtube.com") || host.ends_with(".youtube.com")) {
        return Some(normalized);
    }
    let path = url.path().trim_end_matches('/').to_string();
    let segments: Vec<&str> = path
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    let should_force_videos = match segments.as_slice() {
        ["channel", _] | ["user", _] | ["c", _] => true,
        [segment] => segment.starts_with('@'),
        _ => false,
    };
    if should_force_videos && !path.ends_with("/videos") {
        url.set_path(&format!("{path}/videos"));
    }
    Some(url.to_string())
}

fn is_explicit_youtube_video_url(input: &str) -> bool {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return false;
    }
    let candidate = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let Ok(url) = Url::parse(&candidate) else {
        return false;
    };
    let Some(host) = url.host_str() else {
        return false;
    };
    let host = host.to_ascii_lowercase();
    if host == "youtu.be" || host.ends_with(".youtu.be") {
        return extract_video_id(input).is_some();
    }
    if !(host == "youtube.com" || host.ends_with(".youtube.com")) {
        return false;
    }
    let path = url.path().trim_end_matches('/');
    (path == "/watch"
        || path.starts_with("/shorts/")
        || path.starts_with("/embed/")
        || path.starts_with("/live/"))
        && extract_video_id(input).is_some()
}

fn is_youtube_collection_url(input: &str) -> bool {
    // A concrete video URL must win over any incidental list= / index= parameters
    // (notably YouTube Mix URLs such as watch?v=VIDEO&list=RDSEED).
    // Treating those as collections can replace VIDEO with the mix seed.
    if is_explicit_youtube_video_url(input) {
        return false;
    }
    let Some(normalized) = normalize_youtube_collection_url(input) else {
        return false;
    };
    let Ok(url) = Url::parse(&normalized) else {
        return false;
    };
    let Some(host) = url.host_str() else {
        return false;
    };
    if !(host.eq_ignore_ascii_case("youtube.com") || host.ends_with(".youtube.com")) {
        return false;
    }
    let path = url.path().trim_end_matches('/');
    path.starts_with("/channel/")
        || path.starts_with("/user/")
        || path.starts_with("/c/")
        || path.starts_with("/@")
        || path == "/playlist"
}

const CHANNEL_TABS: [(&str, &str); 7] = [
    ("videos", "stream_audio.channel_newest"),
    ("videos?sort=p", "stream_audio.channel_popular"),
    ("videos?sort=da", "stream_audio.channel_oldest"),
    ("playlists", "stream_audio.search_playlists"),
    ("shorts", "stream_audio.channel_shorts"),
    ("courses", "stream_audio.search_courses"),
    ("podcasts", "stream_audio.search_podcasts"),
];

fn channel_tab_index(input: &str) -> usize {
    Url::parse(input)
        .ok()
        .and_then(|url| {
            let mut parts = url.path().trim_matches('/').split('/');
            let first = parts.next()?;
            if !first.starts_with('@') {
                parts.next()?;
            }
            let selected = match parts.next()? {
                "videos" if url.query_pairs().any(|(k, v)| k == "sort" && v == "p") => {
                    "videos?sort=p"
                }
                "videos" if url.query_pairs().any(|(k, v)| k == "sort" && v == "da") => {
                    "videos?sort=da"
                }
                other => other,
            };
            CHANNEL_TABS.iter().position(|(tab, _)| *tab == selected)
        })
        .unwrap_or(0)
}

fn channel_tab_url(input: &str, tab: &str) -> Option<String> {
    let mut url = Url::parse(&normalize_youtube_collection_url(input)?).ok()?;
    if !is_youtube_channel_url(input) {
        return None;
    }
    let mut segments = url.path().trim_matches('/').split('/');
    let first = segments.next()?;
    let root = if first.starts_with('@') {
        first.to_owned()
    } else {
        format!("{first}/{}", segments.next()?)
    };
    let (path, query) = tab
        .split_once('?')
        .map_or((tab, None), |(p, q)| (p, Some(q)));
    url.set_path(&format!("/{root}/{path}"));
    url.set_query(query);
    url.set_fragment(None);
    Some(url.to_string())
}

fn youtube_mix_seed_video_url(input: &str) -> Option<String> {
    let normalized = normalize_youtube_collection_url(input)?;
    let url = Url::parse(&normalized).ok()?;
    let list_id = url
        .query_pairs()
        .find(|(key, value)| key == "list" && !value.trim().is_empty())
        .map(|(_, value)| value.into_owned())?;
    for prefix in ["RDAMVM", "RDMM", "RD"] {
        if let Some(rest) = list_id.strip_prefix(prefix)
            && rest.len() >= 11
        {
            let video_id = &rest[..11];
            if video_id
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
            {
                return Some(format!("https://www.youtube.com/watch?v={video_id}"));
            }
        }
    }
    None
}

fn is_youtube_channel_url(input: &str) -> bool {
    let Some(normalized) = normalize_youtube_collection_url(input) else {
        return false;
    };
    let Ok(url) = Url::parse(&normalized) else {
        return false;
    };
    let Some(host) = url.host_str() else {
        return false;
    };
    if !(host.eq_ignore_ascii_case("youtube.com") || host.ends_with(".youtube.com")) {
        return false;
    }
    let path = url.path().trim_end_matches('/');
    path.starts_with("/channel/")
        || path.starts_with("/user/")
        || path.starts_with("/c/")
        || path.starts_with("/@")
}

#[derive(Clone)]
struct StreamCollectionEntry {
    label: String,
    title: String,
    url: String,
    position: usize,
}

#[derive(Clone, Copy)]
struct PlaylistDownloadOptions {
    format: StreamOutputFormat,
    quality: StreamQualitySelection,
}

type PlaylistDownloadSelectionResult = Arc<Mutex<Option<Vec<usize>>>>;
type PlaylistDownloadFormatResult = Arc<Mutex<Option<StreamOutputFormat>>>;
type PlaylistDownloadQualityResult = Arc<Mutex<Option<StreamQualitySelection>>>;
type PlaylistDownloadFailure = (String, String);

struct StreamCollectionPageRequest<'a> {
    parent: HWND,
    language: Language,
    ytdlp_path: &'a Path,
    entries: &'a [StreamCollectionEntry],
    has_previous: bool,
    has_more: bool,
    channel_filter: Option<&'a str>,
    show_playlist_download_action: bool,
    initial_selected_label: Option<&'a str>,
    download_options: PlaylistDownloadOptions,
}

#[derive(Clone, Copy)]
struct StreamSelectionResolveOptions<'a> {
    initial_collection_page: Option<usize>,
    initial_selected_label: Option<&'a str>,
    initial_progress: Option<HWND>,
    playlist_download_options: PlaylistDownloadOptions,
}

struct PlaylistFinalizeRequest<'a> {
    parent: HWND,
    progress: HWND,
    downloaded_path: &'a Path,
    target_dir: &'a Path,
    entry: &'a StreamCollectionEntry,
    position_width: usize,
    options: PlaylistDownloadOptions,
    language: Language,
}

struct PlaylistEntryDownloadRequest<'a> {
    parent: HWND,
    progress: HWND,
    language: Language,
    ytdlp_path: &'a Path,
    entry: &'a StreamCollectionEntry,
    cache_dir: &'a Path,
    prefix: &'a str,
    output_template: &'a Path,
    dialog_data: &'a StreamDialogResult,
    credentials: Option<&'a YtdlpAuthCredentials>,
}

pub(crate) struct CheckboxSelectionDialogText {
    pub(crate) title: String,
    pub(crate) instructions: String,
    pub(crate) accept_label: String,
    pub(crate) none_selected_message: String,
    pub(crate) selected_count_template: String,
}

struct PlaylistDownloadSelectionInit {
    parent: HWND,
    language: Language,
    entries: Vec<String>,
    instructions: String,
    accept_label: String,
    none_selected_message: String,
    selected_count_template: String,
    format_options: Vec<(String, StreamOutputFormat)>,
    default_format: Option<StreamOutputFormat>,
    default_quality: Option<StreamQualitySelection>,
    format_result: Option<PlaylistDownloadFormatResult>,
    quality_result: Option<PlaylistDownloadQualityResult>,
    result: PlaylistDownloadSelectionResult,
}

struct PlaylistDownloadSelectionState {
    parent: HWND,
    language: Language,
    list: HWND,
    count_label: HWND,
    format_combo: HWND,
    quality_combo: HWND,
    formats: Vec<StreamOutputFormat>,
    format_result: Option<PlaylistDownloadFormatResult>,
    quality_result: Option<PlaylistDownloadQualityResult>,
    entry_count: usize,
    none_selected_message: String,
    selected_count_template: String,
    result: PlaylistDownloadSelectionResult,
}

struct YoutubeCommentsDialogInit {
    parent: HWND,
    language: Language,
    title: String,
    comments: Vec<YoutubeComment>,
    show_load_all_action: bool,
    action_result: Arc<Mutex<YoutubeCommentsDialogAction>>,
    flat_selection: Option<YoutubeFlatSelectionInit>,
    flat_search: Option<YoutubeFlatSearchInit>,
    flat_secondary_action: Option<YoutubeFlatSecondaryActionInit>,
    flat_close_button_label: Option<String>,
    flat_refresh: Option<MultilineRefreshOptions>,
    flat_context_actions:
        Vec<crate::app_windows::interpreter_select_window::InterpreterContextAction>,
    right_arrow_accepts_selection: bool,
    left_arrow_closes: bool,
    escape_stops_active_player: bool,
}

#[derive(Default)]
struct YoutubeCommentsDialogMode {
    show_load_all_action: bool,
    flat_selection: Option<YoutubeFlatSelectionInit>,
    flat_search: Option<YoutubeFlatSearchInit>,
    flat_secondary_action: Option<YoutubeFlatSecondaryActionInit>,
    flat_close_button_label: Option<String>,
    flat_refresh: Option<MultilineRefreshOptions>,
    flat_context_actions:
        Vec<crate::app_windows::interpreter_select_window::InterpreterContextAction>,
    right_arrow_accepts_selection: bool,
    left_arrow_closes: bool,
    escape_stops_active_player: bool,
    suppress_parent_restore_on_action: bool,
}

#[derive(Clone, Copy, Default, Eq, PartialEq)]
enum YoutubeCommentsDialogAction {
    #[default]
    None,
    LoadAll,
}

#[derive(Clone)]
enum YoutubeCommentRowKind {
    Comment { comment_index: usize },
    LoadAllComments,
}

#[derive(Clone)]
struct YoutubeCommentRow {
    kind: YoutubeCommentRowKind,
    depth: usize,
    height: i32,
    has_children: bool,
    expanded: bool,
}

struct YoutubeCommentsDialogState {
    parent: HWND,
    language: Language,
    title_label: HWND,
    search_label: HWND,
    view: HWND,
    accessibility_proxy: HWND,
    close_button: HWND,
    search_edit: HWND,
    search_button: HWND,
    secondary_button: HWND,
    font: HFONT,
    comments: Vec<YoutubeComment>,
    root_indices: Vec<usize>,
    children_by_parent: HashMap<String, Vec<usize>>,
    expanded_comment_ids: HashSet<String>,
    show_load_all_action: bool,
    action_result: Arc<Mutex<YoutubeCommentsDialogAction>>,
    rows: Vec<YoutubeCommentRow>,
    selected_row: usize,
    scroll_offset: i32,
    content_height: i32,
    flat_list_mode: bool,
    flat_selection_result: Option<Arc<Mutex<Option<String>>>>,
    flat_search_result: Option<Arc<Mutex<Option<String>>>>,
    flat_secondary_action_result: Option<Arc<Mutex<bool>>>,
    flat_refresh: Option<MultilineRefreshOptions>,
    flat_context_actions:
        Vec<crate::app_windows::interpreter_select_window::InterpreterContextAction>,
    right_arrow_accepts_selection: bool,
    left_arrow_closes: bool,
    escape_stops_active_player: bool,
}

#[derive(Clone)]
pub(crate) struct MultilineSelectionItem {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) description: Option<String>,
}

#[derive(Clone)]
pub(crate) struct MultilineRefreshOptions {
    pub(crate) interval_ms: u32,
    pub(crate) loader: Arc<dyn Fn() -> Vec<MultilineSelectionItem> + Send + Sync>,
}

pub(crate) struct MultilineSearchOptions {
    pub(crate) initial_query: String,
    pub(crate) search_button_label: String,
    pub(crate) show_search_edit: bool,
    pub(crate) secondary_action_label: Option<String>,
    pub(crate) context_actions:
        Vec<crate::app_windows::interpreter_select_window::InterpreterContextAction>,
    pub(crate) right_arrow_accepts_selection: bool,
    pub(crate) left_arrow_closes: bool,
    pub(crate) escape_stops_active_player: bool,
    pub(crate) refresh: Option<MultilineRefreshOptions>,
}

struct YoutubeFlatSelectionInit {
    initial_selected_id: Option<String>,
    result: Arc<Mutex<Option<String>>>,
}

struct YoutubeFlatSearchInit {
    initial_query: String,
    button_label: String,
    result: Arc<Mutex<Option<String>>>,
    show_edit: bool,
}

#[derive(Clone)]
struct YoutubeFlatSecondaryActionInit {
    button_label: String,
    result: Arc<Mutex<bool>>,
}

pub(crate) enum MultilineSelectionResult {
    Cancelled,
    Selected(String),
    Search(String),
    SecondaryAction,
}

struct ResolvedStreamSelection {
    playlist: Option<crate::stream_playlist::Batch>,
    url: String,
    collection_url: Option<String>,
    collection_page: Option<usize>,
    selected_label: Option<String>,
    selected_title: Option<String>,
    previous_input: Option<String>,
    previous_collection_page: Option<usize>,
    previous_selected_label: Option<String>,
}

impl ResolvedStreamSelection {
    fn remember_search_page(&mut self, query: &str, page: usize, selected: String) {
        if self.collection_url.is_some() {
            self.previous_input = Some(query.to_owned());
            self.previous_collection_page = Some(page);
            self.previous_selected_label = Some(selected);
        } else {
            // This field carries the page for both collections and search results.
            self.collection_page = Some(page);
            self.selected_label = Some(selected);
        }
    }
}

const STREAM_SELECTION_PAGE_SIZE: usize = crate::sonartube::COLLECTION_PAGE_SIZE;
const STREAM_SELECTION_LOAD_MORE_KEY: &str = "stream_audio.load_more_videos";
const STREAM_SELECTION_PREVIOUS_KEY: &str = "stream_audio.previous_results";
const STREAM_SELECTION_DOWNLOAD_PLAYLIST_KEY: &str = "stream_audio.playlist_download_action";
pub(crate) const YOUTUBE_MPV_STREAM_FORMAT: &str =
    "18/best[height<=360][ext=mp4]/best[height<=480]/best";

fn stream_entry_url(entry: &serde_json::Value) -> Option<String> {
    entry
        .get("webpage_url")
        .and_then(|value| value.as_str())
        .map(|value| value.to_string())
        .or_else(|| {
            entry
                .get("url")
                .and_then(|value| value.as_str())
                .map(|value| {
                    if value.starts_with("http://") || value.starts_with("https://") {
                        value.to_string()
                    } else if value.starts_with('@')
                        || value.starts_with("channel/")
                        || value.starts_with("user/")
                        || value.starts_with("c/")
                        || value.starts_with("playlist")
                    {
                        format!("https://www.youtube.com/{value}")
                    } else {
                        format!("https://www.youtube.com/watch?v={value}")
                    }
                })
        })
}

fn stream_entry_title(entry: &serde_json::Value, language: Language) -> String {
    entry
        .get("title")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(plain_label)
        .unwrap_or_else(|| i18n::tr(language, "app.untitled_base"))
}

fn stream_entry_has_view_count(entry: &serde_json::Value) -> bool {
    match entry.get("view_count") {
        Some(serde_json::Value::Number(_)) => true,
        Some(serde_json::Value::String(value)) => !value.trim().is_empty(),
        _ => false,
    }
}

fn is_usable_youtube_navigation_entry(entry: &serde_json::Value, url: &str) -> bool {
    if is_youtube_collection_url(url) || extract_video_id(url).is_none() {
        return true;
    }
    stream_entry_has_view_count(entry)
}

fn collect_stream_collection_entries(
    entries: &[serde_json::Value],
    language: Language,
    filter_missing_video_views: bool,
) -> Vec<StreamCollectionEntry> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (index, entry) in entries.iter().enumerate() {
        let Some(video_url) = stream_entry_url(entry) else {
            continue;
        };
        if filter_missing_video_views && !is_usable_youtube_navigation_entry(entry, &video_url) {
            crate::log_debug(&format!(
                "YouTube navigation: filtered video without view count: {}",
                stream_entry_title(entry, language)
            ));
            continue;
        }
        let identity = if entry["kind"] != "playlist" && is_explicit_youtube_video_url(&video_url) {
            extract_video_id(&video_url)
                .map(|id| format!("video:{id}"))
                .unwrap_or_else(|| video_url.clone())
        } else {
            video_url.clone()
        };
        if !seen.insert(identity) {
            continue;
        }
        let position = entry
            .get("playlist_index")
            .and_then(|value| value.as_u64())
            .map(|value| value as usize)
            .filter(|value| *value > 0)
            .unwrap_or(index + 1);
        out.push(StreamCollectionEntry {
            label: format_stream_entry_label(entry, language),
            title: stream_entry_title(entry, language),
            url: video_url,
            position,
        });
    }
    let labels = crate::result_labels::accessible_result_labels(
        out.iter().map(|entry| entry.label.clone()).collect(),
    );
    for (entry, display) in out.iter_mut().zip(labels) {
        entry.label = display;
    }
    out
}

fn collect_stream_search_entries(
    entries: &[serde_json::Value],
    language: Language,
    search_type: u8,
) -> Vec<StreamCollectionEntry> {
    let filtered: Vec<serde_json::Value> = entries
        .iter()
        .filter(|entry| {
            if search_type == 0 {
                return true;
            }
            if entry["kind"].is_string() {
                return crate::sonartube::matches_search_type(entry, search_type);
            }
            // yt-dlp uses URLs/ie_key instead of the catalog's `kind` field.
            let Some(url) = stream_entry_url(entry) else {
                return false;
            };
            let channel = is_youtube_channel_url(&url);
            let playlist = !channel
                && (is_youtube_collection_url(&url)
                    || (entry["ie_key"] == "YoutubeTab"
                        && normalize_youtube_playlist_url_from_input(&url).is_some()));
            match search_type {
                1 => !channel && !playlist && extract_video_id(&url).is_some(),
                2 => playlist,
                3 => channel,
                _ => false, // Course/podcast identity requires the catalog metadata.
            }
        })
        .cloned()
        .collect();
    if filtered.len() != entries.len() {
        crate::log_debug(&format!(
            "SonarTube search filter: type={search_type} kept={} discarded={}",
            filtered.len(),
            entries.len() - filtered.len()
        ));
    }
    collect_stream_collection_entries(&filtered, language, true)
}

fn unique_stream_results_page(
    page: usize,
    mut fetch: impl FnMut(usize) -> Result<Vec<serde_json::Value>, String>,
    collect: impl Fn(&[serde_json::Value]) -> Vec<StreamCollectionEntry>,
) -> Result<(Vec<StreamCollectionEntry>, bool), String> {
    let skip = page * STREAM_SELECTION_PAGE_SIZE;
    let needed = skip + STREAM_SELECTION_PAGE_SIZE + 1;
    let mut limit = needed;
    loop {
        let raw = fetch(limit)?;
        let entries = collect(&raw);
        if entries.len() >= needed || raw.len() < limit {
            let has_more = entries.len() > skip + STREAM_SELECTION_PAGE_SIZE;
            return Ok((
                entries
                    .into_iter()
                    .skip(skip)
                    .take(STREAM_SELECTION_PAGE_SIZE)
                    .collect(),
                has_more,
            ));
        }
        // Fill discarded slots before slicing pages, preserving unique-result offsets.
        limit = limit
            .checked_mul(2)
            .ok_or("YouTube result limit exceeded")?;
    }
}

fn probe_youtube_collection_entries(
    ytdlp_path: &Path,
    url: &str,
    language: Language,
    page: usize,
) -> Result<(Vec<StreamCollectionEntry>, bool), String> {
    let locale = serde_json::to_value(language)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_else(|| "en".into());
    let channel = is_youtube_channel_url(url);
    let alternate_tab = channel && !CHANNEL_TABS[channel_tab_index(url)].0.starts_with("videos");
    let target_url = normalize_youtube_collection_url(url).unwrap_or_else(|| url.to_string());
    if let Some(page_data) = crate::sonartube::page(&target_url, true, &locale, page)? {
        crate::log_debug(&format!(
            "SonarTube service navigation: collection=true page={} entries={}",
            page,
            page_data.entries.len()
        ));
        return Ok((
            collect_stream_collection_entries(&page_data.entries, language, false),
            page_data.next.is_some(),
        ));
    }
    crate::log_debug("SonarTube navigation fallback: yt-dlp");
    let extractor_args = youtube_flat_playlist_extractor_args(language);
    crate::log_debug(&format!(
        "yt-dlp collection probe extractor args: {}",
        extractor_args
    ));
    unique_stream_results_page(
        page,
        |limit| {
            let output = ytdlp_command(ytdlp_path)
                .arg("--flat-playlist")
                .arg("--dump-single-json")
                .arg("--playlist-start")
                .arg("1")
                .arg("--playlist-end")
                .arg(limit.to_string())
                .arg("--no-warnings")
                .arg("--skip-download")
                .arg("--extractor-args")
                .arg(&extractor_args)
                .arg("--")
                .arg(&target_url)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .output()
                .map_err(|e| e.to_string())?;
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
                if channel
                    && stderr.contains("This channel does not have a ")
                    && stderr.contains(" tab")
                {
                    return Ok(Vec::new());
                }
                return Err(if stderr.is_empty() {
                    "yt-dlp collection probe failed".to_string()
                } else {
                    stderr
                });
            }

            let json: serde_json::Value =
                serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
            let Some(entries) = json.get("entries").and_then(|value| value.as_array()) else {
                return Ok(Vec::new());
            };
            Ok(entries.clone())
        },
        |entries| collect_stream_collection_entries(entries, language, !alternate_tab),
    )
}

fn probe_youtube_playlist_all_entries(
    ytdlp_path: &Path,
    url: &str,
    language: Language,
) -> Result<(String, Vec<StreamCollectionEntry>), String> {
    let target_url = normalize_youtube_playlist_url_from_input(url)
        .ok_or_else(|| i18n::tr(language, "stream_audio.invalid_url"))?;
    let extractor_args = youtube_flat_playlist_extractor_args(language);
    crate::log_debug(&format!(
        "yt-dlp full playlist probe extractor args: {}",
        extractor_args
    ));
    let output = ytdlp_command(ytdlp_path)
        .arg("--flat-playlist")
        .arg("--dump-single-json")
        .arg("--no-warnings")
        .arg("--skip-download")
        .arg("--extractor-args")
        .arg(extractor_args)
        .arg("--")
        .arg(&target_url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|err| err.to_string())?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            i18n::tr(language, "stream_audio.no_output")
        } else {
            stderr
        });
    }
    let json: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|err| err.to_string())?;
    let playlist_title = json
        .get("title")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(plain_label)
        .unwrap_or_else(|| i18n::tr(language, "stream_audio.playlist_download_default_folder"));
    let entries = json
        .get("entries")
        .and_then(|value| value.as_array())
        .map(|values| collect_stream_collection_entries(values, language, false))
        .unwrap_or_default()
        .into_iter()
        .filter(|entry| {
            !is_youtube_collection_url(&entry.url) && extract_video_id(&entry.url).is_some()
        })
        .collect();
    Ok((playlist_title, entries))
}

// Search pages are cached below in the original order returned by the provider.
// No signed playback URLs are cached: entries contain canonical YouTube links.

#[cfg(test)]
mod youtube_search_stability_tests {
    use super::*;

    #[test]
    fn mix_seed_survives_navigation_but_explicit_video_stays_a_video() {
        let mix = "https://www.youtube.com/playlist?list=RDEMexample&v=xTZUoOblaWo";
        assert!(is_youtube_collection_url(mix));
        assert_eq!(normalize_youtube_collection_url(mix).as_deref(), Some(mix));
        assert!(!is_youtube_collection_url(
            "https://www.youtube.com/watch?v=xTZUoOblaWo&list=RDEMexample"
        ));
    }

    #[test]
    fn channel_tabs_keep_channel_identity_and_replace_the_previous_tab() {
        for channel in ["channel/UCabc", "@example", "user/example", "c/example"] {
            let root = format!("https://www.youtube.com/{channel}");
            for (index, (tab, _)) in CHANNEL_TABS.into_iter().enumerate() {
                assert_eq!(channel_tab_index(&format!("{root}/{tab}")), index);
                assert_eq!(
                    channel_tab_url(&format!("{root}/playlists?view=1"), tab),
                    Some(format!("{root}/{tab}"))
                );
            }
        }
        assert!(channel_tab_url("https://www.youtube.com/playlist?list=PLabc", "shorts").is_none());
    }

    #[test]
    #[ignore = "requires live YouTube access"]
    fn channel_tabs_evren_live() -> Result<(), String> {
        let channel = "https://www.youtube.com/channel/UCWmtNqlWOzlPafA7R-5l__g";
        let ytdlp = PathBuf::from("nonexistent-sonartube-test.exe");
        for url in [
            "https://www.youtube.com/@ZackShutt",
            "https://www.youtube.com/@ZackShutt/videos?sort=p",
            "https://www.youtube.com/@ZackShutt/videos?sort=da",
            "https://www.youtube.com/@RadioVoceLibera",
            "https://www.youtube.com/playlist?list=RDxTZUoOblaWo",
        ] {
            let load =
                |page| probe_youtube_collection_entries(&ytdlp, url, Language::Italian, page);
            let (first, more) = load(0)?;
            assert_eq!(first.len(), STREAM_SELECTION_PAGE_SIZE, "{url}");
            assert!(more, "{url}");
            let (second, _) = load(1)?;
            assert!(!second.is_empty(), "{url}");
            assert!(
                second
                    .iter()
                    .all(|row| !first.iter().any(|old| old.url == row.url))
            );
            assert_eq!(load(0)?.0[0].url, first[0].url);
        }
        for tab in ["shorts", "playlists"] {
            let url = channel_tab_url(channel, tab).ok_or("invalid channel")?;
            let (rows, _) = probe_youtube_collection_entries(&ytdlp, &url, Language::English, 0)?;
            assert!(!rows.is_empty());
            assert!(rows.iter().all(|row| if tab == "shorts" {
                is_explicit_youtube_video_url(&row.url)
            } else {
                is_youtube_collection_url(&row.url)
            }));
        }
        Ok(())
    }

    #[test]
    fn fallback_search_filters_playlists_channels_and_videos_without_kind_metadata() {
        let entries = serde_json::json!([
            {"title":"Episode 1", "url":"https://www.youtube.com/watch?v=abcdefghijk", "ie_key":"Youtube", "view_count":123},
            {"title":"Full series", "url":"https://www.youtube.com/playlist?list=PLseries", "ie_key":"YoutubeTab"},
            {"title":"Channel", "url":"https://www.youtube.com/channel/UCabcd", "ie_key":"YoutubeTab"},
            {"title":"Other series", "webpage_url":"https://www.youtube.com/playlist?list=PLother", "ie_key":"YoutubeTab"},
            {"title":"Episode 2", "url":"https://www.youtube.com/watch?v=123456789ab", "ie_key":"Youtube", "view_count":234}
        ]);
        let entries = entries.as_array().unwrap();
        for (kind, expected) in [
            (
                0,
                vec![
                    "Episode 1",
                    "Full series",
                    "Channel",
                    "Other series",
                    "Episode 2",
                ],
            ),
            (1, vec!["Episode 1", "Episode 2"]),
            (2, vec!["Full series", "Other series"]),
            (3, vec!["Channel"]),
            (4, vec![]),
            (5, vec![]),
        ] {
            let result = collect_stream_search_entries(entries, Language::English, kind);
            assert_eq!(
                result
                    .iter()
                    .map(|row| row.title.as_str())
                    .collect::<Vec<_>>(),
                expected
            );
            if kind == 2 {
                assert!(result.iter().all(
                    |row| row.label.contains("Playlist") && is_youtube_collection_url(&row.url)
                ));
            }
        }
    }

    #[test]
    fn catalog_search_filter_remains_strict_and_direct_videos_ignore_it() {
        let entries = serde_json::json!([
            {"kind":"video", "title":"Episode", "url":"https://www.youtube.com/watch?v=abcdefghijk", "view_count":123},
            {"kind":"playlist", "title":"Series", "url":"https://www.youtube.com/playlist?list=PLseries"},
            {"kind":"playlist", "collection_type":"course", "title":"Course", "url":"https://www.youtube.com/playlist?list=PLcourse"},
            {"kind":"playlist", "collection_type":"podcast", "title":"Podcast", "url":"https://www.youtube.com/playlist?list=PLpodcast"}
        ]);
        let entries = entries.as_array().unwrap();
        for (kind, count) in [(0, 4), (1, 1), (2, 3), (3, 0), (4, 1), (5, 1)] {
            assert_eq!(
                collect_stream_search_entries(entries, Language::English, kind).len(),
                count
            );
        }
        let url = "https://www.youtube.com/watch?v=abcdefghijk";
        for search_type in 0..=5 {
            let resolved = resolve_stream_input_url(
                HWND(0),
                Language::English,
                Path::new("unused.exe"),
                url,
                search_type,
                StreamSelectionResolveOptions {
                    initial_collection_page: None,
                    initial_selected_label: None,
                    initial_progress: None,
                    playlist_download_options: PlaylistDownloadOptions {
                        format: StreamOutputFormat::Auto,
                        quality: StreamQualitySelection::Original,
                    },
                },
            )
            .unwrap()
            .unwrap();
            assert_eq!(resolved.url, url);
        }
    }

    #[test]
    fn stream_playlist_tube_keeps_order_and_excludes_nested_collections() {
        let entries = [
            "watch?v=aaaaaaaaaaa",
            "playlist?list=PLabcdefghijk",
            "watch?v=bbbbbbbbbbb",
        ]
        .into_iter()
        .enumerate()
        .map(|(position, path)| StreamCollectionEntry {
            label: path.into(),
            title: path.into(),
            position,
            url: format!("https://www.youtube.com/{path}"),
        });
        let batch = tube_playlist_batch(
            entries,
            true,
            0,
            String::new(),
            Language::English,
            Path::new("unused.exe").into(),
        );
        assert_eq!(
            batch
                .tracks
                .iter()
                .map(|t| t.title.as_str())
                .collect::<Vec<_>>(),
            ["watch?v=aaaaaaaaaaa", "watch?v=bbbbbbbbbbb"]
        );
        assert!(batch.more.is_some());
    }

    #[test]
    fn youtube_search_keeps_channels_videos_and_playlists_in_provider_order() {
        let items = vec![
            StreamCollectionEntry {
                label: "Channel".into(),
                title: "Channel".into(),
                url: "https://www.youtube.com/channel/UCabcd".into(),
                position: 1,
            },
            StreamCollectionEntry {
                label: "Playlist A".into(),
                title: "Playlist A".into(),
                url: "https://www.youtube.com/playlist?list=PLA".into(),
                position: 2,
            },
            StreamCollectionEntry {
                label: "Video A".into(),
                title: "Video A".into(),
                url: "https://www.youtube.com/watch?v=abcdefghijk".into(),
                position: 3,
            },
            StreamCollectionEntry {
                label: "Playlist B".into(),
                title: "Playlist B".into(),
                url: "https://www.youtube.com/playlist?list=PLB".into(),
                position: 4,
            },
            StreamCollectionEntry {
                label: "Video B".into(),
                title: "Video B".into(),
                url: "https://www.youtube.com/watch?v=123456789ab".into(),
                position: 5,
            },
        ];
        // The ordering is established by the provider, not by the entry type.
        let results = serde_json::json!([
            {"title":"Channel", "kind":"channel", "webpage_url":items[0].url},
            {"title":"Playlist A", "kind":"playlist", "webpage_url":items[1].url},
            {"title":"Video A", "kind":"video", "webpage_url":items[2].url, "view_count":123},
            {"title":"Playlist B", "kind":"playlist", "webpage_url":items[3].url},
            {"title":"Video B", "kind":"video", "webpage_url":items[4].url, "view_count":234}
        ]);
        let collected = collect_stream_collection_entries(
            results.as_array().expect("test results array"),
            Language::English,
            true,
        );
        let names: Vec<&str> = collected.iter().map(|entry| entry.title.as_str()).collect();
        assert_eq!(
            names,
            vec!["Channel", "Playlist A", "Video A", "Playlist B", "Video B"]
        );
        assert_eq!(collected[0].position, 1);
    }
}

fn probe_youtube_search_entries(
    ytdlp_path: &Path,
    query: &str,
    language: Language,
    page: usize,
    search_type: u8,
) -> Result<(Vec<StreamCollectionEntry>, bool), String> {
    type SearchCache = HashMap<String, (std::time::Instant, Vec<StreamCollectionEntry>, bool)>;
    static CACHE: OnceLock<Mutex<SearchCache>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = format!("{language:?}:{page}:{query}:{search_type}");
    {
        let mut guard = cache.lock().unwrap_or_else(|error| error.into_inner());
        guard
            .retain(|_, (created, _, _)| created.elapsed() < std::time::Duration::from_secs(21600));
        if let Some((_, entries, has_more)) = guard.get(&key) {
            crate::log_debug(&format!(
                "YouTube search: restoring cached page={page} entries={}",
                entries.len()
            ));
            return Ok((entries.clone(), *has_more));
        }
    }
    let result =
        probe_youtube_search_entries_uncached(ytdlp_path, query, language, page, search_type)?;
    let mut guard = cache.lock().unwrap_or_else(|error| error.into_inner());
    if guard.len() >= 96 {
        guard.clear();
    }
    guard.insert(key, (std::time::Instant::now(), result.0.clone(), result.1));
    Ok(result)
}

fn probe_youtube_search_entries_uncached(
    ytdlp_path: &Path,
    query: &str,
    language: Language,
    page: usize,
    search_type: u8,
) -> Result<(Vec<StreamCollectionEntry>, bool), String> {
    let locale = serde_json::to_value(language)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_else(|| "en".into());
    if let Some(page_data) = crate::sonartube::search_page(query, &locale, page, search_type)? {
        crate::log_debug(&format!(
            "SonarTube service navigation: collection=false page={} entries={}",
            page,
            page_data.entries.len()
        ));
        let entries = collect_stream_search_entries(&page_data.entries, language, search_type);
        return Ok((entries, page_data.next.is_some()));
    }
    if search_type >= 4 {
        return Ok((Vec::new(), false));
    }
    crate::log_debug("SonarTube navigation fallback: yt-dlp");
    let limit = (page + 1) * STREAM_SELECTION_PAGE_SIZE + 1;
    let encoded_query: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
    let search_url = format!(
        "https://www.youtube.com/results?search_query={encoded_query}&sp={}",
        url::form_urlencoded::byte_serialize(
            crate::sonartube::search_filter(search_type).as_bytes()
        )
        .collect::<String>()
    );
    let extractor_args = youtube_flat_playlist_extractor_args(language);
    crate::log_debug(&format!(
        "yt-dlp search probe extractor args: {}",
        extractor_args
    ));
    let output = ytdlp_command(ytdlp_path)
        .arg("--flat-playlist")
        .arg("--dump-single-json")
        .arg("--playlist-end")
        .arg(limit.to_string())
        .arg("--no-warnings")
        .arg("--skip-download")
        .arg("--extractor-args")
        .arg(extractor_args)
        .arg("--")
        .arg(&search_url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            "yt-dlp search probe failed".to_string()
        } else {
            stderr
        });
    }

    let json: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    let Some(entries) = json.get("entries").and_then(|value| value.as_array()) else {
        return Ok((Vec::new(), false));
    };

    let skip = page * STREAM_SELECTION_PAGE_SIZE;
    let has_more = entries.len() > skip + STREAM_SELECTION_PAGE_SIZE;
    let page_entries: Vec<serde_json::Value> = entries
        .iter()
        .skip(skip)
        .take(STREAM_SELECTION_PAGE_SIZE)
        .cloned()
        .collect();
    let collected = collect_stream_search_entries(&page_entries, language, search_type);
    Ok((collected, has_more))
}

fn youtube_context_menu_label(language: Language, key: &str) -> String {
    i18n::tr(language, key)
        .replace('&', "")
        .split('\t')
        .next()
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn youtube_save_media_formats() -> [StreamOutputFormat; 9] {
    [
        StreamOutputFormat::Auto,
        StreamOutputFormat::Mp4,
        StreamOutputFormat::Webm,
        StreamOutputFormat::Mp3,
        StreamOutputFormat::M4a,
        StreamOutputFormat::Opus,
        StreamOutputFormat::Ogg,
        StreamOutputFormat::Wav,
        StreamOutputFormat::Flac,
    ]
}

fn youtube_context_quality_for_format(
    format: StreamOutputFormat,
    options: PlaylistDownloadOptions,
) -> StreamQualitySelection {
    match (format, options.format, options.quality) {
        (StreamOutputFormat::Mp4, StreamOutputFormat::Mp4, quality) => quality,
        (StreamOutputFormat::Mp3, StreamOutputFormat::Mp3, quality) => quality,
        _ => StreamQualitySelection::Original,
    }
}

fn youtube_selection_save_context(
    parent: HWND,
    ytdlp_path: &Path,
    entry: &StreamCollectionEntry,
    format: StreamOutputFormat,
    quality: StreamQualitySelection,
) -> StreamSaveContext {
    let credentials = stream_auth_site_key(&entry.url)
        .as_deref()
        .and_then(|site| load_saved_stream_site_credentials(parent, site));
    StreamSaveContext {
        url: entry.url.clone(),
        title: Some(entry.title.clone()),
        dialog_data: StreamDialogResult {
            favorite_media_action: None,
            url: entry.url.clone(),
            format,
            quality,
            direct_play: false,
            search_type: 0,
            reopen_collection_page: None,
            reopen_selected_label: None,
            previous_input: None,
            previous_collection_page: None,
            previous_selected_label: None,
        },
        selected_audio_format: None,
        prefer_video: true,
        ytdlp_path: ytdlp_path.to_path_buf(),
        credentials,
    }
}

fn youtube_video_context_actions(
    parent: HWND,
    language: Language,
    ytdlp_path: Arc<PathBuf>,
    entries: Arc<Vec<StreamCollectionEntry>>,
    download_options: PlaylistDownloadOptions,
) -> Vec<crate::app_windows::interpreter_select_window::InterpreterContextAction> {
    use crate::app_windows::interpreter_select_window::InterpreterContextAction;

    let video_enabled = |entries: Arc<Vec<StreamCollectionEntry>>| {
        Arc::new(move |selected: &str| {
            entries
                .iter()
                .find(|entry| entry.label == selected)
                .map(|entry| {
                    crate::dailyemotion::video_id(&entry.url).is_some()
                        || (!is_youtube_collection_url(&entry.url)
                            && extract_video_id(&entry.url).is_some())
                })
                .unwrap_or(false)
        }) as Arc<dyn Fn(&str) -> bool + Send + Sync>
    };

    let save_entries = Arc::clone(&entries);
    let save_entries_for_handler = Arc::clone(&entries);
    let save_ytdlp_path = Arc::clone(&ytdlp_path);
    let save_action = InterpreterContextAction {
        label: youtube_context_menu_label(language, "playback.download_episode"),
        ctrl_c_shortcut: false,
        delete_shortcut: false,
        enabled: video_enabled(save_entries),
        handler: Arc::new(move |selected: String| {
            let Some(entry) = save_entries_for_handler
                .iter()
                .find(|entry| entry.label == selected)
            else {
                return;
            };
            let context = youtube_selection_save_context(
                parent,
                &save_ytdlp_path,
                entry,
                download_options.format,
                download_options.quality,
            );
            let active_url = context.url.clone();
            with_temporary_stream_save_context(context, || {
                download_active_streaming_audio_media(parent, &active_url, language);
            });
            restore_active_media_context_list(parent);
        }),
        children: Vec::new(),
    };

    let transcribe_entries = Arc::clone(&entries);
    let transcribe_entries_for_handler = Arc::clone(&entries);
    let transcribe_ytdlp_path = Arc::clone(&ytdlp_path);
    let transcribe_action = InterpreterContextAction {
        label: youtube_context_menu_label(language, "playback.transcribe_current"),
        ctrl_c_shortcut: false,
        delete_shortcut: false,
        enabled: video_enabled(transcribe_entries),
        handler: Arc::new(move |selected: String| {
            let Some(entry) = transcribe_entries_for_handler
                .iter()
                .find(|entry| entry.label == selected)
            else {
                return;
            };
            let context = youtube_selection_save_context(
                parent,
                &transcribe_ytdlp_path,
                entry,
                StreamOutputFormat::Auto,
                StreamQualitySelection::Original,
            );
            let active_url = context.url.clone();
            let media_title = Some(entry.title.clone());
            let downloaded_path = with_temporary_stream_save_context(context, || {
                download_active_streaming_audio_media_for_transcription(
                    parent,
                    &active_url,
                    language,
                )
            });
            if let Some(path) = downloaded_path {
                mark_context_transcription_started(parent);
                crate::start_whisper_transcription_for_media_context(parent, path, media_title);
            }
        }),
        children: Vec::new(),
    };

    let audio_description_entries = Arc::clone(&entries);
    let audio_description_entries_for_handler = Arc::clone(&entries);
    let audio_description_ytdlp_path = Arc::clone(&ytdlp_path);
    let audio_description_action = InterpreterContextAction {
        label: youtube_context_menu_label(language, "menu.create_audio_description"),
        ctrl_c_shortcut: false,
        delete_shortcut: false,
        enabled: video_enabled(audio_description_entries),
        handler: Arc::new(move |selected: String| {
            let Some(entry) = audio_description_entries_for_handler
                .iter()
                .find(|entry| entry.label == selected)
            else {
                return;
            };
            let context = youtube_selection_save_context(
                parent,
                &audio_description_ytdlp_path,
                entry,
                StreamOutputFormat::Auto,
                StreamQualitySelection::Original,
            );
            let active_url = context.url.clone();
            with_temporary_stream_save_context(context, || {
                if crate::dailyemotion::video_id(&active_url).is_some() {
                    if let Some(context) = active_stream_save_context_for_url(&active_url) {
                        download_stream_context_for_audio_description(
                            parent,
                            context,
                            language,
                            "dailyemotion_audio_description",
                            true,
                        );
                    }
                } else {
                    download_active_youtube_for_audio_description_context(
                        parent,
                        &active_url,
                        language,
                    );
                }
            });
        }),
        children: Vec::new(),
    };

    vec![save_action, transcribe_action, audio_description_action]
}

fn choose_stream_collection_entry_page(
    request: StreamCollectionPageRequest<'_>,
) -> Option<(String, bool)> {
    use crate::app_windows::interpreter_select_window::{self, InterpreterContextAction};
    use std::sync::atomic::{AtomicBool, Ordering};
    let StreamCollectionPageRequest {
        parent,
        language,
        ytdlp_path,
        entries,
        has_previous,
        has_more,
        show_playlist_download_action,
        channel_filter,
        initial_selected_label,
        download_options,
    } = request;
    let mut labels = Vec::with_capacity(
        entries.len()
            + usize::from(has_previous)
            + usize::from(has_more)
            + usize::from(show_playlist_download_action),
    );
    if let Some(label) = channel_filter {
        labels.push(label.to_owned());
    }
    if has_previous {
        labels.push(i18n::tr(language, STREAM_SELECTION_PREVIOUS_KEY));
    }
    if show_playlist_download_action {
        if !has_previous {
            labels.push(i18n::tr(language, "stream_audio.play_all"));
        }
        labels.push(i18n::tr(language, STREAM_SELECTION_DOWNLOAD_PLAYLIST_KEY));
    }
    labels.extend(entries.iter().map(|entry| entry.label.clone()));
    if has_more {
        labels.push(i18n::tr(language, STREAM_SELECTION_LOAD_MORE_KEY));
    }
    let favorite_candidates = Arc::new(entries.to_vec());
    let mut video_actions = youtube_video_context_actions(
        parent,
        language,
        Arc::new(ytdlp_path.to_path_buf()),
        Arc::clone(&favorite_candidates),
        download_options,
    );
    let play_from_here = Arc::new(AtomicBool::new(false));
    if show_playlist_download_action {
        let start = Arc::clone(&play_from_here);
        let candidates = Arc::clone(&favorite_candidates);
        video_actions.insert(
            0,
            InterpreterContextAction {
                label: i18n::tr(language, "stream_audio.play_from_here"),
                ctrl_c_shortcut: false,
                delete_shortcut: false,
                children: Vec::new(),
                enabled: Arc::new(move |selected| {
                    candidates.iter().any(|entry| {
                        entry.label == selected && !is_youtube_collection_url(&entry.url)
                    })
                }),
                handler: Arc::new(move |_| {
                    start.store(
                        interpreter_select_window::accept_active_selection(parent),
                        Ordering::Relaxed,
                    );
                }),
            },
        );
    }
    let add_to_favorites_action =
        crate::app_windows::interpreter_select_window::InterpreterContextAction {
            label: tr_or(
                language,
                "stream_audio.add_to_favorites",
                "Add to favorites",
            ),
            ctrl_c_shortcut: false,
            delete_shortcut: false,
            children: Vec::new(),
            enabled: {
                let favorite_candidates = Arc::clone(&favorite_candidates);
                Arc::new(move |selected: &str| {
                    favorite_candidates
                        .iter()
                        .find(|entry| entry.label == selected)
                        .map(|entry| is_youtube_collection_url(&entry.url))
                        .unwrap_or(false)
                })
            },
            handler: {
                let favorite_candidates = Arc::clone(&favorite_candidates);
                Arc::new(move |selected: String| {
                    if let Some(entry) = favorite_candidates.iter().find(|entry| {
                        entry.label == selected && is_youtube_collection_url(&entry.url)
                    }) {
                        add_stream_favorite(parent, entry.label.clone(), entry.url.clone());
                    }
                })
            },
        };
    let copy_link_action =
        crate::app_windows::interpreter_select_window::InterpreterContextAction {
            label: format!("{} (Ctrl+C)", i18n::tr(language, "stream_audio.copy_link")),
            ctrl_c_shortcut: true,
            delete_shortcut: false,
            children: Vec::new(),
            enabled: {
                let favorite_candidates = Arc::clone(&favorite_candidates);
                Arc::new(move |selected: &str| {
                    favorite_candidates
                        .iter()
                        .any(|entry| entry.label == selected)
                })
            },
            handler: {
                let favorite_candidates = Arc::clone(&favorite_candidates);
                Arc::new(move |selected: String| {
                    if let Some(entry) = favorite_candidates
                        .iter()
                        .find(|entry| entry.label == selected)
                    {
                        crate::app_windows::rai_audiodescrizioni_window::copy_text_to_clipboard(
                            parent, &entry.url,
                        );
                    }
                })
            },
        };
    let view_comments_action =
        crate::app_windows::interpreter_select_window::InterpreterContextAction {
            label: tr_or(language, "stream_audio.view_comments", "View comments"),
            ctrl_c_shortcut: false,
            delete_shortcut: false,
            children: Vec::new(),
            enabled: {
                let favorite_candidates = Arc::clone(&favorite_candidates);
                Arc::new(move |selected: &str| {
                    favorite_candidates
                        .iter()
                        .find(|entry| entry.label == selected)
                        .map(|entry| {
                            !is_youtube_collection_url(&entry.url)
                                && extract_video_id(&entry.url).is_some()
                        })
                        .unwrap_or(false)
                })
            },
            handler: {
                let favorite_candidates = Arc::clone(&favorite_candidates);
                Arc::new(move |selected: String| {
                    if let Some(entry) = favorite_candidates
                        .iter()
                        .find(|entry| entry.label == selected)
                    {
                        show_youtube_comments(parent, language, &entry.url, &entry.label);
                    }
                })
            },
        };
    crate::app_windows::interpreter_select_window::select_interpreter_with_context_actions_without_parent_restore_on_accept(
        parent,
        labels,
        language,
        i18n::tr(language, "stream_audio.prompt_title"),
        initial_selected_label.map(ToOwned::to_owned),
        video_actions
            .into_iter()
            .chain([copy_link_action, view_comments_action, add_to_favorites_action])
            .collect(),
    ).map(|value| (value, play_from_here.load(Ordering::Relaxed)))
}

pub(super) fn show_youtube_comments(parent: HWND, language: Language, url: &str, title: &str) {
    let foreground = crate::get_foreground_window_safe();
    let ui_parent = {
        let mut class_buf = [0u16; 128];
        let class_len = if crate::is_window_handle_valid(foreground) {
            crate::get_class_name_w_safe(foreground, &mut class_buf)
        } else {
            0
        };
        let foreground_is_stream_selector = class_len > 0
            && String::from_utf16_lossy(&class_buf[..class_len as usize])
                == "SonarpadInterpreterSelect";
        if foreground_is_stream_selector {
            foreground
        } else {
            parent
        }
    };
    crate::log_debug(&format!(
        "YT comments choose parent entry_parent={:?} ui_parent={:?} foreground={:?} focus={:?}",
        parent,
        ui_parent,
        foreground,
        crate::get_focus_safe()
    ));
    let restore_video_selection = || {
        crate::log_debug(&format!(
            "YT comments restore selection parent={:?} ui_parent={:?} focus_before={:?}",
            parent,
            ui_parent,
            crate::get_focus_safe()
        ));
        if crate::is_window_handle_valid(ui_parent) {
            crate::bring_window_to_foreground(ui_parent);
            if !crate::app_windows::interpreter_select_window::restore_interpreter_select_focus(
                ui_parent,
            ) {
                restore_stream_dialog_focus(ui_parent);
            }
        } else {
            restore_stream_dialog_focus(parent);
        }
    };
    let Some(video_id) = extract_video_id(url) else {
        show_error(
            ui_parent,
            language,
            &i18n::tr(language, "stream_audio.comments_load_failed"),
        );
        restore_video_selection();
        return;
    };
    let locale = youtube_ui_language_code(language);
    let mut max_parent_comments = Some(YOUTUBE_COMMENTS_INITIAL_PARENT_LIMIT);
    loop {
        let progress = open_progress_dialog(
            ui_parent,
            language,
            "stream_audio.progress_title",
            "stream_audio.comments_loading",
            true,
        );
        let cancelled = Arc::new(AtomicBool::new(false));
        if progress.0 != 0 {
            crate::app_windows::podcast_save_window::set_task_cancel_flag(
                progress,
                Arc::clone(&cancelled),
            );
        }
        let id = video_id.clone();
        let worker_cancelled = Arc::clone(&cancelled);
        let worker = std::thread::spawn(move || {
            crate::direct_catalog::comments::fetch(
                &id,
                locale,
                max_parent_comments,
                &worker_cancelled,
            )
        });
        while !worker.is_finished() {
            if pump_messages_detect_stream_cancel(ui_parent, progress) {
                cancelled.store(true, Ordering::Release);
            }
            if cancelled.load(Ordering::Acquire) {
                close_progress_dialog(progress);
                restore_video_selection();
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        close_progress_dialog(progress);
        let (comments, show_load_all_action) = match worker
            .join()
            .unwrap_or_else(|_| Err("worker panicked".into()))
        {
            Ok(result) => result,
            Err(reason) => {
                crate::log_debug(&format!(
                    "YT comments internal failed video={video_id}: {reason}"
                ));
                show_error(
                    ui_parent,
                    language,
                    &i18n::tr(language, "stream_audio.comments_load_failed"),
                );
                restore_video_selection();
                return;
            }
        };
        crate::log_debug(&format!(
            "YT comments internal video={video_id} count={} more={show_load_all_action}",
            comments.len()
        ));
        if comments.is_empty() {
            show_error(
                ui_parent,
                language,
                &tr_or(
                    language,
                    "stream_audio.no_comments",
                    "No comments are available for this video.",
                ),
            );
            restore_video_selection();
            return;
        }
        let action = open_youtube_comments_window_with_mode(
            ui_parent,
            language,
            title.to_owned(),
            comments,
            YoutubeCommentsDialogMode {
                show_load_all_action,
                ..Default::default()
            },
        );
        if action == YoutubeCommentsDialogAction::LoadAll && max_parent_comments.is_some() {
            max_parent_comments = None;
            continue;
        }
        break;
    }
}

fn register_active_player_return_list(dialog: HWND, parent: HWND) {
    ACTIVE_PLAYER_RETURN_PARENT.store(parent.0, Ordering::SeqCst);
    ACTIVE_PLAYER_RETURN_FLAT_LIST.store(dialog.0, Ordering::SeqCst);
    crate::log_debug(&format!(
        "Registered active player return list dialog={:?} parent={:?}",
        dialog, parent
    ));
}

fn clear_active_player_return_list(dialog: HWND) {
    if ACTIVE_PLAYER_RETURN_FLAT_LIST
        .compare_exchange(dialog.0, 0, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
    {
        ACTIVE_PLAYER_RETURN_PARENT.store(0, Ordering::SeqCst);
        crate::log_debug(&format!(
            "Cleared active player return list dialog={:?}",
            dialog
        ));
    }
}

pub(crate) fn has_active_player_return_list(parent: HWND) -> bool {
    let registered_parent = HWND(ACTIVE_PLAYER_RETURN_PARENT.load(Ordering::SeqCst));
    let dialog = HWND(ACTIVE_PLAYER_RETURN_FLAT_LIST.load(Ordering::SeqCst));
    parent.0 != 0
        && registered_parent == parent
        && dialog.0 != 0
        && crate::is_window_handle_valid(dialog)
}

pub(crate) fn restore_active_player_return_list(parent: HWND) -> bool {
    let registered_parent = HWND(ACTIVE_PLAYER_RETURN_PARENT.load(Ordering::SeqCst));
    let dialog = HWND(ACTIVE_PLAYER_RETURN_FLAT_LIST.load(Ordering::SeqCst));
    if parent.0 == 0
        || registered_parent != parent
        || dialog.0 == 0
        || !crate::is_window_handle_valid(dialog)
    {
        return false;
    }

    let foreground = unsafe { GetForegroundWindow() };
    let dialog_enabled = unsafe { IsWindowEnabled(dialog).as_bool() };
    if !dialog_enabled || (foreground.0 != 0 && foreground != dialog && foreground != parent) {
        // Keep reporting the return list as handled so delayed editor-focus
        // requests remain suppressed, but never steal focus from an owned
        // confirmation box or from another application.
        crate::log_debug(&format!(
            "Active player return list restore deferred dialog={:?} parent={:?} foreground={:?} dialog_enabled={}",
            dialog, parent, foreground, dialog_enabled
        ));
        return true;
    }

    crate::log_debug(&format!(
        "Restoring active player return list dialog={:?} parent={:?}",
        dialog, parent
    ));
    unsafe {
        EnableWindow(parent, true);
        ShowWindow(dialog, SW_SHOW);
    }
    crate::set_foreground_window_safe(dialog);
    focus_youtube_flat_list(dialog);
    crate::log_if_err!(crate::post_message_w_safe(
        dialog,
        WM_YT_REFOCUS_FLAT_LIST,
        WPARAM(0),
        LPARAM(0),
    ));
    schedule_youtube_flat_list_refocus(dialog);
    true
}

fn route_active_player_keyboard_from_flat_list(parent: HWND, message: &MSG) -> bool {
    if message.message != WM_KEYDOWN || parent.0 == 0 || !crate::is_mpv_playback_active(parent) {
        return false;
    }
    let skip_seconds =
        crate::with_state(parent, |state| state.settings.audiobook_skip_seconds).unwrap_or(30);
    let command = handle_player_keyboard(message, skip_seconds);
    if matches!(command, PlayerCommand::None) {
        return false;
    }
    if matches!(command, PlayerCommand::BlockNavigation) {
        return true;
    }
    crate::log_debug(&format!(
        "Flat list routes active-player key={} command={:?}",
        message.wParam.0, command
    ));
    crate::handle_player_command(parent, command);
    true
}

pub(crate) fn select_multiline_items_with_search(
    parent: HWND,
    language: Language,
    title: String,
    items: Vec<MultilineSelectionItem>,
    initial_selected_id: Option<String>,
    search_options: MultilineSearchOptions,
) -> MultilineSelectionResult {
    select_multiline_items_with_search_impl(
        parent,
        language,
        title,
        items,
        initial_selected_id,
        search_options,
        false,
    )
}

pub(crate) fn select_multiline_items_with_search_without_parent_restore_on_action(
    parent: HWND,
    language: Language,
    title: String,
    items: Vec<MultilineSelectionItem>,
    initial_selected_id: Option<String>,
    search_options: MultilineSearchOptions,
) -> MultilineSelectionResult {
    select_multiline_items_with_search_impl(
        parent,
        language,
        title,
        items,
        initial_selected_id,
        search_options,
        true,
    )
}

fn select_multiline_items_with_search_impl(
    parent: HWND,
    language: Language,
    title: String,
    items: Vec<MultilineSelectionItem>,
    initial_selected_id: Option<String>,
    search_options: MultilineSearchOptions,
    suppress_parent_restore_on_action: bool,
) -> MultilineSelectionResult {
    let comments = multiline_items_to_comments(items);
    let selection_result = Arc::new(Mutex::new(None));
    let search_result = Arc::new(Mutex::new(None));
    let secondary_action_result = Arc::new(Mutex::new(false));
    open_youtube_comments_window_with_mode(
        parent,
        language,
        title,
        comments,
        YoutubeCommentsDialogMode {
            show_load_all_action: false,
            flat_selection: Some(YoutubeFlatSelectionInit {
                initial_selected_id,
                result: Arc::clone(&selection_result),
            }),
            flat_search: if search_options.show_search_edit
                || !search_options.search_button_label.trim().is_empty()
            {
                Some(YoutubeFlatSearchInit {
                    initial_query: search_options.initial_query,
                    button_label: search_options.search_button_label,
                    result: Arc::clone(&search_result),
                    show_edit: search_options.show_search_edit,
                })
            } else {
                None
            },
            flat_secondary_action: search_options.secondary_action_label.map(|label| {
                YoutubeFlatSecondaryActionInit {
                    button_label: label,
                    result: Arc::clone(&secondary_action_result),
                }
            }),
            flat_close_button_label: None,
            flat_refresh: search_options.refresh,
            flat_context_actions: search_options.context_actions,
            right_arrow_accepts_selection: search_options.right_arrow_accepts_selection,
            left_arrow_closes: search_options.left_arrow_closes,
            escape_stops_active_player: search_options.escape_stops_active_player,
            suppress_parent_restore_on_action,
        },
    );
    if let Some(value) = selection_result
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
    {
        MultilineSelectionResult::Selected(value)
    } else if let Some(value) = search_result
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
    {
        MultilineSelectionResult::Search(value)
    } else if *secondary_action_result
        .lock()
        .unwrap_or_else(|e| e.into_inner())
    {
        MultilineSelectionResult::SecondaryAction
    } else {
        MultilineSelectionResult::Cancelled
    }
}

fn multiline_items_to_comments(items: Vec<MultilineSelectionItem>) -> Vec<YoutubeComment> {
    items
        .into_iter()
        .map(|item| {
            let title = normalize_comment_text(&item.title);
            let description = item
                .description
                .as_deref()
                .map(normalize_comment_text)
                .unwrap_or_default();
            YoutubeComment {
                id: item.id,
                parent: "root".to_string(),
                author: if title.is_empty() {
                    "Elemento".to_string()
                } else {
                    title
                },
                text: description,
                time_text: String::new(),
            }
        })
        .collect()
}

fn open_youtube_comments_window_with_mode(
    parent: HWND,
    language: Language,
    title: String,
    comments: Vec<YoutubeComment>,
    mode: YoutubeCommentsDialogMode,
) -> YoutubeCommentsDialogAction {
    let hinstance = HINSTANCE(crate::get_module_handle_raw_default());
    let class_name = to_wide(YOUTUBE_COMMENTS_DIALOG_CLASS_NAME);
    let view_class_name = to_wide(YOUTUBE_COMMENTS_VIEW_CLASS_NAME);
    let wc = windows::Win32::UI::WindowsAndMessaging::WNDCLASSW {
        hCursor: windows::Win32::UI::WindowsAndMessaging::HCURSOR(unsafe {
            LoadCursorW(None, IDC_ARROW).unwrap_or_default().0
        }),
        hInstance: hinstance,
        lpszClassName: PCWSTR(class_name.as_ptr()),
        lpfnWndProc: Some(youtube_comments_dialog_wndproc),
        hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as isize),
        ..Default::default()
    };
    crate::register_class_w_safe(&wc);
    let view_wc = windows::Win32::UI::WindowsAndMessaging::WNDCLASSW {
        hCursor: windows::Win32::UI::WindowsAndMessaging::HCURSOR(unsafe {
            LoadCursorW(None, IDC_ARROW).unwrap_or_default().0
        }),
        hInstance: hinstance,
        lpszClassName: PCWSTR(view_class_name.as_ptr()),
        lpfnWndProc: Some(youtube_comments_view_wndproc),
        hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as isize),
        ..Default::default()
    };
    crate::register_class_w_safe(&view_wc);

    let action_result = Arc::new(Mutex::new(YoutubeCommentsDialogAction::None));
    let is_flat_selection = mode.flat_selection.is_some();
    let suppress_parent_restore_on_action = mode.suppress_parent_restore_on_action;
    let flat_selection_result_for_restore = mode
        .flat_selection
        .as_ref()
        .map(|selection| Arc::clone(&selection.result));
    let flat_search_result_for_restore = mode
        .flat_search
        .as_ref()
        .map(|search| Arc::clone(&search.result));
    let flat_secondary_result_for_restore = mode
        .flat_secondary_action
        .as_ref()
        .map(|secondary| Arc::clone(&secondary.result));
    let keep_parent_enabled_for_player = is_flat_selection
        && mode.escape_stops_active_player
        && crate::is_mpv_playback_active(parent);
    let init = Box::new(YoutubeCommentsDialogInit {
        parent,
        language,
        title: plain_label(&title),
        comments,
        show_load_all_action: mode.show_load_all_action,
        action_result: Arc::clone(&action_result),
        flat_selection: mode.flat_selection,
        flat_search: mode.flat_search,
        flat_secondary_action: mode.flat_secondary_action,
        flat_close_button_label: mode.flat_close_button_label,
        flat_refresh: mode.flat_refresh,
        flat_context_actions: mode.flat_context_actions,
        right_arrow_accepts_selection: mode.right_arrow_accepts_selection,
        left_arrow_closes: mode.left_arrow_closes,
        escape_stops_active_player: mode.escape_stops_active_player,
    });
    let window_title = if init.flat_selection.is_some() {
        init.title.clone()
    } else {
        tr_or(
            language,
            "stream_audio.comments_window_title",
            "Video comments",
        )
    };
    let title = to_wide(&window_title);
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_CONTROLPARENT | WS_EX_DLGMODALFRAME,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            820,
            560,
            parent,
            HMENU(0),
            hinstance,
            Some(Box::into_raw(init) as *const _),
        )
    };
    if hwnd.0 == 0 {
        return YoutubeCommentsDialogAction::None;
    }

    if is_flat_selection {
        register_active_multiline_select(hwnd, parent);
    }

    if keep_parent_enabled_for_player {
        register_active_player_return_list(hwnd, parent);
        unsafe {
            EnableWindow(parent, true);
            ShowWindow(hwnd, SW_HIDE);
        }
        crate::bring_window_to_foreground(parent);
        crate::set_focus_safe(parent);
        crate::log_debug(&format!(
            "Flat list hidden behind active player dialog={:?} parent={:?}",
            hwnd, parent
        ));
    } else {
        unsafe {
            EnableWindow(parent, false);
            SetForegroundWindow(hwnd);
        }
        pin_stream_modal_window(hwnd);
    }

    let mut msg = MSG::default();
    loop {
        if !crate::is_window_handle_valid(hwnd) {
            break;
        }
        let res = crate::get_message_w_safe(&mut msg, HWND(0), 0, 0);
        if res.0 == 0 || res.0 == -1 {
            break;
        }
        unsafe {
            // This flat TV/recordings selector owns a nested thread-wide message loop.
            // When a completed TV recording automatically opens the detached
            // audio-description window, messages for that window would otherwise be
            // seen here first: IsDialogMessageW could steal TAB and the player router
            // could steal Space/arrows.  Give every message that belongs to the
            // audio-description window (or one of its controls) exclusively to that
            // window before doing any flat-list/player handling.
            let audio_description_window =
                crate::app_windows::audio_description_window::visible_window(parent);
            if audio_description_window.0 != 0
                && (msg.hwnd == audio_description_window
                    || IsChild(audio_description_window, msg.hwnd).as_bool())
            {
                if crate::app_windows::audio_description_window::handle_navigation(
                    audio_description_window,
                    &msg,
                ) {
                    continue;
                }
                if crate::accessibility::handle_accessibility(audio_description_window, &msg) {
                    continue;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
                continue;
            }

            if msg.message == WM_KEYDOWN {
                if keep_parent_enabled_for_player
                    && crate::is_mpv_playback_active(parent)
                    && msg.wParam.0 as u32 != VK_ESCAPE.0 as u32
                {
                    // This is a nested message loop, so merely dispatching the key to
                    // the main window would bypass the normal player-key routing in
                    // Sonarpad's outer loop. Route Space, arrows, M, +/- and the other
                    // player commands explicitly, exactly as the Radio window does.
                    if route_active_player_keyboard_from_flat_list(parent, &msg) {
                        continue;
                    }
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                    continue;
                }
                let focus = GetFocus();
                crate::log_debug(&format!(
                    "YT comments loop WM_KEYDOWN key={} focus={:?} hwnd={:?} msg_hwnd={:?}",
                    msg.wParam.0, focus, hwnd, msg.hwnd
                ));
                let search_enter_handled = with_youtube_comments_state(hwnd, |state| {
                    focus == state.search_edit && msg.wParam.0 as u32 == VK_RETURN.0 as u32
                })
                .unwrap_or(false);
                if search_enter_handled && trigger_youtube_comments_search(hwnd) {
                    continue;
                }
                let ctrl_c_handled = with_youtube_comments_state(hwnd, |state| {
                    msg.wParam.0 as u32 == 'C' as u32
                        && (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0
                        && focus != state.search_edit
                        && trigger_youtube_comments_context_action(hwnd)
                })
                .unwrap_or(false);
                if ctrl_c_handled {
                    continue;
                }
                let delete_requested = with_youtube_comments_state(hwnd, |state| {
                    msg.wParam.0 as u32 == VK_DELETE.0 as u32
                        && state.flat_list_mode
                        && (focus == state.accessibility_proxy || focus == state.view)
                })
                .unwrap_or(false);
                if delete_requested && trigger_youtube_comments_delete_shortcut(hwnd) {
                    continue;
                }
                let tab_to_list_handled = with_youtube_comments_state(hwnd, |state| {
                    if msg.wParam.0 as u32 != VK_TAB.0 as u32
                        || focus != state.close_button
                        || !state.flat_list_mode
                    {
                        return false;
                    }
                    crate::log_debug(&format!(
                        "YT comments loop rerouting TAB from close button to proxy selected_row={}",
                        state.selected_row
                    ));
                    sync_youtube_comments_accessibility_proxy_selection(state, true);
                    announce_selected_youtube_comment(state);
                    true
                })
                .unwrap_or(false);
                if tab_to_list_handled {
                    continue;
                }
                let back_to_previous_handled = with_youtube_comments_state(hwnd, |state| {
                    msg.wParam.0 as u32 == VK_BACK.0 as u32
                        && state.flat_list_mode
                        && focus != state.search_edit
                        && focus != state.search_button
                        && focus != state.close_button
                })
                .unwrap_or(false);
                if back_to_previous_handled {
                    crate::log_debug("YT comments loop handling BACKSPACE as close");
                    crate::send_message_w_safe(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                    continue;
                }
                let left_arrow_close_handled = with_youtube_comments_state(hwnd, |state| {
                    msg.wParam.0 as u32 == VK_LEFT.0 as u32
                        && state.flat_list_mode
                        && state.left_arrow_closes
                        && focus != state.search_edit
                        && focus != state.search_button
                        && focus != state.close_button
                })
                .unwrap_or(false);
                if left_arrow_close_handled {
                    crate::log_debug("YT comments loop handling LEFT as close");
                    crate::send_message_w_safe(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                    continue;
                }
                if msg.wParam.0 as u32 == VK_ESCAPE.0 as u32 {
                    if stop_active_player_and_refocus_flat_list(hwnd, parent) {
                        crate::log_debug(
                            "YT comments loop handling ESC as player stop and list refocus",
                        );
                        continue;
                    }
                    crate::log_debug("YT comments loop handling ESC as close");
                    crate::send_message_w_safe(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                    continue;
                }
                let (should_capture, handled) = with_youtube_comments_state(hwnd, |state| {
                    let search_edit_has_focus = focus == state.search_edit;
                    let search_controls_have_focus =
                        focus == state.search_edit || focus == state.search_button;
                    let keep_edit_navigation = search_edit_has_focus
                        && matches!(
                            msg.wParam.0 as u32,
                            k if k == VK_HOME.0 as u32
                                || k == VK_END.0 as u32
                                || k == VK_LEFT.0 as u32
                                || k == VK_RIGHT.0 as u32
                        );
                    let keep_search_controls_navigation = search_controls_have_focus
                        && matches!(
                            msg.wParam.0 as u32,
                            k if k == VK_UP.0 as u32 || k == VK_DOWN.0 as u32
                        );
                    let should_capture = focus != state.close_button
                        && !keep_edit_navigation
                        && !keep_search_controls_navigation
                        && is_youtube_comments_dialog_navigation_key(state, msg.wParam.0 as u32);
                    crate::log_debug(&format!(
                        "YT comments loop state before route view={:?} proxy={:?} close={:?} rows={} selected_row={} scroll_offset={} content_height={} should_capture={} keep_edit_navigation={} keep_search_controls_navigation={}",
                        state.view,
                        state.accessibility_proxy,
                        state.close_button,
                        state.rows.len(),
                        state.selected_row,
                        state.scroll_offset,
                        state.content_height,
                        should_capture,
                        keep_edit_navigation,
                        keep_search_controls_navigation
                    ));
                    if should_capture
                        && state.flat_list_mode
                        && msg.wParam.0 as u32 == VK_RETURN.0 as u32
                    {
                        let focus = GetFocus();
                        if focus == state.search_edit || focus == state.search_button {
                            return (false, false);
                        }
                        return (true, false);
                    }
                    let handled = should_capture
                        && crate::is_window_handle_valid(state.view)
                        && handle_youtube_comments_keydown_for_state(
                            state,
                            msg.wParam.0 as u32,
                            true,
                        );
                    (should_capture, handled)
                })
                .unwrap_or((false, false));
                crate::log_debug(&format!(
                    "YT comments loop WM_KEYDOWN should_capture={} handled={} key={}",
                    should_capture, handled, msg.wParam.0
                ));
                if should_capture
                    && msg.wParam.0 as u32 == VK_RETURN.0 as u32
                    && accept_youtube_comments_flat_selection(hwnd)
                {
                    continue;
                }
                let right_arrow_accept_handled = with_youtube_comments_state(hwnd, |state| {
                    let focus_is_flat_list =
                        focus == state.view || focus == state.accessibility_proxy;
                    should_capture
                        && msg.wParam.0 as u32 == VK_RIGHT.0 as u32
                        && state.flat_list_mode
                        && state.right_arrow_accepts_selection
                        && focus_is_flat_list
                })
                .unwrap_or(false);
                if right_arrow_accept_handled && accept_youtube_comments_flat_selection(hwnd) {
                    continue;
                }
                if should_capture {
                    continue;
                }
            }
            if crate::handle_focused_edit_shortcut(&msg) {
                continue;
            }
            if IsDialogMessageW(hwnd, &msg).as_bool() {
                crate::log_debug(&format!(
                    "YT comments IsDialogMessageW handled msg={} wparam={} hwnd={:?}",
                    msg.message, msg.wParam.0, msg.hwnd
                ));
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    clear_active_player_return_list(hwnd);
    unsafe {
        EnableWindow(parent, true);
    }
    let flat_action_accepted = flat_selection_result_for_restore
        .as_ref()
        .is_some_and(|result| {
            result
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .is_some()
        })
        || flat_search_result_for_restore
            .as_ref()
            .is_some_and(|result| {
                result
                    .lock()
                    .unwrap_or_else(|error| error.into_inner())
                    .is_some()
            })
        || flat_secondary_result_for_restore
            .as_ref()
            .is_some_and(|result| *result.lock().unwrap_or_else(|error| error.into_inner()));
    let suppress_parent_restore =
        is_flat_selection && suppress_parent_restore_on_action && flat_action_accepted;
    if crate::is_window_handle_valid(parent) && !suppress_parent_restore {
        crate::log_debug(&format!(
            "YT comments closing restore start parent={:?} focus_before_fg_restore={:?}",
            parent,
            crate::get_focus_safe()
        ));
        crate::set_foreground_window_safe(parent);
    }
    if is_flat_selection {
        if suppress_parent_restore {
            crate::log_debug(&format!(
                "generic flat selection closed after action: parent restore suppressed parent={:?}",
                parent
            ));
        } else {
            crate::log_debug(&format!(
                "generic flat selection closed: restoring parent without stream-state access parent={:?}",
                parent
            ));
            if crate::is_window_handle_valid(parent) {
                crate::set_foreground_window_safe(parent);
                crate::set_focus_safe(parent);
            }
        }
    } else {
        restore_stream_dialog_focus(parent);
    }
    *action_result.lock().unwrap_or_else(|e| e.into_inner())
}

unsafe extern "system" fn youtube_comments_dialog_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        crate::panic_guard::guard(
            "youtube_comments_dialog_wndproc",
            || DefWindowProcW(hwnd, msg, wparam, lparam),
            || youtube_comments_dialog_wndproc_inner(hwnd, msg, wparam, lparam),
        )
    }
}

fn youtube_comments_dialog_wndproc_inner(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let create_struct = lparam.0 as *const CREATESTRUCTW;
            let init_ptr =
                unsafe { (*create_struct).lpCreateParams as *mut YoutubeCommentsDialogInit };
            if init_ptr.is_null() {
                return LRESULT(0);
            }
            let init = crate::box_from_raw_safe(init_ptr);
            // This dialog is also reused as a generic flat-list selector by Weather,
            // Cinema and other tools. Never cast the parent GWLP_USERDATA to the
            // main application state: a tool window owns a different state type.
            let hfont = HFONT(crate::get_stock_object_safe(DEFAULT_GUI_FONT).0);
            let view_class_name = to_wide(YOUTUBE_COMMENTS_VIEW_CLASS_NAME);

            let title_label = unsafe {
                CreateWindowExW(
                    Default::default(),
                    WC_STATIC,
                    PCWSTR(to_wide(&init.title).as_ptr()),
                    WS_CHILD | WS_VISIBLE,
                    10,
                    10,
                    780,
                    22,
                    hwnd,
                    HMENU(0),
                    HINSTANCE(0),
                    None,
                )
            };
            let view = unsafe {
                CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    PCWSTR(view_class_name.as_ptr()),
                    PCWSTR::null(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL,
                    10,
                    40,
                    780,
                    450,
                    hwnd,
                    HMENU(YOUTUBE_COMMENTS_ID_VIEW as isize),
                    HINSTANCE(0),
                    None,
                )
            };
            let accessibility_proxy = unsafe {
                CreateWindowExW(
                    Default::default(),
                    WC_LISTBOXW,
                    PCWSTR::null(),
                    WS_CHILD | WS_VISIBLE | WINDOW_STYLE((LBS_NOTIFY | LBS_HASSTRINGS) as u32),
                    0,
                    0,
                    1,
                    1,
                    hwnd,
                    HMENU(YOUTUBE_COMMENTS_ID_ACCESSIBILITY_PROXY as isize),
                    HINSTANCE(0),
                    None,
                )
            };
            let (search_label, search_edit, search_button, secondary_button) =
                if let Some(search) = init.flat_search.as_ref() {
                    let search_label = if search.show_edit {
                        let search_label_text = i18n::tr(init.language, "find_in_files.term_label");
                        unsafe {
                            CreateWindowExW(
                                Default::default(),
                                WC_STATIC,
                                PCWSTR(to_wide(&search_label_text).as_ptr()),
                                WS_CHILD | WS_VISIBLE,
                                10,
                                40,
                                300,
                                18,
                                hwnd,
                                HMENU(YOUTUBE_COMMENTS_ID_SEARCH_LABEL as isize),
                                HINSTANCE(0),
                                None,
                            )
                        }
                    } else {
                        HWND(0)
                    };
                    let search_edit = if search.show_edit {
                        unsafe {
                            CreateWindowExW(
                                WS_EX_CLIENTEDGE,
                                w!("EDIT"),
                                PCWSTR(to_wide(&search.initial_query).as_ptr()),
                                WS_CHILD
                                    | WS_VISIBLE
                                    | WS_TABSTOP
                                    | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                                10,
                                40,
                                680,
                                26,
                                hwnd,
                                HMENU(YOUTUBE_COMMENTS_ID_SEARCH_EDIT as isize),
                                HINSTANCE(0),
                                None,
                            )
                        }
                    } else {
                        HWND(0)
                    };
                    let search_button = unsafe {
                        CreateWindowExW(
                            Default::default(),
                            WC_BUTTON,
                            PCWSTR(to_wide(&search.button_label).as_ptr()),
                            WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                            700,
                            40,
                            90,
                            26,
                            hwnd,
                            HMENU(YOUTUBE_COMMENTS_ID_SEARCH_BUTTON as isize),
                            HINSTANCE(0),
                            None,
                        )
                    };
                    let secondary_button =
                        if let Some(secondary) = init.flat_secondary_action.as_ref() {
                            unsafe {
                                CreateWindowExW(
                                    Default::default(),
                                    WC_BUTTON,
                                    PCWSTR(to_wide(&secondary.button_label).as_ptr()),
                                    WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                                    600,
                                    40,
                                    90,
                                    26,
                                    hwnd,
                                    HMENU(YOUTUBE_COMMENTS_ID_SECONDARY_BUTTON as isize),
                                    HINSTANCE(0),
                                    None,
                                )
                            }
                        } else {
                            HWND(0)
                        };
                    if search.show_edit {
                        let search_text = to_wide(&search.initial_query);
                        crate::log_if_err!(crate::set_window_text_w_safe(
                            search_edit,
                            PCWSTR(search_text.as_ptr())
                        ));
                    }
                    (search_label, search_edit, search_button, secondary_button)
                } else if let Some(secondary) = init.flat_secondary_action.as_ref() {
                    let secondary_button = unsafe {
                        CreateWindowExW(
                            Default::default(),
                            WC_BUTTON,
                            PCWSTR(to_wide(&secondary.button_label).as_ptr()),
                            WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                            600,
                            40,
                            90,
                            26,
                            hwnd,
                            HMENU(YOUTUBE_COMMENTS_ID_SECONDARY_BUTTON as isize),
                            HINSTANCE(0),
                            None,
                        )
                    };
                    (HWND(0), HWND(0), HWND(0), secondary_button)
                } else {
                    (HWND(0), HWND(0), HWND(0), HWND(0))
                };
            let close_button = unsafe {
                CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(
                        to_wide(
                            init.flat_close_button_label
                                .as_deref()
                                .unwrap_or(&i18n::tr(init.language, "youtube.ok")),
                        )
                        .as_ptr(),
                    ),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_DEFPUSHBUTTON as u32),
                    700,
                    500,
                    90,
                    28,
                    hwnd,
                    HMENU(YOUTUBE_COMMENTS_ID_CLOSE as isize),
                    HINSTANCE(0),
                    None,
                )
            };

            if hfont.0 != 0 {
                unsafe {
                    for control in [
                        title_label,
                        search_label,
                        view,
                        accessibility_proxy,
                        close_button,
                        search_edit,
                        search_button,
                        secondary_button,
                    ] {
                        if control.0 == 0 {
                            continue;
                        }
                        SendMessageW(control, WM_SETFONT, WPARAM(hfont.0 as usize), LPARAM(1));
                    }
                }
            }

            let (root_indices, children_by_parent) = build_youtube_comment_threads(&init.comments);
            let expanded_comment_ids = HashSet::new();
            let flat_selection = init.flat_selection;
            crate::log_debug(&format!(
                "YT comments WM_CREATE title='{}' comments={} roots={} parents_with_children={}",
                init.title,
                init.comments.len(),
                root_indices.len(),
                children_by_parent.len()
            ));
            let mut state = Box::new(YoutubeCommentsDialogState {
                parent: init.parent,
                language: init.language,
                title_label,
                search_label,
                view,
                accessibility_proxy,
                close_button,
                search_edit,
                search_button,
                secondary_button,
                font: hfont,
                comments: init.comments,
                root_indices,
                children_by_parent,
                expanded_comment_ids,
                show_load_all_action: init.show_load_all_action,
                action_result: Arc::clone(&init.action_result),
                rows: Vec::new(),
                selected_row: 0,
                scroll_offset: 0,
                content_height: 0,
                flat_list_mode: flat_selection.is_some(),
                flat_selection_result: flat_selection
                    .as_ref()
                    .map(|selection| Arc::clone(&selection.result)),
                flat_search_result: init
                    .flat_search
                    .as_ref()
                    .map(|search| Arc::clone(&search.result)),
                flat_secondary_action_result: init
                    .flat_secondary_action
                    .as_ref()
                    .map(|secondary| Arc::clone(&secondary.result)),
                flat_refresh: init.flat_refresh,
                flat_context_actions: init.flat_context_actions,
                right_arrow_accepts_selection: init.right_arrow_accepts_selection,
                left_arrow_closes: init.left_arrow_closes,
                escape_stops_active_player: init.escape_stops_active_player,
            });
            if let Some(selection) = flat_selection.as_ref()
                && let Some(index) = state.comments.iter().position(|comment| {
                    Some(comment.id.as_str()) == selection.initial_selected_id.as_deref()
                })
            {
                state.selected_row = index;
            }
            let refresh_interval_ms = state
                .flat_refresh
                .as_ref()
                .map(|refresh| refresh.interval_ms.max(250));
            crate::set_window_long_ptr_w_safe(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
            if let Some(interval_ms) = refresh_interval_ms
                && unsafe { SetTimer(hwnd, YOUTUBE_COMMENTS_REFRESH_TIMER_ID, interval_ms, None) }
                    == 0
            {
                crate::log_debug("Unable to start flat-list refresh timer");
            }
            relayout_youtube_comments_dialog(hwnd);
            unsafe {
                SetFocus(accessibility_proxy);
            }
            crate::log_debug(&format!(
                "YT comments WM_CREATE completed hwnd={:?} view={:?} proxy={:?} close_button={:?}",
                hwnd, view, accessibility_proxy, close_button
            ));
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == YOUTUBE_COMMENTS_REFRESH_TIMER_ID => {
            refresh_youtube_flat_items(hwnd);
            LRESULT(0)
        }
        WM_SIZE => {
            crate::log_debug(&format!(
                "YT comments WM_SIZE hwnd={:?} width={} height={}",
                hwnd,
                (lparam.0 as u32 & 0xffff) as i16 as i32,
                ((lparam.0 as u32 >> 16) & 0xffff) as i16 as i32
            ));
            relayout_youtube_comments_dialog(hwnd);
            LRESULT(0)
        }
        WM_YT_REFOCUS_FLAT_LIST => {
            let foreground = unsafe { GetForegroundWindow() };
            let parent = with_youtube_comments_state(hwnd, |state| state.parent).unwrap_or(HWND(0));
            let dialog_enabled = unsafe { IsWindowEnabled(hwnd).as_bool() };
            if dialog_enabled && (foreground.0 == 0 || foreground == hwnd || foreground == parent) {
                focus_youtube_flat_list(hwnd);
            } else {
                crate::log_debug(&format!(
                    "YT comments refocus skipped hwnd={:?} parent={:?} foreground={:?} dialog_enabled={}",
                    hwnd, parent, foreground, dialog_enabled
                ));
            }
            LRESULT(0)
        }
        WM_SETFOCUS => {
            with_youtube_comments_state(hwnd, |state| {
                let target = if crate::is_window_handle_valid(state.accessibility_proxy) {
                    state.accessibility_proxy
                } else if crate::is_window_handle_valid(state.search_edit) {
                    state.search_edit
                } else if crate::is_window_handle_valid(state.view) {
                    state.view
                } else {
                    HWND(0)
                };
                if target.0 != 0 {
                    unsafe {
                        SetFocus(target);
                    }
                }
            });
            LRESULT(0)
        }
        WM_KEYDOWN => {
            crate::log_debug(&format!(
                "YT comments dialog WM_KEYDOWN key={} focus={:?}",
                wparam.0,
                unsafe { GetFocus() }
            ));
            if wparam.0 as u32 == VK_ESCAPE.0 as u32 {
                let parent =
                    with_youtube_comments_state(hwnd, |state| state.parent).unwrap_or(HWND(0));
                if stop_active_player_and_refocus_flat_list(hwnd, parent) {
                    crate::log_debug(
                        "YT comments dialog handling ESC as player stop and list refocus",
                    );
                    return LRESULT(0);
                }
                crate::log_debug("YT comments dialog handling ESC as close");
                crate::send_message_w_safe(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                return LRESULT(0);
            }
            let handled = with_youtube_comments_state(hwnd, |state| {
                let focus = unsafe { GetFocus() };
                let keep_search_controls_navigation =
                    (focus == state.search_edit || focus == state.search_button)
                        && matches!(
                            wparam.0 as u32,
                            k if k == VK_UP.0 as u32 || k == VK_DOWN.0 as u32
                        );
                if focus == state.close_button
                    || focus == state.secondary_button
                    || keep_search_controls_navigation
                    || !is_youtube_comments_dialog_navigation_key(state, wparam.0 as u32)
                {
                    crate::log_debug(&format!(
                        "YT comments dialog WM_KEYDOWN ignored key={} focus={:?} close_button={:?} keep_search_controls_navigation={}",
                        wparam.0, focus, state.close_button, keep_search_controls_navigation
                    ));
                    return false;
                }
                if state.flat_list_mode && wparam.0 as u32 == VK_RETURN.0 as u32 {
                    if focus == state.search_edit || focus == state.search_button {
                        return false;
                    }
                    return accept_youtube_comments_flat_selection(hwnd);
                }
                if state.flat_list_mode
                    && state.right_arrow_accepts_selection
                    && wparam.0 as u32 == VK_RIGHT.0 as u32
                {
                    let focus_is_flat_list =
                        focus == state.view || focus == state.accessibility_proxy;
                    if !focus_is_flat_list {
                        return false;
                    }
                    return accept_youtube_comments_flat_selection(hwnd);
                }
                handle_youtube_comments_keydown_for_state(state, wparam.0 as u32, true)
            })
            .unwrap_or(false);
            crate::log_debug(&format!(
                "YT comments dialog WM_KEYDOWN handled={} key={}",
                handled, wparam.0
            ));
            if handled
                || with_youtube_comments_state(hwnd, |state| {
                    is_youtube_comments_dialog_navigation_key(state, wparam.0 as u32)
                })
                .unwrap_or(false)
            {
                return LRESULT(0);
            }
            crate::def_window_proc_w_safe(hwnd, msg, wparam, lparam)
        }
        WM_COMMAND => {
            let cmd_id = wparam.0 & 0xffff;
            let notify = ((wparam.0 >> 16) & 0xffff) as u16;
            if cmd_id == YOUTUBE_COMMENTS_ID_ACCESSIBILITY_PROXY && notify == LBN_SELCHANGE as u16 {
                with_youtube_comments_state(hwnd, |state| {
                    let sel = crate::send_message_w_safe(
                        state.accessibility_proxy,
                        LB_GETCURSEL,
                        WPARAM(0),
                        LPARAM(0),
                    )
                    .0 as i32;
                    crate::log_debug(&format!(
                        "YT comments proxy LBN_SELCHANGE sel={} previous_selected={} rows={}",
                        sel,
                        state.selected_row,
                        state.rows.len()
                    ));
                    if sel >= 0 {
                        let selected_row = sel as usize;
                        if selected_row < state.rows.len() && selected_row != state.selected_row {
                            state.selected_row = selected_row;
                            let mut rect = windows::Win32::Foundation::RECT::default();
                            if crate::get_client_rect_safe(state.view, &mut rect).is_ok() {
                                let viewport_height = rect.bottom - rect.top;
                                ensure_selected_youtube_comment_visible(state, viewport_height);
                                update_youtube_comments_scrollbar(state, viewport_height);
                            }
                            if !unsafe { InvalidateRect(state.view, None, BOOL(1)) }.as_bool() {
                                crate::log_debug(
                                    "InvalidateRect failed after proxy selection change",
                                );
                            }
                        }
                    }
                });
                return LRESULT(0);
            }
            if (cmd_id == YOUTUBE_COMMENTS_ID_SEARCH_BUTTON
                || (cmd_id == YOUTUBE_COMMENTS_ID_SEARCH_EDIT && notify == 0))
                && trigger_youtube_comments_search(hwnd)
            {
                return LRESULT(0);
            }
            if cmd_id == YOUTUBE_COMMENTS_ID_SECONDARY_BUTTON
                && trigger_youtube_comments_secondary_action(hwnd)
            {
                return LRESULT(0);
            }
            if cmd_id == YOUTUBE_COMMENTS_ID_CLOSE || cmd_id == 1 {
                if accept_youtube_comments_flat_selection(hwnd) {
                    return LRESULT(0);
                }
                crate::log_if_err!(crate::destroy_window_safe(hwnd));
                return LRESULT(0);
            }
            crate::def_window_proc_w_safe(hwnd, msg, wparam, lparam)
        }
        WM_CONTEXTMENU => {
            if show_youtube_comments_context_menu(hwnd, wparam, lparam) {
                return LRESULT(0);
            }
            crate::def_window_proc_w_safe(hwnd, msg, wparam, lparam)
        }
        WM_CLOSE => {
            crate::log_if_err!(crate::destroy_window_safe(hwnd));
            LRESULT(0)
        }
        WM_NCDESTROY => {
            unregister_active_multiline_select(hwnd);
            let had_refresh =
                with_youtube_comments_state(hwnd, |state| state.flat_refresh.is_some())
                    .unwrap_or(false);
            if had_refresh {
                crate::log_if_err!(unsafe { KillTimer(hwnd, YOUTUBE_COMMENTS_REFRESH_TIMER_ID) });
            }
            let ptr = crate::get_window_long_ptr_w_safe(hwnd, GWLP_USERDATA)
                as *mut YoutubeCommentsDialogState;
            if !ptr.is_null() {
                let _unused_box = crate::box_from_raw_safe(ptr);
            }
            LRESULT(0)
        }
        _ => crate::def_window_proc_w_safe(hwnd, msg, wparam, lparam),
    }
}

fn refresh_youtube_flat_items(hwnd: HWND) {
    let refresh_context = with_youtube_comments_state(hwnd, |state| {
        let refresh = state.flat_refresh.clone()?;
        let selected_id = state
            .rows
            .get(state.selected_row)
            .and_then(|row| youtube_comments_row_comment(state, row))
            .map(|comment| comment.id.clone());
        Some((refresh.loader, selected_id, state.selected_row))
    })
    .flatten();
    let Some((loader, selected_id, previous_row)) = refresh_context else {
        return;
    };

    let refreshed_comments = multiline_items_to_comments(loader());
    let changed = with_youtube_comments_state(hwnd, |state| {
        if refreshed_comments == state.comments {
            return false;
        }
        state.comments = refreshed_comments;
        let (root_indices, children_by_parent) = build_youtube_comment_threads(&state.comments);
        state.root_indices = root_indices;
        state.children_by_parent = children_by_parent;
        state.expanded_comment_ids.clear();
        state.selected_row = selected_id
            .as_deref()
            .and_then(|id| {
                state
                    .comments
                    .iter()
                    .position(|comment| comment.id.as_str() == id)
            })
            .unwrap_or(previous_row.min(state.comments.len().saturating_sub(1)));
        true
    })
    .unwrap_or(false);

    if changed {
        crate::log_debug("Recordings flat list changed; refreshing visible rows");
        rebuild_youtube_comment_rows(hwnd);
    }
}

fn with_youtube_comments_state<R>(
    hwnd: HWND,
    f: impl FnOnce(&mut YoutubeCommentsDialogState) -> R,
) -> Option<R> {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut YoutubeCommentsDialogState;
    if ptr.is_null() {
        return None;
    }
    Some(f(unsafe { &mut *ptr }))
}

fn youtube_comments_row_comment<'a>(
    state: &'a YoutubeCommentsDialogState,
    row: &'a YoutubeCommentRow,
) -> Option<&'a YoutubeComment> {
    match &row.kind {
        YoutubeCommentRowKind::Comment { comment_index } => state.comments.get(*comment_index),
        YoutubeCommentRowKind::LoadAllComments => None,
    }
}

fn youtube_comments_load_all_label(language: Language) -> String {
    i18n::tr(language, "stream_audio.load_all_comments")
}

fn request_youtube_comments_load_all(state: &YoutubeCommentsDialogState) -> bool {
    if !state.show_load_all_action {
        return false;
    }
    let mut action = state
        .action_result
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if *action == YoutubeCommentsDialogAction::LoadAll {
        return false;
    }
    *action = YoutubeCommentsDialogAction::LoadAll;
    true
}

fn stop_active_player_and_refocus_flat_list(hwnd: HWND, parent: HWND) -> bool {
    let enabled = with_youtube_comments_state(hwnd, |state| {
        state.flat_list_mode && state.escape_stops_active_player
    })
    .unwrap_or(false);
    if !enabled || parent.0 == 0 || !crate::is_mpv_playback_active(parent) {
        return false;
    }

    crate::log_debug(&format!(
        "Flat list: ESC stops mpv and returns to list hwnd={:?} parent={:?}",
        hwnd, parent
    ));
    crate::stop_managed_mpv_playback(parent);
    // Focus once before and once after closing the temporary player document,
    // because closing it can post a delayed focus request to the editor.
    focus_youtube_flat_list(hwnd);
    crate::editor_manager::close_current_document(parent);
    focus_youtube_flat_list(hwnd);
    crate::log_if_err!(crate::post_message_w_safe(
        hwnd,
        WM_YT_REFOCUS_FLAT_LIST,
        WPARAM(0),
        LPARAM(0),
    ));
    schedule_youtube_flat_list_refocus(hwnd);
    true
}

fn focus_youtube_flat_list(hwnd: HWND) {
    if !crate::is_window_handle_valid(hwnd) {
        return;
    }
    crate::set_foreground_window_safe(hwnd);
    let _state_access = with_youtube_comments_state(hwnd, |state| {
        let target = if crate::is_window_handle_valid(state.accessibility_proxy) {
            state.accessibility_proxy
        } else {
            state.view
        };
        if target.0 != 0 {
            crate::set_focus_safe(target);
            crate::send_message_w_safe(hwnd, WM_NEXTDLGCTL, WPARAM(target.0 as usize), LPARAM(1));
        }
    });
}

fn schedule_youtube_flat_list_refocus(hwnd: HWND) {
    let hwnd_value = hwnd.0;
    std::thread::spawn(move || {
        for delay in [40_u64, 150, 500, 900] {
            std::thread::sleep(std::time::Duration::from_millis(delay));
            let hwnd = HWND(hwnd_value);
            if crate::is_window_handle_valid(hwnd) {
                crate::log_if_err!(crate::post_message_w_safe(
                    hwnd,
                    WM_YT_REFOCUS_FLAT_LIST,
                    WPARAM(0),
                    LPARAM(0),
                ));
            }
        }
    });
}

fn accept_youtube_comments_flat_selection(hwnd: HWND) -> bool {
    let accepted = with_youtube_comments_state(hwnd, |state| {
        if !state.flat_list_mode {
            return false;
        }
        let Some(row) = state.rows.get(state.selected_row) else {
            return false;
        };
        let Some(comment) = youtube_comments_row_comment(state, row) else {
            return false;
        };
        let Some(result) = &state.flat_selection_result else {
            return false;
        };
        *result.lock().unwrap_or_else(|e| e.into_inner()) = Some(comment.id.clone());
        true
    })
    .unwrap_or(false);
    if accepted {
        crate::log_if_err!(crate::destroy_window_safe(hwnd));
    }
    accepted
}

fn trigger_youtube_comments_search(hwnd: HWND) -> bool {
    let query = with_youtube_comments_state(hwnd, |state| {
        let Some(result) = &state.flat_search_result else {
            return None;
        };
        if !crate::is_window_handle_valid(state.search_edit) {
            *result.lock().unwrap_or_else(|e| e.into_inner()) = Some(String::new());
            return Some(String::new());
        }
        let text = read_edit_text(state.search_edit).trim().to_string();
        if text.is_empty() {
            return None;
        }
        *result.lock().unwrap_or_else(|e| e.into_inner()) = Some(text.clone());
        Some(text)
    })
    .flatten();
    if query.is_some() {
        crate::log_if_err!(crate::destroy_window_safe(hwnd));
        return true;
    }
    false
}

fn trigger_youtube_comments_secondary_action(hwnd: HWND) -> bool {
    let triggered = with_youtube_comments_state(hwnd, |state| {
        let Some(result) = &state.flat_secondary_action_result else {
            return false;
        };
        *result.lock().unwrap_or_else(|e| e.into_inner()) = true;
        true
    })
    .unwrap_or(false);
    if triggered {
        crate::log_if_err!(crate::destroy_window_safe(hwnd));
    }
    triggered
}

fn build_youtube_comment_threads(
    comments: &[YoutubeComment],
) -> (Vec<usize>, HashMap<String, Vec<usize>>) {
    let known_ids: HashSet<&str> = comments.iter().map(|comment| comment.id.as_str()).collect();
    let mut root_indices = Vec::new();
    let mut children_by_parent: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, comment) in comments.iter().enumerate() {
        let parent_id = comment.parent.trim();
        if parent_id.eq_ignore_ascii_case("root") || !known_ids.contains(parent_id) {
            root_indices.push(index);
        } else {
            children_by_parent
                .entry(parent_id.to_string())
                .or_default()
                .push(index);
        }
    }
    crate::log_debug(&format!(
        "YT comments build threads comments={} roots={} parent_buckets={}",
        comments.len(),
        root_indices.len(),
        children_by_parent.len()
    ));
    (root_indices, children_by_parent)
}

const YOUTUBE_COMMENTS_MARGIN: i32 = 10;
const YOUTUBE_COMMENTS_VIEW_TOP: i32 = 40;
const YOUTUBE_COMMENTS_SEARCH_LABEL_HEIGHT: i32 = 18;
const YOUTUBE_COMMENTS_SEARCH_HEIGHT: i32 = 26;
const YOUTUBE_COMMENTS_SEARCH_GAP: i32 = 8;
const YOUTUBE_COMMENTS_CLOSE_WIDTH: i32 = 90;
const YOUTUBE_COMMENTS_CLOSE_HEIGHT: i32 = 28;
const YOUTUBE_COMMENTS_CLOSE_BOTTOM_MARGIN: i32 = 12;
const YOUTUBE_COMMENTS_VIEW_BOTTOM_GAP: i32 = 10;
const YOUTUBE_COMMENTS_ROW_PADDING_X: i32 = 8;
const YOUTUBE_COMMENTS_ROW_PADDING_Y: i32 = 6;
const YOUTUBE_COMMENTS_ROW_GAP: i32 = 4;
const YOUTUBE_COMMENTS_INDENT_WIDTH: i32 = 22;
const YOUTUBE_COMMENTS_TOGGLE_WIDTH: i32 = 22;
const YOUTUBE_COMMENTS_SCROLL_LINE: i32 = 40;
const YOUTUBE_COMMENTS_WHEEL_DELTA: i32 = 120;

fn relayout_youtube_comments_dialog(hwnd: HWND) {
    let mut client = windows::Win32::Foundation::RECT::default();
    if crate::get_client_rect_safe(hwnd, &mut client).is_err() {
        crate::log_debug("Failed to query YouTube comments dialog client rect");
        return;
    }
    with_youtube_comments_state(hwnd, |state| unsafe {
        let width = (client.right - client.left).max(220);
        let height = (client.bottom - client.top).max(180);
        let close_x = width - YOUTUBE_COMMENTS_MARGIN - YOUTUBE_COMMENTS_CLOSE_WIDTH;
        let close_y = height - YOUTUBE_COMMENTS_CLOSE_BOTTOM_MARGIN - YOUTUBE_COMMENTS_CLOSE_HEIGHT;
        let search_row_height = if crate::is_window_handle_valid(state.search_edit) {
            YOUTUBE_COMMENTS_SEARCH_LABEL_HEIGHT
                + YOUTUBE_COMMENTS_SEARCH_GAP
                + YOUTUBE_COMMENTS_SEARCH_HEIGHT
                + YOUTUBE_COMMENTS_SEARCH_GAP
        } else {
            0
        };
        let view_top = YOUTUBE_COMMENTS_VIEW_TOP + search_row_height;
        let view_height = (close_y - view_top - YOUTUBE_COMMENTS_VIEW_BOTTOM_GAP).max(80);
        crate::log_if_err!(windows::Win32::UI::WindowsAndMessaging::MoveWindow(
            state.title_label,
            YOUTUBE_COMMENTS_MARGIN,
            YOUTUBE_COMMENTS_MARGIN,
            width - (YOUTUBE_COMMENTS_MARGIN * 2),
            22,
            true
        ));
        crate::log_if_err!(windows::Win32::UI::WindowsAndMessaging::MoveWindow(
            state.view,
            YOUTUBE_COMMENTS_MARGIN,
            view_top,
            width - (YOUTUBE_COMMENTS_MARGIN * 2),
            view_height,
            true
        ));
        if crate::is_window_handle_valid(state.search_edit) {
            let search_button_width = 90;
            let search_button_x = width - YOUTUBE_COMMENTS_MARGIN - search_button_width;
            let search_edit_width =
                (search_button_x - YOUTUBE_COMMENTS_MARGIN - YOUTUBE_COMMENTS_SEARCH_GAP).max(120);
            crate::log_if_err!(windows::Win32::UI::WindowsAndMessaging::MoveWindow(
                state.search_label,
                YOUTUBE_COMMENTS_MARGIN,
                YOUTUBE_COMMENTS_VIEW_TOP,
                width - (YOUTUBE_COMMENTS_MARGIN * 2),
                YOUTUBE_COMMENTS_SEARCH_LABEL_HEIGHT,
                true
            ));
            crate::log_if_err!(windows::Win32::UI::WindowsAndMessaging::MoveWindow(
                state.search_edit,
                YOUTUBE_COMMENTS_MARGIN,
                YOUTUBE_COMMENTS_VIEW_TOP
                    + YOUTUBE_COMMENTS_SEARCH_LABEL_HEIGHT
                    + YOUTUBE_COMMENTS_SEARCH_GAP,
                search_edit_width,
                YOUTUBE_COMMENTS_SEARCH_HEIGHT,
                true
            ));
            crate::log_if_err!(windows::Win32::UI::WindowsAndMessaging::MoveWindow(
                state.search_button,
                search_button_x,
                YOUTUBE_COMMENTS_VIEW_TOP
                    + YOUTUBE_COMMENTS_SEARCH_LABEL_HEIGHT
                    + YOUTUBE_COMMENTS_SEARCH_GAP,
                search_button_width,
                YOUTUBE_COMMENTS_SEARCH_HEIGHT,
                true
            ));
        } else if crate::is_window_handle_valid(state.search_button) {
            let search_button_x =
                close_x - YOUTUBE_COMMENTS_SEARCH_GAP - YOUTUBE_COMMENTS_CLOSE_WIDTH;
            crate::log_if_err!(windows::Win32::UI::WindowsAndMessaging::MoveWindow(
                state.search_button,
                search_button_x,
                close_y,
                YOUTUBE_COMMENTS_CLOSE_WIDTH,
                YOUTUBE_COMMENTS_CLOSE_HEIGHT,
                true
            ));
        }
        crate::log_if_err!(windows::Win32::UI::WindowsAndMessaging::MoveWindow(
            state.close_button,
            close_x,
            close_y,
            YOUTUBE_COMMENTS_CLOSE_WIDTH,
            YOUTUBE_COMMENTS_CLOSE_HEIGHT,
            true
        ));
        crate::log_if_err!(windows::Win32::UI::WindowsAndMessaging::MoveWindow(
            state.accessibility_proxy,
            close_x - 2,
            close_y + YOUTUBE_COMMENTS_CLOSE_HEIGHT - 2,
            1,
            1,
            true
        ));
    });
    rebuild_youtube_comment_rows(hwnd);
}

fn rebuild_youtube_comment_rows(hwnd: HWND) {
    with_youtube_comments_state(hwnd, |state| {
        let mut rect = windows::Win32::Foundation::RECT::default();
        if crate::get_client_rect_safe(state.view, &mut rect).is_err() {
            crate::log_debug("Failed to query comment custom view rect");
            return;
        }
        let view_width = (rect.right - rect.left).max(120);
        let viewport_height = (rect.bottom - rect.top).max(1);
        let hdc = unsafe { GetDC(state.view) };
        if hdc.0 == 0 {
            crate::log_debug("Failed to acquire DC for YouTube comments view");
            return;
        }
        let old_font = if state.font.0 != 0 {
            unsafe { SelectObject(hdc, HGDIOBJ(state.font.0)) }
        } else {
            HGDIOBJ(0)
        };
        let mut rows = Vec::new();
        for &comment_index in &state.root_indices {
            append_youtube_comment_rows(state, hdc, view_width, comment_index, 0, &mut rows);
        }
        if state.show_load_all_action {
            let height = measure_youtube_comment_row_height(
                hdc,
                view_width,
                0,
                &youtube_comments_load_all_label(state.language),
            );
            rows.push(YoutubeCommentRow {
                kind: YoutubeCommentRowKind::LoadAllComments,
                depth: 0,
                height,
                has_children: false,
                expanded: false,
            });
        }
        if old_font.0 != 0 {
            unsafe {
                let _prev = SelectObject(hdc, old_font);
            }
        }
        let _released = unsafe { ReleaseDC(state.view, hdc) };

        state.rows = rows;
        state.content_height = state
            .rows
            .iter()
            .fold(0, |acc, row| acc + row.height + YOUTUBE_COMMENTS_ROW_GAP)
            .saturating_sub(YOUTUBE_COMMENTS_ROW_GAP);
        if !state.rows.is_empty() {
            state.selected_row = state.selected_row.min(state.rows.len().saturating_sub(1));
        } else {
            state.selected_row = 0;
        }
        clamp_youtube_comment_scroll(state, viewport_height);
        ensure_selected_youtube_comment_visible(state, viewport_height);
        update_youtube_comments_scrollbar(state, viewport_height);
        crate::log_debug(&format!(
            "YT comments rebuild rows comments={} roots={} rows={} selected_row={} scroll_offset={} content_height={} viewport_height={} view_width={}",
            state.comments.len(),
            state.root_indices.len(),
            state.rows.len(),
            state.selected_row,
            state.scroll_offset,
            state.content_height,
            viewport_height,
            view_width
        ));
        rebuild_youtube_comments_accessibility_proxy(state);
        if !unsafe { InvalidateRect(state.view, None, BOOL(1)) }.as_bool() {
            crate::log_debug("InvalidateRect failed for YouTube comments custom view");
        }
    });
}

fn append_youtube_comment_rows(
    state: &YoutubeCommentsDialogState,
    hdc: windows::Win32::Graphics::Gdi::HDC,
    view_width: i32,
    comment_index: usize,
    depth: usize,
    rows: &mut Vec<YoutubeCommentRow>,
) {
    let Some(comment) = state.comments.get(comment_index) else {
        return;
    };
    let has_children = state
        .children_by_parent
        .get(comment.id.as_str())
        .map(|items| !items.is_empty())
        .unwrap_or(false);
    let effective_depth = if state.flat_list_mode { 0 } else { depth };
    let expanded = has_children && state.expanded_comment_ids.contains(comment.id.as_str());
    let height = measure_youtube_comment_row_height(
        hdc,
        view_width,
        effective_depth,
        &format_youtube_comment_tree_label(state, comment),
    );
    rows.push(YoutubeCommentRow {
        kind: YoutubeCommentRowKind::Comment { comment_index },
        depth: effective_depth,
        height,
        has_children,
        expanded,
    });
    crate::log_debug(&format!(
        "YT comments append row comment_index={} id={} depth={} has_children={} expanded={} current_rows={}",
        comment_index,
        comment.id,
        depth,
        has_children,
        expanded,
        rows.len()
    ));
    if expanded && let Some(children) = state.children_by_parent.get(comment.id.as_str()) {
        for &child_index in children {
            append_youtube_comment_rows(state, hdc, view_width, child_index, depth + 1, rows);
        }
    }
}

fn measure_youtube_comment_row_height(
    hdc: windows::Win32::Graphics::Gdi::HDC,
    view_width: i32,
    depth: usize,
    text: &str,
) -> i32 {
    let indent = (depth as i32 * YOUTUBE_COMMENTS_INDENT_WIDTH) + YOUTUBE_COMMENTS_TOGGLE_WIDTH;
    let available_width = (view_width
        - (YOUTUBE_COMMENTS_ROW_PADDING_X * 2)
        - indent
        - YOUTUBE_COMMENTS_ROW_PADDING_X)
        .max(80);
    let mut rect = windows::Win32::Foundation::RECT {
        left: 0,
        top: 0,
        right: available_width,
        bottom: 0,
    };
    let mut wide = to_wide(text);
    unsafe {
        let _drawn = DrawTextW(
            hdc,
            wide.as_mut_slice(),
            &mut rect,
            DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX,
        );
    }
    (rect.bottom - rect.top + (YOUTUBE_COMMENTS_ROW_PADDING_Y * 2)).max(24)
}

fn youtube_comment_reply_position(
    state: &YoutubeCommentsDialogState,
    comment: &YoutubeComment,
    depth: usize,
) -> Option<(usize, usize)> {
    if depth == 0 {
        return None;
    }
    let siblings = state.children_by_parent.get(comment.parent.as_str())?;
    let total = siblings.len();
    let index = siblings.iter().position(|&comment_index| {
        state
            .comments
            .get(comment_index)
            .map(|item| item.id.as_str())
            == Some(comment.id.as_str())
    })?;
    Some((index + 1, total))
}

fn format_youtube_comment_tree_label(
    state: &YoutubeCommentsDialogState,
    comment: &YoutubeComment,
) -> String {
    if state.flat_list_mode {
        let title = normalize_comment_text(&comment.author);
        let description = normalize_comment_text(&comment.text);
        if title.is_empty() {
            return description;
        }
        if description.is_empty() {
            return title;
        }
        return format!("{title}\r\n{description}");
    }
    let language = state.language;
    let mut parts = vec![comment.author.clone()];
    if !comment.time_text.is_empty() {
        parts.push(localize_comment_time_text(language, &comment.time_text));
    }
    let mut label = parts.join(" - ");
    let text = normalize_comment_text(&comment.text);
    if !text.is_empty() {
        label.push_str(" - ");
        label.push_str(&text);
    }
    label
}

fn format_youtube_comment_accessibility_label(
    state: &YoutubeCommentsDialogState,
    comment: &YoutubeComment,
    depth: usize,
) -> String {
    if state.flat_list_mode {
        let title = normalize_comment_text(&comment.author);
        let description = normalize_comment_text(&comment.text);
        if title.is_empty() {
            return description;
        }
        if description.is_empty() {
            return title;
        }
        return format!("{title} - {description}");
    }
    let language = state.language;
    let mut parts = Vec::new();
    if let Some((index, total)) = youtube_comment_reply_position(state, comment, depth) {
        parts.push(i18n::tr_f(
            language,
            "stream_audio.comment_reply_position",
            &[("index", &index.to_string()), ("total", &total.to_string())],
        ));
    }
    parts.push(comment.author.clone());
    if !comment.time_text.is_empty() {
        parts.push(localize_comment_time_text(language, &comment.time_text));
    }
    let mut label = parts.join(" - ");
    let text = normalize_comment_text(&comment.text);
    if !text.is_empty() {
        label.push_str(" - ");
        label.push_str(&text);
    }
    label
}

fn normalize_comment_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_youtube_comments_dialog_navigation_key(state: &YoutubeCommentsDialogState, key: u32) -> bool {
    if state.flat_list_mode {
        return matches!(
            key,
            k if k == VK_UP.0 as u32
                || k == VK_DOWN.0 as u32
                || k == VK_HOME.0 as u32
                || k == VK_END.0 as u32
                || k == VK_PRIOR.0 as u32
                || k == VK_NEXT.0 as u32
                || (state.right_arrow_accepts_selection && k == VK_RIGHT.0 as u32)
                || k == VK_RETURN.0 as u32
        );
    }
    matches!(
        key,
        k if k == VK_UP.0 as u32
            || k == VK_DOWN.0 as u32
            || k == VK_LEFT.0 as u32
            || k == VK_RIGHT.0 as u32
            || k == VK_HOME.0 as u32
            || k == VK_END.0 as u32
            || k == VK_PRIOR.0 as u32
            || k == VK_NEXT.0 as u32
            || k == VK_RETURN.0 as u32
    )
}

fn youtube_comment_row_accessibility_label(
    state: &YoutubeCommentsDialogState,
    row: &YoutubeCommentRow,
) -> Option<String> {
    if matches!(&row.kind, YoutubeCommentRowKind::LoadAllComments) {
        return Some(youtube_comments_load_all_label(state.language));
    }
    let comment = youtube_comments_row_comment(state, row)?;
    let mut label = String::new();
    if row.depth > 0 {
        label.push_str(&"  ".repeat(row.depth));
    }
    label.push_str(&format_youtube_comment_accessibility_label(
        state, comment, row.depth,
    ));
    if row.has_children {
        let reply_count = state
            .children_by_parent
            .get(comment.id.as_str())
            .map(|children| children.len())
            .unwrap_or(0);
        let reply_count_text = if reply_count == 1 {
            tr_or(
                state.language,
                "stream_audio.comment_reply_count_one",
                "1 reply",
            )
        } else {
            i18n::tr_f(
                state.language,
                "stream_audio.comment_reply_count_many",
                &[("count", &reply_count.to_string())],
            )
        };
        let state_text = if row.expanded {
            tr_or(
                state.language,
                "stream_audio.comment_expandable_expanded",
                "expanded",
            )
        } else {
            tr_or(
                state.language,
                "stream_audio.comment_expandable_collapsed",
                "not expanded",
            )
        };
        label.push_str(". ");
        label.push_str(&reply_count_text);
        label.push_str(". ");
        label.push_str(&state_text);
    }
    Some(label)
}

fn rebuild_youtube_comments_accessibility_proxy(state: &YoutubeCommentsDialogState) {
    crate::log_debug(&format!(
        "YT comments rebuild proxy rows={} selected_row={} proxy={:?}",
        state.rows.len(),
        state.selected_row,
        state.accessibility_proxy
    ));
    crate::send_message_w_safe(
        state.accessibility_proxy,
        LB_RESETCONTENT,
        WPARAM(0),
        LPARAM(0),
    );
    for row in &state.rows {
        let Some(label) = youtube_comment_row_accessibility_label(state, row) else {
            continue;
        };
        crate::send_message_w_safe(
            state.accessibility_proxy,
            LB_ADDSTRING,
            WPARAM(0),
            LPARAM(to_wide(&label).as_ptr() as isize),
        );
    }
    if !state.rows.is_empty() {
        crate::send_message_w_safe(
            state.accessibility_proxy,
            LB_SETCURSEL,
            WPARAM(state.selected_row),
            LPARAM(0),
        );
    }
}

fn sync_youtube_comments_accessibility_proxy_selection(
    state: &YoutubeCommentsDialogState,
    focus_proxy: bool,
) {
    crate::log_debug(&format!(
        "YT comments sync proxy selection selected_row={} focus_proxy={} proxy={:?}",
        state.selected_row, focus_proxy, state.accessibility_proxy
    ));
    crate::send_message_w_safe(
        state.accessibility_proxy,
        LB_SETCURSEL,
        WPARAM(state.selected_row),
        LPARAM(0),
    );
    if focus_proxy {
        if crate::media_action_progress_is_active(state.parent) {
            crate::log_debug(&format!(
                "YT comments sync proxy selection: preserving active progress modal parent={:?}",
                state.parent
            ));
        } else {
            unsafe {
                SetFocus(state.accessibility_proxy);
            }
        }
    }
}

fn selected_youtube_comment_id(state: &YoutubeCommentsDialogState) -> Option<String> {
    let row = state.rows.get(state.selected_row)?;
    let comment = youtube_comments_row_comment(state, row)?;
    Some(comment.id.clone())
}

fn restore_youtube_comments_dialog_focus(hwnd: HWND) {
    crate::set_foreground_window_safe(hwnd);
    with_youtube_comments_state(hwnd, |state| {
        if state.flat_list_mode && crate::is_window_handle_valid(state.accessibility_proxy) {
            sync_youtube_comments_accessibility_proxy_selection(state, true);
        }
    });
}

fn trigger_youtube_comments_context_action(hwnd: HWND) -> bool {
    let action = with_youtube_comments_state(hwnd, |state| {
        let selected_id = selected_youtube_comment_id(state)?;
        state
            .flat_context_actions
            .iter()
            .find(|action| action.ctrl_c_shortcut && (action.enabled)(&selected_id))
            .cloned()
            .map(|action| (action, selected_id))
    })
    .flatten();
    let Some((action, selected_id)) = action else {
        return false;
    };
    (action.handler)(selected_id);
    restore_youtube_comments_dialog_focus(hwnd);
    true
}

fn trigger_youtube_comments_delete_shortcut(hwnd: HWND) -> bool {
    let action = with_youtube_comments_state(hwnd, |state| {
        let selected_id = selected_youtube_comment_id(state)?;
        state
            .flat_context_actions
            .iter()
            .find(|action| action.delete_shortcut && (action.enabled)(&selected_id))
            .cloned()
            .map(|action| (action, selected_id))
    })
    .flatten();
    let Some((action, selected_id)) = action else {
        return false;
    };
    (action.handler)(selected_id);
    restore_youtube_comments_dialog_focus(hwnd);
    true
}

fn show_youtube_comments_context_menu(hwnd: HWND, wparam: WPARAM, lparam: LPARAM) -> bool {
    with_youtube_comments_state(hwnd, |state| unsafe {
        let target = HWND(wparam.0 as isize);
        if target.0 != 0
            && target != hwnd
            && target != state.view
            && target != state.accessibility_proxy
        {
            return false;
        }
        let Some(selected_id) = selected_youtube_comment_id(state) else {
            return false;
        };
        let menu = match CreatePopupMenu() {
            Ok(menu) => menu,
            Err(err) => {
                crate::log_debug(&format!("Failed to create multiline context menu: {}", err));
                return false;
            }
        };
        let applicable_actions =
            match crate::app_windows::interpreter_select_window::append_context_actions_to_menu(
                menu,
                &state.flat_context_actions,
                &selected_id,
            ) {
                Ok(actions) => actions,
                Err(err) => {
                    crate::log_debug(&format!(
                        "Failed to append multiline context menu item: {}",
                        err
                    ));
                    crate::log_if_err!(DestroyMenu(menu));
                    return false;
                }
            };
        if applicable_actions.is_empty() {
            crate::log_if_err!(DestroyMenu(menu));
            return false;
        }
        let point = if lparam.0 == -1 {
            let mut pt = POINT::default();
            if let Err(err) = GetCursorPos(&mut pt) {
                crate::log_debug(&format!(
                    "Failed to query cursor position for multiline context menu: {}",
                    err
                ));
                crate::log_if_err!(DestroyMenu(menu));
                return false;
            }
            pt
        } else {
            POINT {
                x: (lparam.0 as u32 & 0xFFFF) as i16 as i32,
                y: ((lparam.0 as u32 >> 16) & 0xFFFF) as i16 as i32,
            }
        };
        let command = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_NONOTIFY,
            point.x,
            point.y,
            0,
            hwnd,
            None,
        );
        crate::log_if_err!(DestroyMenu(menu));
        if command.0 > 0 {
            let index = command.0 as usize - 1;
            if let Some(action) = applicable_actions.get(index) {
                (action.handler)(selected_id);
                if crate::media_action_progress_is_active(state.parent) {
                    crate::log_debug(&format!(
                        "YT comments context action: preserving active progress modal parent={:?}",
                        state.parent
                    ));
                } else {
                    crate::set_foreground_window_safe(hwnd);
                    if state.flat_list_mode
                        && crate::is_window_handle_valid(state.accessibility_proxy)
                    {
                        sync_youtube_comments_accessibility_proxy_selection(state, true);
                    }
                }
            }
        }
        true
    })
    .unwrap_or(false)
}

unsafe extern "system" fn youtube_comments_view_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        crate::panic_guard::guard(
            "youtube_comments_view_wndproc",
            || DefWindowProcW(hwnd, msg, wparam, lparam),
            || youtube_comments_view_wndproc_inner(hwnd, msg, wparam, lparam),
        )
    }
}

fn youtube_comments_view_wndproc_inner(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_GETDLGCODE => {
            crate::log_debug(&format!("YT comments view WM_GETDLGCODE hwnd={:?}", hwnd));
            LRESULT(DLGC_WANTARROWS as isize)
        }
        WM_SETFOCUS => {
            with_youtube_comments_view_state(hwnd, |state| {
                if state.rows.is_empty() {
                    crate::log_debug("YT comments view WM_SETFOCUS with no rows");
                    return;
                }
                state.selected_row = state.selected_row.min(state.rows.len().saturating_sub(1));
                crate::log_debug(&format!(
                    "YT comments view WM_SETFOCUS selected_row={} rows={} flat_list_mode={}",
                    state.selected_row,
                    state.rows.len(),
                    state.flat_list_mode
                ));
                sync_youtube_comments_accessibility_proxy_selection(state, false);
                announce_selected_youtube_comment(state);
            });
            LRESULT(0)
        }
        WM_PAINT => {
            paint_youtube_comments_view(hwnd);
            LRESULT(0)
        }
        WM_VSCROLL => {
            crate::log_debug(&format!(
                "YT comments view WM_VSCROLL wparam={} hwnd={:?}",
                wparam.0, hwnd
            ));
            if handle_youtube_comments_vscroll(hwnd, wparam) {
                return LRESULT(0);
            }
            crate::def_window_proc_w_safe(hwnd, msg, wparam, lparam)
        }
        WM_MOUSEWHEEL => {
            crate::log_debug(&format!(
                "YT comments view WM_MOUSEWHEEL wparam={} hwnd={:?}",
                wparam.0, hwnd
            ));
            if handle_youtube_comments_mouse_wheel(hwnd, wparam) {
                return LRESULT(0);
            }
            crate::def_window_proc_w_safe(hwnd, msg, wparam, lparam)
        }
        WM_LBUTTONDOWN => {
            crate::log_debug(&format!(
                "YT comments view WM_LBUTTONDOWN lparam={} hwnd={:?}",
                lparam.0, hwnd
            ));
            activate_youtube_comment_row_from_click(hwnd, lparam);
            LRESULT(0)
        }
        WM_KEYDOWN => {
            crate::log_debug(&format!(
                "YT comments view WM_KEYDOWN key={} hwnd={:?}",
                wparam.0, hwnd
            ));
            if wparam.0 as u32 == VK_ESCAPE.0 as u32 {
                let dialog = unsafe { GetParent(hwnd) };
                let parent =
                    with_youtube_comments_state(dialog, |state| state.parent).unwrap_or(HWND(0));
                if stop_active_player_and_refocus_flat_list(dialog, parent) {
                    crate::log_debug(
                        "YT comments view handling ESC as player stop and list refocus",
                    );
                    return LRESULT(0);
                }
            }
            if handle_youtube_comments_keydown(hwnd, wparam.0 as u32) {
                return LRESULT(0);
            }
            crate::def_window_proc_w_safe(hwnd, msg, wparam, lparam)
        }
        _ => crate::def_window_proc_w_safe(hwnd, msg, wparam, lparam),
    }
}

fn with_youtube_comments_view_state<R>(
    hwnd: HWND,
    f: impl FnOnce(&mut YoutubeCommentsDialogState) -> R,
) -> Option<R> {
    let parent = unsafe { GetParent(hwnd) };
    if parent.0 == 0 {
        return None;
    }
    with_youtube_comments_state(parent, f)
}

fn paint_youtube_comments_view(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
    if hdc.0 == 0 {
        return;
    }
    with_youtube_comments_view_state(hwnd, |state| {
        let mut client = windows::Win32::Foundation::RECT::default();
        if crate::get_client_rect_safe(hwnd, &mut client).is_err() {
            return;
        }
        unsafe {
            let _filled = FillRect(hdc, &client, HBRUSH((COLOR_WINDOW.0 + 1) as isize));
        }
        let old_font = if state.font.0 != 0 {
            unsafe { SelectObject(hdc, HGDIOBJ(state.font.0)) }
        } else {
            HGDIOBJ(0)
        };
        unsafe {
            let _mode = SetBkMode(hdc, TRANSPARENT);
        }
        let mut y = -state.scroll_offset;
        for (row_index, row) in state.rows.iter().enumerate() {
            let top = y;
            let bottom = y + row.height;
            if bottom >= 0 && top <= client.bottom {
                let row_rect = windows::Win32::Foundation::RECT {
                    left: 0,
                    top,
                    right: client.right,
                    bottom,
                };
                if row_index == state.selected_row {
                    unsafe {
                        let _filled =
                            FillRect(hdc, &row_rect, HBRUSH((COLOR_HIGHLIGHT.0 + 1) as isize));
                    }
                }
                let indent_left = YOUTUBE_COMMENTS_ROW_PADDING_X
                    + (row.depth as i32 * YOUTUBE_COMMENTS_INDENT_WIDTH);
                if row.has_children {
                    let marker = if row.expanded { "[-]" } else { "[+]" };
                    let mut marker_rect = windows::Win32::Foundation::RECT {
                        left: indent_left,
                        top: top + YOUTUBE_COMMENTS_ROW_PADDING_Y,
                        right: indent_left + YOUTUBE_COMMENTS_TOGGLE_WIDTH,
                        bottom: bottom - YOUTUBE_COMMENTS_ROW_PADDING_Y,
                    };
                    let mut marker_w = to_wide(marker);
                    unsafe {
                        let _drawn =
                            DrawTextW(hdc, marker_w.as_mut_slice(), &mut marker_rect, DT_NOPREFIX);
                    }
                }
                let mut text_rect = windows::Win32::Foundation::RECT {
                    left: indent_left + YOUTUBE_COMMENTS_TOGGLE_WIDTH,
                    top: top + YOUTUBE_COMMENTS_ROW_PADDING_Y,
                    right: client.right - YOUTUBE_COMMENTS_ROW_PADDING_X,
                    bottom: bottom - YOUTUBE_COMMENTS_ROW_PADDING_Y,
                };
                let label = match &row.kind {
                    YoutubeCommentRowKind::Comment { .. } => {
                        youtube_comments_row_comment(state, row)
                            .map(|comment| format_youtube_comment_tree_label(state, comment))
                    }
                    YoutubeCommentRowKind::LoadAllComments => {
                        Some(youtube_comments_load_all_label(state.language))
                    }
                };
                if let Some(label) = label {
                    let mut wide = to_wide(&label);
                    unsafe {
                        let _drawn = DrawTextW(
                            hdc,
                            wide.as_mut_slice(),
                            &mut text_rect,
                            DT_WORDBREAK | DT_NOPREFIX,
                        );
                    }
                }
            }
            y = bottom + YOUTUBE_COMMENTS_ROW_GAP;
        }
        if old_font.0 != 0 {
            unsafe {
                let _prev = SelectObject(hdc, old_font);
            }
        }
    });
    unsafe {
        let _ended = EndPaint(hwnd, &ps);
    }
}

fn clamp_youtube_comment_scroll(state: &mut YoutubeCommentsDialogState, viewport_height: i32) {
    let max_offset = (state.content_height - viewport_height.max(1)).max(0);
    state.scroll_offset = state.scroll_offset.clamp(0, max_offset);
}

fn update_youtube_comments_scrollbar(state: &YoutubeCommentsDialogState, viewport_height: i32) {
    let max_offset = (state.content_height - viewport_height.max(1)).max(0);
    let info = SCROLLINFO {
        cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
        fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
        nMin: 0,
        nMax: max_offset,
        nPage: viewport_height.max(1) as u32,
        nPos: state.scroll_offset,
        ..Default::default()
    };
    if unsafe { SetScrollInfo(state.view, SB_VERT, &info, true) } == 0 {
        crate::log_debug("SetScrollInfo failed for YouTube comments custom view");
    }
    if unsafe { ShowScrollBar(state.view, SB_VERT, max_offset > 0) }.is_err() {
        crate::log_debug("ShowScrollBar failed for YouTube comments custom view");
    }
}

fn youtube_comment_row_bounds(
    state: &YoutubeCommentsDialogState,
    row_index: usize,
) -> Option<(i32, i32)> {
    let mut y = 0i32;
    for (index, row) in state.rows.iter().enumerate() {
        let bottom = y + row.height;
        if index == row_index {
            return Some((y, bottom));
        }
        y = bottom + YOUTUBE_COMMENTS_ROW_GAP;
    }
    None
}

fn ensure_selected_youtube_comment_visible(
    state: &mut YoutubeCommentsDialogState,
    viewport_height: i32,
) {
    let Some((top, bottom)) = youtube_comment_row_bounds(state, state.selected_row) else {
        return;
    };
    if top < state.scroll_offset {
        state.scroll_offset = top;
    } else if bottom > state.scroll_offset + viewport_height {
        state.scroll_offset = (bottom - viewport_height).max(0);
    }
    clamp_youtube_comment_scroll(state, viewport_height);
}

fn handle_youtube_comments_mouse_wheel(hwnd: HWND, wparam: WPARAM) -> bool {
    let delta = (((wparam.0 >> 16) & 0xffff) as i16) as i32;
    if delta == 0 {
        return false;
    }
    let changed = with_youtube_comments_view_state(hwnd, |state| {
        let mut rect = windows::Win32::Foundation::RECT::default();
        if crate::get_client_rect_safe(hwnd, &mut rect).is_err() {
            return false;
        }
        let viewport_height = rect.bottom - rect.top;
        let steps = (delta.abs() / YOUTUBE_COMMENTS_WHEEL_DELTA).max(1);
        let delta_pixels = steps * YOUTUBE_COMMENTS_SCROLL_LINE;
        let old = state.scroll_offset;
        state.scroll_offset = if delta > 0 {
            old - delta_pixels
        } else {
            old + delta_pixels
        };
        clamp_youtube_comment_scroll(state, viewport_height);
        if state.scroll_offset != old {
            update_youtube_comments_scrollbar(state, viewport_height);
            true
        } else {
            false
        }
    })
    .unwrap_or(false);
    crate::log_debug(&format!(
        "YT comments mouse wheel delta={} changed={}",
        delta, changed
    ));
    if changed && !unsafe { InvalidateRect(hwnd, None, BOOL(1)) }.as_bool() {
        crate::log_debug("InvalidateRect failed after mouse wheel in comment custom view");
    }
    changed
}

fn handle_youtube_comments_vscroll(hwnd: HWND, wparam: WPARAM) -> bool {
    let command = (wparam.0 & 0xffff) as u32;
    let thumb_pos = ((wparam.0 >> 16) & 0xffff) as i32;
    let changed = with_youtube_comments_view_state(hwnd, |state| {
        let mut rect = windows::Win32::Foundation::RECT::default();
        if crate::get_client_rect_safe(hwnd, &mut rect).is_err() {
            return false;
        }
        let viewport_height = rect.bottom - rect.top;
        let max_offset = (state.content_height - viewport_height.max(1)).max(0);
        let old = state.scroll_offset;
        let page_step =
            (viewport_height - YOUTUBE_COMMENTS_SCROLL_LINE).max(YOUTUBE_COMMENTS_SCROLL_LINE);
        let mut new = old;
        match command {
            c if c == SB_LINEUP.0 as u32 => new -= YOUTUBE_COMMENTS_SCROLL_LINE,
            c if c == SB_LINEDOWN.0 as u32 => new += YOUTUBE_COMMENTS_SCROLL_LINE,
            c if c == SB_PAGEUP.0 as u32 => new -= page_step,
            c if c == SB_PAGEDOWN.0 as u32 => new += page_step,
            c if c == SB_TOP.0 as u32 => new = 0,
            c if c == SB_BOTTOM.0 as u32 => new = max_offset,
            c if c == SB_THUMBPOSITION.0 as u32 || c == SB_THUMBTRACK.0 as u32 => {
                let mut info = SCROLLINFO {
                    cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
                    fMask: SIF_TRACKPOS,
                    ..Default::default()
                };
                if unsafe { GetScrollInfo(hwnd, SB_VERT, &mut info) }.is_ok() {
                    new = info.nTrackPos;
                } else {
                    new = thumb_pos;
                }
            }
            _ => {}
        }
        state.scroll_offset = new.clamp(0, max_offset);
        if state.scroll_offset != old {
            update_youtube_comments_scrollbar(state, viewport_height);
            true
        } else {
            false
        }
    })
    .unwrap_or(false);
    crate::log_debug(&format!(
        "YT comments vscroll command={} thumb_pos={} changed={}",
        command, thumb_pos, changed
    ));
    if changed && !unsafe { InvalidateRect(hwnd, None, BOOL(1)) }.as_bool() {
        crate::log_debug("InvalidateRect failed after vscroll in comment custom view");
    }
    changed
}

fn activate_youtube_comment_row_from_click(hwnd: HWND, lparam: LPARAM) {
    let click_x = (lparam.0 as u32 & 0xffff) as i16 as i32;
    let click_y = ((lparam.0 as u32 >> 16) & 0xffff) as i16 as i32;
    crate::log_debug(&format!(
        "YT comments click x={} y={} hwnd={:?}",
        click_x, click_y, hwnd
    ));
    let mut invalidate = false;
    with_youtube_comments_view_state(hwnd, |state| {
        if let Some(row_index) = hit_test_youtube_comment_row(state, click_y) {
            crate::log_debug(&format!(
                "YT comments click hit row_index={} previous_selected={}",
                row_index, state.selected_row
            ));
            state.selected_row = row_index;
            sync_youtube_comments_accessibility_proxy_selection(state, true);
            if let Some(row) = state.rows.get(row_index) {
                let toggle_left = YOUTUBE_COMMENTS_ROW_PADDING_X
                    + (row.depth as i32 * YOUTUBE_COMMENTS_INDENT_WIDTH);
                let toggle_right = toggle_left + YOUTUBE_COMMENTS_TOGGLE_WIDTH;
                if matches!(&row.kind, YoutubeCommentRowKind::LoadAllComments) {
                    if request_youtube_comments_load_all(state) {
                        let parent_hwnd =
                            unsafe { windows::Win32::UI::WindowsAndMessaging::GetParent(hwnd) };
                        if parent_hwnd.0 != 0 {
                            crate::log_if_err!(crate::destroy_window_safe(parent_hwnd));
                        }
                        return;
                    }
                } else if row.has_children && click_x >= toggle_left && click_x <= toggle_right {
                    toggle_youtube_comment_row_expansion(state, row_index);
                } else {
                    let mut rect = windows::Win32::Foundation::RECT::default();
                    if crate::get_client_rect_safe(hwnd, &mut rect).is_ok() {
                        ensure_selected_youtube_comment_visible(state, rect.bottom - rect.top);
                        update_youtube_comments_scrollbar(state, rect.bottom - rect.top);
                    }
                }
                invalidate = true;
            }
        }
    });
    if invalidate && !unsafe { InvalidateRect(hwnd, None, BOOL(1)) }.as_bool() {
        crate::log_debug("InvalidateRect failed after comment row click");
    }
}

fn hit_test_youtube_comment_row(state: &YoutubeCommentsDialogState, click_y: i32) -> Option<usize> {
    let mut y = -state.scroll_offset;
    for (index, row) in state.rows.iter().enumerate() {
        let bottom = y + row.height;
        if click_y >= y && click_y < bottom {
            return Some(index);
        }
        y = bottom + YOUTUBE_COMMENTS_ROW_GAP;
    }
    None
}

fn announce_selected_youtube_comment(state: &YoutubeCommentsDialogState) {
    let Some(announcement) = selected_youtube_comment_announcement(state) else {
        return;
    };
    crate::log_debug(&format!(
        "YT comments announce selected via proxy selected_row={} text='{}'",
        state.selected_row, announcement
    ));
    let wide = to_wide(&announcement);
    crate::log_if_err!(crate::set_window_text_w_safe(
        state.accessibility_proxy,
        PCWSTR(wide.as_ptr())
    ));
}

fn announce_selected_youtube_comment_expand_state(
    state: &YoutubeCommentsDialogState,
    expanded: bool,
) {
    let key = if expanded {
        "stream_audio.comment_expandable_expanded"
    } else {
        "stream_audio.comment_expandable_collapsed"
    };
    let fallback = if expanded { "expanded" } else { "not expanded" };
    screen_reader_speak(&tr_or(state.language, key, fallback));
}

fn selected_youtube_comment_announcement(state: &YoutubeCommentsDialogState) -> Option<String> {
    let row = state.rows.get(state.selected_row)?;
    if matches!(&row.kind, YoutubeCommentRowKind::LoadAllComments) {
        return Some(youtube_comments_load_all_label(state.language));
    }
    let comment = youtube_comments_row_comment(state, row)?;
    let mut announcement = format_youtube_comment_accessibility_label(state, comment, row.depth);
    if row.has_children {
        let reply_count = state
            .children_by_parent
            .get(comment.id.as_str())
            .map(|children| children.len())
            .unwrap_or(0);
        let reply_count_text = if reply_count == 1 {
            tr_or(
                state.language,
                "stream_audio.comment_reply_count_one",
                "1 reply",
            )
        } else {
            i18n::tr_f(
                state.language,
                "stream_audio.comment_reply_count_many",
                &[("count", &reply_count.to_string())],
            )
        };
        let state_text = if row.expanded {
            tr_or(
                state.language,
                "stream_audio.comment_expandable_expanded",
                "expanded",
            )
        } else {
            tr_or(
                state.language,
                "stream_audio.comment_expandable_collapsed",
                "not expanded",
            )
        };
        announcement.push_str(". ");
        announcement.push_str(&reply_count_text);
        announcement.push_str(". ");
        announcement.push_str(&state_text);
    }
    Some(announcement)
}

fn handle_youtube_comments_keydown(hwnd: HWND, key: u32) -> bool {
    crate::log_debug(&format!(
        "YT comments handle keydown entry hwnd={:?} key={}",
        hwnd, key
    ));
    let handled = with_youtube_comments_view_state(hwnd, |state| {
        let mut rect = windows::Win32::Foundation::RECT::default();
        if crate::get_client_rect_safe(hwnd, &mut rect).is_err() {
            crate::log_debug("YT comments handle keydown: get_client_rect failed");
            return false;
        }
        handle_youtube_comments_keydown_inner(state, key, rect.bottom - rect.top)
    })
    .unwrap_or(false);
    let load_all_requested = with_youtube_comments_view_state(hwnd, |state| {
        *state
            .action_result
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            == YoutubeCommentsDialogAction::LoadAll
    })
    .unwrap_or(false);
    if handled && load_all_requested {
        let parent_hwnd = unsafe { windows::Win32::UI::WindowsAndMessaging::GetParent(hwnd) };
        if parent_hwnd.0 != 0 {
            crate::log_if_err!(crate::destroy_window_safe(parent_hwnd));
        }
        return true;
    }
    if handled && !unsafe { InvalidateRect(hwnd, None, BOOL(1)) }.as_bool() {
        crate::log_debug("InvalidateRect failed after comment keydown");
    }
    handled
}

fn handle_youtube_comments_keydown_for_state(
    state: &mut YoutubeCommentsDialogState,
    key: u32,
    focus_proxy: bool,
) -> bool {
    crate::log_debug(&format!(
        "YT comments keydown for state key={} focus_proxy={} view={:?} proxy={:?} close_button={:?} rows={} selected_row={} scroll_offset={}",
        key,
        focus_proxy,
        state.view,
        state.accessibility_proxy,
        state.close_button,
        state.rows.len(),
        state.selected_row,
        state.scroll_offset
    ));
    if !crate::is_window_handle_valid(state.view)
        || !crate::is_window_handle_valid(state.accessibility_proxy)
    {
        crate::log_debug("YT comments keydown for state aborted: invalid view or proxy handle");
        return false;
    }
    let mut rect = windows::Win32::Foundation::RECT::default();
    if crate::get_client_rect_safe(state.view, &mut rect).is_err() {
        crate::log_debug("YT comments keydown for state aborted: failed get_client_rect");
        return false;
    }
    if focus_proxy {
        unsafe {
            SetFocus(state.accessibility_proxy);
        }
        crate::log_debug(&format!(
            "YT comments keydown for state forced focus to proxy={:?}",
            state.accessibility_proxy
        ));
    }
    let handled = handle_youtube_comments_keydown_inner(state, key, rect.bottom - rect.top);
    crate::log_debug(&format!(
        "YT comments keydown for state result handled={} key={} selected_row={} scroll_offset={}",
        handled, key, state.selected_row, state.scroll_offset
    ));
    if handled
        && *state
            .action_result
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            == YoutubeCommentsDialogAction::LoadAll
    {
        let parent_hwnd = unsafe { windows::Win32::UI::WindowsAndMessaging::GetParent(state.view) };
        if parent_hwnd.0 != 0 {
            crate::log_if_err!(crate::destroy_window_safe(parent_hwnd));
        }
        return true;
    }
    if handled && !unsafe { InvalidateRect(state.view, None, BOOL(1)) }.as_bool() {
        crate::log_debug("InvalidateRect failed after dialog-routed comment keydown");
    }
    handled
}

fn handle_youtube_comments_keydown_inner(
    state: &mut YoutubeCommentsDialogState,
    key: u32,
    viewport_height: i32,
) -> bool {
    if state.rows.is_empty() {
        crate::log_debug("YT comments keydown inner aborted: rows is empty");
        return false;
    }
    let previous_selected_row = state.selected_row;
    let previous_scroll_offset = state.scroll_offset;
    let selected_row_before = state.rows.get(state.selected_row).cloned();
    match key {
        k if k == VK_UP.0 as u32 => {
            if state.selected_row > 0 {
                state.selected_row -= 1;
            }
        }
        k if k == VK_DOWN.0 as u32 => {
            if state.selected_row + 1 < state.rows.len() {
                state.selected_row += 1;
            }
        }
        k if k == VK_HOME.0 as u32 => {
            state.selected_row = 0;
        }
        k if k == VK_END.0 as u32 => {
            state.selected_row = state.rows.len().saturating_sub(1);
        }
        k if k == VK_PRIOR.0 as u32 => {
            move_youtube_comment_selection_by_page(state, -1);
        }
        k if k == VK_NEXT.0 as u32 => {
            move_youtube_comment_selection_by_page(state, 1);
        }
        k if k == VK_LEFT.0 as u32 => {
            if !collapse_or_select_parent_youtube_comment(state) {
                return false;
            }
        }
        k if k == VK_RIGHT.0 as u32 => {
            if !expand_youtube_comment(state) {
                return false;
            }
        }
        k if k == VK_RETURN.0 as u32 => {
            if state
                .rows
                .get(state.selected_row)
                .map(|row| matches!(&row.kind, YoutubeCommentRowKind::LoadAllComments))
                .unwrap_or(false)
            {
                return request_youtube_comments_load_all(state);
            }
            if !toggle_youtube_comment_expansion(state) {
                return false;
            }
        }
        _ => return false,
    }
    ensure_selected_youtube_comment_visible(state, viewport_height);
    update_youtube_comments_scrollbar(state, viewport_height);
    if state.selected_row != previous_selected_row {
        sync_youtube_comments_accessibility_proxy_selection(state, false);
        announce_selected_youtube_comment(state);
    } else if let Some(row_before) = selected_row_before {
        if key == VK_LEFT.0 as u32 && row_before.has_children && row_before.expanded {
            announce_selected_youtube_comment_expand_state(state, false);
        } else if (key == VK_RIGHT.0 as u32 || key == VK_RETURN.0 as u32)
            && row_before.has_children
            && !row_before.expanded
        {
            announce_selected_youtube_comment_expand_state(state, true);
        }
    }
    crate::log_debug(&format!(
        "YT comments keydown inner key={} rows={} selected_row {}->{} scroll_offset {}->{} viewport_height={}",
        key,
        state.rows.len(),
        previous_selected_row,
        state.selected_row,
        previous_scroll_offset,
        state.scroll_offset,
        viewport_height
    ));
    true
}

fn move_youtube_comment_selection_by_page(state: &mut YoutubeCommentsDialogState, direction: i32) {
    let step = 8usize;
    if direction < 0 {
        state.selected_row = state.selected_row.saturating_sub(step);
    } else if !state.rows.is_empty() {
        state.selected_row = (state.selected_row + step).min(state.rows.len().saturating_sub(1));
    }
}

fn collapse_or_select_parent_youtube_comment(state: &mut YoutubeCommentsDialogState) -> bool {
    let Some(row) = state.rows.get(state.selected_row).cloned() else {
        return false;
    };
    let YoutubeCommentRowKind::Comment { comment_index } = row.kind else {
        return false;
    };
    if row.has_children && row.expanded {
        toggle_youtube_comment_row_expansion(state, state.selected_row);
        return true;
    }
    if row.depth == 0 {
        return false;
    }
    let Some(comment) = state.comments.get(comment_index) else {
        return false;
    };
    let parent_id = comment.parent.as_str();
    if let Some(parent_row_index) = state.rows.iter().position(|candidate| {
        youtube_comments_row_comment(state, candidate)
            .map(|candidate_comment| candidate_comment.id.as_str() == parent_id)
            .unwrap_or(false)
    }) {
        if let Some(parent_row) = state.rows.get(parent_row_index)
            && parent_row.has_children
            && parent_row.expanded
        {
            toggle_youtube_comment_row_expansion(state, parent_row_index);
            state.selected_row = parent_row_index.min(state.rows.len().saturating_sub(1));
            return true;
        }
        state.selected_row = parent_row_index;
        return true;
    }
    false
}

fn expand_youtube_comment(state: &mut YoutubeCommentsDialogState) -> bool {
    let Some(row) = state.rows.get(state.selected_row).cloned() else {
        return false;
    };
    if !matches!(row.kind, YoutubeCommentRowKind::Comment { .. }) {
        return false;
    }
    if !row.has_children || row.expanded {
        return false;
    }
    toggle_youtube_comment_row_expansion(state, state.selected_row);
    true
}

fn toggle_youtube_comment_expansion(state: &mut YoutubeCommentsDialogState) -> bool {
    let Some(row) = state.rows.get(state.selected_row).cloned() else {
        return false;
    };
    if !matches!(row.kind, YoutubeCommentRowKind::Comment { .. }) {
        return false;
    }
    if !row.has_children {
        return false;
    }
    toggle_youtube_comment_row_expansion(state, state.selected_row);
    true
}

fn toggle_youtube_comment_row_expansion(state: &mut YoutubeCommentsDialogState, row_index: usize) {
    let Some(row) = state.rows.get(row_index).cloned() else {
        return;
    };
    let YoutubeCommentRowKind::Comment { comment_index } = row.kind else {
        return;
    };
    let Some(comment) = state.comments.get(comment_index) else {
        return;
    };
    crate::log_debug(&format!(
        "YT comments toggle expansion row_index={} comment_id={} expanded_before={} rows={} selected_row={}",
        row_index,
        comment.id,
        row.expanded,
        state.rows.len(),
        state.selected_row
    ));
    if row.expanded {
        state.expanded_comment_ids.remove(comment.id.as_str());
    } else {
        state.expanded_comment_ids.insert(comment.id.clone());
    }
    let parent_hwnd = unsafe { windows::Win32::UI::WindowsAndMessaging::GetParent(state.view) };
    if parent_hwnd.0 != 0 {
        rebuild_youtube_comment_rows(parent_hwnd);
    }
}

fn localize_comment_time_text(language: Language, raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let raw_edited_suffix = " (edited)";
    let localized_edited_suffix = format!(
        " {}",
        tr_or(language, "stream_audio.comment_edited_suffix", "(edited)")
    );
    let (base_text, edited) = if let Some(base) = trimmed.strip_suffix(raw_edited_suffix) {
        (base.trim_end(), true)
    } else {
        (trimmed, false)
    };
    let normalized = base_text.to_ascii_lowercase();
    if normalized == "just now" {
        let mut localized = i18n::tr(language, "stream_audio.comment_time_just_now");
        if edited {
            localized.push_str(&localized_edited_suffix);
        }
        return localized;
    }

    let parts: Vec<&str> = normalized.split_whitespace().collect();
    if parts.len() < 3 || parts.last() != Some(&"ago") {
        return trimmed.to_string();
    }

    let count = match parts[0] {
        "a" | "an" => 1u64,
        value => match value.parse::<u64>() {
            Ok(value) => value,
            Err(_) => return trimmed.to_string(),
        },
    };
    let count_string = count.to_string();
    let args = [("count", count_string.as_str())];

    let localized = match parts[1] {
        "minute" | "minutes" => {
            if count == 1 {
                i18n::tr(language, "stream_audio.comment_time_minute_ago")
            } else {
                i18n::tr_f(language, "stream_audio.comment_time_minutes_ago", &args)
            }
        }
        "hour" | "hours" => {
            if count == 1 {
                i18n::tr(language, "stream_audio.comment_time_hour_ago")
            } else {
                i18n::tr_f(language, "stream_audio.comment_time_hours_ago", &args)
            }
        }
        "day" | "days" => {
            if count == 1 {
                i18n::tr(language, "stream_audio.comment_time_day_ago")
            } else {
                i18n::tr_f(language, "stream_audio.comment_time_days_ago", &args)
            }
        }
        "week" | "weeks" => {
            if count == 1 {
                i18n::tr(language, "stream_audio.comment_time_week_ago")
            } else {
                i18n::tr_f(language, "stream_audio.comment_time_weeks_ago", &args)
            }
        }
        "month" | "months" => {
            if count == 1 {
                i18n::tr(language, "stream_audio.comment_time_month_ago")
            } else {
                i18n::tr_f(language, "stream_audio.comment_time_months_ago", &args)
            }
        }
        "year" | "years" => {
            if count == 1 {
                i18n::tr(language, "stream_audio.comment_time_year_ago")
            } else {
                i18n::tr_f(language, "stream_audio.comment_time_years_ago", &args)
            }
        }
        _ => return trimmed.to_string(),
    };

    if edited {
        format!("{localized}{localized_edited_suffix}")
    } else {
        localized
    }
}

fn tube_playlist_batch(
    entries: impl Iterator<Item = StreamCollectionEntry>,
    has_more: bool,
    page: usize,
    url: String,
    language: Language,
    path: PathBuf,
) -> crate::stream_playlist::Batch {
    use crate::stream_playlist::{Batch, Track};
    let tracks = entries
        .filter(|entry| !is_youtube_collection_url(&entry.url))
        .map(|entry| Track {
            url: entry.url,
            title: entry.title,
            remember: Box::new(move |hwnd| {
                with_state(hwnd, |state| {
                    let context = &mut state.active_youtube_return_context;
                    context.collection_page = Some(page);
                    context.selected_label = Some(entry.label.clone());
                });
            }),
        })
        .collect();
    Batch {
        tracks,
        more: if has_more {
            Some(Box::new(move || {
                let (entries, more) =
                    probe_youtube_collection_entries(&path, &url, language, page + 1)?;
                Ok(tube_playlist_batch(
                    entries.into_iter(),
                    more,
                    page + 1,
                    url,
                    language,
                    path,
                ))
            }))
        } else {
            None
        },
    }
}

pub(crate) fn remember_playlist_media(parent: HWND, url: &str, title: &str, path: &Path) {
    let entry = StreamCollectionEntry {
        url: url.to_owned(),
        title: title.to_owned(),
        label: title.to_owned(),
        position: 1,
    };
    set_active_stream_save_context(youtube_selection_save_context(
        parent,
        path,
        &entry,
        StreamOutputFormat::Auto,
        StreamQualitySelection::Original,
    ));
    crate::menu::update_playback_menu(parent, true);
}

pub(crate) fn playlist_extractor_path() -> PathBuf {
    let local = settings_dir().join(YTDLP_EXE_NAME);
    if local.is_file() {
        local
    } else {
        find_ytdlp_in_path().unwrap_or(local)
    }
}

fn choose_youtube_collection_entry(
    parent: HWND,
    language: Language,
    ytdlp_path: &Path,
    url: &str,
    options: StreamSelectionResolveOptions<'_>,
) -> Result<Option<ResolvedStreamSelection>, String> {
    let StreamSelectionResolveOptions {
        initial_collection_page: initial_page,
        initial_selected_label,
        initial_progress,
        playlist_download_options,
    } = options;
    if !is_youtube_collection_url(url) {
        return Ok(Some(ResolvedStreamSelection {
            playlist: None,
            url: url.to_string(),
            collection_url: None,
            collection_page: None,
            selected_label: None,
            selected_title: None,
            previous_input: None,
            previous_collection_page: None,
            previous_selected_label: None,
        }));
    }

    let channel = is_youtube_channel_url(url);
    let mut current_url = url.to_owned();
    let mut restore_label = initial_selected_label;
    let mut page = initial_page.unwrap_or(0);
    let mut shared_progress = initial_progress;
    let mut navigation_path = ytdlp_path.to_path_buf();
    loop {
        let ytdlp_path = navigation_path.as_path();
        let url = current_url.as_str();
        let progress = if let Some(existing) = shared_progress.take() {
            report_progress_status(existing, &i18n::tr(language, "podcasts.loading"));
            keep_stream_progress_focus(existing);
            existing
        } else {
            open_progress_dialog(
                parent,
                language,
                "stream_audio.progress_title",
                "podcasts.loading",
                false,
            )
        };
        let ytdlp = ytdlp_path.to_path_buf();
        let url_owned = url.to_string();
        let worker = std::thread::spawn(move || {
            probe_youtube_collection_entries(&ytdlp, &url_owned, language, page)
        });
        let mut last_focus_keepalive = std::time::Instant::now();
        while !worker.is_finished() {
            ignore_bool(pump_messages_detect_stream_cancel(parent, progress));
            if last_focus_keepalive.elapsed() > std::time::Duration::from_millis(300) {
                keep_stream_progress_focus(progress);
                last_focus_keepalive = std::time::Instant::now();
            }
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        let (entries, has_more) = match worker.join() {
            Ok(Ok(result)) => result,
            Ok(Err(_)) if !ytdlp_path.is_file() => {
                close_progress_dialog(progress);
                let Some(installed) =
                    ensure_ytdlp_available(parent, language, &labels(language), None)?
                else {
                    return Ok(None);
                };
                navigation_path = installed;
                continue;
            }
            Ok(Err(err)) => {
                close_progress_dialog(progress);
                restore_stream_parent_after_selection_cancel(parent);
                if is_explicit_youtube_video_url(url)
                    && let Some(video_id) = extract_video_id(url)
                {
                    let direct_url = format!("https://www.youtube.com/watch?v={video_id}");
                    crate::log_debug(&format!(
                        "stream transition [collection_probe.explicit_video_fallback]: url={} direct_url={}",
                        url, direct_url
                    ));
                    return Ok(Some(ResolvedStreamSelection {
                        playlist: None,
                        url: direct_url,
                        collection_url: None,
                        collection_page: None,
                        selected_label: None,
                        selected_title: None,
                        previous_input: None,
                        previous_collection_page: None,
                        previous_selected_label: None,
                    }));
                }
                if let Some(seed_url) = youtube_mix_seed_video_url(url) {
                    crate::log_debug(&format!(
                        "stream transition [collection_probe.mix_seed_fallback]: url={} seed_url={}",
                        url, seed_url
                    ));
                    return Ok(Some(ResolvedStreamSelection {
                        playlist: None,
                        url: seed_url,
                        collection_url: None,
                        collection_page: None,
                        selected_label: None,
                        selected_title: None,
                        previous_input: None,
                        previous_collection_page: None,
                        previous_selected_label: None,
                    }));
                }
                return Err(err);
            }
            Err(_) => {
                close_progress_dialog(progress);
                restore_stream_parent_after_selection_cancel(parent);
                return Err("yt-dlp collection probe worker failed".to_string());
            }
        };
        crate::log_debug(&format!(
            "stream transition [collection_probe.completed]: page={} entries={} has_more={}",
            page,
            entries.len(),
            has_more
        ));
        if channel || !entries.is_empty() {
            crate::app_windows::podcast_save_window::suppress_parent_restore_on_close(progress);
        }
        close_progress_dialog(progress);
        if entries.is_empty() && !channel {
            crate::log_debug(&format!(
                "stream transition [collection_probe.empty]: page={} url={}",
                page, url
            ));
            restore_stream_parent_after_selection_cancel(parent);
            return if page == 0 {
                Err(i18n::tr(language, "stream_audio.no_matching_videos"))
            } else {
                Ok(None)
            };
        }

        let current_tab = channel_tab_index(url);
        let filter = channel.then(|| {
            let mut label = format!(
                "{} ({})",
                i18n::tr(language, "stream_audio.channel_filter"),
                i18n::tr(language, CHANNEL_TABS[current_tab].1)
            );
            if entries.is_empty() {
                label.push_str(&format!(
                    " – {}",
                    i18n::tr(language, "podcasts.search.no_results")
                ));
            }
            label
        });
        let Some((selected, play_from_here)) =
            choose_stream_collection_entry_page(StreamCollectionPageRequest {
                parent,
                language,
                ytdlp_path,
                entries: &entries,
                has_previous: page > 0,
                has_more,
                channel_filter: filter.as_deref(),
                show_playlist_download_action: normalize_youtube_playlist_url_from_input(url)
                    .is_some(),
                initial_selected_label: restore_label.filter(|_| page == initial_page.unwrap_or(0)),
                download_options: playlist_download_options,
            })
        else {
            if context_stream_selector_unwind_pending(parent) {
                crate::log_debug(&format!(
                    "stream transition [collection_probe.context_unwind]: page={} returning without reopening previous page",
                    page
                ));
                return Ok(None);
            }
            if page > 0 {
                crate::log_debug(&format!(
                    "stream transition [collection_probe.cancel_previous]: current_page={} next_page={}",
                    page,
                    page.saturating_sub(1)
                ));
                page = page.saturating_sub(1);
                continue;
            }
            restore_stream_parent_after_selection_cancel(parent);
            return Ok(None);
        };
        restore_stream_parent_after_selection(parent);
        if filter.as_deref() == Some(selected.as_str()) {
            let labels: Vec<_> = CHANNEL_TABS
                .iter()
                .map(|(_, key)| i18n::tr(language, key))
                .collect();
            if let Some(choice) = crate::app_windows::interpreter_select_window::select_interpreter_with_context_actions_without_parent_restore_on_accept(
                parent, labels.clone(), language, i18n::tr(language, "stream_audio.channel_filter"),
                Some(labels[current_tab].clone()), Vec::new(),
            ) && let Some(index) = labels.iter().position(|label| label == &choice)
                && let Some(next) = channel_tab_url(url, CHANNEL_TABS[index].0) {
                current_url = next;
                page = 0;
                restore_label = None;
            }
            continue;
        }
        if play_from_here
            || (page == 0
                && selected == i18n::tr(language, "stream_audio.play_all")
                && normalize_youtube_playlist_url_from_input(url).is_some())
        {
            let start = if play_from_here {
                entries
                    .iter()
                    .position(|entry| entry.label == selected)
                    .unwrap_or(entries.len())
            } else {
                0
            };
            let Some(first) = entries.get(start) else {
                continue;
            };
            return Ok(Some(ResolvedStreamSelection {
                url: first.url.clone(),
                collection_url: Some(url.to_owned()),
                collection_page: Some(page),
                selected_label: Some(first.label.clone()),
                selected_title: Some(first.title.clone()),
                previous_input: None,
                previous_collection_page: None,
                previous_selected_label: None,
                playlist: Some(tube_playlist_batch(
                    entries.into_iter().skip(start),
                    has_more,
                    page,
                    url.to_owned(),
                    language,
                    ytdlp_path.to_owned(),
                )),
            }));
        }
        if selected == i18n::tr(language, STREAM_SELECTION_DOWNLOAD_PLAYLIST_KEY) {
            crate::log_debug(&format!(
                "stream transition [collection_probe.download_playlist]: page={} url={}",
                page, url
            ));
            choose_and_download_youtube_playlist_items(
                parent,
                language,
                ytdlp_path,
                url,
                playlist_download_options,
            );
            continue;
        }
        if selected == i18n::tr(language, STREAM_SELECTION_LOAD_MORE_KEY) {
            crate::log_debug(&format!(
                "stream transition [collection_probe.load_more]: current_page={} next_page={}",
                page,
                page + 1
            ));
            page += 1;
            continue;
        }
        if selected == i18n::tr(language, STREAM_SELECTION_PREVIOUS_KEY) {
            crate::log_debug(&format!(
                "stream transition [collection_probe.previous]: current_page={} next_page={}",
                page,
                page.saturating_sub(1)
            ));
            page = page.saturating_sub(1);
            continue;
        }
        let selected_entry = entries
            .into_iter()
            .find(|entry| entry.label == selected)
            .map(|entry| (entry.url, entry.title));
        if let Some((selected_url, selected_title)) = selected_entry {
            if is_youtube_collection_url(&selected_url) {
                crate::log_debug(&format!(
                    "stream transition [collection_probe.selected_collection]: url={}",
                    selected_url
                ));
                match choose_youtube_collection_entry(
                    parent,
                    language,
                    ytdlp_path,
                    &selected_url,
                    StreamSelectionResolveOptions {
                        initial_collection_page: None,
                        initial_selected_label: None,
                        initial_progress: None,
                        playlist_download_options,
                    },
                )? {
                    Some(mut selection) => {
                        if selection.collection_url.is_some() || selection.collection_page.is_some()
                        {
                            selection.previous_input = Some(url.to_string());
                            selection.previous_collection_page = Some(page);
                            selection.previous_selected_label = Some(selected);
                        } else {
                            selection.collection_url = Some(url.to_string());
                            selection.collection_page = Some(page);
                            selection.selected_label = Some(selected);
                        }
                        return Ok(Some(selection));
                    }
                    None => {
                        if context_stream_selector_unwind_pending(parent) {
                            crate::log_debug(
                                "stream transition [collection_probe.nested_context_unwind]: returning without reopening parent collection",
                            );
                            return Ok(None);
                        }
                        continue;
                    }
                }
            }
            crate::log_debug(&format!(
                "stream transition [collection_probe.selected_video]: page={} url={}",
                page, selected_url
            ));
            return Ok(Some(ResolvedStreamSelection {
                playlist: None,
                url: selected_url,
                collection_url: Some(url.to_string()),
                collection_page: Some(page),
                selected_label: Some(selected),
                selected_title: Some(selected_title),
                previous_input: None,
                previous_collection_page: None,
                previous_selected_label: None,
            }));
        }
        return Ok(None);
    }
}

fn choose_youtube_search_entry(
    parent: HWND,
    language: Language,
    ytdlp_path: &Path,
    query: &str,
    search_type: u8,
    options: StreamSelectionResolveOptions<'_>,
) -> Result<Option<ResolvedStreamSelection>, String> {
    let StreamSelectionResolveOptions {
        initial_collection_page,
        initial_selected_label,
        initial_progress,
        playlist_download_options,
        ..
    } = options;
    let search_type = search_type.min(5);
    crate::log_debug(&format!("SonarTube search started: type={search_type}"));
    let initial_page = initial_collection_page.unwrap_or(0);
    let mut page = initial_page;
    let mut shared_progress = initial_progress;
    let mut navigation_path = ytdlp_path.to_path_buf();
    loop {
        let ytdlp_path = navigation_path.as_path();
        let progress = if let Some(existing) = shared_progress.take() {
            report_progress_status(existing, &i18n::tr(language, "podcasts.loading"));
            keep_stream_progress_focus(existing);
            existing
        } else {
            open_progress_dialog(
                parent,
                language,
                "stream_audio.progress_title",
                "podcasts.loading",
                false,
            )
        };
        let ytdlp = ytdlp_path.to_path_buf();
        let query_owned = query.to_string();
        let worker = std::thread::spawn(move || {
            probe_youtube_search_entries(&ytdlp, &query_owned, language, page, search_type)
        });
        let mut last_focus_keepalive = std::time::Instant::now();
        while !worker.is_finished() {
            ignore_bool(pump_messages_detect_stream_cancel(parent, progress));
            if last_focus_keepalive.elapsed() > std::time::Duration::from_millis(300) {
                keep_stream_progress_focus(progress);
                last_focus_keepalive = std::time::Instant::now();
            }
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        let (entries, has_more) = match worker.join() {
            Ok(Ok(result)) => result,
            Ok(Err(_)) if !ytdlp_path.is_file() => {
                close_progress_dialog(progress);
                let Some(installed) =
                    ensure_ytdlp_available(parent, language, &labels(language), None)?
                else {
                    return Ok(None);
                };
                navigation_path = installed;
                continue;
            }
            Ok(Err(err)) => {
                close_progress_dialog(progress);
                restore_stream_parent_after_selection_cancel(parent);
                return Err(err);
            }
            Err(_) => {
                close_progress_dialog(progress);
                restore_stream_parent_after_selection_cancel(parent);
                return Err("yt-dlp search probe worker failed".to_string());
            }
        };
        crate::log_debug(&format!(
            "stream transition [search_probe.completed]: page={} entries={} has_more={}",
            page,
            entries.len(),
            has_more
        ));
        if !entries.is_empty() {
            crate::app_windows::podcast_save_window::suppress_parent_restore_on_close(progress);
        }
        close_progress_dialog(progress);
        if entries.is_empty() {
            restore_stream_parent_after_selection_cancel(parent);
            return if page == 0 {
                Err(i18n::tr(language, "stream_audio.no_matching_videos"))
            } else {
                Ok(None)
            };
        }

        let Some((selected, _)) =
            choose_stream_collection_entry_page(StreamCollectionPageRequest {
                parent,
                language,
                ytdlp_path,
                entries: &entries,
                has_previous: page > 0,
                has_more,
                channel_filter: None,
                show_playlist_download_action: false,
                initial_selected_label: initial_selected_label.filter(|_| page == initial_page),
                download_options: playlist_download_options,
            })
        else {
            if context_stream_selector_unwind_pending(parent) {
                crate::log_debug(&format!(
                    "stream transition [search_probe.context_unwind]: page={} returning without reopening previous page",
                    page
                ));
                return Ok(None);
            }
            if page > 0 {
                crate::log_debug(&format!(
                    "stream transition [search_probe.cancel_previous]: current_page={} next_page={}",
                    page,
                    page.saturating_sub(1)
                ));
                page = page.saturating_sub(1);
                continue;
            }
            restore_stream_parent_after_selection_cancel(parent);
            return Ok(None);
        };
        restore_stream_parent_after_selection(parent);
        if selected == i18n::tr(language, STREAM_SELECTION_LOAD_MORE_KEY) {
            page += 1;
            continue;
        }
        if selected == i18n::tr(language, STREAM_SELECTION_PREVIOUS_KEY) {
            page = page.saturating_sub(1);
            continue;
        }
        let selected_entry = entries
            .into_iter()
            .find(|entry| entry.label == selected)
            .map(|entry| (entry.url, entry.title));
        if let Some((selected_url, selected_title)) = selected_entry {
            if is_youtube_collection_url(&selected_url) {
                crate::log_debug(&format!(
                    "stream transition [search_probe.selected_collection]: url={}",
                    selected_url
                ));
                match choose_youtube_collection_entry(
                    parent,
                    language,
                    ytdlp_path,
                    &selected_url,
                    StreamSelectionResolveOptions {
                        initial_collection_page: None,
                        initial_selected_label: None,
                        initial_progress: None,
                        playlist_download_options,
                    },
                )? {
                    Some(mut selection) => {
                        selection.remember_search_page(query, page, selected);
                        return Ok(Some(selection));
                    }
                    None => {
                        if context_stream_selector_unwind_pending(parent) {
                            crate::log_debug(
                                "stream transition [search_probe.nested_context_unwind]: returning without reopening search results",
                            );
                            return Ok(None);
                        }
                        continue;
                    }
                }
            }
            let mut selection = ResolvedStreamSelection {
                playlist: None,
                url: selected_url,
                collection_url: None,
                collection_page: None,
                selected_label: None,
                selected_title: Some(selected_title),
                previous_input: None,
                previous_collection_page: None,
                previous_selected_label: None,
            };
            selection.remember_search_page(query, page, selected);
            return Ok(Some(selection));
        }
        return Ok(None);
    }
}
fn resolve_stream_input_url(
    parent: HWND,
    language: Language,
    ytdlp_path: &Path,
    input: &str,
    search_type: u8,
    options: StreamSelectionResolveOptions<'_>,
) -> Result<Option<ResolvedStreamSelection>, String> {
    if looks_like_valid_stream_url(input) {
        return choose_youtube_collection_entry(parent, language, ytdlp_path, input, options);
    }
    choose_youtube_search_entry(parent, language, ytdlp_path, input, search_type, options)
}

fn is_members_only_stream_error(err: &str) -> bool {
    let err_lc = err.to_ascii_lowercase();
    err_lc.contains("members-only")
        || err_lc.contains("members only")
        || err_lc.contains("join this channel to get access to members-only content")
        || err_lc.contains("available to this channel's members")
        || err_lc.contains("available to members of this channel")
}

fn is_drm_not_supported_stream_error(err: &str) -> bool {
    let err_lc = err.to_ascii_lowercase();
    err_lc.contains("this video is drm protected")
        || err_lc.contains("known to use drm protection")
        || err_lc.contains("uses drm protection")
        || err_lc.contains("widevine")
        || err_lc.contains("[drm]")
}

fn youtube_mpv_error_detail(detail: &str) -> &str {
    if detail.trim().is_empty() {
        "MPV non ha caricato alcuna traccia audio."
    } else {
        detail
    }
}

pub(crate) fn youtube_mpv_playback_error_message(language: Language, detail: &str) -> String {
    let detail = youtube_mpv_error_detail(detail);
    if is_members_only_stream_error(detail) {
        members_only_stream_message(language)
    } else if is_drm_not_supported_stream_error(detail) {
        drm_not_supported_stream_message(language)
    } else if detail == "youtube verification" || is_youtube_sign_in_verification_error(detail) {
        i18n::tr(language, "stream_audio.youtube_verification_retry")
    } else if detail == "login required" {
        i18n::tr(language, "stream_audio.youtube_sign_in_required")
    } else {
        i18n::tr_f(language, "stream_audio.download_failed", &[("err", detail)])
    }
}

fn members_only_stream_message(language: Language) -> String {
    format!(
        "{} {}",
        i18n::tr(language, "stream_audio.members_only_video"),
        i18n::tr(language, "stream_audio.choose_another_video")
    )
}

fn drm_not_supported_stream_message(language: Language) -> String {
    i18n::tr(language, "stream_audio.drm_not_supported")
}

fn stream_download_error_message(language: Language, err: &str) -> String {
    if is_members_only_stream_error(err) {
        members_only_stream_message(language)
    } else if is_drm_not_supported_stream_error(err) {
        drm_not_supported_stream_message(language)
    } else if is_youtube_sign_in_verification_error(err) {
        i18n::tr(language, "stream_audio.youtube_verification_retry")
    } else {
        i18n::tr_f(language, "stream_audio.download_failed", &[("err", err)])
    }
}

fn is_login_required_stream_error(err: &str) -> bool {
    if FORCE_YTDLP_AUTH_PROMPT_FOR_TESTING {
        return true;
    }
    let err_lc = err.to_ascii_lowercase();
    err_lc.contains("use --username and --password") || err_lc.contains("login required")
}

fn stream_auth_site_key(url: &str) -> Option<String> {
    Url::parse(url)
        .ok()
        .and_then(|parsed| parsed.host_str().map(|host| host.to_ascii_lowercase()))
}

fn load_saved_stream_site_credentials(
    parent: HWND,
    site_key: &str,
) -> Option<YtdlpAuthCredentials> {
    with_state(parent, |state| {
        get_ytdlp_site_credentials(&state.settings, site_key)
            .map(|(username, password)| YtdlpAuthCredentials { username, password })
    })
    .flatten()
}

fn save_stream_site_credentials(parent: HWND, site_key: &str, credentials: &YtdlpAuthCredentials) {
    let Some(settings_snapshot) = with_state(parent, |state| {
        if !set_ytdlp_site_credentials(
            &mut state.settings,
            site_key,
            &credentials.username,
            &credentials.password,
        ) {
            return None;
        }
        Some(state.settings.clone())
    })
    .flatten() else {
        return;
    };
    save_settings(settings_snapshot);
}

fn clear_stream_site_credentials(parent: HWND, site_key: &str) {
    let Some(settings_snapshot) = with_state(parent, |state| {
        if !clear_ytdlp_site_credentials(&mut state.settings, site_key) {
            return None;
        }
        Some(state.settings.clone())
    })
    .flatten() else {
        return;
    };
    save_settings(settings_snapshot);
}

struct PromptedYtdlpCredentials {
    credentials: YtdlpAuthCredentials,
    save_credentials: bool,
}

fn prompt_ytdlp_credentials(
    parent: HWND,
    language: Language,
    username_default: &str,
    save_credentials_default: bool,
    saved_credentials_failed: bool,
) -> Option<PromptedYtdlpCredentials> {
    let title = tr_or(
        language,
        "stream_audio.auth_required_title",
        "Authentication required",
    );
    let body_key = if saved_credentials_failed {
        "stream_audio.saved_credentials_failed"
    } else {
        "stream_audio.auth_prompt"
    };
    let body = i18n::tr(language, body_key);
    let result = prompt_window::prompt_credentials(
        parent,
        &title,
        &body,
        username_default,
        save_credentials_default,
        language,
    )?;
    let username = result.username.trim().to_string();
    if username.is_empty() {
        return None;
    }
    let password = result.password.trim().to_string();
    if password.is_empty() {
        return None;
    }
    Some(PromptedYtdlpCredentials {
        credentials: YtdlpAuthCredentials { username, password },
        save_credentials: result.save_credentials,
    })
}

fn looks_like_valid_stream_url(input: &str) -> bool {
    let Some(normalized) = normalize_youtube_input_for_download(input) else {
        return false;
    };
    let Ok(url) = Url::parse(&normalized) else {
        return false;
    };
    let scheme = url.scheme();
    if scheme != "http" && scheme != "https" {
        return false;
    }
    let Some(host) = url.host_str() else {
        return false;
    };
    let host_lc = host.to_ascii_lowercase();
    host_lc == "localhost"
        || host_lc.contains('.')
        || host_lc.chars().all(|c| c.is_ascii_digit() || c == '.')
        || (host_lc.starts_with('[') && host_lc.ends_with(']'))
}

pub(crate) fn is_youtube_stream_url(input: &str) -> bool {
    let Some(normalized) = normalize_youtube_input_for_download(input) else {
        return false;
    };
    let Ok(url) = Url::parse(&normalized) else {
        return false;
    };
    let Some(host) = url.host_str() else {
        return false;
    };
    host.eq_ignore_ascii_case("youtu.be")
        || host.eq_ignore_ascii_case("youtube.com")
        || host.ends_with(".youtube.com")
}

fn should_play_streaming_audio_with_mpv() -> bool {
    true
}

fn set_active_stream_save_context(context: StreamSaveContext) {
    let mut guard = ACTIVE_STREAM_SAVE_CONTEXT
        .lock()
        .unwrap_or_else(|err| err.into_inner());
    *guard = Some(context);
}

fn active_stream_save_context_for_url(url: &str) -> Option<StreamSaveContext> {
    let guard = ACTIVE_STREAM_SAVE_CONTEXT
        .lock()
        .unwrap_or_else(|err| err.into_inner());
    guard.as_ref().filter(|context| context.url == url).cloned()
}

fn with_temporary_stream_save_context<T>(
    context: StreamSaveContext,
    action: impl FnOnce() -> T,
) -> T {
    let previous = {
        let mut guard = ACTIVE_STREAM_SAVE_CONTEXT
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        guard.replace(context)
    };
    let result = action();
    let mut guard = ACTIVE_STREAM_SAVE_CONTEXT
        .lock()
        .unwrap_or_else(|err| err.into_inner());
    *guard = previous;
    result
}

pub(crate) fn can_create_audio_description_from_active_youtube(active_url: &str) -> bool {
    is_youtube_stream_url(active_url)
}

pub(crate) fn can_create_audio_description_from_active_stream(active_url: &str) -> bool {
    // The save preference reflects whether the playback video window is shown,
    // not whether the source can supply video for an audio description.
    !is_youtube_stream_url(active_url) && active_stream_save_context_for_url(active_url).is_some()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum StreamOutputFormat {
    Webm,
    Auto,
    Mp3,
    M4a,
    Opus,
    Ogg,
    Wav,
    Flac,
    Mp4,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum StreamQualitySelection {
    Original,
    BitrateKbps(u32),
    Mp4High,
    Mp4Medium,
    Mp4Low,
}

#[derive(Clone)]
struct StreamDialogResult {
    favorite_media_action: Option<(StreamFavorite, usize)>,
    url: String,
    format: StreamOutputFormat,
    quality: StreamQualitySelection,
    direct_play: bool,
    search_type: u8,
    reopen_collection_page: Option<usize>,
    reopen_selected_label: Option<String>,
    previous_input: Option<String>,
    previous_collection_page: Option<usize>,
    previous_selected_label: Option<String>,
}

#[derive(Clone)]
struct StreamAudioTrack {
    format_id: String,
    label: String,
}

#[derive(Clone)]
struct YtdlpAuthCredentials {
    username: String,
    password: String,
}

struct YtdlpDownloadAttempt {
    primary_path: Option<PathBuf>,
    stderr_capture: String,
    stalled: bool,
}

struct YtdlpDownloadRequest<'a> {
    parent: HWND,
    progress: HWND,
    language: Language,
    ytdlp_path: &'a Path,
    url: &'a str,
    cache_dir: &'a Path,
    prefix: &'a str,
    output_template: &'a Path,
    dialog_data: &'a StreamDialogResult,
    selected_audio_format: Option<&'a str>,
    prefer_video: bool,
    ytdlp_debug: bool,
    credentials: Option<&'a YtdlpAuthCredentials>,
}

#[derive(Clone)]
struct StreamSaveContext {
    url: String,
    title: Option<String>,
    dialog_data: StreamDialogResult,
    selected_audio_format: Option<String>,
    prefer_video: bool,
    ytdlp_path: PathBuf,
    credentials: Option<YtdlpAuthCredentials>,
}

struct StreamDialogInit {
    dailyemotion: bool,
    parent: HWND,
    language: Language,
    default_format: StreamOutputFormat,
    result: Arc<Mutex<Option<StreamDialogResult>>>,
}

const STREAM_ID_SEARCH_TYPE: usize = 8910;

struct StreamDialogState {
    dailyemotion: bool,
    search_type_combo: HWND,
    parent: HWND,
    language: Language,
    url_edit: HWND,
    favorites_combo: HWND,
    favorites: Vec<StreamFavorite>,
    default_save_format: StreamOutputFormat,
    open_comments_button: HWND,
    ok_button: HWND,
    result: Arc<Mutex<Option<StreamDialogResult>>>,
}

fn capture_stream_dialog_result(state: &StreamDialogState) -> StreamDialogResult {
    // Read the real control at submission, including accessibility selections
    // that did not send CBN_SELCHANGE. Carry it with this search so background
    // preference updates cannot replace the user's choice while it starts.
    let search_type = unsafe {
        SendMessageW(state.search_type_combo, CB_GETCURSEL, WPARAM(0), LPARAM(0))
            .0
            .clamp(0, 5) as u8
    };
    with_state(state.parent, |app| {
        if !state.dailyemotion && app.settings.sonartube_search_type != search_type {
            app.settings.sonartube_search_type = search_type;
            save_settings(app.settings.clone());
        }
    });
    StreamDialogResult {
        favorite_media_action: None,
        url: current_stream_dialog_input(state),
        format: state.default_save_format,
        quality: StreamQualitySelection::Original,
        direct_play: true,
        search_type,
        reopen_collection_page: None,
        reopen_selected_label: None,
        previous_input: None,
        previous_collection_page: None,
        previous_selected_label: None,
    }
}

struct StreamSaveOptionsInit {
    parent: HWND,
    language: Language,
    initial: PlaylistDownloadOptions,
    result: Arc<Mutex<Option<PlaylistDownloadOptions>>>,
}

struct StreamSaveOptionsState {
    parent: HWND,
    language: Language,
    format_combo: HWND,
    quality_combo: HWND,
    result: Arc<Mutex<Option<PlaylistDownloadOptions>>>,
}

type DependentComboLoader = Arc<dyn Fn(usize) -> Result<Vec<String>, String> + Send + Sync>;

struct DependentComboOptions {
    label: String,
    load: DependentComboLoader,
    result: Arc<Mutex<Option<usize>>>,
}

struct StreamTrackDialogInit {
    parent: HWND,
    language: Language,
    label: String,
    options: Vec<String>,
    default_selection: usize,
    result: Arc<Mutex<Option<usize>>>,
    dependent: Option<DependentComboOptions>,
}

struct StreamTrackDialogState {
    dependent_combo: HWND,
    dependent_options: Vec<String>,
    dependent_receiver: Option<std::sync::mpsc::Receiver<Result<Vec<String>, String>>>,
    parent: HWND,
    language: Language,
    combo: HWND,
    ok_button: HWND,
    options: Vec<String>,
    result: Arc<Mutex<Option<usize>>>,
    dependent: Option<DependentComboOptions>,
}

impl StreamOutputFormat {
    fn as_audio_convert_settings(
        self,
        quality: StreamQualitySelection,
    ) -> Option<crate::ffmpeg_export::ConvertAudioSettings> {
        use crate::ffmpeg_export::{
            ConvertAudioFormat as F, ConvertAudioQuality as Q, ConvertAudioSettings,
        };
        match self {
            StreamOutputFormat::Mp3 => Some(ConvertAudioSettings {
                format: F::Mp3,
                quality: match quality {
                    StreamQualitySelection::BitrateKbps(kbps) => Q::BitrateKbps(kbps),
                    StreamQualitySelection::Original => Q::None,
                    _ => Q::BitrateKbps(192),
                },
            }),
            StreamOutputFormat::M4a => Some(ConvertAudioSettings {
                format: F::Aac,
                quality: Q::BitrateKbps(192),
            }),
            StreamOutputFormat::Opus => Some(ConvertAudioSettings {
                format: F::Opus,
                quality: Q::BitrateKbps(160),
            }),
            StreamOutputFormat::Ogg => Some(ConvertAudioSettings {
                format: F::Ogg,
                quality: Q::OggQuality(6),
            }),
            StreamOutputFormat::Flac => Some(ConvertAudioSettings {
                format: F::Flac,
                quality: Q::FlacCompression(5),
            }),
            StreamOutputFormat::Wav => Some(ConvertAudioSettings {
                format: F::Wav,
                quality: Q::None,
            }),
            StreamOutputFormat::Auto | StreamOutputFormat::Mp4 | StreamOutputFormat::Webm => None,
        }
    }

    fn extension(self) -> Option<&'static str> {
        match self {
            StreamOutputFormat::Mp3 => Some("mp3"),
            StreamOutputFormat::M4a => Some("m4a"),
            StreamOutputFormat::Opus => Some("opus"),
            StreamOutputFormat::Ogg => Some("ogg"),
            StreamOutputFormat::Wav => Some("wav"),
            StreamOutputFormat::Flac => Some("flac"),
            StreamOutputFormat::Mp4 => Some("mp4"),
            StreamOutputFormat::Webm => Some("webm"),
            StreamOutputFormat::Auto => None,
        }
    }

    fn from_settings_value(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "mp4" => StreamOutputFormat::Mp4,
            "webm" => StreamOutputFormat::Webm,
            "mp3" => StreamOutputFormat::Mp3,
            "m4a" => StreamOutputFormat::M4a,
            "opus" => StreamOutputFormat::Opus,
            "ogg" => StreamOutputFormat::Ogg,
            "wav" => StreamOutputFormat::Wav,
            "flac" => StreamOutputFormat::Flac,
            _ => StreamOutputFormat::Auto,
        }
    }

    fn settings_value(self) -> &'static str {
        match self {
            StreamOutputFormat::Auto => "auto",
            StreamOutputFormat::Mp4 => "mp4",
            StreamOutputFormat::Webm => "webm",
            StreamOutputFormat::Mp3 => "mp3",
            StreamOutputFormat::M4a => "m4a",
            StreamOutputFormat::Opus => "opus",
            StreamOutputFormat::Ogg => "ogg",
            StreamOutputFormat::Wav => "wav",
            StreamOutputFormat::Flac => "flac",
        }
    }
}

fn stream_quality_items(
    language: Language,
    format: StreamOutputFormat,
) -> Vec<(String, StreamQualitySelection)> {
    match format {
        StreamOutputFormat::Mp3 => {
            let mut items = vec![(
                i18n::tr(language, "stream_audio.quality.original"),
                StreamQualitySelection::Original,
            )];
            for kbps in [64u32, 80, 96, 128, 160, 192, 196, 224, 250, 256, 320] {
                items.push((
                    format!("{kbps} kbps"),
                    StreamQualitySelection::BitrateKbps(kbps),
                ));
            }
            items
        }
        StreamOutputFormat::Mp4 => vec![
            (
                i18n::tr(language, "stream_audio.quality.original"),
                StreamQualitySelection::Original,
            ),
            (
                i18n::tr(language, "stream_audio.quality.high"),
                StreamQualitySelection::Mp4High,
            ),
            (
                i18n::tr(language, "stream_audio.quality.medium"),
                StreamQualitySelection::Mp4Medium,
            ),
            (
                i18n::tr(language, "stream_audio.quality.low"),
                StreamQualitySelection::Mp4Low,
            ),
        ],
        _ => vec![(
            i18n::tr(language, "stream_audio.quality.original"),
            StreamQualitySelection::Original,
        )],
    }
}

fn stream_save_format_items(language: Language) -> Vec<(String, StreamOutputFormat)> {
    youtube_save_media_formats()
        .into_iter()
        .map(|format| {
            let label = if format == StreamOutputFormat::Auto {
                i18n::tr(language, "stream_audio.format.auto")
            } else {
                format.settings_value().to_ascii_uppercase()
            };
            (label, format)
        })
        .collect()
}

fn normalized_stream_save_format(
    format: StreamOutputFormat,
    prefer_video: bool,
) -> StreamOutputFormat {
    if !prefer_video && matches!(format, StreamOutputFormat::Mp4 | StreamOutputFormat::Webm) {
        return StreamOutputFormat::Mp3;
    }
    if youtube_save_media_formats().contains(&format) {
        format
    } else if prefer_video {
        StreamOutputFormat::Mp4
    } else {
        StreamOutputFormat::Mp3
    }
}

fn matching_stream_quality(
    format: StreamOutputFormat,
    previous_format: StreamOutputFormat,
    previous_quality: StreamQualitySelection,
) -> StreamQualitySelection {
    if format != previous_format {
        return StreamQualitySelection::Original;
    }
    match (format, previous_quality) {
        (StreamOutputFormat::Mp3, StreamQualitySelection::Original)
        | (StreamOutputFormat::Mp3, StreamQualitySelection::BitrateKbps(_))
        | (StreamOutputFormat::Mp4, StreamQualitySelection::Original)
        | (StreamOutputFormat::Mp4, StreamQualitySelection::Mp4High)
        | (StreamOutputFormat::Mp4, StreamQualitySelection::Mp4Medium)
        | (StreamOutputFormat::Mp4, StreamQualitySelection::Mp4Low) => previous_quality,
        (_, StreamQualitySelection::Original) => StreamQualitySelection::Original,
        _ => StreamQualitySelection::Original,
    }
}

fn set_combo_selection_for_quality(
    combo: HWND,
    language: Language,
    format: StreamOutputFormat,
    preferred: StreamQualitySelection,
) {
    crate::send_message_w_safe(combo, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
    let items = stream_quality_items(language, format);
    for (label, _) in &items {
        let wide = to_wide(label);
        crate::send_message_w_safe(
            combo,
            CB_ADDSTRING,
            WPARAM(0),
            LPARAM(wide.as_ptr() as isize),
        );
    }
    let selected = items
        .iter()
        .position(|(_, quality)| *quality == preferred)
        .unwrap_or(0);
    crate::send_message_w_safe(combo, CB_SETCURSEL, WPARAM(selected), LPARAM(0));
}

fn selected_stream_format_from_combo(
    combo: HWND,
    formats: &[(String, StreamOutputFormat)],
    fallback: StreamOutputFormat,
) -> StreamOutputFormat {
    let index = crate::send_message_w_safe(combo, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
    formats
        .get(index.max(0) as usize)
        .map(|(_, format)| *format)
        .unwrap_or(fallback)
}

fn selected_stream_quality_from_combo(
    combo: HWND,
    language: Language,
    format: StreamOutputFormat,
) -> StreamQualitySelection {
    let index = crate::send_message_w_safe(combo, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
    stream_quality_items(language, format)
        .get(index.max(0) as usize)
        .map(|(_, quality)| *quality)
        .unwrap_or(StreamQualitySelection::Original)
}

fn persist_stream_save_format(parent: HWND, format: StreamOutputFormat) {
    if !youtube_save_media_formats().contains(&format) {
        return;
    }
    let saved = with_state(parent, |state| {
        let new_value = format.settings_value().to_string();
        if state.settings.stream_audio_default_format != new_value {
            state.settings.stream_audio_default_format = new_value;
            save_settings(state.settings.clone());
        }
    });
    if saved.is_none() {
        crate::log_debug("Failed to persist stream save format preference");
    }
}

fn current_stream_dialog_input(state: &StreamDialogState) -> String {
    let url = read_edit_text(state.url_edit);
    if !url.trim().is_empty() {
        return url;
    }
    let favorite_idx =
        crate::send_message_w_safe(state.favorites_combo, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
    if favorite_idx >= 0
        && let Some(favorite) = state.favorites.get(favorite_idx as usize)
    {
        return favorite.url.clone();
    }
    String::new()
}

fn update_stream_open_comments_button(state: &StreamDialogState) {
    if state.dailyemotion {
        return;
    }
    let input = current_stream_dialog_input(state);
    let is_enabled = extract_video_id(&input).is_some() && !is_youtube_collection_url(&input);
    crate::enable_window_safe(state.open_comments_button, is_enabled);
}

fn with_stream_dialog_state<F, R>(hwnd: HWND, f: F) -> Option<R>
where
    F: FnOnce(&mut StreamDialogState) -> R,
{
    let ptr = crate::get_window_long_ptr_w_safe(hwnd, GWLP_USERDATA) as *mut StreamDialogState;
    crate::with_raw_mut_ptr_safe(ptr, f)
}

fn with_stream_track_dialog_state<F, R>(hwnd: HWND, f: F) -> Option<R>
where
    F: FnOnce(&mut StreamTrackDialogState) -> R,
{
    let ptr = crate::get_window_long_ptr_w_safe(hwnd, GWLP_USERDATA) as *mut StreamTrackDialogState;
    crate::with_raw_mut_ptr_safe(ptr, f)
}

fn with_playlist_download_selection_state<F, R>(hwnd: HWND, f: F) -> Option<R>
where
    F: FnOnce(&mut PlaylistDownloadSelectionState) -> R,
{
    let ptr = crate::get_window_long_ptr_w_safe(hwnd, GWLP_USERDATA)
        as *mut PlaylistDownloadSelectionState;
    crate::with_raw_mut_ptr_safe(ptr, f)
}

fn playlist_download_entry_is_checked(list: HWND, index: usize) -> bool {
    let state = unsafe {
        SendMessageW(
            list,
            LVM_GETITEMSTATE,
            WPARAM(index),
            LPARAM(LVIS_STATEIMAGEMASK.0 as isize),
        )
        .0 as u32
    };
    state & LVIS_STATEIMAGEMASK.0 == 2 << 12
}

pub(crate) fn playlist_download_set_entry_checked(list: HWND, index: usize, checked: bool) {
    let mut item = LVITEMW {
        state: LIST_VIEW_ITEM_STATE_FLAGS((if checked { 2 } else { 1 }) << 12),
        stateMask: LVIS_STATEIMAGEMASK,
        ..Default::default()
    };
    unsafe {
        SendMessageW(
            list,
            LVM_SETITEMSTATE,
            WPARAM(index),
            LPARAM((&mut item as *mut LVITEMW) as isize),
        );
    }
}

pub(crate) fn playlist_download_selected_indices(list: HWND) -> Vec<usize> {
    let item_count = unsafe { SendMessageW(list, LVM_GETITEMCOUNT, WPARAM(0), LPARAM(0)).0 };
    if item_count <= 0 {
        return Vec::new();
    }
    (0..item_count as usize)
        .filter(|&index| playlist_download_entry_is_checked(list, index))
        .collect()
}

pub(crate) fn playlist_download_insert_entry(list: HWND, index: usize, entry_label: &str) {
    let mut label = to_wide(entry_label);
    let mut item = LVITEMW {
        mask: LVIF_TEXT,
        iItem: index as i32,
        pszText: PWSTR(label.as_mut_ptr()),
        ..Default::default()
    };
    unsafe {
        SendMessageW(
            list,
            LVM_INSERTITEMW,
            WPARAM(0),
            LPARAM((&mut item as *mut LVITEMW) as isize),
        );
    }
    playlist_download_set_entry_checked(list, index, false);
}

fn playlist_download_focus_first_entry(list: HWND) {
    let mut item = LVITEMW {
        state: LIST_VIEW_ITEM_STATE_FLAGS(LVIS_SELECTED.0 | LVIS_FOCUSED.0),
        stateMask: LIST_VIEW_ITEM_STATE_FLAGS(LVIS_SELECTED.0 | LVIS_FOCUSED.0),
        ..Default::default()
    };
    unsafe {
        SendMessageW(
            list,
            LVM_SETITEMSTATE,
            WPARAM(0),
            LPARAM((&mut item as *mut LVITEMW) as isize),
        );
        SendMessageW(list, LVM_ENSUREVISIBLE, WPARAM(0), LPARAM(0));
    }
}

fn update_playlist_download_selection_count(state: &PlaylistDownloadSelectionState) {
    let selected = playlist_download_selected_indices(state.list).len();
    let selected_text = selected.to_string();
    let total_text = state.entry_count.to_string();
    let text = state
        .selected_count_template
        .replace("{selected}", &selected_text)
        .replace("{total}", &total_text);
    unsafe {
        let wide = to_wide(&text);
        crate::log_if_err!(SetWindowTextW(state.count_label, PCWSTR(wide.as_ptr())));
    }
}

fn playlist_download_selected_format(state: &PlaylistDownloadSelectionState) -> StreamOutputFormat {
    if state.format_combo.0 == 0 {
        return StreamOutputFormat::Mp3;
    }
    let index =
        crate::send_message_w_safe(state.format_combo, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
    state
        .formats
        .get(index.max(0) as usize)
        .copied()
        .unwrap_or(StreamOutputFormat::Mp3)
}

fn refill_playlist_download_quality(
    state: &PlaylistDownloadSelectionState,
    preferred: StreamQualitySelection,
) {
    if state.quality_combo.0 == 0 {
        return;
    }
    let format = playlist_download_selected_format(state);
    set_combo_selection_for_quality(state.quality_combo, state.language, format, preferred);
}

unsafe extern "system" fn playlist_download_selection_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        crate::panic_guard::guard(
            "playlist_download_selection_wndproc",
            || DefWindowProcW(hwnd, msg, wparam, lparam),
            || playlist_download_selection_wndproc_inner(hwnd, msg, wparam, lparam),
        )
    }
}

fn playlist_download_selection_wndproc_inner(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_CREATE => {
                let create_struct = lparam.0 as *const CREATESTRUCTW;
                let init_ptr =
                    (*create_struct).lpCreateParams as *mut PlaylistDownloadSelectionInit;
                if init_ptr.is_null() {
                    return LRESULT(0);
                }
                let init = Box::from_raw(init_ptr);
                let hfont = HFONT(crate::get_stock_object_safe(DEFAULT_GUI_FONT).0);
                let instructions = CreateWindowExW(
                    Default::default(),
                    WC_STATIC,
                    PCWSTR(to_wide(&init.instructions).as_ptr()),
                    WS_CHILD | WS_VISIBLE,
                    16,
                    14,
                    650,
                    38,
                    hwnd,
                    HMENU(0),
                    HINSTANCE(0),
                    None,
                );
                let list = CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    w!("SysListView32"),
                    PCWSTR::null(),
                    WS_CHILD
                        | WS_VISIBLE
                        | WS_TABSTOP
                        | WS_VSCROLL
                        | WINDOW_STYLE(0x0001 | 0x0004 | 0x0008 | 0x4000),
                    16,
                    58,
                    650,
                    330,
                    hwnd,
                    HMENU(PLAYLIST_DOWNLOAD_SELECT_ID_LIST as isize),
                    HINSTANCE(0),
                    None,
                );
                SendMessageW(
                    list,
                    LVM_SETEXTENDEDLISTVIEWSTYLE,
                    WPARAM(0x0000_0004 | 0x0000_0020),
                    LPARAM((0x0000_0004 | 0x0000_0020) as isize),
                );
                let mut column = LVCOLUMNW {
                    mask: LVCF_WIDTH,
                    cx: 620,
                    ..Default::default()
                };
                SendMessageW(
                    list,
                    LVM_INSERTCOLUMNW,
                    WPARAM(0),
                    LPARAM((&mut column as *mut LVCOLUMNW) as isize),
                );
                let count_label = CreateWindowExW(
                    Default::default(),
                    WC_STATIC,
                    PCWSTR::null(),
                    WS_CHILD | WS_VISIBLE,
                    16,
                    398,
                    650,
                    22,
                    hwnd,
                    HMENU(PLAYLIST_DOWNLOAD_SELECT_ID_COUNT as isize),
                    HINSTANCE(0),
                    None,
                );
                let has_format_selector = !init.format_options.is_empty();
                let (format_label, format_combo) = if has_format_selector {
                    let label = CreateWindowExW(
                        Default::default(),
                        WC_STATIC,
                        PCWSTR(
                            to_wide(&i18n::tr(init.language, "stream_audio.format_label")).as_ptr(),
                        ),
                        WS_CHILD | WS_VISIBLE,
                        16,
                        430,
                        90,
                        22,
                        hwnd,
                        HMENU(0),
                        HINSTANCE(0),
                        None,
                    );
                    let combo = CreateWindowExW(
                        WS_EX_CLIENTEDGE,
                        WC_COMBOBOXW,
                        PCWSTR::null(),
                        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
                        110,
                        426,
                        210,
                        180,
                        hwnd,
                        HMENU(PLAYLIST_DOWNLOAD_SELECT_ID_FORMAT as isize),
                        HINSTANCE(0),
                        None,
                    );
                    for (label_text, _) in &init.format_options {
                        let wide = to_wide(label_text);
                        SendMessageW(
                            combo,
                            CB_ADDSTRING,
                            WPARAM(0),
                            LPARAM(wide.as_ptr() as isize),
                        );
                    }
                    let default_index = init
                        .default_format
                        .and_then(|default_format| {
                            init.format_options
                                .iter()
                                .position(|(_, format)| *format == default_format)
                        })
                        .unwrap_or(0);
                    SendMessageW(combo, CB_SETCURSEL, WPARAM(default_index), LPARAM(0));
                    (label, combo)
                } else {
                    (HWND(0), HWND(0))
                };
                let (quality_label, quality_combo) = if has_format_selector {
                    let label = CreateWindowExW(
                        Default::default(),
                        WC_STATIC,
                        PCWSTR(
                            to_wide(&i18n::tr(init.language, "stream_audio.quality_label"))
                                .as_ptr(),
                        ),
                        WS_CHILD | WS_VISIBLE,
                        16,
                        466,
                        90,
                        22,
                        hwnd,
                        HMENU(0),
                        HINSTANCE(0),
                        None,
                    );
                    let combo = CreateWindowExW(
                        WS_EX_CLIENTEDGE,
                        WC_COMBOBOXW,
                        PCWSTR::null(),
                        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
                        110,
                        462,
                        210,
                        210,
                        hwnd,
                        HMENU(PLAYLIST_DOWNLOAD_SELECT_ID_QUALITY as isize),
                        HINSTANCE(0),
                        None,
                    );
                    let selected_format = init.default_format.unwrap_or_else(|| {
                        init.format_options
                            .first()
                            .map(|(_, format)| *format)
                            .unwrap_or(StreamOutputFormat::Mp3)
                    });
                    let preferred_quality = init
                        .default_quality
                        .unwrap_or(StreamQualitySelection::Original);
                    set_combo_selection_for_quality(
                        combo,
                        init.language,
                        selected_format,
                        preferred_quality,
                    );
                    (label, combo)
                } else {
                    (HWND(0), HWND(0))
                };
                let buttons_y = if has_format_selector { 500 } else { 430 };
                let select_all = CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(
                        to_wide(&i18n::tr(
                            init.language,
                            "stream_audio.playlist_download_select_all",
                        ))
                        .as_ptr(),
                    ),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                    16,
                    buttons_y,
                    130,
                    30,
                    hwnd,
                    HMENU(PLAYLIST_DOWNLOAD_SELECT_ID_ALL as isize),
                    HINSTANCE(0),
                    None,
                );
                let select_none = CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(
                        to_wide(&i18n::tr(
                            init.language,
                            "stream_audio.playlist_download_select_none",
                        ))
                        .as_ptr(),
                    ),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                    152,
                    buttons_y,
                    130,
                    30,
                    hwnd,
                    HMENU(PLAYLIST_DOWNLOAD_SELECT_ID_NONE as isize),
                    HINSTANCE(0),
                    None,
                );
                let download = CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(to_wide(&init.accept_label).as_ptr()),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_DEFPUSHBUTTON as u32),
                    470,
                    buttons_y,
                    94,
                    30,
                    hwnd,
                    HMENU(PLAYLIST_DOWNLOAD_SELECT_ID_DOWNLOAD as isize),
                    HINSTANCE(0),
                    None,
                );
                let cancel = CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(to_wide(&i18n::tr(init.language, "youtube.cancel")).as_ptr()),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                    572,
                    buttons_y,
                    94,
                    30,
                    hwnd,
                    HMENU(PLAYLIST_DOWNLOAD_SELECT_ID_CANCEL as isize),
                    HINSTANCE(0),
                    None,
                );
                for control in [
                    instructions,
                    list,
                    count_label,
                    format_label,
                    format_combo,
                    quality_label,
                    quality_combo,
                    select_all,
                    select_none,
                    download,
                    cancel,
                ] {
                    if control.0 != 0 && hfont.0 != 0 {
                        SendMessageW(control, WM_SETFONT, WPARAM(hfont.0 as usize), LPARAM(1));
                    }
                }
                let has_entries = !init.entries.is_empty();
                let state = Box::new(PlaylistDownloadSelectionState {
                    parent: init.parent,
                    language: init.language,
                    list,
                    count_label,
                    format_combo,
                    quality_combo,
                    formats: init
                        .format_options
                        .iter()
                        .map(|(_, format)| *format)
                        .collect(),
                    format_result: init.format_result.clone(),
                    quality_result: init.quality_result.clone(),
                    entry_count: init.entries.len(),
                    none_selected_message: init.none_selected_message.clone(),
                    selected_count_template: init.selected_count_template.clone(),
                    result: Arc::clone(&init.result),
                });
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
                for (index, entry) in init.entries.iter().enumerate() {
                    playlist_download_insert_entry(list, index, entry);
                }
                if has_entries {
                    playlist_download_focus_first_entry(list);
                }
                if with_playlist_download_selection_state(hwnd, |state| {
                    update_playlist_download_selection_count(state);
                })
                .is_none()
                {
                    crate::log_debug("Failed to initialize playlist download selection count");
                }
                SetFocus(list);
                LRESULT(0)
            }
            WM_COMMAND => {
                let cmd_id = wparam.0 & 0xffff;
                let notify_code = (wparam.0 >> 16) & 0xffff;
                if cmd_id == PLAYLIST_DOWNLOAD_SELECT_ID_FORMAT
                    && notify_code == CBN_SELCHANGE as usize
                {
                    if with_playlist_download_selection_state(hwnd, |state| {
                        refill_playlist_download_quality(state, StreamQualitySelection::Original);
                    })
                    .is_none()
                    {
                        crate::log_debug("Failed to refresh playlist download quality combo");
                    }
                    return LRESULT(0);
                }
                if cmd_id == PLAYLIST_DOWNLOAD_SELECT_ID_ALL {
                    if with_playlist_download_selection_state(hwnd, |state| {
                        for index in 0..state.entry_count {
                            playlist_download_set_entry_checked(state.list, index, true);
                        }
                        update_playlist_download_selection_count(state);
                        SetFocus(state.list);
                    })
                    .is_none()
                    {
                        crate::log_debug("Failed to select all playlist download entries");
                    }
                    return LRESULT(0);
                }
                if cmd_id == PLAYLIST_DOWNLOAD_SELECT_ID_NONE {
                    if with_playlist_download_selection_state(hwnd, |state| {
                        for index in 0..state.entry_count {
                            playlist_download_set_entry_checked(state.list, index, false);
                        }
                        update_playlist_download_selection_count(state);
                        SetFocus(state.list);
                    })
                    .is_none()
                    {
                        crate::log_debug("Failed to clear playlist download selection");
                    }
                    return LRESULT(0);
                }
                if cmd_id == PLAYLIST_DOWNLOAD_SELECT_ID_DOWNLOAD || cmd_id == 1 {
                    let accepted = with_playlist_download_selection_state(hwnd, |state| {
                        let selected = playlist_download_selected_indices(state.list);
                        if selected.is_empty() {
                            show_error(hwnd, state.language, &state.none_selected_message);
                            SetFocus(state.list);
                            return false;
                        }
                        if state.format_combo.0 != 0 {
                            let selected_format = playlist_download_selected_format(state);
                            if let Some(format_result) = state.format_result.as_ref() {
                                *format_result.lock().unwrap_or_else(|err| err.into_inner()) =
                                    Some(selected_format);
                            }
                            if let Some(quality_result) = state.quality_result.as_ref() {
                                let selected_quality = selected_stream_quality_from_combo(
                                    state.quality_combo,
                                    state.language,
                                    selected_format,
                                );
                                *quality_result.lock().unwrap_or_else(|err| err.into_inner()) =
                                    Some(selected_quality);
                            }
                        }
                        *state.result.lock().unwrap_or_else(|err| err.into_inner()) =
                            Some(selected);
                        true
                    })
                    .unwrap_or(false);
                    if accepted {
                        crate::log_if_err!(PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)));
                    }
                    return LRESULT(0);
                }
                if cmd_id == PLAYLIST_DOWNLOAD_SELECT_ID_CANCEL || cmd_id == 2 {
                    crate::log_if_err!(PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)));
                    return LRESULT(0);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_NOTIFY => {
                if lparam.0 != 0 {
                    let change = &*(lparam.0 as *const NMLISTVIEW);
                    if change.hdr.idFrom == PLAYLIST_DOWNLOAD_SELECT_ID_LIST
                        && change.hdr.code == LVN_ITEMCHANGED
                        && (change.uOldState ^ change.uNewState) & LVIS_STATEIMAGEMASK.0 != 0
                    {
                        if with_playlist_download_selection_state(hwnd, |state| {
                            update_playlist_download_selection_count(state);
                        })
                        .is_none()
                        {
                            crate::log_debug(
                                "Failed to update native playlist checkbox selection count",
                            );
                        }
                        return LRESULT(0);
                    }
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_KEYDOWN => {
                if wparam.0 as u32 == VK_ESCAPE.0 as u32 {
                    crate::log_if_err!(PostMessageW(
                        hwnd,
                        WM_COMMAND,
                        WPARAM(PLAYLIST_DOWNLOAD_SELECT_ID_CANCEL),
                        LPARAM(0),
                    ));
                    return LRESULT(0);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_CLOSE => {
                crate::log_if_err!(crate::destroy_window_safe(hwnd));
                LRESULT(0)
            }
            WM_DESTROY => {
                if with_playlist_download_selection_state(hwnd, |state| {
                    EnableWindow(state.parent, true);
                    let accepted = state
                        .result
                        .lock()
                        .unwrap_or_else(|err| err.into_inner())
                        .is_some();
                    if !accepted {
                        SetForegroundWindow(state.parent);
                    }
                })
                .is_none()
                {
                    crate::log_debug("Failed to access playlist download selection state");
                }
                LRESULT(0)
            }
            WM_NCDESTROY => {
                let ptr =
                    GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PlaylistDownloadSelectionState;
                if !ptr.is_null() {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    let _unused = Box::from_raw(ptr);
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn choose_checkbox_selection_entries_internal(
    parent: HWND,
    language: Language,
    text: CheckboxSelectionDialogText,
    entries: Vec<String>,
    format_options: Vec<(String, StreamOutputFormat)>,
    default_format: Option<StreamOutputFormat>,
    default_quality: Option<StreamQualitySelection>,
) -> Option<(
    Vec<usize>,
    Option<StreamOutputFormat>,
    Option<StreamQualitySelection>,
)> {
    if entries.is_empty() {
        return None;
    }
    let hinstance = HINSTANCE(crate::get_module_handle_raw_default());
    let class_name = to_wide(PLAYLIST_DOWNLOAD_SELECT_CLASS_NAME);
    let wc = windows::Win32::UI::WindowsAndMessaging::WNDCLASSW {
        hCursor: windows::Win32::UI::WindowsAndMessaging::HCURSOR(unsafe {
            LoadCursorW(None, IDC_ARROW).unwrap_or_default().0
        }),
        hInstance: hinstance,
        lpszClassName: PCWSTR(class_name.as_ptr()),
        lpfnWndProc: Some(playlist_download_selection_wndproc),
        hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as isize),
        ..Default::default()
    };
    unsafe {
        RegisterClassW(&wc);
    }
    let result = Arc::new(Mutex::new(None));
    let format_result: Option<PlaylistDownloadFormatResult> = if format_options.is_empty() {
        None
    } else {
        Some(Arc::new(Mutex::new(None)))
    };
    let quality_result: Option<PlaylistDownloadQualityResult> = if format_options.is_empty() {
        None
    } else {
        Some(Arc::new(Mutex::new(None)))
    };
    let has_format_selector = format_result.is_some();
    let CheckboxSelectionDialogText {
        title,
        instructions,
        accept_label,
        none_selected_message,
        selected_count_template,
    } = text;
    let init = Box::new(PlaylistDownloadSelectionInit {
        parent,
        language,
        entries,
        instructions,
        accept_label,
        none_selected_message,
        selected_count_template,
        format_options,
        default_format,
        default_quality,
        format_result: format_result.clone(),
        quality_result: quality_result.clone(),
        result: Arc::clone(&result),
    });
    let title = to_wide(&title);
    let init_ptr = Box::into_raw(init);
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_CONTROLPARENT | WS_EX_DLGMODALFRAME,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            700,
            if has_format_selector { 600 } else { 520 },
            parent,
            HMENU(0),
            hinstance,
            Some(init_ptr.cast()),
        )
    };
    if hwnd.0 == 0 {
        unsafe {
            let _unused_init = Box::from_raw(init_ptr);
        }
        return None;
    }
    unsafe {
        EnableWindow(parent, false);
    }
    pin_stream_modal_window(hwnd);
    let mut msg = MSG::default();
    loop {
        if !crate::is_window_handle_valid(hwnd) {
            break;
        }
        let res = crate::get_message_w_safe(&mut msg, HWND(0), 0, 0);
        if res.0 == 0 || res.0 == -1 {
            break;
        }
        unsafe {
            if IsDialogMessageW(hwnd, &msg).as_bool() {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    if crate::is_window_handle_valid(hwnd) {
        crate::log_if_err!(crate::destroy_window_safe(hwnd));
    }
    unsafe {
        EnableWindow(parent, true);
    }
    let selected = {
        let guard = result.lock().unwrap_or_else(|err| err.into_inner());
        guard.clone()
    }?;
    let selected_format = format_result
        .and_then(|format_result| *format_result.lock().unwrap_or_else(|err| err.into_inner()));
    let selected_quality = quality_result
        .and_then(|quality_result| *quality_result.lock().unwrap_or_else(|err| err.into_inner()));
    Some((selected, selected_format, selected_quality))
}

pub(crate) fn choose_checkbox_selection_entries(
    parent: HWND,
    language: Language,
    text: CheckboxSelectionDialogText,
    entries: Vec<String>,
) -> Option<Vec<usize>> {
    choose_checkbox_selection_entries_internal(
        parent,
        language,
        text,
        entries,
        Vec::new(),
        None,
        None,
    )
    .map(|(selected, _, _)| selected)
}

fn choose_playlist_download_entries(
    parent: HWND,
    language: Language,
    entries: Vec<StreamCollectionEntry>,
    options: PlaylistDownloadOptions,
) -> Option<(Vec<usize>, PlaylistDownloadOptions)> {
    let display_entries = entries
        .into_iter()
        .map(|entry| format!("{}. {}", entry.position, entry.label))
        .collect();
    let format_options = stream_save_format_items(language);
    let default_format = if youtube_save_media_formats().contains(&options.format) {
        options.format
    } else {
        StreamOutputFormat::Mp3
    };
    let default_quality = youtube_context_quality_for_format(default_format, options);
    let (selected, format, quality) = choose_checkbox_selection_entries_internal(
        parent,
        language,
        CheckboxSelectionDialogText {
            title: i18n::tr(language, "stream_audio.playlist_download_title"),
            instructions: i18n::tr(language, "stream_audio.playlist_download_instructions"),
            accept_label: i18n::tr(language, "stream_audio.playlist_download_button"),
            none_selected_message: i18n::tr(
                language,
                "stream_audio.playlist_download_none_selected",
            ),
            selected_count_template: i18n::tr(
                language,
                "stream_audio.playlist_download_selected_count",
            ),
        },
        display_entries,
        format_options,
        Some(default_format),
        Some(default_quality),
    )?;
    let format = format.unwrap_or(default_format);
    let quality = quality.unwrap_or_else(|| youtube_context_quality_for_format(format, options));
    Some((selected, PlaylistDownloadOptions { format, quality }))
}

fn selected_stream_save_options(state: &StreamSaveOptionsState) -> PlaylistDownloadOptions {
    let formats = stream_save_format_items(state.language);
    let format =
        selected_stream_format_from_combo(state.format_combo, &formats, StreamOutputFormat::Mp3);
    let quality = selected_stream_quality_from_combo(state.quality_combo, state.language, format);
    PlaylistDownloadOptions { format, quality }
}

fn refill_stream_save_options_quality(
    state: &StreamSaveOptionsState,
    preferred: StreamQualitySelection,
) {
    let formats = stream_save_format_items(state.language);
    let format =
        selected_stream_format_from_combo(state.format_combo, &formats, StreamOutputFormat::Mp3);
    set_combo_selection_for_quality(state.quality_combo, state.language, format, preferred);
}

unsafe extern "system" fn stream_save_options_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        crate::panic_guard::guard(
            "stream_save_options_wndproc",
            || DefWindowProcW(hwnd, msg, wparam, lparam),
            || stream_save_options_wndproc_inner(hwnd, msg, wparam, lparam),
        )
    }
}

fn stream_save_options_wndproc_inner(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_CREATE => {
                let create_struct = lparam.0 as *const CREATESTRUCTW;
                let init_ptr = (*create_struct).lpCreateParams as *mut StreamSaveOptionsInit;
                if init_ptr.is_null() {
                    return LRESULT(0);
                }
                let init = Box::from_raw(init_ptr);
                let hfont = with_state(init.parent, |state| state.hfont).unwrap_or(HFONT(0));
                let format_label = CreateWindowExW(
                    Default::default(),
                    WC_STATIC,
                    PCWSTR(to_wide(&i18n::tr(init.language, "stream_audio.format_label")).as_ptr()),
                    WS_CHILD | WS_VISIBLE,
                    16,
                    20,
                    96,
                    22,
                    hwnd,
                    HMENU(0),
                    HINSTANCE(0),
                    None,
                );
                let format_combo = CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    WC_COMBOBOXW,
                    PCWSTR::null(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
                    120,
                    16,
                    260,
                    190,
                    hwnd,
                    HMENU(STREAM_SAVE_OPTIONS_ID_FORMAT as isize),
                    HINSTANCE(0),
                    None,
                );
                let quality_label = CreateWindowExW(
                    Default::default(),
                    WC_STATIC,
                    PCWSTR(
                        to_wide(&i18n::tr(init.language, "stream_audio.quality_label")).as_ptr(),
                    ),
                    WS_CHILD | WS_VISIBLE,
                    16,
                    56,
                    96,
                    22,
                    hwnd,
                    HMENU(0),
                    HINSTANCE(0),
                    None,
                );
                let quality_combo = CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    WC_COMBOBOXW,
                    PCWSTR::null(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
                    120,
                    52,
                    260,
                    220,
                    hwnd,
                    HMENU(STREAM_SAVE_OPTIONS_ID_QUALITY as isize),
                    HINSTANCE(0),
                    None,
                );
                let save_button = CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(
                        to_wide(&youtube_context_menu_label(
                            init.language,
                            "playback.download_episode",
                        ))
                        .as_ptr(),
                    ),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_DEFPUSHBUTTON as u32),
                    196,
                    96,
                    116,
                    30,
                    hwnd,
                    HMENU(STREAM_SAVE_OPTIONS_ID_SAVE as isize),
                    HINSTANCE(0),
                    None,
                );
                let cancel_button = CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(to_wide(&i18n::tr(init.language, "youtube.cancel")).as_ptr()),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                    320,
                    96,
                    96,
                    30,
                    hwnd,
                    HMENU(STREAM_SAVE_OPTIONS_ID_CANCEL as isize),
                    HINSTANCE(0),
                    None,
                );
                for control in [
                    format_label,
                    format_combo,
                    quality_label,
                    quality_combo,
                    save_button,
                    cancel_button,
                ] {
                    if control.0 != 0 && hfont.0 != 0 {
                        SendMessageW(control, WM_SETFONT, WPARAM(hfont.0 as usize), LPARAM(1));
                    }
                }

                let formats = stream_save_format_items(init.language);
                for (label, _) in &formats {
                    let wide = to_wide(label);
                    SendMessageW(
                        format_combo,
                        CB_ADDSTRING,
                        WPARAM(0),
                        LPARAM(wide.as_ptr() as isize),
                    );
                }
                let default_index = formats
                    .iter()
                    .position(|(_, format)| *format == init.initial.format)
                    .unwrap_or(0);
                SendMessageW(format_combo, CB_SETCURSEL, WPARAM(default_index), LPARAM(0));
                set_combo_selection_for_quality(
                    quality_combo,
                    init.language,
                    init.initial.format,
                    init.initial.quality,
                );

                let state = Box::new(StreamSaveOptionsState {
                    parent: init.parent,
                    language: init.language,
                    format_combo,
                    quality_combo,
                    result: init.result.clone(),
                });
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
                SetFocus(format_combo);
                LRESULT(0)
            }
            WM_COMMAND => {
                let cmd_id = wparam.0 & 0xffff;
                let notify_code = (wparam.0 >> 16) & 0xffff;
                if cmd_id == STREAM_SAVE_OPTIONS_ID_FORMAT && notify_code == CBN_SELCHANGE as usize
                {
                    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut StreamSaveOptionsState;
                    if !ptr.is_null() {
                        refill_stream_save_options_quality(&*ptr, StreamQualitySelection::Original);
                    }
                    return LRESULT(0);
                }
                if cmd_id == STREAM_SAVE_OPTIONS_ID_SAVE {
                    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut StreamSaveOptionsState;
                    if !ptr.is_null() {
                        let state = &*ptr;
                        *state.result.lock().unwrap_or_else(|err| err.into_inner()) =
                            Some(selected_stream_save_options(state));
                    }
                    crate::log_if_err!(PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)));
                    return LRESULT(0);
                }
                if cmd_id == STREAM_SAVE_OPTIONS_ID_CANCEL || cmd_id == 2 {
                    crate::log_if_err!(PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)));
                    return LRESULT(0);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_KEYDOWN => {
                if wparam.0 as u32 == VK_ESCAPE.0 as u32 {
                    crate::log_if_err!(PostMessageW(
                        hwnd,
                        WM_COMMAND,
                        WPARAM(STREAM_SAVE_OPTIONS_ID_CANCEL),
                        LPARAM(0),
                    ));
                    return LRESULT(0);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_CLOSE => {
                crate::log_if_err!(crate::destroy_window_safe(hwnd));
                LRESULT(0)
            }
            WM_DESTROY => {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut StreamSaveOptionsState;
                if !ptr.is_null() {
                    let state = &*ptr;
                    EnableWindow(state.parent, true);
                    let accepted = state
                        .result
                        .lock()
                        .unwrap_or_else(|err| err.into_inner())
                        .is_some();
                    if !accepted {
                        SetForegroundWindow(state.parent);
                    }
                }
                LRESULT(0)
            }
            WM_NCDESTROY => {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut StreamSaveOptionsState;
                if !ptr.is_null() {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    let _unused = Box::from_raw(ptr);
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn choose_stream_save_options(
    parent: HWND,
    language: Language,
    initial: PlaylistDownloadOptions,
) -> Option<PlaylistDownloadOptions> {
    let hinstance = HINSTANCE(crate::get_module_handle_raw_default());
    let class_name = to_wide(STREAM_SAVE_OPTIONS_CLASS_NAME);
    let wc = windows::Win32::UI::WindowsAndMessaging::WNDCLASSW {
        hCursor: windows::Win32::UI::WindowsAndMessaging::HCURSOR(unsafe {
            LoadCursorW(None, IDC_ARROW).unwrap_or_default().0
        }),
        hInstance: hinstance,
        lpszClassName: PCWSTR(class_name.as_ptr()),
        lpfnWndProc: Some(stream_save_options_wndproc),
        hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as isize),
        ..Default::default()
    };
    unsafe {
        RegisterClassW(&wc);
    }
    let result = Arc::new(Mutex::new(None));
    let init = Box::new(StreamSaveOptionsInit {
        parent,
        language,
        initial,
        result: Arc::clone(&result),
    });
    let title = to_wide(&youtube_context_menu_label(
        language,
        "playback.download_episode",
    ));
    let init_ptr = Box::into_raw(init);
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_CONTROLPARENT | WS_EX_DLGMODALFRAME,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            450,
            190,
            parent,
            HMENU(0),
            hinstance,
            Some(init_ptr.cast()),
        )
    };
    if hwnd.0 == 0 {
        unsafe {
            let _unused_init = Box::from_raw(init_ptr);
        }
        return None;
    }
    unsafe {
        EnableWindow(parent, false);
    }
    pin_stream_modal_window(hwnd);
    let mut msg = MSG::default();
    loop {
        if !crate::is_window_handle_valid(hwnd) {
            break;
        }
        let res = crate::get_message_w_safe(&mut msg, HWND(0), 0, 0);
        if res.0 == 0 || res.0 == -1 {
            break;
        }
        unsafe {
            if IsDialogMessageW(hwnd, &msg).as_bool() {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    if crate::is_window_handle_valid(hwnd) {
        crate::log_if_err!(crate::destroy_window_safe(hwnd));
    }
    unsafe {
        EnableWindow(parent, true);
    }
    *result.lock().unwrap_or_else(|err| err.into_inner())
}

unsafe extern "system" fn stream_dialog_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        crate::panic_guard::guard(
            "stream_dialog_wndproc",
            || DefWindowProcW(hwnd, msg, wparam, lparam),
            || stream_dialog_wndproc_inner(hwnd, msg, wparam, lparam),
        )
    }
}

fn stream_dialog_wndproc_inner(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_CREATE => {
                let create_struct = lparam.0 as *const CREATESTRUCTW;
                let init_ptr = (*create_struct).lpCreateParams as *mut StreamDialogInit;
                if init_ptr.is_null() {
                    return LRESULT(0);
                }
                let init = Box::from_raw(init_ptr);
                let hfont = with_state(init.parent, |state| state.hfont).unwrap_or(HFONT(0));

                let url_label = CreateWindowExW(
                    Default::default(),
                    WC_STATIC,
                    PCWSTR(
                        to_wide(&i18n::tr(
                            init.language,
                            if init.dailyemotion {
                                "dailyemotion.input"
                            } else {
                                "stream_audio.url_label"
                            },
                        ))
                        .as_ptr(),
                    ),
                    WS_CHILD | WS_VISIBLE,
                    16,
                    18,
                    90,
                    20,
                    hwnd,
                    HMENU(0),
                    HINSTANCE(0),
                    None,
                );
                let url_edit = CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    w!("EDIT"),
                    PCWSTR::null(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                    110,
                    16,
                    330,
                    22,
                    hwnd,
                    HMENU(STREAM_ID_URL as isize),
                    HINSTANCE(0),
                    None,
                );
                let favorites_label = CreateWindowExW(
                    Default::default(),
                    WC_STATIC,
                    PCWSTR(
                        to_wide(&tr_or(
                            init.language,
                            "stream_audio.favorites_label",
                            "Favorites:",
                        ))
                        .as_ptr(),
                    ),
                    WS_CHILD | WS_VISIBLE,
                    16,
                    50,
                    90,
                    20,
                    hwnd,
                    HMENU(0),
                    HINSTANCE(0),
                    None,
                );
                let favorites_combo = CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    WC_COMBOBOXW,
                    PCWSTR::null(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
                    110,
                    48,
                    330,
                    180,
                    hwnd,
                    HMENU(STREAM_ID_FAVORITES as isize),
                    HINSTANCE(0),
                    None,
                );
                let search_type_label = CreateWindowExW(
                    Default::default(),
                    WC_STATIC,
                    PCWSTR(to_wide(&i18n::tr(init.language, "stream_audio.search_type")).as_ptr()),
                    WS_CHILD | WS_VISIBLE,
                    16,
                    84,
                    90,
                    28,
                    hwnd,
                    HMENU(0),
                    HINSTANCE(0),
                    None,
                );
                let search_type_combo = CreateWindowExW(
                    Default::default(),
                    WC_COMBOBOXW,
                    PCWSTR::null(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
                    110,
                    82,
                    330,
                    180,
                    hwnd,
                    HMENU(STREAM_ID_SEARCH_TYPE as isize),
                    HINSTANCE(0),
                    None,
                );
                for key in if init.dailyemotion {
                    &["videos", "channels"][..]
                } else {
                    &[
                        "all",
                        "videos",
                        "playlists",
                        "channels",
                        "courses",
                        "podcasts",
                    ][..]
                } {
                    SendMessageW(
                        search_type_combo,
                        CB_ADDSTRING,
                        WPARAM(0),
                        LPARAM(
                            to_wide(&i18n::tr(
                                init.language,
                                &format!("stream_audio.search_{key}"),
                            ))
                            .as_ptr() as isize,
                        ),
                    );
                }
                let selected_type =
                    with_state(init.parent, |state| state.settings.sonartube_search_type)
                        .unwrap_or(0)
                        .min(5);
                SendMessageW(
                    search_type_combo,
                    CB_SETCURSEL,
                    WPARAM(if init.dailyemotion {
                        0
                    } else {
                        selected_type as usize
                    }),
                    LPARAM(0),
                );
                let open_comments_button = CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(
                        to_wide(&i18n::tr(
                            init.language,
                            if init.dailyemotion {
                                "dailyemotion.recent"
                            } else {
                                "stream_audio.open_comments"
                            },
                        ))
                        .as_ptr(),
                    ),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                    110,
                    120,
                    160,
                    28,
                    hwnd,
                    HMENU(STREAM_ID_OPEN_COMMENTS as isize),
                    HINSTANCE(0),
                    None,
                );
                let ok_button = CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(to_wide(&i18n::tr(init.language, "youtube.ok")).as_ptr()),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_DEFPUSHBUTTON as u32),
                    350,
                    120,
                    90,
                    28,
                    hwnd,
                    HMENU(STREAM_ID_OK as isize),
                    HINSTANCE(0),
                    None,
                );
                let cancel_button = CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(to_wide(&i18n::tr(init.language, "youtube.cancel")).as_ptr()),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                    350,
                    152,
                    90,
                    28,
                    hwnd,
                    HMENU(STREAM_ID_CANCEL as isize),
                    HINSTANCE(0),
                    None,
                );

                for control in [
                    url_label,
                    url_edit,
                    favorites_label,
                    favorites_combo,
                    search_type_label,
                    search_type_combo,
                    open_comments_button,
                    ok_button,
                    cancel_button,
                ] {
                    if control.0 != 0 && hfont.0 != 0 {
                        SendMessageW(control, WM_SETFONT, WPARAM(hfont.0 as usize), LPARAM(1));
                    }
                }

                let favorites = if init.dailyemotion {
                    with_state(init.parent, |app| {
                        app.settings.dailyemotion_favorites.clone()
                    })
                    .unwrap_or_default()
                } else {
                    load_stream_favorites(init.parent)
                };

                let state = Box::new(StreamDialogState {
                    dailyemotion: init.dailyemotion,
                    search_type_combo,
                    parent: init.parent,
                    language: init.language,
                    url_edit,
                    favorites_combo,
                    favorites,
                    default_save_format: init.default_format,
                    open_comments_button,
                    ok_button,
                    result: init.result.clone(),
                });
                refill_stream_favorites_combo(&state, Some(0));
                update_stream_open_comments_button(&state);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
                SetFocus(url_edit);
                LRESULT(0)
            }
            WM_SETFOCUS => {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut StreamDialogState;
                if ptr.is_null() {
                    return LRESULT(0);
                }
                let state = &mut *ptr;
                SetFocus(state.url_edit);
                LRESULT(0)
            }
            WM_CONTEXTMENU => {
                let target = HWND(wparam.0 as isize);
                let handled = with_stream_dialog_state(hwnd, |state| {
                    if target.0 != 0 && target != state.favorites_combo && target != hwnd {
                        return false;
                    }
                    let selected =
                        SendMessageW(state.favorites_combo, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
                    if selected < 0 || selected as usize >= state.favorites.len() {
                        return false;
                    }
                    let menu = match CreatePopupMenu() {
                        Ok(menu) => menu,
                        Err(err) => {
                            crate::log_debug(&format!(
                                "Failed to create stream favorites context menu: {}",
                                err
                            ));
                            return false;
                        }
                    };
                    let label =
                        to_wide(&i18n::tr(state.language, "voice_panel.remove_favorite"));
                    if let Err(err) = AppendMenuW(menu, MF_STRING, 1, PCWSTR(label.as_ptr())) {
                        crate::log_debug(&format!(
                            "Failed to append stream favorites context menu item: {}",
                            err
                        ));
                        crate::log_if_err!(DestroyMenu(menu));
                        return false;
                    }
                    crate::log_if_err!(AppendMenuW(
                        menu, MF_STRING, 2,
                        PCWSTR(to_wide(&i18n::tr(state.language, "favorites.sort_alphabetically")).as_ptr()),
                    ));
                    if state.dailyemotion {
                        let favorite = &state.favorites[selected as usize];
                        if crate::dailyemotion::video_id(&favorite.url).is_some() {
                            let entry = dailyemotion_ui::video_entry(&favorite.url, &favorite.label);
                            let actions = dailyemotion_ui::video_actions(state.parent, state.language, Arc::new(vec![entry]));
                            for (index, action) in actions.iter().enumerate() {
                                crate::log_if_err!(AppendMenuW(menu, MF_STRING, 5 + index, PCWSTR(to_wide(&action.label).as_ptr())));
                            }
                        }
                        for (command,key,enabled) in [
                            (3,"rss.reorder.move_up",selected > 0),
                            (4,"rss.reorder.move_down",(selected as usize)+1 < state.favorites.len()),
                        ] {
                            if enabled {
                                let label=i18n::tr(state.language,key);
                                let label=label.split('\t').next().unwrap_or(&label);
                                crate::log_if_err!(AppendMenuW(menu, MF_STRING, command, PCWSTR(to_wide(label).as_ptr())));
                            }
                        }
                    }
                    let point = if lparam.0 == -1 {
                        let mut pt = POINT::default();
                        if let Err(err) = GetCursorPos(&mut pt) {
                            crate::log_debug(&format!(
                                "Failed to query cursor position for stream favorites context menu: {}",
                                err
                            ));
                            crate::log_if_err!(DestroyMenu(menu));
                            return false;
                        }
                        pt
                    } else {
                        POINT {
                            x: (lparam.0 as u32 & 0xFFFF) as i16 as i32,
                            y: ((lparam.0 as u32 >> 16) & 0xFFFF) as i16 as i32,
                        }
                    };
                    let command = TrackPopupMenu(
                        menu,
                        TPM_RETURNCMD | TPM_NONOTIFY,
                        point.x,
                        point.y,
                        0,
                        hwnd,
                        None,
                    );
                    crate::log_if_err!(DestroyMenu(menu));
                    if state.dailyemotion && command.0 >= 5 {
                        let mut result = capture_stream_dialog_result(state);
                        result.favorite_media_action = Some((state.favorites[selected as usize].clone(), command.0 as usize - 5));
                        *state.result.lock().unwrap_or_else(|e| e.into_inner()) = Some(result);
                        crate::log_if_err!(PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)));
                        return true;
                    }
                    if state.dailyemotion && matches!(command.0,3|4) {
                        let from=selected as usize;
                        let to=if command.0==3 {from.checked_sub(1)} else {from.checked_add(1)};
                        if let Some(to)=to.filter(|to|*to<state.favorites.len()){
                            state.favorites.swap(from,to);
                            with_state(state.parent, |app|{
                                app.settings.dailyemotion_favorites=state.favorites.clone();
                                save_settings(app.settings.clone());
                            });
                            refill_stream_favorites_combo(state,Some(to));
                            SetFocus(state.favorites_combo);
                        }
                        return true;
                    }
                    if command.0 == 2 {
                        let selected_url = state.favorites[selected as usize].url.clone();
                        state.favorites.sort_by_key(|favorite| {
                            let label = if favorite.label.trim().is_empty() { &favorite.url } else { &favorite.label };
                            label.trim().to_lowercase()
                        });
                        with_state(state.parent, |app| {
                            if state.dailyemotion {app.settings.dailyemotion_favorites = state.favorites.clone();} else {app.settings.stream_favorites = state.favorites.clone();}
                            save_settings(app.settings.clone());
                        });
                        let selection = state.favorites.iter().position(|item| item.url == selected_url);
                        refill_stream_favorites_combo(state, selection);
                        SetFocus(state.favorites_combo);
                        crate::screen_reader_speak(&i18n::tr(state.language, "favorites.sorted_alphabetically"));
                        return true;
                    }
                    if command.0 != 1 {
                        return true;
                    }
                    let removed_url = state.favorites[selected as usize].url.clone();
                    state.favorites.remove(selected as usize);
                    if state.dailyemotion { with_state(state.parent, |app| {app.settings.dailyemotion_favorites = state.favorites.clone(); save_settings(app.settings.clone());}); } else {remove_stream_favorite(state.parent, &removed_url);}
                    let next_selection = if state.favorites.is_empty() {
                        None
                    } else if selected as usize >= state.favorites.len() {
                        Some(state.favorites.len() - 1)
                    } else {
                        Some(selected as usize)
                    };
                    refill_stream_favorites_combo(state, next_selection);
                    true
                })
                .unwrap_or(false);
                if handled {
                    return LRESULT(0);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_COMMAND => {
                let cmd_id = wparam.0 & 0xffff;
                let notify_code = (wparam.0 >> 16) & 0xffff;
                if cmd_id == STREAM_ID_SEARCH_TYPE && notify_code == CBN_SELCHANGE as usize {
                    with_stream_dialog_state(hwnd, |state| {
                        if state.dailyemotion {
                            return;
                        }
                        let selected = SendMessageW(
                            state.search_type_combo,
                            CB_GETCURSEL,
                            WPARAM(0),
                            LPARAM(0),
                        )
                        .0
                        .clamp(0, 5) as u8;
                        with_state(state.parent, |app| {
                            app.settings.sonartube_search_type = selected;
                            save_settings(app.settings.clone());
                        });
                    });
                    return LRESULT(0);
                }
                if cmd_id == STREAM_ID_URL && notify_code == EN_CHANGE as usize {
                    if with_stream_dialog_state(hwnd, |state| {
                        update_stream_open_comments_button(state);
                    })
                    .is_none()
                    {
                        crate::log_debug("Failed to update stream open comments button");
                    }
                    return LRESULT(0);
                }
                if cmd_id == STREAM_ID_FAVORITES && notify_code == CBN_SELCHANGE as usize {
                    if with_stream_dialog_state(hwnd, |state| {
                        update_stream_open_comments_button(state);
                    })
                    .is_none()
                    {
                        crate::log_debug("Failed to update stream open comments button");
                    }
                    return LRESULT(0);
                }
                if cmd_id == STREAM_ID_OPEN_COMMENTS {
                    if with_stream_dialog_state(hwnd, |state| {
                        if !state.dailyemotion {
                            return false;
                        }
                        let mut result = capture_stream_dialog_result(state);
                        result.url = dailyemotion_ui::RECENT.into();
                        *state.result.lock().unwrap_or_else(|e| e.into_inner()) = Some(result);
                        true
                    })
                    .unwrap_or(false)
                    {
                        crate::log_if_err!(PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)));
                        return LRESULT(0);
                    }
                    let Some((language, input)) = with_stream_dialog_state(hwnd, |state| {
                        (state.language, current_stream_dialog_input(state))
                    }) else {
                        crate::log_debug("Failed to access stream dialog state");
                        return LRESULT(0);
                    };
                    let Some(normalized_url) = normalize_youtube_input_for_download(&input) else {
                        return LRESULT(0);
                    };
                    if extract_video_id(&normalized_url).is_none()
                        || is_youtube_collection_url(&normalized_url)
                    {
                        return LRESULT(0);
                    }

                    show_youtube_comments(hwnd, language, &normalized_url, &normalized_url);
                    if with_stream_dialog_state(hwnd, |state| {
                        update_stream_open_comments_button(state);
                    })
                    .is_none()
                    {
                        crate::log_debug("Failed to refresh stream open comments button");
                    }
                    return LRESULT(0);
                }
                if cmd_id == STREAM_ID_OK || cmd_id == 1 {
                    if with_stream_dialog_state(hwnd, |state| {
                        let msg = i18n::tr(
                            state.language,
                            if state.dailyemotion {
                                "podcasts.loading"
                            } else {
                                "stream_audio.progress_downloading"
                            },
                        );
                        if !screen_reader_speak(&msg) {
                            crate::log_debug("Screen reader speak failed");
                        }
                        *state.result.lock().unwrap_or_else(|e| e.into_inner()) =
                            Some(capture_stream_dialog_result(state));
                    })
                    .is_none()
                    {
                        crate::log_debug("Failed to access stream dialog state");
                    }
                    crate::log_if_err!(PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)));
                    return LRESULT(0);
                }
                if cmd_id == STREAM_ID_CANCEL || cmd_id == 2 {
                    if with_stream_dialog_state(hwnd, |state| {
                        *state.result.lock().unwrap_or_else(|e| e.into_inner()) = None;
                    })
                    .is_none()
                    {
                        crate::log_debug("Failed to access stream dialog state");
                    }
                    crate::log_if_err!(PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)));
                    return LRESULT(0);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_KEYDOWN => {
                if wparam.0 as u32 == VK_ESCAPE.0 as u32 {
                    crate::log_if_err!(PostMessageW(
                        hwnd,
                        WM_COMMAND,
                        WPARAM(STREAM_ID_CANCEL),
                        LPARAM(0)
                    ));
                    return LRESULT(0);
                }
                if wparam.0 as u32 == VK_RETURN.0 as u32 {
                    let ok =
                        with_stream_dialog_state(hwnd, |state| state.ok_button).unwrap_or(HWND(0));
                    let favorites_combo =
                        with_stream_dialog_state(hwnd, |state| state.favorites_combo)
                            .unwrap_or(HWND(0));
                    if GetFocus() == ok || GetFocus() == favorites_combo {
                        crate::log_if_err!(PostMessageW(
                            hwnd,
                            WM_COMMAND,
                            WPARAM(STREAM_ID_OK),
                            LPARAM(0)
                        ));
                        return LRESULT(0);
                    }
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_CLOSE => {
                prepare_stream_dialog_close(hwnd);
                crate::log_if_err!(crate::destroy_window_safe(hwnd));
                LRESULT(0)
            }
            WM_DESTROY => {
                if with_stream_dialog_state(hwnd, |state| {
                    EnableWindow(state.parent, true);
                    let accepted = state
                        .result
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .is_some();
                    if !accepted {
                        SetForegroundWindow(state.parent);
                    }
                })
                .is_none()
                {
                    crate::log_debug("Failed to access stream dialog state");
                }
                LRESULT(0)
            }
            WM_NCDESTROY => {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut StreamDialogState;
                if !ptr.is_null() {
                    let _unused = Box::from_raw(ptr);
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn show_stream_dialog(
    parent: HWND,
    language: Language,
    default_format: StreamOutputFormat,
) -> Option<StreamDialogResult> {
    show_provider_dialog(parent, language, default_format, false)
}

fn show_provider_dialog(
    parent: HWND,
    language: Language,
    default_format: StreamOutputFormat,
    dailyemotion: bool,
) -> Option<StreamDialogResult> {
    if !dailyemotion && let Some(context) = take_pending_stream_reopen_context() {
        let input = context.input.unwrap_or_default();
        crate::log_debug(&format!(
            "stream transition [reopen_stream_selection]: input={} page={:?}",
            input, context.collection_page
        ));
        return Some(StreamDialogResult {
            favorite_media_action: None,
            url: input,
            format: default_format,
            quality: StreamQualitySelection::Original,
            direct_play: true,
            search_type: with_state(parent, |state| state.settings.sonartube_search_type)
                .unwrap_or(0)
                .min(5),
            reopen_collection_page: context.collection_page,
            reopen_selected_label: context.selected_label,
            previous_input: context.previous_input,
            previous_collection_page: context.previous_collection_page,
            previous_selected_label: context.previous_selected_label,
        });
    }
    let hinstance = HINSTANCE(crate::get_module_handle_raw_default());
    let class_name = to_wide(STREAM_DIALOG_CLASS_NAME);
    let wc = windows::Win32::UI::WindowsAndMessaging::WNDCLASSW {
        hCursor: windows::Win32::UI::WindowsAndMessaging::HCURSOR(unsafe {
            LoadCursorW(None, IDC_ARROW).unwrap_or_default().0
        }),
        hInstance: hinstance,
        lpszClassName: PCWSTR(class_name.as_ptr()),
        lpfnWndProc: Some(stream_dialog_wndproc),
        hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as isize),
        ..Default::default()
    };
    unsafe {
        RegisterClassW(&wc);
    }

    let result = Arc::new(Mutex::new(None));
    let init = Box::new(StreamDialogInit {
        dailyemotion,
        parent,
        language,
        default_format,
        result: Arc::clone(&result),
    });
    let title = to_wide(&if dailyemotion {
        "DailyEmotion".into()
    } else {
        i18n::tr(language, "stream_audio.prompt_title")
    });
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_CONTROLPARENT | WS_EX_DLGMODALFRAME,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            470,
            265,
            parent,
            HMENU(0),
            hinstance,
            Some(Box::into_raw(init) as *const _),
        )
    };
    if hwnd.0 == 0 {
        return None;
    }
    unsafe {
        EnableWindow(parent, false);
    }
    pin_stream_modal_window(hwnd);

    let mut msg = MSG::default();
    loop {
        if !crate::is_window_handle_valid(hwnd) {
            break;
        }
        let res = crate::get_message_w_safe(&mut msg, HWND(0), 0, 0);
        if res.0 == 0 || res.0 == -1 {
            break;
        }
        unsafe {
            if crate::handle_focused_edit_shortcut(&msg) {
                continue;
            }
            if IsDialogMessageW(hwnd, &msg).as_bool() {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    crate::watchdog::exit_modal_dialog();
    let result_value = result.lock().unwrap_or_else(|e| e.into_inner()).clone();
    unsafe {
        if result_value.is_none() {
            EnableWindow(parent, true);
            SetForegroundWindow(parent);
        } else {
            crate::log_debug(
                "stream track selection accepted: keeping parent disabled to avoid focus bounce",
            );
        }
    }
    result_value
}

fn set_pending_stream_reopen_context(context: Option<crate::YouTubeReturnContext>) {
    let mut pending = PENDING_STREAM_REOPEN_CONTEXT
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    *pending = context;
}

fn take_pending_stream_reopen_context() -> Option<crate::YouTubeReturnContext> {
    let mut pending = PENDING_STREAM_REOPEN_CONTEXT
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    pending.take()
}

struct StreamReturnContextUpdate<'a> {
    original_input: &'a str,
    collection_url: Option<&'a str>,
    collection_page: Option<usize>,
    selected_label: Option<&'a str>,
    previous_input: Option<&'a str>,
    previous_collection_page: Option<usize>,
    previous_selected_label: Option<&'a str>,
}

fn update_youtube_return_context_from_selection(
    parent: HWND,
    update: StreamReturnContextUpdate<'_>,
) {
    let return_input = update
        .collection_url
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| update.original_input.to_string());
    crate::log_debug(&format!(
        "stream transition [update_return_context_from_selection]: input={} collection_page={:?} selected_label={}",
        return_input,
        update.collection_page,
        update.selected_label.unwrap_or("")
    ));
    if crate::with_state(parent, |state| {
        state.active_youtube_return_context.input = Some(return_input);
        state.active_youtube_return_context.collection_page = update.collection_page;
        state.active_youtube_return_context.selected_label =
            update.selected_label.map(ToOwned::to_owned);
        state.active_youtube_return_context.previous_input =
            update.previous_input.map(ToOwned::to_owned);
        state.active_youtube_return_context.previous_collection_page =
            update.previous_collection_page;
        state.active_youtube_return_context.previous_selected_label =
            update.previous_selected_label.map(ToOwned::to_owned);
    })
    .is_none()
    {
        crate::log_debug("Failed to update YouTube return context from selection");
    }
}

/// Reuse SonarTube's complete opening path, including resolution and all player fallbacks.
pub(crate) fn reopen_stream_bookmark(
    parent: HWND,
    url: String,
    title: Option<String>,
    seconds: u64,
    from_sonarmusic: bool,
) {
    with_state(parent, |state| {
        state.pending_stream_bookmark = Some((url.clone(), seconds))
    });
    if from_sonarmusic {
        let title = title.as_deref().unwrap_or("SonarMusic");
        if let Err(error) = sonarmusic_action(parent, &url, title, 0) {
            let language = with_state(parent, |state| state.settings.language).unwrap_or_default();
            show_error(parent, language, &error);
        }
    } else {
        reopen_stream_selection(
            parent,
            crate::YouTubeReturnContext {
                input: Some(url),
                selected_label: title,
                ..Default::default()
            },
        );
    }
    with_state(parent, |state| state.pending_stream_bookmark = None);
}

pub(crate) fn reopen_stream_selection(parent: HWND, context: crate::YouTubeReturnContext) {
    if dailyemotion_ui::reopen(parent, &context) {
        return;
    }
    set_pending_stream_reopen_context(Some(context));
    play_streaming_audio_from_url(parent);
}

fn open_progress_dialog(
    parent: HWND,
    language: Language,
    title_key: &str,
    status_key: &str,
    show_cancel: bool,
) -> HWND {
    let labels = crate::app_windows::podcast_save_window::SaveDialogLabels {
        title: i18n::tr(language, title_key),
        in_progress: i18n::tr(language, status_key),
        cancel: i18n::tr(language, "podcast.save.cancel"),
        cancel_confirm: i18n::tr(language, "podcast.cancel_confirm"),
    };
    // Long-running/cancellable stream downloads expose a focusable read-only status field.
    // This gives screen readers the current item/status when the user returns with Alt+Tab,
    // without changing the existing Cancel action or keyboard navigation.
    let accessible_status = show_cancel || title_key == "stream_audio.ytdlp_progress_title";
    let dialog = if accessible_status {
        crate::app_windows::podcast_save_window::open_with_labels_and_status_field(
            parent,
            language,
            labels,
            show_cancel,
            true,
        )
    } else {
        crate::app_windows::podcast_save_window::open_with_labels(parent, language, labels, false)
    };
    crate::log_debug(&format!(
        "stream progress dialog opened: parent={:?} dialog={:?} title_key={} status_key={} show_cancel={}",
        parent, dialog, title_key, status_key, show_cancel
    ));
    if dialog.0 != 0 {
        crate::app_windows::podcast_save_window::disable_fake_progress(dialog);
        if accessible_status {
            crate::app_windows::podcast_save_window::enable_accessible_progress_context(dialog);
        }
        activate_stream_progress_window(dialog);
        if accessible_status {
            crate::app_windows::podcast_save_window::focus_primary_control(dialog);
        } else {
            crate::app_windows::podcast_save_window::focus_cancel_button(dialog);
        }
        keep_stream_progress_focus(dialog);
        std::thread::sleep(std::time::Duration::from_millis(15));
        keep_stream_progress_focus(dialog);
        log_stream_focus_snapshot("open_progress_dialog.after_focus", dialog);
    }
    dialog
}

fn restore_stream_parent_focus(hwnd: HWND) {
    if hwnd.0 == 0 {
        return;
    }
    crate::set_foreground_window_safe(hwnd);
}

fn restore_stream_parent_after_selection(hwnd: HWND) {
    if hwnd.0 == 0 {
        return;
    }
    unsafe {
        EnableWindow(hwnd, true);
    }
    restore_stream_parent_focus(hwnd);
}

fn restore_stream_parent_after_selection_cancel(hwnd: HWND) {
    restore_stream_parent_after_selection(hwnd);
}

fn log_stream_transition(tag: &str, parent: HWND) {
    crate::log_debug(&format!(
        "stream transition [{}]: parent={}",
        tag,
        describe_window_handle(parent)
    ));
    log_stream_focus_snapshot(tag, parent);
}

fn reclaim_stream_modal_parent_foreground(parent: HWND, tag: &str) {
    if parent.0 == 0 {
        return;
    }
    crate::log_debug(&format!(
        "stream parent foreground reclaim [{}]: before={}",
        tag,
        describe_window_handle(crate::get_foreground_window_safe())
    ));
    crate::bring_window_to_foreground(parent);
    log_stream_transition(tag, parent);
}

fn restore_stream_dialog_focus(parent: HWND) {
    crate::log_debug(&format!(
        "stream focus restore after comments start parent={:?} focus_before={:?}",
        parent,
        crate::get_focus_safe()
    ));
    if crate::app_windows::interpreter_select_window::restore_interpreter_select_focus(parent) {
        crate::log_debug(&format!(
            "stream focus restore after comments: restored interpreter selection parent={:?}",
            parent
        ));
        log_stream_focus_snapshot("youtube_comments.closed.after_restore", parent);
        return;
    }
    // SonarMusic restores its own results focus and has a different GWLP_USERDATA type.
    let mut class = [0u16; 128];
    let len = crate::get_class_name_w_safe(parent, &mut class);
    if len <= 0 || String::from_utf16_lossy(&class[..len as usize]) != STREAM_DIALOG_CLASS_NAME {
        if crate::is_window_handle_valid(parent) {
            crate::set_foreground_window_safe(parent);
            crate::set_focus_safe(parent);
        }
        return;
    }
    let restored = with_stream_dialog_state(parent, |state| {
        let target = if crate::is_window_handle_valid(state.url_edit) {
            state.url_edit
        } else if crate::is_window_handle_valid(state.favorites_combo) {
            state.favorites_combo
        } else if crate::is_window_handle_valid(state.ok_button) {
            state.ok_button
        } else {
            HWND(0)
        };
        crate::log_debug(&format!(
            "stream focus restore after comments fallback: parent={:?} target={:?} url_edit={:?} favorites_combo={:?} ok_button={:?} focus_before_target={:?}",
            parent,
            target,
            state.url_edit,
            state.favorites_combo,
            state.ok_button,
            crate::get_focus_safe()
        ));
        if target.0 != 0 {
            unsafe {
                SetFocus(target);
            }
            crate::log_debug(&format!(
                "stream focus restore after comments fallback target applied: parent={:?} target={:?} focus_after={:?}",
                parent,
                target,
                crate::get_focus_safe()
            ));
            true
        } else {
            false
        }
    })
    .unwrap_or(false);
    if !restored {
        crate::log_debug(&format!(
            "stream focus restore after comments: no stream dialog state for parent={:?}",
            parent
        ));
        post_focus_editor(parent);
        crate::schedule_italiaonline_close_focus_debug_snapshots(parent);
        crate::log_debug(&format!(
            "stream focus restore after comments: posted WM_FOCUS_EDITOR parent={:?} foreground_after_post={:?} focus_after_post={:?}",
            parent,
            crate::get_foreground_window_safe(),
            crate::get_focus_safe()
        ));
    }
    log_stream_focus_snapshot("youtube_comments.closed.after_restore", parent);
}

fn activate_stream_progress_window(hwnd: HWND) {
    if hwnd.0 == 0 {
        return;
    }
    unsafe {
        if let Err(err) = SetWindowPos(
            hwnd,
            HWND_TOP,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
        ) {
            crate::log_debug(&format!(
                "Failed to raise stream progress window {:?}: {}",
                hwnd, err
            ));
        }
    }
    crate::set_foreground_window_safe(hwnd);
}

fn pin_stream_modal_window(hwnd: HWND) {
    if hwnd.0 == 0 {
        return;
    }
    unsafe {
        if let Err(err) = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
        ) {
            crate::log_debug(&format!(
                "Failed to pin stream modal window {:?} as topmost: {}",
                hwnd, err
            ));
        }
    }
    crate::set_foreground_window_safe(hwnd);
}

/// Re-enable the owner BEFORE destroying an active modal window. Doing this
/// in WM_DESTROY/after the modal loop is too late: Windows may already have
/// activated an unrelated application because the owner was still disabled.
/// No editor focus/timers are scheduled; the next streaming dialog takes over.
pub(crate) fn prepare_stream_dialog_close(dialog: HWND) {
    use windows::Win32::UI::WindowsAndMessaging::{GW_OWNER, GetWindow};
    let parent = unsafe { GetWindow(dialog, GW_OWNER) };
    if parent.0 == 0 || !crate::is_window_handle_valid(parent) {
        return;
    }
    let active = crate::get_foreground_window_safe() == dialog;
    crate::enable_window_safe(parent, true);
    if active {
        crate::set_foreground_window_safe(parent);
    }
    crate::log_debug(&format!(
        "stream modal handoff: closing={dialog:?} owner={parent:?} active={active}"
    ));
}

fn close_progress_dialog(dialog: HWND) {
    if dialog.0 == 0 {
        return;
    }
    prepare_stream_dialog_close(dialog);
    crate::send_message_w_safe(
        dialog,
        crate::app_windows::podcast_save_window::WM_PODCAST_SAVE_DONE,
        WPARAM(0),
        LPARAM(0),
    );
}

fn report_progress(dialog: HWND, pct: u32) {
    if dialog.0 == 0 {
        return;
    }
    crate::log_debug(&format!(
        "stream progress update: dialog={:?} pct={}",
        dialog, pct
    ));
    crate::send_message_w_safe(
        dialog,
        crate::app_windows::podcast_save_window::WM_PODCAST_SAVE_PROGRESS,
        WPARAM(pct.min(100) as usize),
        LPARAM(0),
    );
}

fn report_progress_status(dialog: HWND, text: &str) {
    if dialog.0 == 0 {
        return;
    }
    crate::log_debug(&format!(
        "stream progress status: dialog={:?} text={}",
        dialog, text
    ));
    crate::app_windows::podcast_save_window::set_status_text(dialog, text);
}

#[cfg(test)]
mod stream_startup_wait_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

    static TIMER_TICKS: AtomicUsize = AtomicUsize::new(0);

    unsafe extern "system" fn timer_tick(_: HWND, _: u32, _: usize, _: u32) {
        TIMER_TICKS.fetch_add(1, Ordering::Relaxed);
    }

    #[test]
    fn stream_startup_wait_dispatches_real_windows_messages_and_keeps_error() {
        TIMER_TICKS.store(0, Ordering::Relaxed);
        // A thread timer invokes its callback only when Windows messages are dispatched.
        let timer = unsafe { SetTimer(HWND(0), 0, 20, Some(timer_tick)) };
        assert_ne!(timer, 0);
        let result = wait_for_stream_startup_responsive(HWND(0), || {
            std::thread::sleep(std::time::Duration::from_millis(180));
            Err("HTTP 403".to_string())
        });
        // The timer belongs to this test thread and must not outlive it.
        unsafe { KillTimer(HWND(0), timer).expect("remove test timer") };
        assert_eq!(result, Err("HTTP 403".to_string()));
        assert!(TIMER_TICKS.load(Ordering::Relaxed) >= 2);
    }

    #[test]
    fn stream_startup_wait_preserves_success() {
        assert!(wait_for_stream_startup_responsive(HWND(0), || Ok(())).is_ok());
    }

    #[test]
    fn stream_startup_wait_errors_are_localized() {
        let message = stream_download_error_message(
            Language::English,
            &i18n::tr(Language::English, "stream_audio.player_load_timeout"),
        );
        assert!(message.contains("60 seconds"));
        assert!(!message.contains("non ha caricato"));
        for locale in [
            "it", "en", "de", "es", "pt", "pt-BR", "sv", "vi", "cs", "pl", "fr", "sr", "uk", "lt",
            "ru", "zh", "hi", "id", "tr",
        ] {
            let language: Language = serde_json::from_value(serde_json::json!(locale)).unwrap();
            for key in [
                "stream_audio.player_loading",
                "stream_audio.player_load_timeout",
                "stream_audio.player_exited_before_load",
            ] {
                let text = i18n::tr(language, key);
                assert!(!text.is_empty() && text != key, "{locale}: {key}");
            }
        }
    }
}

// The same progress window and message pump used by stream downloads, while
// mpv IPC/file reads run off the UI thread. Borrowed child ownership stays here.
pub(crate) fn wait_for_stream_startup_responsive<F>(parent: HWND, task: F) -> Result<(), String>
where
    F: FnOnce() -> Result<(), String> + Send,
{
    stream_task_responsive(
        parent,
        "stream_audio.prompt_title",
        "stream_audio.player_loading",
        task,
    )
}

pub(crate) fn stream_task_responsive<F, T: Send>(
    parent: HWND,
    title_key: &str,
    status_key: &str,
    task: F,
) -> Result<T, String>
where
    F: FnOnce() -> Result<T, String> + Send,
{
    let language = with_state(parent, |state| state.settings.language).unwrap_or_default();
    std::thread::scope(|scope| {
        let worker = std::thread::Builder::new()
            .name("mpv-stream-load".to_string())
            .spawn_scoped(scope, task)
            .map_err(|error| error.to_string())?;
        let started = std::time::Instant::now();
        let mut dialog = HWND(0);
        while !worker.is_finished() {
            if dialog.0 == 0 && parent.0 != 0 && started.elapsed().as_millis() >= 400 {
                dialog = open_progress_dialog(parent, language, title_key, status_key, false);
            }
            ignore_bool(pump_messages_detect_stream_cancel(parent, dialog));
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        close_progress_dialog(dialog);
        worker.join().unwrap_or_else(|_| {
            crate::log_debug("Managed mpv load worker panicked");
            Err(i18n::tr(language, "stream_audio.player_exited_before_load"))
        })
    })
}

fn pump_messages_detect_stream_cancel(parent: HWND, dialog: HWND) -> bool {
    // Long streaming downloads/conversions temporarily run this responsive nested
    // message pump on the UI thread. Since reaching this point means the UI is
    // actively running (not hung), keep the watchdog heartbeat in sync with it.
    crate::watchdog::heartbeat();
    let mut cancelled = false;
    let mut msg = MSG::default();
    unsafe {
        while PeekMessageW(&mut msg, HWND(0), 0, 0, PM_REMOVE).as_bool() {
            if msg.hwnd == parent
                && msg.message == crate::app_windows::podcast_save_window::WM_PODCAST_SAVE_CANCEL
            {
                cancelled = true;
                continue;
            }
            if dialog.0 != 0 && IsDialogMessageW(dialog, &msg).as_bool() {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    cancelled
}

fn lower_current_stream_worker_priority(context: &str) {
    unsafe {
        if let Err(err) = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) {
            crate::log_debug(&format!(
                "{}: failed to lower worker thread priority: {}",
                context, err
            ));
        }
    }
}

fn convert_stream_audio_responsive(
    parent: HWND,
    progress_dialog: HWND,
    input: &Path,
    output: &Path,
    settings: crate::ffmpeg_export::ConvertAudioSettings,
    cancel_as_empty_error: bool,
) -> Result<(), String> {
    let input = input.to_path_buf();
    let output = output.to_path_buf();
    let cancel = Arc::new(AtomicBool::new(false));
    let worker_cancel = Arc::clone(&cancel);
    let worker_progress = Arc::new(AtomicU32::new(0));
    let worker_progress_for_thread = Arc::clone(&worker_progress);

    let worker = std::thread::Builder::new()
        .name("stream-audio-convert".to_string())
        .spawn(move || {
            lower_current_stream_worker_priority("Stream FFmpeg conversion");
            let mut progress_cb = |pct: u32| {
                worker_progress_for_thread.store((pct / 100).min(100), Ordering::Relaxed);
            };
            crate::ffmpeg_export::convert_audio_file(
                &input,
                &output,
                &settings,
                Some(worker_cancel),
                Some(&mut progress_cb),
            )
        })
        .map_err(|err| format!("Failed to start conversion worker: {err}"))?;

    let mut last_reported = u32::MAX;
    let mut last_focus_keepalive = std::time::Instant::now();
    while !worker.is_finished() {
        if pump_messages_detect_stream_cancel(parent, progress_dialog) {
            cancel.store(true, Ordering::Relaxed);
        }
        let pct = worker_progress.load(Ordering::Relaxed);
        if pct != last_reported {
            last_reported = pct;
            report_progress(progress_dialog, pct);
        }
        if last_focus_keepalive.elapsed() >= std::time::Duration::from_millis(300) {
            keep_stream_progress_focus(progress_dialog);
            last_focus_keepalive = std::time::Instant::now();
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }

    // Drain any messages generated while the worker was completing and publish
    // the final progress value before returning to the caller.
    if pump_messages_detect_stream_cancel(parent, progress_dialog) {
        cancel.store(true, Ordering::Relaxed);
    }
    let pct = worker_progress.load(Ordering::Relaxed);
    if pct != last_reported {
        report_progress(progress_dialog, pct);
    }

    let was_cancelled = cancel.load(Ordering::Relaxed);
    let result = match worker.join() {
        Ok(result) => result,
        Err(_) => Err("FFmpeg conversion worker terminated unexpectedly.".to_string()),
    };
    if was_cancelled && cancel_as_empty_error {
        Err(String::new())
    } else {
        result
    }
}

fn remux_stream_media_responsive(
    parent: HWND,
    progress_dialog: HWND,
    input: &Path,
    output: &Path,
    language: Language,
    external_audio: Option<&Path>,
    audio_only: bool,
) -> Result<(), String> {
    let external_audio = external_audio.map(Path::to_path_buf);
    let input = input.to_path_buf();
    let output = output.to_path_buf();
    let worker_output = output.clone();
    let cancel = Arc::new(AtomicBool::new(false));
    let worker_cancel = Arc::clone(&cancel);
    let worker_progress = Arc::new(AtomicU32::new(0));
    let worker_progress_for_thread = Arc::clone(&worker_progress);

    let worker = std::thread::Builder::new()
        .name("stream-media-remux".to_string())
        .spawn(move || {
            lower_current_stream_worker_priority("Stream FFmpeg remux");
            let mut progress_cb = |pct: u32| {
                // Remux and packet-copy callbacks already report percentages.
                worker_progress_for_thread.store(pct.min(100), Ordering::Relaxed);
            };
            if audio_only {
                crate::ffmpeg_export::copy_conversion_audio(
                    &input,
                    &worker_output,
                    &worker_cancel,
                    &mut progress_cb,
                )
            } else if let Some(audio) = external_audio {
                crate::ffmpeg_export::remux_media_file_to_mp4_with_external_audio_stream(
                    &input,
                    &audio,
                    &worker_output,
                    Some(worker_cancel),
                    Some(&mut progress_cb),
                )
            } else {
                crate::ffmpeg_export::remux_media_file_to_mp4_with_preferred_audio_stream(
                    &input,
                    &worker_output,
                    None,
                    Some(worker_cancel),
                    Some(&mut progress_cb),
                )
            }
        })
        .map_err(|err| {
            let error_text = err.to_string();
            i18n::tr_f(
                language,
                "stream_audio.convert_failed",
                &[("err", &error_text)],
            )
        })?;

    let mut last_reported = u32::MAX;
    let mut last_focus_keepalive = std::time::Instant::now();
    while !worker.is_finished() {
        if pump_messages_detect_stream_cancel(parent, progress_dialog) {
            cancel.store(true, Ordering::Relaxed);
        }
        let pct = worker_progress.load(Ordering::Relaxed);
        if pct != last_reported {
            last_reported = pct;
            report_progress(progress_dialog, pct);
        }
        if last_focus_keepalive.elapsed() >= std::time::Duration::from_millis(300) {
            keep_stream_progress_focus(progress_dialog);
            last_focus_keepalive = std::time::Instant::now();
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }

    if pump_messages_detect_stream_cancel(parent, progress_dialog) {
        cancel.store(true, Ordering::Relaxed);
    }
    let pct = worker_progress.load(Ordering::Relaxed);
    if pct != last_reported {
        report_progress(progress_dialog, pct);
    }

    let was_cancelled = cancel.load(Ordering::Relaxed);
    let result = match worker.join() {
        Ok(result) => result,
        Err(_) => Err(i18n::tr(language, "stream_audio.no_output")),
    };
    if was_cancelled {
        crate::log_if_err!(std::fs::remove_file(output));
        Err(String::new())
    } else {
        result
    }
}

fn keep_stream_progress_focus(dialog: HWND) {
    unsafe {
        if dialog.0 == 0 || !IsWindow(dialog).as_bool() {
            return;
        }
        let fg = GetForegroundWindow();
        let dialog_is_foreground = fg == dialog || (fg.0 != 0 && IsChild(dialog, fg).as_bool());
        if !dialog_is_foreground {
            // Only repair focus bounces that stay inside this Sonarpad process.  If the user
            // deliberately Alt+Tabs to another application (or the Windows task switcher),
            // never take foreground back from it.
            let mut foreground_pid = 0u32;
            if fg.0 != 0 {
                let _thread = GetWindowThreadProcessId(fg, Some(&mut foreground_pid));
            }
            if foreground_pid != std::process::id() {
                crate::log_debug(&format!(
                    "stream focus keepalive: respecting external foreground dialog={:?} current_fg={} pid={}",
                    dialog,
                    describe_window_handle(fg),
                    foreground_pid
                ));
                return;
            }
            crate::log_debug(&format!(
                "stream focus keepalive: restoring Sonarpad foreground dialog={:?} current_fg={}",
                dialog,
                describe_window_handle(fg)
            ));
            SetForegroundWindow(dialog);
        }
        let focus = GetFocus();
        let dialog_has_focus =
            focus == dialog || (focus.0 != 0 && IsChild(dialog, focus).as_bool());
        if !dialog_has_focus {
            crate::log_debug(&format!(
                "stream focus keepalive: restoring keyboard focus dialog={:?} current_focus={}",
                dialog,
                describe_window_handle(focus)
            ));
            crate::app_windows::podcast_save_window::focus_primary_control(dialog);
            log_stream_focus_snapshot("keep_stream_progress_focus.after_restore", dialog);
        }
    }
}

fn get_window_text_for_log(hwnd: HWND, max_len: usize) -> String {
    if hwnd.0 == 0 {
        return String::new();
    }
    let len = crate::get_window_text_length_w_safe(hwnd);
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; len as usize + 1];
    let read = crate::get_window_text_w_safe(hwnd, &mut buf);
    if read <= 0 {
        return String::new();
    }
    let mut text = String::from_utf16_lossy(&buf[..read as usize]);
    if text.chars().count() > max_len {
        text = text.chars().take(max_len).collect();
        text.push_str("...");
    }
    text
}

fn get_window_class_for_log(hwnd: HWND) -> String {
    if hwnd.0 == 0 {
        return String::new();
    }
    let mut class_buf = [0u16; 128];
    let len = crate::get_class_name_w_safe(hwnd, &mut class_buf);
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&class_buf[..len as usize])
}

fn describe_window_handle(hwnd: HWND) -> String {
    if hwnd.0 == 0 {
        return "HWND(0)".to_string();
    }
    format!(
        "HWND({}) class='{}' text='{}'",
        hwnd.0,
        get_window_class_for_log(hwnd),
        get_window_text_for_log(hwnd, 120)
    )
}

fn log_stream_focus_snapshot(tag: &str, dialog: HWND) {
    let fg = crate::get_foreground_window_safe();
    let focus = crate::get_focus_safe();
    crate::log_debug(&format!(
        "stream focus snapshot [{}]: dialog={} foreground={} focus={}",
        tag,
        describe_window_handle(dialog),
        describe_window_handle(fg),
        describe_window_handle(focus)
    ));
}

fn parse_ytdlp_progress_pct(line: &str) -> Option<u32> {
    if let Some(pct) = parse_ytdlp_progress_template_pct(line) {
        return Some(pct);
    }
    let lower = line.to_ascii_lowercase();
    let has_download_progress_prefix = lower.contains("[download]");
    let has_named_progress_fields = lower.contains("downloaded_bytes")
        || lower.contains("total_bytes")
        || lower.contains("total_bytes_estimate");
    if !has_download_progress_prefix && !has_named_progress_fields {
        return None;
    }
    if let Some(pct) = parse_ytdlp_progress_bytes_pct(line) {
        return Some(pct);
    }
    let marker = line.find('%')?;
    let before = &line[..marker];
    let mut start = before.len();
    for (idx, ch) in before.char_indices().rev() {
        if ch.is_ascii_digit() || ch == '.' {
            start = idx;
        } else {
            break;
        }
    }
    if start >= before.len() {
        return None;
    }
    let value = before[start..].trim().parse::<f32>().ok()?;
    Some(value.clamp(0.0, 100.0).round() as u32)
}

fn parse_ytdlp_progress_template_pct(line: &str) -> Option<u32> {
    let marker = format!("{YTDLP_PROGRESS_TEMPLATE_PREFIX}:");
    let start = line.find(&marker)? + marker.len();
    let parts: Vec<_> = line[start..].split(':').collect();
    // HLS may initially estimate the whole video from its tiny initialization
    // fragment. Use the known fragment count instead of pinning progress at 100%.
    if let Some(fragment) = parts
        .get(12)
        .and_then(|part| part.trim().parse::<u64>().ok())
        && let Some(count) = parts
            .get(13)
            .and_then(|part| part.trim().parse::<u64>().ok())
            .filter(|count| *count > 0)
    {
        return Some((fragment.saturating_mul(100) / count).min(100) as u32);
    }
    let downloaded = parts
        .first()?
        .trim()
        .parse::<u64>()
        .ok()
        .filter(|v| *v > 0)?;
    let total = parts
        .get(1)
        .into_iter()
        .chain(parts.get(2))
        .filter_map(|part| part.trim().parse::<f64>().ok())
        .find(|value| value.is_finite() && *value > 0.0)?;
    Some(
        ((downloaded as f64 / total) * 100.0)
            .clamp(0.0, 100.0)
            .round() as u32,
    )
}

fn parse_ytdlp_progress_bytes_pct(line: &str) -> Option<u32> {
    let downloaded = parse_ytdlp_named_u64(line, "downloaded_bytes")
        .or_else(|| parse_ytdlp_named_u64(line, "downloaded"))
        .filter(|value| *value > 0)?;
    let total = parse_ytdlp_named_u64(line, "total_bytes")
        .or_else(|| parse_ytdlp_named_u64(line, "total_bytes_estimate"))
        .or_else(|| parse_ytdlp_named_u64(line, "total"))
        .filter(|value| *value > 0)?;
    Some(
        ((downloaded as f64 / total as f64) * 100.0)
            .clamp(0.0, 100.0)
            .round() as u32,
    )
}

fn ytdlp_download_progress_template() -> String {
    format!(
        "download:{prefix}:%(progress.downloaded_bytes)s:%(progress.total_bytes)s:%(progress.total_bytes_estimate)s:%(progress.speed)s:%(progress.eta)s:%(progress.elapsed)s:%(info.format_id)s:%(info.ext)s:%(info.height)s:%(info.protocol)s:%(info.vcodec)s:%(info.acodec)s:%(progress.fragment_index)s:%(progress.fragment_count)s:%(progress.status)s",
        prefix = YTDLP_PROGRESS_TEMPLATE_PREFIX
    )
}

fn ytdlp_download_diagnostics(line: &str) -> Option<String> {
    let values = line
        .strip_prefix(YTDLP_PROGRESS_TEMPLATE_PREFIX)?
        .strip_prefix(':')?;
    let names = [
        "downloaded_bytes",
        "total_bytes",
        "estimated_total_bytes",
        "speed_bytes_per_sec",
        "eta_sec",
        "elapsed_sec",
        "format_id",
        "extension",
        "height",
        "protocol",
        "video_codec",
        "audio_codec",
        "fragment",
        "fragments",
        "status",
    ];
    let parts: Vec<_> = values.split(':').collect();
    if parts.len() != names.len() {
        return None;
    }
    Some(
        names
            .iter()
            .zip(parts)
            .map(|(name, value)| {
                // Log only bounded diagnostic fields, never media URLs or credentials.
                let value: String = value
                    .chars()
                    .take(80)
                    .map(|ch| {
                        if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-' | '+') {
                            ch
                        } else {
                            '?'
                        }
                    })
                    .collect();
                format!("{name}={value}")
            })
            .collect::<Vec<_>>()
            .join(" "),
    )
}

fn configure_ytdlp_stream_download_command(
    cmd: &mut Command,
    url: &str,
    output_template: &Path,
    dialog_data: &StreamDialogResult,
    selected_audio_format: Option<&str>,
    prefer_video: bool,
    credentials: Option<&YtdlpAuthCredentials>,
) {
    configure_ytdlp_stream_download_command_with_client(
        cmd,
        url,
        output_template,
        dialog_data,
        selected_audio_format,
        prefer_video,
        credentials,
        false,
    );
}

#[allow(clippy::too_many_arguments)]
fn configure_ytdlp_stream_download_command_with_client(
    cmd: &mut Command,
    url: &str,
    output_template: &Path,
    dialog_data: &StreamDialogResult,
    selected_audio_format: Option<&str>,
    prefer_video: bool,
    credentials: Option<&YtdlpAuthCredentials>,
    automatic_youtube_client: bool,
) {
    // Keep automatic video on yt-dlp's default extractor client. YouTube
    // downloads separate tracks below for merging with the bundled DLLs.
    let native_video_selection = dialog_data.format == StreamOutputFormat::Auto && prefer_video;
    // Native video initially uses yt-dlp's default client. On a verification
    // failure, use Android for a single genuinely different fallback attempt.
    // Other formats initially use Android and can fall back to yt-dlp defaults.
    let use_android_client = if native_video_selection {
        automatic_youtube_client
    } else {
        !automatic_youtube_client && dialog_data.format != StreamOutputFormat::Webm
    };
    configure_ytdlp_youtube_client(cmd, url, use_android_client);
    cmd.arg("--no-playlist")
        .arg("--socket-timeout")
        .arg(YTDLP_SOCKET_TIMEOUT_SECS)
        .arg("--no-warnings")
        .arg("--newline")
        .arg("--progress-template")
        .arg(ytdlp_download_progress_template());

    if let Some(credentials) = credentials {
        crate::log_debug("yt-dlp auth args enabled");
        cmd.arg("--username")
            .arg(&credentials.username)
            .arg("--password")
            .arg(&credentials.password);
    }

    let dailyemotion = crate::dailyemotion::video_id(url).is_some();
    let dailyemotion_video =
        dailyemotion && (native_video_selection || dialog_data.format == StreamOutputFormat::Mp4);
    let youtube_video = is_youtube_stream_url(url)
        && (native_video_selection || dialog_data.format == StreamOutputFormat::Mp4);
    if dailyemotion || is_youtube_stream_url(url) {
        if !cmd.get_args().any(|arg| arg == "--ignore-config") {
            cmd.arg("--ignore-config");
        }
        cmd.args(["--downloader", "native", "--fixup", "never"]);
        // Restrict yt-dlp to fetching tracks. SonarPad's DLLs handle the container.
        let no_external_tools = Path::new(cmd.get_program()).join("no-external-tools");
        cmd.arg("--ffmpeg-location").arg(no_external_tools);
    }
    if dailyemotion_video {
        // Prefer a complete rendition where available; otherwise fetch both tracks separately.
        let selector = match dialog_data.quality {
            StreamQualitySelection::Mp4Medium => {
                "best[height<=720]/(bestvideo[height<=720],bestaudio)/best"
            }
            StreamQualitySelection::Mp4Low => {
                "best[height<=480]/(bestvideo[height<=480],bestaudio)/worst"
            }
            _ => "best/(bestvideo,bestaudio)",
        };
        cmd.arg("-f").arg(selector);
    } else if youtube_video {
        // Fetch separate tracks and reuse the DLL muxer below; yt-dlp never merges.
        let selector = if dialog_data.format == StreamOutputFormat::Mp4 {
            let video = match dialog_data.quality {
                StreamQualitySelection::Mp4Medium => "bestvideo[ext=mp4][height<=720]",
                StreamQualitySelection::Mp4Low => "bestvideo[ext=mp4][height<=480]",
                _ => "bestvideo[ext=mp4]",
            };
            let audio = selected_audio_format.unwrap_or("bestaudio[ext=m4a]");
            format!("({video},{audio})/best[ext=mp4]")
        } else {
            let audio = selected_audio_format.unwrap_or("bestaudio");
            format!("(bestvideo,{audio})/best")
        };
        cmd.arg("-f").arg(selector);
    } else if native_video_selection {
        // No forced -f, container or audio track; yt-dlp chooses the original
        // available source format on Dailymotion, TikTok, YouTube and others.
    } else if dialog_data.format == StreamOutputFormat::Webm {
        // Comma downloads individual streams; Sonarpad's existing DLL muxer
        // joins them without launching ffmpeg.exe or re-encoding either track.
        let selector = selected_audio_format
            .map(|id| format!("bestvideo[ext=webm],{id}[ext=webm]"))
            .unwrap_or_else(|| "(bestvideo[ext=webm],bestaudio[ext=webm])/best[ext=webm]".into());
        cmd.arg("--fixup").arg("never").arg("-f").arg(selector);
    } else if let Some(format_id) = selected_audio_format {
        match (dialog_data.format, prefer_video) {
            (StreamOutputFormat::Mp4, _) => {
                cmd.arg("--merge-output-format").arg("mp4");
                cmd.arg("-f").arg(format!(
                    "bestvideo[ext=mp4]+{id}/bestvideo[ext=mp4]+bestaudio[ext=m4a]/best[ext=mp4]/best",
                    id = format_id
                ));
            }
            (StreamOutputFormat::Auto, true) => {
                cmd.arg("-f").arg(format!(
                    "bestvideo[ext=webm]+{id}/bestvideo+{id}/best",
                    id = format_id
                ));
            }
            _ => {
                cmd.arg("-f").arg(format_id);
            }
        }
    } else {
        match dialog_data.format {
            StreamOutputFormat::Mp4 => {
                cmd.arg("--merge-output-format").arg("mp4");
                let mp4_profile = match dialog_data.quality {
                    StreamQualitySelection::Mp4High => {
                        "bestvideo[ext=mp4]+bestaudio[ext=m4a]/best[ext=mp4]/best"
                    }
                    StreamQualitySelection::Mp4Medium => {
                        "best[ext=mp4][height<=720]/best[height<=720]/best"
                    }
                    StreamQualitySelection::Mp4Low => {
                        "best[ext=mp4][height<=480]/best[height<=480]/worst"
                    }
                    _ => "best[ext=mp4]/best",
                };
                cmd.arg("-f").arg(mp4_profile);
            }
            StreamOutputFormat::Auto => {
                if prefer_video {
                    // Prefer a single already-muxed stream without requiring
                    // an external ffmpeg.exe for merging. Some extractors omit
                    // codec metadata: accept unknown codecs, but still reject
                    // streams explicitly marked as audio-only or video-only.
                    // Do not prefer 720p: a lower-resolution rendition can be
                    // served much more slowly than the best available stream.
                    cmd.arg("-f").arg("best[vcodec!=?none][acodec!=?none]");
                } else {
                    cmd.arg("-f").arg("bestaudio/best");
                }
            }
            StreamOutputFormat::Mp3
                if matches!(dialog_data.quality, StreamQualitySelection::Original) =>
            {
                cmd.arg("-f").arg("bestaudio[ext=mp3]/bestaudio/best");
            }
            StreamOutputFormat::M4a => {
                cmd.arg("-f").arg("m4a/bestaudio[ext=m4a]/bestaudio/best");
            }
            _ => {
                cmd.arg("-f").arg("bestaudio/best");
            }
        }
    }

    let output_template =
        if dialog_data.format == StreamOutputFormat::Webm || dailyemotion_video || youtube_video {
            output_template.with_extension("f%(format_id)s.%(ext)s")
        } else {
            output_template.to_path_buf()
        };
    cmd.arg("-o")
        .arg(output_template.to_string_lossy().to_string())
        .arg("--")
        .arg(url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
}

fn handle_ytdlp_progress_line(
    line: String,
    ytdlp_debug: bool,
    output_label: &str,
    stderr_capture: &Arc<Mutex<String>>,
    progress: &Arc<AtomicU32>,
    activity: &Arc<AtomicU32>,
) {
    if let Ok(mut captured) = stderr_capture.lock()
        && captured.len() < 16_384
    {
        if !captured.is_empty() {
            captured.push('\n');
        }
        captured.push_str(&line);
    }
    if ytdlp_debug {
        crate::log_debug(&format!("yt-dlp {}: {}", output_label, line));
    }
    activity.fetch_add(1, Ordering::Relaxed);
    if let Some(pct) = parse_ytdlp_progress_pct(&line) {
        progress.fetch_max(pct, Ordering::Relaxed);
    }
}

fn spawn_ytdlp_output_reader<R: Read + Send + 'static>(
    pipe: R,
    ytdlp_debug: bool,
    output_label: &'static str,
    stderr_capture: Arc<Mutex<String>>,
    progress: Arc<AtomicU32>,
    activity: Arc<AtomicU32>,
    download_id: String,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut last_diagnostic_at: Option<std::time::Instant> = None;
        let mut pending_diagnostic = None;
        for line_result in BufReader::new(pipe).lines() {
            let line = match line_result {
                Ok(line) => line,
                Err(err) => {
                    crate::log_debug(&format!("yt-dlp {} read failed: {}", output_label, err));
                    continue;
                }
            };
            if let Some(diagnostic) = ytdlp_download_diagnostics(&line) {
                if last_diagnostic_at
                    .is_none_or(|at| at.elapsed() >= std::time::Duration::from_secs(5))
                    || diagnostic.ends_with("status=finished")
                {
                    crate::log_debug(&format!("Stream download [{download_id}]: {diagnostic}"));
                    last_diagnostic_at = Some(std::time::Instant::now());
                    pending_diagnostic = None;
                } else {
                    pending_diagnostic = Some(diagnostic);
                }
            }
            handle_ytdlp_progress_line(
                line,
                ytdlp_debug,
                output_label,
                &stderr_capture,
                &progress,
                &activity,
            );
        }
        if let Some(diagnostic) = pending_diagnostic {
            crate::log_debug(&format!(
                "Stream download [{download_id}] last sample: {diagnostic}"
            ));
        }
    })
}

fn download_native_youtube(req: &YtdlpDownloadRequest<'_>) -> Result<YtdlpDownloadAttempt, String> {
    let watch = crate::sonartube::direct_watch_url(req.url, req.credentials.is_some())
        .ok_or("Native YouTube download unavailable")?;
    if req.selected_audio_format.is_some() {
        return Err("Use the existing extractor for an explicitly selected format".into());
    }
    let video = matches!(
        req.dialog_data.format,
        StreamOutputFormat::Mp4 | StreamOutputFormat::Webm
    ) || (req.dialog_data.format == StreamOutputFormat::Auto && req.prefer_video);
    let height = match req.dialog_data.quality {
        StreamQualitySelection::Mp4Medium => Some(720),
        StreamQualitySelection::Mp4Low => Some(480),
        _ => None,
    };
    let webm = req.dialog_data.format == StreamOutputFormat::Webm;
    let started = std::time::Instant::now();
    let (input, audio) = crate::sonarmusic::resolve_download(&watch, video, height, webm)?;
    let extension = if webm {
        "webm"
    } else if video {
        "mp4"
    } else {
        "m4a"
    };
    let output = req
        .cache_dir
        .join(format!("{}.native.{extension}", req.prefix));
    crate::log_debug(&format!(
        "Native YouTube download [{}]: video={video} external_audio={} resolver_ms={}",
        req.prefix,
        audio.is_some(),
        started.elapsed().as_millis()
    ));
    let result = remux_stream_media_responsive(
        req.parent,
        req.progress,
        Path::new(&input),
        &output,
        req.language,
        audio.as_deref().map(Path::new),
        !video,
    );
    if let Err(error) = result {
        if output.exists() {
            crate::log_if_err!(std::fs::remove_file(&output));
        }
        return Err(error);
    }
    crate::log_debug(&format!(
        "Native YouTube download [{}] complete: elapsed_ms={}",
        req.prefix,
        started.elapsed().as_millis()
    ));
    Ok(YtdlpDownloadAttempt {
        primary_path: Some(output),
        stderr_capture: String::new(),
        stalled: false,
    })
}

fn run_ytdlp_stream_download_attempt(
    req: YtdlpDownloadRequest<'_>,
) -> Result<YtdlpDownloadAttempt, String> {
    run_ytdlp_stream_download_attempt_with_client(req, false)
}

fn run_ytdlp_stream_download_attempt_with_client(
    req: YtdlpDownloadRequest<'_>,
    automatic_youtube_client: bool,
) -> Result<YtdlpDownloadAttempt, String> {
    if !automatic_youtube_client && is_youtube_stream_url(req.url) && req.credentials.is_none() {
        match download_native_youtube(&req) {
            Ok(attempt) => return Ok(attempt),
            Err(error)
                if error.is_empty() || crate::sonarmusic::is_youtube_copyright_block(&error) =>
            {
                return Err(error);
            }
            Err(error) => crate::log_debug(&format!(
                "Native YouTube download [{}] failed; falling back to yt-dlp: {error}",
                req.prefix
            )),
        }
    }
    let _power_awake = crate::power_awake::acquire("download");
    let started_at = std::time::Instant::now();
    crate::log_debug(&format!(
        "Stream download [{}] start: output_format={:?} quality={:?} prefer_video={}",
        req.prefix, req.dialog_data.format, req.dialog_data.quality, req.prefer_video
    ));
    let dailyemotion = crate::dailyemotion::video_id(req.url).is_some();
    let installed;
    let extractor = if dailyemotion && !req.ytdlp_path.is_file() {
        let Some(path) =
            ensure_ytdlp_available(req.parent, req.language, &labels(req.language), None)?
        else {
            close_progress_dialog(req.progress);
            return Err(String::new());
        };
        installed = path;
        installed.as_path()
    } else {
        req.ytdlp_path
    };
    let mut cmd = ytdlp_command(extractor);
    if automatic_youtube_client {
        configure_ytdlp_stream_download_command_with_client(
            &mut cmd,
            req.url,
            req.output_template,
            req.dialog_data,
            req.selected_audio_format,
            req.prefer_video,
            req.credentials,
            true,
        );
    } else {
        configure_ytdlp_stream_download_command(
            &mut cmd,
            req.url,
            req.output_template,
            req.dialog_data,
            req.selected_audio_format,
            req.prefer_video,
            req.credentials,
        );
    }
    let mut cookies = YoutubeCookieLog::command(&cmd, "download");
    let debug_output = req.ytdlp_debug && cookies.browser.is_none();
    if debug_output {
        let format_for_log = req.selected_audio_format.map_or_else(
            || match req.dialog_data.format {
                StreamOutputFormat::Auto => i18n::tr(req.language, "stream_audio.format.auto"),
                StreamOutputFormat::Mp3 => "mp3".to_string(),
                StreamOutputFormat::M4a => "m4a".to_string(),
                StreamOutputFormat::Opus => "opus".to_string(),
                StreamOutputFormat::Ogg => "ogg".to_string(),
                StreamOutputFormat::Wav => "wav".to_string(),
                StreamOutputFormat::Flac => "flac".to_string(),
                StreamOutputFormat::Mp4 => "mp4".to_string(),
                StreamOutputFormat::Webm => "webm".to_string(),
            },
            |f| f.to_string(),
        );
        crate::log_debug(&format!(
            "yt-dlp stream start: url={} output_template={} format={} prefer_video={} auth={}",
            req.url,
            req.output_template.to_string_lossy(),
            format_for_log,
            req.prefer_video,
            req.credentials.is_some()
        ));
    }
    let mut child = cmd.spawn().map_err(|err| {
        i18n::tr_f(
            req.language,
            "stream_audio.download_failed",
            &[("err", &err.to_string())],
        )
    })?;
    keep_stream_progress_focus(req.progress);

    let stderr_pipe = child.stderr.take().ok_or_else(|| {
        i18n::tr_f(
            req.language,
            "stream_audio.download_failed",
            &[("err", "yt-dlp stderr unavailable")],
        )
    })?;
    let stdout_pipe = child.stdout.take().ok_or_else(|| {
        i18n::tr_f(
            req.language,
            "stream_audio.download_failed",
            &[("err", "yt-dlp stdout unavailable")],
        )
    })?;

    let progress_shared = Arc::new(AtomicU32::new(0));
    let activity_shared = Arc::new(AtomicU32::new(0));
    let stderr_shared = Arc::new(Mutex::new(String::new()));
    let stderr_thread = spawn_ytdlp_output_reader(
        stderr_pipe,
        debug_output,
        "stderr",
        Arc::clone(&stderr_shared),
        Arc::clone(&progress_shared),
        Arc::clone(&activity_shared),
        req.prefix.to_string(),
    );
    let stdout_thread = spawn_ytdlp_output_reader(
        stdout_pipe,
        debug_output,
        "stdout",
        Arc::clone(&stderr_shared),
        Arc::clone(&progress_shared),
        Arc::clone(&activity_shared),
        req.prefix.to_string(),
    );

    let allow_early_finalize = !matches!(
        req.dialog_data.format,
        StreamOutputFormat::Auto | StreamOutputFormat::Mp4 | StreamOutputFormat::Webm
    );
    let mut last_pct = 0u32;
    let mut ui_pct = 0u32;
    let mut ui_target_pct = 0u32;
    let mut last_activity = 0u32;
    let mut stalled = false;
    let mut last_progress_at = std::time::Instant::now();
    let mut reached_100_at: Option<std::time::Instant> = None;
    let mut last_focus_keepalive = std::time::Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {
                if pump_messages_detect_stream_cancel(req.parent, req.progress) {
                    crate::log_debug(&format!(
                        "Stream download [{}] cancelled: wall_elapsed_sec={:.2}",
                        req.prefix,
                        started_at.elapsed().as_secs_f64()
                    ));
                    cookies.outcome = "cancelled";
                    close_progress_dialog(req.progress);
                    if let Err(err) = child.kill() {
                        crate::log_debug(&format!(
                            "Failed to kill cancelled yt-dlp process: {}",
                            err
                        ));
                    }
                    return Err(String::new());
                }
                let pct = progress_shared.load(Ordering::Relaxed);
                if pct > last_pct {
                    last_pct = pct;
                    last_progress_at = std::time::Instant::now();
                    ui_target_pct = pct.min(99);
                    if last_pct >= 100 && reached_100_at.is_none() {
                        reached_100_at = Some(std::time::Instant::now());
                    }
                }
                if ui_pct < ui_target_pct {
                    ui_pct = ui_target_pct;
                    report_progress(req.progress, ui_pct);
                }
                if last_focus_keepalive.elapsed() > std::time::Duration::from_millis(300) {
                    keep_stream_progress_focus(req.progress);
                    last_focus_keepalive = std::time::Instant::now();
                }
                if allow_early_finalize
                    && reached_100_at
                        .map(|t| {
                            t.elapsed() > std::time::Duration::from_secs(STREAM_POST_100_GRACE_SECS)
                        })
                        .unwrap_or(false)
                    && find_latest_downloaded_stream_file(req.cache_dir, req.prefix).is_some()
                {
                    if let Err(err) = child.kill() {
                        crate::log_debug(&format!(
                            "Failed to kill finalized yt-dlp process: {}",
                            err
                        ));
                    }
                    break None;
                }
                let activity = activity_shared.load(Ordering::Relaxed);
                if activity != last_activity {
                    last_activity = activity;
                    last_progress_at = std::time::Instant::now();
                }
                if last_progress_at.elapsed()
                    > std::time::Duration::from_secs(STREAM_DOWNLOAD_STALL_SECS)
                {
                    stalled = true;
                    if let Err(err) = child.kill() {
                        crate::log_debug(&format!(
                            "Failed to kill stalled yt-dlp process: {}",
                            err
                        ));
                    }
                    break None;
                }
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
            Err(err) => {
                return Err(i18n::tr_f(
                    req.language,
                    "stream_audio.download_failed",
                    &[("err", &err.to_string())],
                ));
            }
        }
    };

    if status.is_some() {
        if let Err(err) = stderr_thread.join() {
            crate::log_debug(&format!("yt-dlp stderr thread join failed: {:?}", err));
        }
        if let Err(err) = stdout_thread.join() {
            crate::log_debug(&format!("yt-dlp stdout thread join failed: {:?}", err));
        }
    }

    let stderr_capture = stderr_shared
        .lock()
        .map(|s| s.clone())
        .unwrap_or_else(|_| String::new());

    cookies.check_errors(&stderr_capture);
    let dailyemotion_video = dailyemotion
        && (req.dialog_data.format == StreamOutputFormat::Mp4
            || (req.dialog_data.format == StreamOutputFormat::Auto && req.prefer_video));
    let youtube_video = is_youtube_stream_url(req.url)
        && (req.dialog_data.format == StreamOutputFormat::Mp4
            || (req.dialog_data.format == StreamOutputFormat::Auto && req.prefer_video));
    let primary_path = if dailyemotion_video
        || youtube_video
        || req.dialog_data.format == StreamOutputFormat::Webm
    {
        if status.is_some_and(|s| s.success()) && !stalled {
            let (video, audio) = if dailyemotion_video || youtube_video {
                completed_download_tracks(
                    req.cache_dir,
                    req.prefix,
                    &["mp4", "m4a", "webm", "ts", "aac", "mkv", "opus"],
                )
                .inspect_err(|_| remove_stream_cache_files_for_prefix(req.cache_dir, req.prefix))?
            } else {
                webm_download_tracks(req.cache_dir, req.prefix)?
            };
            let extension = if youtube_video && req.dialog_data.format == StreamOutputFormat::Auto {
                "mkv"
            } else if dailyemotion_video || youtube_video {
                "mp4"
            } else {
                "webm"
            };
            let output = req.cache_dir.join(format!("{}.{extension}", req.prefix));
            if video == audio && !dailyemotion_video {
                std::fs::rename(&video, &output).map_err(|e| e.to_string())?;
            } else {
                report_progress_status(
                    req.progress,
                    &i18n::tr(req.language, "stream_audio.progress_converting"),
                );
                if let Err(error) = remux_stream_media_responsive(
                    req.parent,
                    req.progress,
                    &video,
                    &output,
                    req.language,
                    (video != audio).then_some(audio.as_path()),
                    false,
                ) {
                    remove_stream_cache_files_for_prefix(req.cache_dir, req.prefix);
                    if error.is_empty() {
                        close_progress_dialog(req.progress);
                    }
                    return Err(error);
                }
                if video != audio {
                    crate::log_if_err!(std::fs::remove_file(audio));
                }
                crate::log_if_err!(std::fs::remove_file(video));
            }
            Some(output)
        } else {
            None
        }
    } else if !stalled
        && (status.is_some_and(|result| result.success())
            || (status.is_none() && allow_early_finalize && reached_100_at.is_some()))
    {
        // A failed yt-dlp merge can leave separately downloaded video and
        // audio fragments. Never present those artifacts as the final media.
        let completed = find_latest_downloaded_stream_file(req.cache_dir, req.prefix);
        if completed.is_none()
            && status.is_some_and(|result| result.success())
            && req.dialog_data.format == StreamOutputFormat::Auto
            && req.prefer_video
        {
            // Without an external FFmpeg, yt-dlp can exit successfully while
            // leaving separate completed tracks (e.g. H.264 MP4 + Opus WEBM).
            // Reuse our DLL muxer; never return a video-only fragment as media.
            let (video, audio) = completed_download_tracks(
                req.cache_dir,
                req.prefix,
                &["mp4", "webm", "m4a", "opus", "mkv"],
            )?;
            let output = req.cache_dir.join(format!("{}.mkv", req.prefix));
            crate::log_debug(&format!(
                "Stream download [{}]: recovering completed separate tracks with DLL muxer",
                req.prefix
            ));
            if let Err(error) = remux_stream_media_responsive(
                req.parent,
                req.progress,
                &video,
                &output,
                req.language,
                (video != audio).then_some(audio.as_path()),
                false,
            ) {
                crate::log_if_err!(std::fs::remove_file(&output));
                return Err(error);
            }
            crate::log_if_err!(std::fs::remove_file(&video));
            if audio != video {
                crate::log_if_err!(std::fs::remove_file(&audio));
            }
            Some(output)
        } else {
            completed
        }
    } else {
        None
    };
    if primary_path.is_some() {
        cookies.outcome = "success";
    } else if stalled {
        cookies.outcome = "stalled";
    }
    let file_bytes = primary_path
        .as_ref()
        .and_then(|path| std::fs::metadata(path).ok())
        .map(|metadata| metadata.len());
    let elapsed = started_at.elapsed().as_secs_f64();
    crate::log_debug(&format!(
        "Stream download [{}] end: exit_code={:?} stalled={} wall_elapsed_sec={:.2} file_bytes={:?} average_bytes_per_sec={:?}",
        req.prefix,
        status.and_then(|status| status.code()),
        stalled,
        elapsed,
        file_bytes,
        file_bytes.map(|bytes| bytes as f64 / elapsed.max(0.001))
    ));
    Ok(YtdlpDownloadAttempt {
        primary_path,
        stderr_capture,
        stalled,
    })
}

fn parse_ytdlp_named_u64(line: &str, key: &str) -> Option<u64> {
    for separator in ['=', ':'] {
        let marker = format!("{key}{separator}");
        let start = line.find(&marker)? + marker.len();
        let digits: String = line[start..]
            .chars()
            .skip_while(|ch| ch.is_whitespace())
            .take_while(|ch| ch.is_ascii_digit())
            .collect();
        if let Ok(value) = digits.parse::<u64>() {
            return Some(value);
        }
    }
    None
}

fn truncate_debug_text(text: &str, max_chars: usize) -> String {
    if cookie_read_error(text) {
        return "cookie_read_error".to_string();
    }
    let mut out = String::new();
    for ch in text.chars().take(max_chars) {
        out.push(ch);
    }
    if text.chars().count() > max_chars {
        out.push_str("...(truncated)");
    }
    out
}

fn log_stream_cache_snapshot(cache_dir: &Path, prefix: &str, context: &str) {
    let mut items: Vec<String> = Vec::new();
    let Ok(entries) = std::fs::read_dir(cache_dir) else {
        crate::log_debug(&format!(
            "yt-dlp cache snapshot [{}]: read_dir failed for {}",
            context,
            cache_dir.to_string_lossy()
        ));
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if !name.starts_with(prefix) {
            continue;
        }
        let len = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        items.push(format!("{name} ({len} bytes)"));
    }
    items.sort_unstable();
    if items.is_empty() {
        crate::log_debug(&format!(
            "yt-dlp cache snapshot [{}]: no files for prefix={}",
            context, prefix
        ));
    } else {
        crate::log_debug(&format!(
            "yt-dlp cache snapshot [{}]: {}",
            context,
            items.join(", ")
        ));
    }
}

fn find_latest_downloaded_stream_file(cache_dir: &Path, prefix: &str) -> Option<PathBuf> {
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    const ALLOWED_EXTS: &[&str] = &[
        "mp3", "m4a", "aac", "opus", "ogg", "wav", "flac", "mp4", "webm", "mkv", "ts",
    ];
    let entries = std::fs::read_dir(cache_dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let Some(suffix) = name
            .strip_prefix(prefix)
            .and_then(|tail| tail.strip_prefix('.'))
        else {
            continue;
        };
        // With output template prefix.%(ext)s, completed files have just one
        // extension; prefix.f137.mp4 and similar are separate tracks and must
        // never be interpreted as the finished download.
        if suffix.is_empty() || suffix.contains('.') {
            continue;
        }
        let name_lc = name.to_ascii_lowercase();
        // Exclude temporary/fragment artifacts (e.g. .part, .ytdl, .part-FragNNN).
        if name_lc.ends_with(".part")
            || name_lc.ends_with(".ytdl")
            || name_lc.contains(".part-")
            || name_lc.contains(".ytdl-")
            || name_lc.contains("-frag")
            || name_lc.contains(".frag")
        {
            continue;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        let ext = ext.to_ascii_lowercase();
        if !ALLOWED_EXTS.contains(&ext.as_str())
            || ext == "part"
            || ext == "ytdl"
            || ext == "tmp"
            || ext == "temp"
        {
            continue;
        }
        if std::fs::metadata(&path)
            .map(|m| m.len() == 0)
            .unwrap_or(false)
        {
            continue;
        }
        let modified = std::fs::metadata(&path)
            .and_then(|m| m.modified())
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        match &best {
            Some((best_time, _)) if modified <= *best_time => {}
            _ => best = Some((modified, path)),
        }
    }
    best.map(|(_, p)| p)
}

fn plain_label(text: &str) -> String {
    text.replace('&', "")
}

fn format_stream_entry_view_count(entry: &serde_json::Value, language: Language) -> Option<String> {
    let value = entry.get("view_count")?;
    if let Some(raw) = value.as_str().map(str::trim).filter(|s| !s.is_empty()) {
        // Native/PHP counts are already localized, often abbreviated (e.g. 1,2 M).
        if let Ok(count) = raw.parse::<u64>() {
            return Some(format!(
                "{} {}",
                i18n::tr(language, "stream_audio.views_label"),
                format_stream_count(count)
            ));
        }
        return Some(raw.to_owned());
    }
    let count = value.as_u64()?;
    Some(format!(
        "{} {}",
        i18n::tr(language, "stream_audio.views_label"),
        format_stream_count(count)
    ))
}

fn format_stream_count(count: u64) -> String {
    let digits = count.to_string();
    let mut formatted = String::with_capacity(digits.len() + digits.len() / 3);
    for (idx, ch) in digits.chars().rev().enumerate() {
        if idx != 0 && idx % 3 == 0 {
            formatted.push('.');
        }
        formatted.push(ch);
    }
    formatted.chars().rev().collect()
}

fn format_stream_entry_subscriber_count(
    entry: &serde_json::Value,
    language: Language,
) -> Option<String> {
    if let Some(raw) = entry
        .get("subscriber_count")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        if raw.parse::<u64>().is_err() {
            return Some(raw.to_owned());
        }
        return Some(format!(
            "{} {}",
            i18n::tr(language, "stream_audio.subscribers_label"),
            format_stream_count(raw.parse().ok()?)
        ));
    }
    let count = entry
        .get("channel_follower_count")
        .and_then(|value| {
            value
                .as_u64()
                .or_else(|| value.as_f64().map(|v| v.round() as u64))
        })
        .or_else(|| {
            entry.get("subscriber_count").and_then(|value| {
                value
                    .as_u64()
                    .or_else(|| value.as_f64().map(|v| v.round() as u64))
            })
        })?;
    let formatted = format_stream_count(count);
    Some(format!(
        "{} {}",
        i18n::tr(language, "stream_audio.subscribers_label"),
        formatted
    ))
}

fn format_stream_entry_channel(entry: &serde_json::Value) -> Option<String> {
    entry
        .get("channel")
        .and_then(|value| value.as_str())
        .or_else(|| entry.get("uploader").and_then(|value| value.as_str()))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(plain_label)
}

fn format_stream_entry_duration(entry: &serde_json::Value, language: Language) -> Option<String> {
    if let Some(text) = entry
        .get("duration_string")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return Some(crate::result_labels::media_duration(text, language));
    }
    let seconds = entry.get("duration").and_then(|value| {
        value
            .as_u64()
            .or_else(|| value.as_f64().map(|v| v.round() as u64))
    })?;
    Some(crate::result_labels::spoken_time(seconds as f64, language))
}
fn stream_publication_label(entry: &serde_json::Value, language: Language) -> Option<String> {
    if let Some(raw) = entry["published"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if let Ok(time) = chrono::DateTime::parse_from_rfc3339(raw) {
            let date = time.with_timezone(&chrono::Local).date_naive();
            return Some(crate::result_labels::format_date(
                &date.to_string(),
                language,
            ));
        }
        return Some(crate::result_labels::format_date(raw, language));
    }
    let date = entry["upload_date"]
        .as_str()
        .and_then(|raw| chrono::NaiveDate::parse_from_str(raw, "%Y%m%d").ok())
        .or_else(|| {
            let time = chrono::DateTime::from_timestamp(entry["timestamp"].as_i64()?, 0)?;
            Some(time.with_timezone(&chrono::Local).date_naive())
        })?;
    Some(crate::result_labels::format_date(
        &date.to_string(),
        language,
    ))
}
fn format_stream_entry_label(entry: &serde_json::Value, language: Language) -> String {
    let title = entry
        .get("title")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Untitled");
    let mut parts = vec![plain_label(title)];
    let url = stream_entry_url(entry).unwrap_or_default();
    let is_channel = entry["kind"] == "channel" || is_youtube_channel_url(&url);
    let is_playlist =
        entry["kind"] == "playlist" || (!is_channel && is_youtube_collection_url(&url));
    if is_channel {
        parts.push(i18n::tr(language, "stream_audio.channel_label"));
    } else if is_playlist {
        parts.push(i18n::tr(language, "stream_audio.playlist_label"));
    } else if entry["is_live"] == true {
        parts.push(i18n::tr(language, "stream_audio.live_label"));
    }
    if !is_channel && let Some(channel) = format_stream_entry_channel(entry) {
        parts.push(format!(
            "{} {}",
            i18n::tr(language, "stream_audio.channel_label"),
            channel
        ));
    }
    if is_channel && let Some(handle) = entry["handle"].as_str().filter(|v| !v.is_empty()) {
        parts.push(handle.to_owned());
    }
    if is_channel
        && let Some(subscriber_count) = format_stream_entry_subscriber_count(entry, language)
    {
        parts.push(subscriber_count);
    }
    if is_playlist
        && let Some(count) = entry["video_count"]
            .as_u64()
            .or_else(|| entry["video_count"].as_str()?.parse().ok())
    {
        parts.push(format!(
            "{}: {}",
            i18n::tr(language, "stream_audio.search_videos"),
            count
        ));
    }
    if let Some(duration) = format_stream_entry_duration(entry, language) {
        parts.push(format!(
            "{} {}",
            i18n::tr(language, "stream_audio.duration_label"),
            duration
        ));
    }
    if let Some(published) = stream_publication_label(entry, language) {
        parts.push(published);
    }
    if let Some(view_count) = format_stream_entry_view_count(entry, language) {
        parts.push(view_count);
    }
    parts.join(" - ")
}
pub(crate) fn probe_stream_media_title(ytdlp_path: &Path, url: &str) -> Option<String> {
    let mut command = ytdlp_command(ytdlp_path);
    configure_ytdlp_youtube_client(&mut command, url, true);
    command
        .arg("--no-playlist")
        .arg("--no-warnings")
        .arg("--skip-download")
        .arg("--print")
        .arg("title")
        .arg("--")
        .arg(url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut cookies = YoutubeCookieLog::command(&command, "title");
    let output = cookies.output(&mut command).ok()?;
    if output.status.success() {
        cookies.outcome = "success";
    } else {
        return None;
    }
    let raw = match String::from_utf8(output.stdout.clone()) {
        Ok(text) => text,
        Err(_) => {
            let (decoded, _, _) = WINDOWS_1252.decode(&output.stdout);
            decoded.into_owned()
        }
    };
    let first_non_empty = raw.lines().map(str::trim).find(|line| !line.is_empty())?;
    let repaired = repair_stream_title_mojibake(first_non_empty);
    let sanitized = crate::sanitize_filename(&repaired);
    if sanitized.is_empty() {
        None
    } else {
        Some(sanitized)
    }
}

fn probe_youtube_stream_playable(ytdlp_path: &Path, url: &str) -> Result<(), String> {
    let mut command = ytdlp_command(ytdlp_path);
    configure_ytdlp_youtube_client(&mut command, url, true);
    command
        .arg("--no-playlist")
        .arg("--no-warnings")
        .arg("--skip-download")
        .arg("--print")
        .arg("id")
        .arg("--")
        .arg(url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut cookies = YoutubeCookieLog::command(&command, "preflight");
    let output = cookies
        .output(&mut command)
        .map_err(|err| err.to_string())?;
    if output.status.success() {
        cookies.outcome = "success";
        return Ok(());
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let error = format!("{stderr}\n{stdout}");
    Err(error.trim().to_string())
}

fn repair_stream_title_mojibake(text: &str) -> String {
    let repaired = text
        .replace("â€™", "’")
        .replace("â€˜", "‘")
        .replace("â€œ", "“")
        .replace("â€", "”")
        .replace("â€“", "–")
        .replace("â€”", "—")
        .replace("â€¦", "…")
        .replace("Â ", " ")
        .replace("Ã ", "à")
        .replace("Ã¨", "è")
        .replace("Ã©", "é")
        .replace("Ã¬", "ì")
        .replace("Ã²", "ò")
        .replace("Ã¹", "ù")
        .replace("Ã€", "À")
        .replace("Ãˆ", "È")
        .replace("Ã‰", "É")
        .replace("ÃŒ", "Ì")
        .replace("Ã’", "Ò")
        .replace("Ã™", "Ù");
    repaired.replace('\u{FFFD}', "")
}

fn unique_stream_named_path(dir: &Path, title: &str, ext: &str) -> PathBuf {
    let first = dir.join(format!("{title}.{ext}"));
    if !first.exists() {
        return first;
    }
    for n in 2..=999 {
        let candidate = dir.join(format!("{title} ({n}).{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    dir.join(format!("{title}_{stamp}.{ext}"))
}

fn probe_stream_audio_tracks(
    ytdlp_path: &Path,
    url: &str,
    credentials: Option<&YtdlpAuthCredentials>,
) -> Result<Vec<StreamAudioTrack>, String> {
    let mut command = ytdlp_command(ytdlp_path);
    configure_ytdlp_youtube_client(&mut command, url, true);
    command
        .arg("--dump-single-json")
        .arg("--no-playlist")
        .arg("--no-warnings")
        .arg("--force-ipv4");
    if let Some(credentials) = credentials {
        crate::log_debug("yt-dlp track probe auth args enabled");
        command
            .arg("--username")
            .arg(&credentials.username)
            .arg("--password")
            .arg(&credentials.password);
    }
    command
        .arg("--")
        .arg(url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut cookies = YoutubeCookieLog::command(&command, "audio_tracks");
    let output = cookies.output(&mut command).map_err(|e| e.to_string())?;
    if output.status.success() {
        cookies.outcome = "success";
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            "yt-dlp probe failed".to_string()
        } else {
            stderr
        });
    }
    let json: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    let mut seen = HashSet::new();
    let mut tracks = Vec::new();
    if let Some(formats) = json.get("formats").and_then(|v| v.as_array()) {
        for fmt in formats {
            let format_id = fmt
                .get("format_id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if format_id.is_empty() || !seen.insert(format_id.to_string()) {
                continue;
            }
            let acodec = fmt
                .get("acodec")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if acodec.is_empty() || acodec.eq_ignore_ascii_case("none") {
                continue;
            }
            let vcodec = fmt
                .get("vcodec")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if !vcodec.is_empty() && !vcodec.eq_ignore_ascii_case("none") {
                continue;
            }
            let lang = fmt
                .get("language")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let note = fmt
                .get("format_note")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let abr = fmt.get("abr").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let mut label = String::new();
            if !lang.is_empty() {
                label.push_str(lang);
            } else if !note.is_empty() {
                label.push_str(note);
            } else {
                label.push_str("audio");
            }
            if abr > 0.0 {
                label.push_str(&format!(" {}k", abr.round() as i64));
            }
            label.push_str(&format!(" ({format_id})"));
            tracks.push(StreamAudioTrack {
                format_id: format_id.to_string(),
                label,
            });
        }
    }
    Ok(tracks)
}

fn probe_stream_audio_tracks_responsive(
    parent: HWND,
    language: Language,
    ytdlp_path: &Path,
    url: &str,
    credentials: Option<&YtdlpAuthCredentials>,
) -> Result<Vec<StreamAudioTrack>, String> {
    let progress = open_progress_dialog(
        parent,
        language,
        "stream_audio.progress_title",
        "podcasts.loading",
        false,
    );
    let ytdlp = ytdlp_path.to_path_buf();
    let url = url.to_string();
    let credentials = credentials.cloned();
    let worker =
        std::thread::spawn(move || probe_stream_audio_tracks(&ytdlp, &url, credentials.as_ref()));
    let mut last_focus_keepalive = std::time::Instant::now();
    while !worker.is_finished() {
        ignore_bool(pump_messages_detect_stream_cancel(parent, progress));
        if last_focus_keepalive.elapsed() > std::time::Duration::from_millis(300) {
            keep_stream_progress_focus(progress);
            last_focus_keepalive = std::time::Instant::now();
        }
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
    let result = match worker.join() {
        Ok(result) => result,
        Err(_) => Err("yt-dlp track probe worker failed".to_string()),
    };
    crate::log_debug(&format!(
        "stream transition [track_probe.completed]: ok={} track_count={}",
        result.is_ok(),
        result.as_ref().map(|tracks| tracks.len()).unwrap_or(0)
    ));
    if result.is_ok() {
        crate::app_windows::podcast_save_window::suppress_parent_restore_on_close(progress);
    }
    close_progress_dialog(progress);
    result
}

const STREAM_TRACK_ID_DEPENDENT: usize = 9324;
const STREAM_TRACK_DEPENDENT_TIMER: usize = 9325;

fn load_dependent_combo(hwnd: HWND) {
    with_stream_track_dialog_state(hwnd, |state| {
        let Some(dependent) = state.dependent.as_ref() else {
            return;
        };
        let index = crate::send_message_w_safe(state.combo, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
        if index < 0 {
            return;
        }
        state.dependent_options.clear();
        unsafe {
            EnableWindow(state.ok_button, false);
            EnableWindow(state.dependent_combo, false);
            SendMessageW(state.dependent_combo, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
            let loading = to_wide(&i18n::tr(state.language, "podcasts.loading"));
            SendMessageW(
                state.dependent_combo,
                CB_ADDSTRING,
                WPARAM(0),
                LPARAM(loading.as_ptr() as isize),
            );
            SendMessageW(state.dependent_combo, CB_SETCURSEL, WPARAM(0), LPARAM(0));
        }
        let load = dependent.load.clone();
        let (sender, receiver) = std::sync::mpsc::channel();
        // Replacing the receiver discards a result from a previously selected season.
        state.dependent_receiver = Some(receiver);
        std::thread::spawn(move || {
            if sender.send(load(index as usize)).is_err() {
                crate::log_debug("Dependent selection closed before options were loaded");
            }
        });
    });
}

unsafe extern "system" fn stream_track_dialog_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        crate::panic_guard::guard(
            "stream_track_dialog_wndproc",
            || DefWindowProcW(hwnd, msg, wparam, lparam),
            || stream_track_dialog_wndproc_inner(hwnd, msg, wparam, lparam),
        )
    }
}

fn stream_track_dialog_wndproc_inner(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_CREATE => {
                let create_struct = lparam.0 as *const CREATESTRUCTW;
                let init_ptr = (*create_struct).lpCreateParams as *mut StreamTrackDialogInit;
                if init_ptr.is_null() {
                    return LRESULT(0);
                }
                let init = Box::from_raw(init_ptr);
                // This dialog is reused by tool windows such as Weather.  The parent's
                // GWLP_USERDATA is not necessarily the main Sonarpad state, so never cast it
                // through `with_state` merely to obtain a font.
                let hfont = HFONT(crate::get_stock_object_safe(DEFAULT_GUI_FONT).0);

                let label = CreateWindowExW(
                    Default::default(),
                    WC_STATIC,
                    PCWSTR(to_wide(&plain_label(&init.label)).as_ptr()),
                    WS_CHILD | WS_VISIBLE,
                    16,
                    18,
                    120,
                    20,
                    hwnd,
                    HMENU(0),
                    HINSTANCE(0),
                    None,
                );
                let combo = CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    WC_COMBOBOXW,
                    PCWSTR::null(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
                    140,
                    16,
                    300,
                    220,
                    hwnd,
                    HMENU(STREAM_TRACK_ID_COMBO as isize),
                    HINSTANCE(0),
                    None,
                );
                let dependent_combo = if let Some(dependent) = init.dependent.as_ref() {
                    let label = CreateWindowExW(
                        Default::default(),
                        WC_STATIC,
                        PCWSTR(to_wide(&plain_label(&dependent.label)).as_ptr()),
                        WS_CHILD | WS_VISIBLE,
                        16,
                        58,
                        120,
                        20,
                        hwnd,
                        HMENU(0),
                        HINSTANCE(0),
                        None,
                    );
                    let control = CreateWindowExW(
                        WS_EX_CLIENTEDGE,
                        WC_COMBOBOXW,
                        PCWSTR::null(),
                        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
                        140,
                        56,
                        300,
                        220,
                        hwnd,
                        HMENU(STREAM_TRACK_ID_DEPENDENT as isize),
                        HINSTANCE(0),
                        None,
                    );
                    for child in [label, control] {
                        SendMessageW(child, WM_SETFONT, WPARAM(hfont.0 as usize), LPARAM(1));
                    }
                    control
                } else {
                    HWND(0)
                };
                let button_y = if init.dependent.is_some() { 96 } else { 56 };
                let ok_button = CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(to_wide(&i18n::tr(init.language, "youtube.ok")).as_ptr()),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_DEFPUSHBUTTON as u32),
                    260,
                    button_y,
                    88,
                    28,
                    hwnd,
                    HMENU(STREAM_TRACK_ID_OK as isize),
                    HINSTANCE(0),
                    None,
                );
                let cancel_button = CreateWindowExW(
                    Default::default(),
                    WC_BUTTON,
                    PCWSTR(to_wide(&i18n::tr(init.language, "youtube.cancel")).as_ptr()),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                    352,
                    button_y,
                    88,
                    28,
                    hwnd,
                    HMENU(STREAM_TRACK_ID_CANCEL as isize),
                    HINSTANCE(0),
                    None,
                );

                for control in [label, combo, ok_button, cancel_button] {
                    if control.0 != 0 && hfont.0 != 0 {
                        SendMessageW(control, WM_SETFONT, WPARAM(hfont.0 as usize), LPARAM(1));
                    }
                }

                for option in crate::result_labels::accessible_result_labels(init.options.clone()) {
                    let w = to_wide(&option);
                    SendMessageW(combo, CB_ADDSTRING, WPARAM(0), LPARAM(w.as_ptr() as isize));
                }
                let default_selection = init
                    .default_selection
                    .min(init.options.len().saturating_sub(1));
                SendMessageW(combo, CB_SETCURSEL, WPARAM(default_selection), LPARAM(0));

                let has_dependent = init.dependent.is_some();
                let state = Box::new(StreamTrackDialogState {
                    dependent_combo,
                    dependent_options: Vec::new(),
                    dependent_receiver: None,
                    dependent: init.dependent,
                    parent: init.parent,
                    language: init.language,
                    combo,
                    ok_button,
                    options: init.options,
                    result: init.result,
                });
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
                if has_dependent {
                    SetTimer(hwnd, STREAM_TRACK_DEPENDENT_TIMER, 100, None);
                    load_dependent_combo(hwnd);
                }
                SetFocus(combo);
                LRESULT(0)
            }
            WM_TIMER if wparam.0 == STREAM_TRACK_DEPENDENT_TIMER => {
                let error = with_stream_track_dialog_state(hwnd, |state| {
                    let value = state
                        .dependent_receiver
                        .as_ref()
                        .and_then(|receiver| receiver.try_recv().ok());
                    let value = value?;
                    state.dependent_receiver = None;
                    match value {
                        Ok(options) => {
                            SendMessageW(
                                state.dependent_combo,
                                CB_RESETCONTENT,
                                WPARAM(0),
                                LPARAM(0),
                            );
                            for option in &options {
                                let wide = to_wide(option);
                                SendMessageW(
                                    state.dependent_combo,
                                    CB_ADDSTRING,
                                    WPARAM(0),
                                    LPARAM(wide.as_ptr() as isize),
                                );
                            }
                            SendMessageW(state.dependent_combo, CB_SETCURSEL, WPARAM(0), LPARAM(0));
                            EnableWindow(state.dependent_combo, !options.is_empty());
                            EnableWindow(state.ok_button, !options.is_empty());
                            state.dependent_options = options;
                            None
                        }
                        Err(error) => Some((state.language, error)),
                    }
                })
                .flatten();
                if let Some((language, error)) = error {
                    show_error(hwnd, language, &error);
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                let cmd_id = wparam.0 & 0xffff;
                if cmd_id == STREAM_TRACK_ID_COMBO && (wparam.0 >> 16) == CBN_SELCHANGE as usize {
                    load_dependent_combo(hwnd);
                    return LRESULT(0);
                }
                if cmd_id == STREAM_TRACK_ID_OK || cmd_id == 1 {
                    let ready = with_stream_track_dialog_state(hwnd, |state| {
                        state.dependent.is_none()
                            || (!state.dependent_options.is_empty()
                                && state.dependent_receiver.is_none())
                    })
                    .unwrap_or(false);
                    if !ready {
                        return LRESULT(0);
                    }
                    if with_stream_track_dialog_state(hwnd, |state| {
                        let msg = i18n::tr(state.language, "podcasts.loading");
                        if !screen_reader_speak(&msg) {
                            crate::log_debug("Screen reader speak failed");
                        }
                        let idx = SendMessageW(state.combo, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
                        let selected = (idx >= 0)
                            .then_some(idx as usize)
                            .filter(|idx| *idx < state.options.len());
                        if let Some(dependent) = state.dependent.as_ref() {
                            let index = SendMessageW(
                                state.dependent_combo,
                                CB_GETCURSEL,
                                WPARAM(0),
                                LPARAM(0),
                            )
                            .0;
                            *dependent.result.lock().unwrap_or_else(|e| e.into_inner()) = (index
                                >= 0)
                                .then_some(index as usize)
                                .filter(|index| *index < state.dependent_options.len());
                        }
                        if let Some(selected) = selected {
                            *state.result.lock().unwrap_or_else(|e| e.into_inner()) =
                                Some(selected);
                        }
                    })
                    .is_none()
                    {
                        crate::log_debug("Failed to access stream track dialog state");
                    }
                    crate::log_if_err!(PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)));
                    return LRESULT(0);
                }
                if cmd_id == STREAM_TRACK_ID_CANCEL || cmd_id == 2 {
                    if with_stream_track_dialog_state(hwnd, |_state| {}).is_none() {
                        crate::log_debug("Failed to access stream track dialog state");
                    }
                    crate::log_if_err!(PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)));
                    return LRESULT(0);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_KEYDOWN => {
                if wparam.0 as u32 == VK_ESCAPE.0 as u32 {
                    crate::log_if_err!(PostMessageW(
                        hwnd,
                        WM_COMMAND,
                        WPARAM(STREAM_TRACK_ID_CANCEL),
                        LPARAM(0)
                    ));
                    return LRESULT(0);
                }
                if wparam.0 as u32 == VK_RETURN.0 as u32 {
                    let ok = with_stream_track_dialog_state(hwnd, |state| state.ok_button)
                        .unwrap_or(HWND(0));
                    if GetFocus() == ok {
                        crate::log_if_err!(PostMessageW(
                            hwnd,
                            WM_COMMAND,
                            WPARAM(STREAM_TRACK_ID_OK),
                            LPARAM(0)
                        ));
                        return LRESULT(0);
                    }
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_CLOSE => {
                crate::log_if_err!(crate::destroy_window_safe(hwnd));
                LRESULT(0)
            }
            WM_DESTROY => {
                crate::log_if_err!(KillTimer(hwnd, STREAM_TRACK_DEPENDENT_TIMER));
                if with_stream_track_dialog_state(hwnd, |state| {
                    EnableWindow(state.parent, true);
                    let accepted = state
                        .result
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .is_some();
                    if !accepted {
                        SetForegroundWindow(state.parent);
                    }
                })
                .is_none()
                {
                    crate::log_debug("Failed to access stream track dialog state");
                }
                LRESULT(0)
            }
            WM_NCDESTROY => {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut StreamTrackDialogState;
                if !ptr.is_null() {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    let _unused = Box::from_raw(ptr);
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

pub(crate) fn choose_combo_option_dialog(
    parent: HWND,
    language: Language,
    title: String,
    label: String,
    options: Vec<String>,
    default_selection: usize,
) -> Option<usize> {
    choose_combo_option_dialog_impl(
        parent,
        language,
        title,
        label,
        options,
        default_selection,
        None,
    )
}

pub(crate) fn choose_dependent_combo_options_dialog(
    parent: HWND,
    language: Language,
    title: String,
    label: String,
    options: Vec<String>,
    dependent_label: String,
    load: DependentComboLoader,
) -> Option<(usize, usize)> {
    let result = Arc::new(Mutex::new(None));
    let first = choose_combo_option_dialog_impl(
        parent,
        language,
        title,
        label,
        options,
        0,
        Some(DependentComboOptions {
            label: dependent_label,
            load,
            result: result.clone(),
        }),
    )?;
    let second = (*result.lock().unwrap_or_else(|e| e.into_inner()))?;
    Some((first, second))
}

fn choose_combo_option_dialog_impl(
    parent: HWND,
    language: Language,
    title: String,
    label: String,
    options: Vec<String>,
    default_selection: usize,
    dependent: Option<DependentComboOptions>,
) -> Option<usize> {
    if options.is_empty() {
        return None;
    }
    let hinstance = HINSTANCE(crate::get_module_handle_raw_default());
    let class_name = to_wide(STREAM_TRACK_DIALOG_CLASS_NAME);
    let wc = windows::Win32::UI::WindowsAndMessaging::WNDCLASSW {
        hCursor: windows::Win32::UI::WindowsAndMessaging::HCURSOR(unsafe {
            LoadCursorW(None, IDC_ARROW).unwrap_or_default().0
        }),
        hInstance: hinstance,
        lpszClassName: PCWSTR(class_name.as_ptr()),
        lpfnWndProc: Some(stream_track_dialog_wndproc),
        hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as isize),
        ..Default::default()
    };
    unsafe {
        RegisterClassW(&wc);
    }
    let result = Arc::new(Mutex::new(None));
    let dialog_height = if dependent.is_some() { 180 } else { 140 };
    let init = Box::new(StreamTrackDialogInit {
        dependent,
        parent,
        language,
        label,
        options,
        default_selection,
        result: Arc::clone(&result),
    });
    let title = to_wide(&plain_label(&title));
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_CONTROLPARENT | WS_EX_DLGMODALFRAME,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            470,
            dialog_height,
            parent,
            HMENU(0),
            hinstance,
            Some(Box::into_raw(init) as *const _),
        )
    };
    if hwnd.0 == 0 {
        return None;
    }
    unsafe {
        EnableWindow(parent, false);
    }
    pin_stream_modal_window(hwnd);
    let mut msg = MSG::default();
    loop {
        if !crate::is_window_handle_valid(hwnd) {
            break;
        }
        let res = crate::get_message_w_safe(&mut msg, HWND(0), 0, 0);
        if res.0 == 0 || res.0 == -1 {
            break;
        }
        unsafe {
            if IsDialogMessageW(hwnd, &msg).as_bool() {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    let result_value = *result.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        EnableWindow(parent, true);
        if result_value.is_none() {
            SetForegroundWindow(parent);
        }
    }
    result_value
}

fn choose_stream_audio_track(
    parent: HWND,
    language: Language,
    tracks: Vec<StreamAudioTrack>,
) -> Option<Option<String>> {
    let mut options = Vec::with_capacity(tracks.len() + 1);
    options.push(i18n::tr(language, "stream_audio.track.auto"));
    options.extend(tracks.iter().map(|track| track.label.clone()));
    let selected = choose_combo_option_dialog(
        parent,
        language,
        i18n::tr(language, "playback.audio_track"),
        i18n::tr(language, "playback.audio_track"),
        options,
        0,
    );
    match selected {
        Some(0) => Some(None),
        Some(index) => tracks
            .get(index - 1)
            .map(|track| Some(track.format_id.clone())),
        None => None,
    }
}

fn ensure_stream_save_extension(mut path: PathBuf, ext: &str) -> PathBuf {
    let has_extension = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false);
    if !has_extension {
        path.set_extension(ext);
    }
    path
}

fn usable_youtube_save_title<'a>(title: Option<&'a str>, url: &str) -> Option<&'a str> {
    let title = title?.trim();
    if title.is_empty() || title.starts_with("ytdl://") || title == url {
        return None;
    }
    if let Some(id) = extract_video_id(url)
        && (title == id
            || ["youtube_", "yt-dlp-", "yt-dlp_", "yt-dlp "]
                .iter()
                .any(|prefix| title.strip_prefix(prefix) == Some(id.as_str())))
    {
        return None;
    }
    Some(title)
}

fn youtube_playback_title_for_save<'a>(
    url: &str,
    playing_url: Option<&str>,
    playing_title: Option<&'a str>,
) -> Option<&'a str> {
    if !crate::same_bookmark_stream_url(playing_url?, url) {
        return None;
    }
    usable_youtube_save_title(playing_title, url)
}

fn stream_playback_title(parent: HWND, url: &str) -> Option<String> {
    if !is_youtube_stream_url(url) {
        return None;
    }
    // A pasted URL may have acquired its title in the player.
    with_state(parent, |state| {
        youtube_playback_title_for_save(
            url,
            state.active_podcast_episode_url.as_deref(),
            state.active_podcast_episode_title.as_deref(),
        )
        .map(str::to_owned)
    })
    .flatten()
}

fn refresh_missing_stream_save_title(
    playback_title: Option<String>,
    context: &mut StreamSaveContext,
) {
    let url = &context.url;
    if !is_youtube_stream_url(url) {
        return;
    }
    if let Some(title) = playback_title {
        context.title = Some(title);
        return;
    }
    if usable_youtube_save_title(context.title.as_deref(), url).is_some() {
        return;
    }
    context.title = probe_stream_media_title(&context.ytdlp_path, url)
        .and_then(|title| usable_youtube_save_title(Some(&title), url).map(str::to_owned));
}

fn suggested_stream_save_name(context: &StreamSaveContext) -> String {
    if let Some(title) = context
        .title
        .as_deref()
        .map(crate::sanitize_filename)
        .filter(|title| !title.trim().is_empty())
    {
        return title;
    }

    // YouTube should never surface the generic streaming fallback as the saved
    // file name.  Normally the title is populated before this point; if title
    // probing failed, keep a stable and recognizable fallback based on video ID.
    if is_youtube_stream_url(&context.url) {
        if let Some(video_id) = extract_video_id(&context.url) {
            return format!("youtube_{video_id}");
        }
        return "youtube_video".to_string();
    }

    "stream_media".to_string()
}

pub(crate) fn unique_stream_media_path(folder: &Path, base_name: &str, extension: &str) -> PathBuf {
    let first = folder.join(format!("{base_name}.{extension}"));
    if !first.exists() {
        return first;
    }
    for index in 2..=9_999 {
        let candidate = folder.join(format!("{base_name} ({index}).{extension}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    folder.join(format!("{base_name}_{}.{}", std::process::id(), extension))
}

fn stream_save_target_ext(format: StreamOutputFormat) -> &'static str {
    // Automatic mode has no fixed extension. MP4 is only a dialog hint;
    // stream_save_final_target_path assigns the actual downloaded extension.
    format.extension().unwrap_or("mp4")
}

fn stream_save_final_target_path(
    mut target: PathBuf,
    downloaded_path: &Path,
    format: StreamOutputFormat,
) -> PathBuf {
    if format == StreamOutputFormat::Auto
        && let Some(ext) = downloaded_path
            .extension()
            .and_then(|value| value.to_str())
            .filter(|value| !value.trim().is_empty())
    {
        target.set_extension(ext);
    }
    target
}

fn remove_stream_cache_files_for_prefix(cache_dir: &Path, prefix: &str) {
    let Ok(entries) = std::fs::read_dir(cache_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let matches = path
            .file_name()
            .and_then(|value| value.to_str())
            .map(|name| name.starts_with(prefix))
            .unwrap_or(false);
        if matches && path.is_file() {
            crate::log_if_err!(std::fs::remove_file(path));
        }
    }
}

fn fetch_playlist_download_entries_responsive(
    parent: HWND,
    language: Language,
    ytdlp_path: &Path,
    playlist_url: &str,
) -> Result<(String, Vec<StreamCollectionEntry>), String> {
    let progress = open_progress_dialog(
        parent,
        language,
        "stream_audio.progress_title",
        "stream_audio.playlist_download_loading",
        false,
    );
    let ytdlp = ytdlp_path.to_path_buf();
    let playlist_url = playlist_url.to_string();
    let worker = std::thread::spawn(move || {
        probe_youtube_playlist_all_entries(&ytdlp, &playlist_url, language)
    });
    let mut last_focus_keepalive = std::time::Instant::now();
    while !worker.is_finished() {
        ignore_bool(pump_messages_detect_stream_cancel(parent, progress));
        if last_focus_keepalive.elapsed() > std::time::Duration::from_millis(300) {
            keep_stream_progress_focus(progress);
            last_focus_keepalive = std::time::Instant::now();
        }
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
    let joined = worker.join();
    close_progress_dialog(progress);
    joined.map_err(|_| i18n::tr(language, "stream_audio.no_output"))?
}

fn playlist_download_target_folder(parent: HWND, playlist_title: &str) -> PathBuf {
    let base = with_state(parent, |state| state.settings.media_save_folder.clone())
        .filter(|value| !value.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(crate::settings::default_media_save_folder()));
    let folder_name = crate::sanitize_filename(playlist_title);
    if folder_name.trim().is_empty() {
        base
    } else {
        base.join(folder_name)
    }
}

fn playlist_download_file_base_name(
    entry: &StreamCollectionEntry,
    position_width: usize,
    language: Language,
) -> String {
    let title = crate::sanitize_filename(&entry.title);
    let title = if title.trim().is_empty() {
        format!(
            "{}_{}",
            i18n::tr(language, "app.untitled_base"),
            entry.position
        )
    } else {
        title
    };
    format!(
        "{position:0width$} - {title}",
        position = entry.position,
        width = position_width,
    )
}

fn finalize_playlist_downloaded_file(
    request: PlaylistFinalizeRequest<'_>,
) -> Result<PathBuf, String> {
    let PlaylistFinalizeRequest {
        parent,
        progress,
        downloaded_path,
        target_dir,
        entry,
        position_width,
        options,
        language,
    } = request;
    let downloaded_ext = downloaded_path
        .extension()
        .and_then(|value| value.to_str())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("webm");
    let base_name = playlist_download_file_base_name(entry, position_width, language);

    let target = match options.format {
        StreamOutputFormat::Auto | StreamOutputFormat::Webm => {
            let target = unique_stream_named_path(target_dir, &base_name, downloaded_ext);
            if let Err(err) = std::fs::copy(downloaded_path, &target) {
                crate::log_if_err!(std::fs::remove_file(&target));
                return Err(err.to_string());
            }
            target
        }
        StreamOutputFormat::Mp4 => {
            let target = unique_stream_named_path(target_dir, &base_name, "mp4");
            if downloaded_ext.eq_ignore_ascii_case("mp4") {
                if let Err(err) = std::fs::copy(downloaded_path, &target) {
                    crate::log_if_err!(std::fs::remove_file(&target));
                    return Err(err.to_string());
                }
            } else {
                report_progress_status(
                    progress,
                    &i18n::tr(language, "stream_audio.progress_converting"),
                );
                if let Err(err) = remux_stream_media_responsive(
                    parent,
                    progress,
                    downloaded_path,
                    &target,
                    language,
                    None,
                    false,
                ) {
                    crate::log_if_err!(std::fs::remove_file(&target));
                    return Err(err);
                }
            }
            target
        }
        _ => {
            let target_ext = options.format.extension().unwrap_or(downloaded_ext);
            let target = unique_stream_named_path(target_dir, &base_name, target_ext);
            let Some(convert_settings) = options.format.as_audio_convert_settings(options.quality)
            else {
                return Err(i18n::tr(language, "stream_audio.no_output"));
            };
            let same_extension = downloaded_ext.eq_ignore_ascii_case(target_ext);
            let must_reencode_mp3 = matches!(
                (options.format, options.quality),
                (
                    StreamOutputFormat::Mp3,
                    StreamQualitySelection::BitrateKbps(_)
                )
            );
            if same_extension && !must_reencode_mp3 {
                if let Err(err) = std::fs::copy(downloaded_path, &target) {
                    crate::log_if_err!(std::fs::remove_file(&target));
                    return Err(err.to_string());
                }
            } else {
                report_progress_status(
                    progress,
                    &i18n::tr(language, "stream_audio.progress_converting"),
                );
                if let Err(err) = convert_stream_audio_responsive(
                    parent,
                    progress,
                    downloaded_path,
                    &target,
                    convert_settings,
                    true,
                ) {
                    crate::log_if_err!(std::fs::remove_file(&target));
                    return Err(err);
                }
            }
            target
        }
    };

    Ok(target)
}

fn summarize_playlist_download_failures(failures: &[PlaylistDownloadFailure]) -> String {
    const MAX_REPORTED_FAILURES: usize = 10;
    let mut lines: Vec<String> = failures
        .iter()
        .take(MAX_REPORTED_FAILURES)
        .map(|(title, _)| format!("• {title}"))
        .collect();
    if failures.len() > MAX_REPORTED_FAILURES {
        lines.push(format!("… +{}", failures.len() - MAX_REPORTED_FAILURES));
    }
    lines.join("\n")
}

fn find_completed_playlist_download_file(cache_dir: &Path, prefix: &str) -> Option<PathBuf> {
    const ALLOWED_EXTENSIONS: &[&str] = &[
        "mp3", "m4a", "aac", "opus", "ogg", "wav", "flac", "mp4", "webm", "mkv", "ts",
    ];
    let mut latest: Option<(std::time::SystemTime, PathBuf)> = None;
    let directory = std::fs::read_dir(cache_dir).ok()?;
    for entry in directory.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        let Some(suffix) = name
            .strip_prefix(prefix)
            .and_then(|value| value.strip_prefix('.'))
        else {
            continue;
        };
        // A completed yt-dlp output has exactly "prefix.extension". Names such as
        // "prefix.f137.mp4" are separate video/audio fragments and must never be
        // treated as the final media file.
        if suffix.is_empty() || suffix.contains('.') {
            continue;
        }
        let extension = suffix.to_ascii_lowercase();
        if !ALLOWED_EXTENSIONS.contains(&extension.as_str()) {
            continue;
        }
        let Ok(metadata) = std::fs::metadata(&path) else {
            continue;
        };
        if metadata.len() == 0 {
            continue;
        }
        let modified = metadata
            .modified()
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        match &latest {
            Some((latest_time, _)) if modified <= *latest_time => {}
            _ => latest = Some((modified, path)),
        }
    }
    latest.map(|(_, path)| path)
}

fn should_retry_youtube_download_failure(error: &str, stalled: bool) -> bool {
    if playlist_download_error_is_permanent(error) {
        return false;
    }
    let lower = error.to_ascii_lowercase();
    stalled
        || [
            "downloaded file is empty",
            "http error 403",
            "http error 404",
            "http error 500",
            "http error 502",
            "http error 503",
            "http error 504",
            "read timed out",
            "connection reset",
            "unable to download video data",
            "requested format is not available",
            "no video formats found",
            "unable to extract",
        ]
        .iter()
        .any(|needle| lower.contains(needle))
}

fn is_youtube_sign_in_verification_error(error: &str) -> bool {
    let lower = error.to_ascii_lowercase();
    lower.contains("please sign in.")
        || lower.contains("sign in to confirm you're not a bot")
        || lower.contains("sign in to confirm you’re not a bot")
}

fn playlist_download_error_is_permanent(error: &str) -> bool {
    if is_drm_not_supported_stream_error(error)
        || is_login_required_stream_error(error)
        || is_youtube_sign_in_verification_error(error)
    {
        return true;
    }
    let lower = error.to_ascii_lowercase();
    [
        "video unavailable",
        "private video",
        "this video has been removed",
        "unsupported url",
        "not available in your country",
        "account has been terminated",
        "members-only content",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn wait_before_playlist_download_retry(parent: HWND, progress: HWND) -> bool {
    let started = std::time::Instant::now();
    while started.elapsed() < std::time::Duration::from_millis(650) {
        if pump_messages_detect_stream_cancel(parent, progress) {
            return false;
        }
        keep_stream_progress_focus(progress);
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    true
}

fn download_playlist_entry_with_retries(
    request: PlaylistEntryDownloadRequest<'_>,
) -> Result<PathBuf, String> {
    let PlaylistEntryDownloadRequest {
        parent,
        progress,
        language,
        ytdlp_path,
        entry,
        cache_dir,
        prefix,
        output_template,
        dialog_data,
        credentials,
    } = request;
    let mut automatic_youtube_client = false;
    for attempt_number in 1..=PLAYLIST_DOWNLOAD_MAX_ATTEMPTS {
        remove_stream_cache_files_for_prefix(cache_dir, prefix);
        let result = run_ytdlp_stream_download_attempt_with_client(
            YtdlpDownloadRequest {
                parent,
                progress,
                language,
                ytdlp_path,
                url: &entry.url,
                cache_dir,
                prefix,
                output_template,
                dialog_data,
                selected_audio_format: None,
                prefer_video: matches!(
                    dialog_data.format,
                    StreamOutputFormat::Auto | StreamOutputFormat::Mp4 | StreamOutputFormat::Webm
                ),
                ytdlp_debug: ytdlp_debug_enabled(),
                credentials,
            },
            automatic_youtube_client,
        );
        let attempt = match result {
            Ok(attempt) => attempt,
            Err(message) if message.is_empty() => return Err(String::new()),
            Err(message) => {
                crate::log_debug(&format!(
                    "YouTube playlist download process failed: position={} url={} attempt={}/{} error={}",
                    entry.position,
                    entry.url,
                    attempt_number,
                    PLAYLIST_DOWNLOAD_MAX_ATTEMPTS,
                    truncate_debug_text(&message, 1500)
                ));
                if attempt_number == PLAYLIST_DOWNLOAD_MAX_ATTEMPTS
                    || playlist_download_error_is_permanent(&message)
                {
                    return Err(message);
                }
                if !wait_before_playlist_download_retry(parent, progress) {
                    return Err(String::new());
                }
                continue;
            }
        };
        if let Some(path) = find_completed_playlist_download_file(cache_dir, prefix) {
            return Ok(path);
        }
        let error = if attempt.stderr_capture.trim().is_empty() {
            i18n::tr(language, "stream_audio.no_output")
        } else {
            attempt.stderr_capture.trim().to_string()
        };
        crate::log_debug(&format!(
            "YouTube playlist download output missing: position={} url={} attempt={}/{} stalled={} error={}",
            entry.position,
            entry.url,
            attempt_number,
            PLAYLIST_DOWNLOAD_MAX_ATTEMPTS,
            attempt.stalled,
            truncate_debug_text(&error, 1500)
        ));
        if !automatic_youtube_client
            && attempt_number < PLAYLIST_DOWNLOAD_MAX_ATTEMPTS
            && is_youtube_stream_url(&entry.url)
            && is_youtube_sign_in_verification_error(&error)
        {
            automatic_youtube_client = true;
            crate::log_debug(
                "YouTube playlist: verification requested; trying alternate extractor client once",
            );
        } else if attempt_number == PLAYLIST_DOWNLOAD_MAX_ATTEMPTS
            || playlist_download_error_is_permanent(&error)
        {
            return Err(error);
        }
        if !automatic_youtube_client
            && is_youtube_stream_url(&entry.url)
            && should_retry_youtube_download_failure(&error, attempt.stalled)
        {
            automatic_youtube_client = true;
            crate::log_debug(
                "YouTube playlist: retrying failed item with automatic extractor clients",
            );
        }
        if !wait_before_playlist_download_retry(parent, progress) {
            return Err(String::new());
        }
    }
    Err(i18n::tr(language, "stream_audio.no_output"))
}

fn download_selected_youtube_playlist_entries(
    parent: HWND,
    language: Language,
    ytdlp_path: &Path,
    playlist_title: &str,
    entries: &[StreamCollectionEntry],
    options: PlaylistDownloadOptions,
) {
    if entries.is_empty() {
        return;
    }
    let target_dir = playlist_download_target_folder(parent, playlist_title);
    if let Err(err) = std::fs::create_dir_all(&target_dir) {
        let error_text = err.to_string();
        show_error(
            parent,
            language,
            &i18n::tr_f(
                language,
                "stream_audio.playlist_download_folder_failed",
                &[("err", &error_text)],
            ),
        );
        return;
    }
    let cache_dir = settings_dir().join("podcast cache");
    if let Err(err) = std::fs::create_dir_all(&cache_dir) {
        let error_text = err.to_string();
        show_error(
            parent,
            language,
            &i18n::tr_f(
                language,
                "stream_audio.download_failed",
                &[("err", &error_text)],
            ),
        );
        return;
    }
    let progress = open_progress_dialog(
        parent,
        language,
        "stream_audio.playlist_download_title",
        "stream_audio.progress_downloading",
        true,
    );
    let site_key = stream_auth_site_key("https://www.youtube.com/");
    let credentials = site_key
        .as_deref()
        .and_then(|site| load_saved_stream_site_credentials(parent, site));
    let width = entries
        .iter()
        .map(|entry| entry.position)
        .max()
        .unwrap_or(entries.len())
        .to_string()
        .len()
        .max(2);
    let total = entries.len();
    let mut completed = 0usize;
    let mut failures: Vec<PlaylistDownloadFailure> = Vec::new();
    let mut cancelled = false;
    let total_text = total.to_string();
    for (selected_index, entry) in entries.iter().enumerate() {
        let current_text = (selected_index + 1).to_string();
        let status = i18n::tr_f(
            language,
            "stream_audio.playlist_download_progress",
            &[
                ("current", &current_text),
                ("total", &total_text),
                ("title", &entry.title),
            ],
        );
        report_progress_status(progress, &status);
        report_progress(progress, 0);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis())
            .unwrap_or(0);
        let prefix = format!(
            "playlist_save_{}_{}_{}",
            std::process::id(),
            stamp,
            selected_index
        );
        let output_template = cache_dir.join(format!("{prefix}.%(ext)s"));
        let dialog_data = StreamDialogResult {
            favorite_media_action: None,
            url: entry.url.clone(),
            format: options.format,
            quality: options.quality,
            direct_play: false,
            search_type: 0,
            reopen_collection_page: None,
            reopen_selected_label: None,
            previous_input: None,
            previous_collection_page: None,
            previous_selected_label: None,
        };
        let downloaded_path = match download_playlist_entry_with_retries(
            PlaylistEntryDownloadRequest {
                parent,
                progress,
                language,
                ytdlp_path,
                entry,
                cache_dir: &cache_dir,
                prefix: &prefix,
                output_template: &output_template,
                dialog_data: &dialog_data,
                credentials: credentials.as_ref(),
            },
        ) {
            Ok(path) => path,
            Err(message) if message.is_empty() => {
                cancelled = true;
                remove_stream_cache_files_for_prefix(&cache_dir, &prefix);
                break;
            }
            Err(message) => {
                crate::log_debug(&format!(
                    "YouTube playlist item failed after retries: position={} url={} title={} error={}",
                    entry.position,
                    entry.url,
                    entry.title,
                    truncate_debug_text(&message, 2000)
                ));
                failures.push((entry.title.clone(), message));
                remove_stream_cache_files_for_prefix(&cache_dir, &prefix);
                continue;
            }
        };
        match finalize_playlist_downloaded_file(PlaylistFinalizeRequest {
            parent,
            progress,
            downloaded_path: &downloaded_path,
            target_dir: &target_dir,
            entry,
            position_width: width,
            options,
            language,
        }) {
            Ok(target) => {
                completed += 1;
                crate::log_debug(&format!(
                    "YouTube playlist download complete: position={} url={} target={}",
                    entry.position,
                    entry.url,
                    target.to_string_lossy()
                ));
            }
            Err(error) => {
                if error.is_empty() {
                    cancelled = true;
                } else {
                    crate::log_debug(&format!(
                        "YouTube playlist item finalization failed: position={} url={} title={} error={}",
                        entry.position,
                        entry.url,
                        entry.title,
                        truncate_debug_text(&error, 2000)
                    ));
                    failures.push((entry.title.clone(), error));
                }
            }
        }
        crate::log_if_err!(std::fs::remove_file(&downloaded_path));
        remove_stream_cache_files_for_prefix(&cache_dir, &prefix);
        if cancelled {
            break;
        }
    }
    if crate::is_window_handle_valid(progress) {
        close_progress_dialog(progress);
    }
    let folder = target_dir.to_string_lossy().to_string();
    let completed_text = completed.to_string();
    if cancelled {
        crate::show_info(
            parent,
            language,
            &i18n::tr_f(
                language,
                "stream_audio.playlist_download_cancelled",
                &[("completed", &completed_text), ("folder", &folder)],
            ),
        );
    } else if failures.is_empty() {
        crate::show_info(
            parent,
            language,
            &i18n::tr_f(
                language,
                "stream_audio.playlist_download_complete",
                &[("count", &completed_text), ("folder", &folder)],
            ),
        );
    } else {
        let errors = summarize_playlist_download_failures(&failures);
        let failed_text = failures.len().to_string();
        crate::show_info(
            parent,
            language,
            &i18n::tr_f(
                language,
                "stream_audio.playlist_download_partial",
                &[
                    ("completed", &completed_text),
                    ("failed", &failed_text),
                    ("folder", &folder),
                    ("errors", &errors),
                ],
            ),
        );
    }
}

fn choose_and_download_youtube_playlist_items(
    parent: HWND,
    language: Language,
    ytdlp_path: &Path,
    playlist_url: &str,
    options: PlaylistDownloadOptions,
) {
    let (playlist_title, entries) = match fetch_playlist_download_entries_responsive(
        parent,
        language,
        ytdlp_path,
        playlist_url,
    ) {
        Ok(result) => result,
        Err(error) => {
            if !error.is_empty() {
                show_error(
                    parent,
                    language,
                    &i18n::tr_f(language, "stream_audio.download_failed", &[("err", &error)]),
                );
            }
            return;
        }
    };
    if entries.is_empty() {
        show_error(
            parent,
            language,
            &i18n::tr(language, "stream_audio.playlist_download_empty"),
        );
        return;
    }
    let Some((indices, selected_options)) =
        choose_playlist_download_entries(parent, language, entries.clone(), options)
    else {
        return;
    };
    let selected: Vec<StreamCollectionEntry> = indices
        .into_iter()
        .filter_map(|index| entries.get(index).cloned())
        .collect();
    persist_stream_save_format(parent, selected_options.format);
    crate::log_debug(&format!(
        "YouTube playlist download selection: items={} format={} quality={:?}",
        selected.len(),
        selected_options.format.settings_value(),
        selected_options.quality
    ));
    download_selected_youtube_playlist_entries(
        parent,
        language,
        ytdlp_path,
        &playlist_title,
        &selected,
        selected_options,
    );
}

pub(crate) fn download_active_streaming_audio_media(
    parent: HWND,
    active_url: &str,
    language: Language,
) -> bool {
    let Some(mut context) = active_stream_save_context_for_url(active_url) else {
        return false;
    };
    if let Some(id) = crate::dailyemotion::video_id(&context.url)
        && let Ok(true) = stream_task_responsive(
            parent,
            "stream_audio.progress_title",
            "stream_audio.progress_downloading",
            || crate::dailyemotion::is_deleted(&id),
        )
    {
        show_error(
            parent,
            language,
            &i18n::tr(language, "dailyemotion.video_deleted"),
        );
        return true;
    }
    let initial_format =
        normalized_stream_save_format(context.dialog_data.format, context.prefer_video);
    let initial_quality = matching_stream_quality(
        initial_format,
        context.dialog_data.format,
        context.dialog_data.quality,
    );
    let Some(selected_options) = choose_stream_save_options(
        parent,
        language,
        PlaylistDownloadOptions {
            format: initial_format,
            quality: initial_quality,
        },
    ) else {
        return true;
    };
    context.dialog_data.format = selected_options.format;
    context.dialog_data.quality = selected_options.quality;
    persist_stream_save_format(parent, selected_options.format);

    refresh_missing_stream_save_title(stream_playback_title(parent, &context.url), &mut context);

    set_active_stream_save_context(context.clone());
    let target_ext = stream_save_target_ext(context.dialog_data.format);
    let suggested_full = format!("{}.{}", suggested_stream_save_name(&context), target_ext);
    let Some(target) = crate::save_podcast_episode_dialog(parent, language, &suggested_full) else {
        return true;
    };
    let target = ensure_stream_save_extension(target, target_ext);
    let cache_dir = settings_dir().join("podcast cache");
    if let Err(err) = std::fs::create_dir_all(&cache_dir) {
        show_error(
            parent,
            language,
            &i18n::tr_f(
                language,
                "stream_audio.download_failed",
                &[("err", &err.to_string())],
            ),
        );
        return true;
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    let prefix = format!("stream_save_{}_{}", std::process::id(), stamp);
    let output_template = cache_dir.join(format!("{prefix}.%(ext)s"));
    let mut progress = open_progress_dialog(
        parent,
        language,
        "stream_audio.progress_title",
        "stream_audio.progress_downloading",
        true,
    );
    if has_active_media_context_list(parent) {
        crate::app_windows::podcast_save_window::suppress_parent_restore_on_close(progress);
    }
    report_progress_status(
        progress,
        &i18n::tr(language, "stream_audio.progress_downloading"),
    );
    let mut active_credentials = context.credentials.clone();
    let mut attempt = match run_ytdlp_stream_download_attempt(YtdlpDownloadRequest {
        parent,
        progress,
        language,
        ytdlp_path: &context.ytdlp_path,
        url: &context.url,
        cache_dir: &cache_dir,
        prefix: &prefix,
        output_template: &output_template,
        dialog_data: &context.dialog_data,
        selected_audio_format: context.selected_audio_format.as_deref(),
        prefer_video: context.prefer_video
            || context.dialog_data.format == StreamOutputFormat::Auto,
        ytdlp_debug: ytdlp_debug_enabled(),
        credentials: active_credentials.as_ref(),
    }) {
        Ok(attempt) => attempt,
        Err(message) => {
            if !message.is_empty() {
                close_progress_dialog(progress);
                show_error(parent, language, &message);
            }
            return true;
        }
    };
    let mut downloaded_path = attempt.primary_path.take();
    if downloaded_path.is_none()
        && is_youtube_stream_url(&context.url)
        && should_retry_youtube_download_failure(&attempt.stderr_capture, attempt.stalled)
    {
        crate::log_debug(&format!(
            "Stream save [{}]: retrying with alternate YouTube client",
            prefix
        ));
        remove_stream_cache_files_for_prefix(&cache_dir, &prefix);
        report_progress(progress, 0);
        attempt = match run_ytdlp_stream_download_attempt_with_client(
            YtdlpDownloadRequest {
                parent,
                progress,
                language,
                ytdlp_path: &context.ytdlp_path,
                url: &context.url,
                cache_dir: &cache_dir,
                prefix: &prefix,
                output_template: &output_template,
                dialog_data: &context.dialog_data,
                selected_audio_format: context.selected_audio_format.as_deref(),
                prefer_video: context.prefer_video
                    || context.dialog_data.format == StreamOutputFormat::Auto,
                ytdlp_debug: ytdlp_debug_enabled(),
                credentials: active_credentials.as_ref(),
            },
            true,
        ) {
            Ok(attempt) => attempt,
            Err(message) => {
                if !message.is_empty() {
                    close_progress_dialog(progress);
                    show_error(parent, language, &message);
                }
                return true;
            }
        };
        downloaded_path = attempt.primary_path.take();
    }

    if downloaded_path.is_none() {
        let err = if attempt.stderr_capture.trim().is_empty() {
            "yt-dlp failed".to_string()
        } else {
            attempt.stderr_capture.trim().to_string()
        };
        if is_login_required_stream_error(&err) {
            close_progress_dialog(progress);
            let site_key = stream_auth_site_key(&context.url);
            let saved_credentials_failed = active_credentials.is_some();
            let saved_username = active_credentials
                .as_ref()
                .map(|credentials| credentials.username.clone())
                .unwrap_or_default();
            if let Some(site) = site_key.as_deref()
                && saved_credentials_failed
            {
                clear_stream_site_credentials(parent, site);
            }
            let Some(prompted) = prompt_ytdlp_credentials(
                parent,
                language,
                &saved_username,
                site_key.is_some(),
                saved_credentials_failed,
            ) else {
                return true;
            };
            if let Some(site) = site_key.as_ref() {
                if prompted.save_credentials {
                    save_stream_site_credentials(parent, site, &prompted.credentials);
                } else {
                    clear_stream_site_credentials(parent, site);
                }
            }
            active_credentials = Some(prompted.credentials);
            progress = open_progress_dialog(
                parent,
                language,
                "stream_audio.progress_title",
                "stream_audio.progress_downloading",
                true,
            );
            if has_active_media_context_list(parent) {
                crate::app_windows::podcast_save_window::suppress_parent_restore_on_close(progress);
            }
            attempt = match run_ytdlp_stream_download_attempt(YtdlpDownloadRequest {
                parent,
                progress,
                language,
                ytdlp_path: &context.ytdlp_path,
                url: &context.url,
                cache_dir: &cache_dir,
                prefix: &prefix,
                output_template: &output_template,
                dialog_data: &context.dialog_data,
                selected_audio_format: context.selected_audio_format.as_deref(),
                prefer_video: context.prefer_video
                    || context.dialog_data.format == StreamOutputFormat::Auto,
                ytdlp_debug: ytdlp_debug_enabled(),
                credentials: active_credentials.as_ref(),
            }) {
                Ok(attempt) => attempt,
                Err(message) => {
                    if !message.is_empty() {
                        close_progress_dialog(progress);
                        show_error(parent, language, &message);
                    }
                    return true;
                }
            };
            downloaded_path = attempt.primary_path.take();
        } else {
            close_progress_dialog(progress);
            let message = stream_download_error_message(language, &err);
            show_error(parent, language, &message);
            return true;
        }
    }
    let Some(downloaded_path) = downloaded_path else {
        close_progress_dialog(progress);
        show_error(
            parent,
            language,
            &i18n::tr(language, "stream_audio.no_output"),
        );
        return true;
    };
    let target =
        stream_save_final_target_path(target, &downloaded_path, context.dialog_data.format);
    if let Some(convert_settings) = context
        .dialog_data
        .format
        .as_audio_convert_settings(context.dialog_data.quality)
    {
        let target_ext = context.dialog_data.format.extension().unwrap_or("mp3");
        let same_extension = downloaded_path
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| value.eq_ignore_ascii_case(target_ext))
            .unwrap_or(false);
        let must_reencode_mp3 = matches!(
            (context.dialog_data.format, context.dialog_data.quality),
            (
                StreamOutputFormat::Mp3,
                StreamQualitySelection::BitrateKbps(_)
            )
        );
        if same_extension && !must_reencode_mp3 {
            let result = std::fs::copy(&downloaded_path, &target)
                .map(|_| ())
                .map_err(|err| err.to_string());
            crate::log_if_err!(std::fs::remove_file(&downloaded_path));
            close_progress_dialog(progress);
            crate::post_media_save_result(parent, language, target, result.err());
        } else {
            report_progress_status(
                progress,
                &i18n::tr(language, "stream_audio.progress_converting"),
            );
            match convert_stream_audio_responsive(
                parent,
                progress,
                &downloaded_path,
                &target,
                convert_settings,
                false,
            ) {
                Ok(()) => {
                    crate::log_if_err!(std::fs::remove_file(&downloaded_path));
                    close_progress_dialog(progress);
                    crate::post_media_save_result(parent, language, target, None);
                }
                Err(err) => {
                    close_progress_dialog(progress);
                    crate::post_media_save_result(parent, language, target, Some(err));
                }
            }
        }
    } else {
        let result = std::fs::copy(&downloaded_path, &target)
            .map(|_| ())
            .map_err(|err| err.to_string());
        crate::log_if_err!(std::fs::remove_file(&downloaded_path));
        close_progress_dialog(progress);
        crate::post_media_save_result(parent, language, target, result.err());
    }
    true
}

pub(crate) fn download_active_streaming_video_for_audio_description(
    parent: HWND,
    active_url: &str,
    language: Language,
) -> bool {
    let Some(context) = active_stream_save_context_for_url(active_url) else {
        return false;
    };
    download_stream_context_for_audio_description(
        parent,
        context,
        language,
        "stream_audio_description",
        false,
    )
}

fn should_retry_audio_description_download(error: &str, stalled: bool) -> bool {
    is_youtube_sign_in_verification_error(error)
        || should_retry_youtube_download_failure(error, stalled)
}

fn save_audio_description_video(
    source: &Path,
    folder: &Path,
    name: &str,
) -> Result<PathBuf, String> {
    let extension = source
        .extension()
        .and_then(|ext| ext.to_str())
        .filter(|ext| !ext.trim().is_empty())
        .unwrap_or("webm");
    let target = unique_stream_media_path(folder, name, extension);
    crate::podcast_recorder::rename_atomic(source, &target)?;
    Ok(target)
}

fn download_stream_context_for_audio_description(
    parent: HWND,
    mut context: StreamSaveContext,
    language: Language,
    prefix_label: &str,
    youtube_context_menu: bool,
) -> bool {
    let target_dir = crate::with_state(parent, |state| state.settings.media_save_folder.clone())
        .map(|folder| folder.trim().to_string())
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(crate::settings::default_media_save_folder()));
    if let Err(err) = std::fs::create_dir_all(&target_dir) {
        show_error(
            parent,
            language,
            &i18n::tr_f(
                language,
                "stream_audio.download_failed",
                &[("err", &err.to_string())],
            ),
        );
        return true;
    }

    let cache_dir = settings_dir().join("podcast cache");
    if let Err(err) = std::fs::create_dir_all(&cache_dir) {
        show_error(
            parent,
            language,
            &i18n::tr_f(
                language,
                "stream_audio.download_failed",
                &[("err", &err.to_string())],
            ),
        );
        return true;
    }

    let mut download_options = context.dialog_data.clone();
    download_options.format = StreamOutputFormat::Auto;
    download_options.quality = StreamQualitySelection::Original;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    let prefix = format!("{prefix_label}_{}_{}", std::process::id(), stamp);
    let output_template = cache_dir.join(format!("{prefix}.%(ext)s"));
    let mut progress = open_progress_dialog(
        parent,
        language,
        "stream_audio.progress_title",
        "stream_audio.progress_downloading",
        true,
    );
    if youtube_context_menu && has_active_media_context_list(parent) {
        crate::app_windows::podcast_save_window::suppress_parent_restore_on_close(progress);
    }
    report_progress_status(
        progress,
        &i18n::tr(language, "stream_audio.progress_downloading"),
    );

    let mut active_credentials = context.credentials.clone();
    let mut attempt = match run_ytdlp_stream_download_attempt(YtdlpDownloadRequest {
        parent,
        progress,
        language,
        ytdlp_path: &context.ytdlp_path,
        url: &context.url,
        cache_dir: &cache_dir,
        prefix: &prefix,
        output_template: &output_template,
        dialog_data: &download_options,
        selected_audio_format: None,
        prefer_video: true,
        ytdlp_debug: ytdlp_debug_enabled(),
        credentials: active_credentials.as_ref(),
    }) {
        Ok(attempt) => attempt,
        Err(message) => {
            if !message.is_empty() {
                close_progress_dialog(progress);
                show_error(parent, language, &message);
            }
            return true;
        }
    };

    let mut downloaded_path = attempt.primary_path.take();
    // Keep the successful/default path unchanged. Reuse the existing alternate
    // YouTube client on temporary failures, retaining video for audio description.
    if downloaded_path.is_none()
        && is_youtube_stream_url(&context.url)
        && should_retry_audio_description_download(&attempt.stderr_capture, attempt.stalled)
    {
        crate::log_debug(&format!(
            "Audio description download [{}]: retrying with alternate YouTube client after temporary failure: {}",
            prefix,
            truncate_debug_text(attempt.stderr_capture.trim(), 1500)
        ));
        remove_stream_cache_files_for_prefix(&cache_dir, &prefix);
        report_progress(progress, 0);
        attempt = match run_ytdlp_stream_download_attempt_with_client(
            YtdlpDownloadRequest {
                parent,
                progress,
                language,
                ytdlp_path: &context.ytdlp_path,
                url: &context.url,
                cache_dir: &cache_dir,
                prefix: &prefix,
                output_template: &output_template,
                dialog_data: &download_options,
                selected_audio_format: None,
                prefer_video: true,
                ytdlp_debug: ytdlp_debug_enabled(),
                credentials: active_credentials.as_ref(),
            },
            true,
        ) {
            Ok(attempt) => attempt,
            Err(message) => {
                if !message.is_empty() {
                    close_progress_dialog(progress);
                    show_error(parent, language, &message);
                }
                return true;
            }
        };
        downloaded_path = attempt.primary_path.take();
    }
    if downloaded_path.is_none() {
        let err = if attempt.stderr_capture.trim().is_empty() {
            "yt-dlp failed".to_string()
        } else {
            attempt.stderr_capture.trim().to_string()
        };
        if is_login_required_stream_error(&err) {
            close_progress_dialog(progress);
            let site_key = stream_auth_site_key(&context.url);
            let saved_credentials_failed = active_credentials.is_some();
            let saved_username = active_credentials
                .as_ref()
                .map(|credentials| credentials.username.clone())
                .unwrap_or_default();
            if let Some(site) = site_key.as_deref()
                && saved_credentials_failed
            {
                clear_stream_site_credentials(parent, site);
            }
            let Some(prompted) = prompt_ytdlp_credentials(
                parent,
                language,
                &saved_username,
                site_key.is_some(),
                saved_credentials_failed,
            ) else {
                return true;
            };
            if let Some(site) = site_key.as_ref() {
                if prompted.save_credentials {
                    save_stream_site_credentials(parent, site, &prompted.credentials);
                } else {
                    clear_stream_site_credentials(parent, site);
                }
            }
            active_credentials = Some(prompted.credentials);
            progress = open_progress_dialog(
                parent,
                language,
                "stream_audio.progress_title",
                "stream_audio.progress_downloading",
                true,
            );
            if youtube_context_menu && has_active_media_context_list(parent) {
                crate::app_windows::podcast_save_window::suppress_parent_restore_on_close(progress);
            }
            attempt = match run_ytdlp_stream_download_attempt(YtdlpDownloadRequest {
                parent,
                progress,
                language,
                ytdlp_path: &context.ytdlp_path,
                url: &context.url,
                cache_dir: &cache_dir,
                prefix: &prefix,
                output_template: &output_template,
                dialog_data: &download_options,
                selected_audio_format: None,
                prefer_video: true,
                ytdlp_debug: ytdlp_debug_enabled(),
                credentials: active_credentials.as_ref(),
            }) {
                Ok(attempt) => attempt,
                Err(message) => {
                    if !message.is_empty() {
                        close_progress_dialog(progress);
                        show_error(parent, language, &message);
                    }
                    return true;
                }
            };
            downloaded_path = attempt.primary_path.take();
        } else {
            close_progress_dialog(progress);
            show_error(
                parent,
                language,
                &stream_download_error_message(language, &err),
            );
            return true;
        }
    }

    let Some(downloaded_path) = downloaded_path else {
        close_progress_dialog(progress);
        show_error(
            parent,
            language,
            &i18n::tr(language, "stream_audio.no_output"),
        );
        return true;
    };
    let playback_title = stream_playback_title(parent, &context.url);
    let mut cancelled = false;
    // Title lookup can wait on the network and moving across volumes copies the entire video.
    let saved = std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            refresh_missing_stream_save_title(playback_title, &mut context);
            let target = save_audio_description_video(
                &downloaded_path,
                &target_dir,
                &suggested_stream_save_name(&context),
            )?;
            remove_stream_cache_files_for_prefix(&cache_dir, &prefix);
            Ok(target)
        });
        while !worker.is_finished() {
            cancelled |= pump_messages_detect_stream_cancel(parent, progress);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        worker
            .join()
            .unwrap_or_else(|_| Err("Stream save worker failed".to_string()))
    });
    set_active_stream_save_context(context);
    close_progress_dialog(progress);
    if cancelled {
        return true;
    }
    let target_path = match saved {
        Ok(path) => path,
        Err(err) => {
            show_error(
                parent,
                language,
                &i18n::tr_f(language, "stream_audio.download_failed", &[("err", &err)]),
            );
            return true;
        }
    };

    if youtube_context_menu {
        crate::queue_youtube_context_audio_description(parent, target_path);
    } else {
        crate::app_windows::audio_description_window::open_with_input(parent, target_path);
    }
    true
}

pub(crate) fn download_active_youtube_for_audio_description(
    parent: HWND,
    active_url: &str,
    language: Language,
) -> bool {
    download_active_youtube_for_audio_description_with_mode(parent, active_url, language, false)
}

pub(crate) fn download_active_youtube_for_audio_description_context(
    parent: HWND,
    active_url: &str,
    language: Language,
) -> bool {
    download_active_youtube_for_audio_description_with_mode(parent, active_url, language, true)
}

fn download_active_youtube_for_audio_description_with_mode(
    parent: HWND,
    active_url: &str,
    language: Language,
    youtube_context_menu: bool,
) -> bool {
    let Some(normalized_url) = normalize_youtube_input_for_download(active_url) else {
        return false;
    };
    if !is_youtube_stream_url(&normalized_url) {
        return false;
    }
    let context = if let Some(context) = active_stream_save_context_for_url(active_url)
        .or_else(|| active_stream_save_context_for_url(&normalized_url))
    {
        context
    } else {
        let labels_data = labels(language);
        let ytdlp_path = match ensure_ytdlp_available(parent, language, &labels_data, None) {
            Ok(Some(path)) => path,
            Ok(None) => return true,
            Err(err) => {
                show_error(
                    parent,
                    language,
                    &i18n::tr_f(language, "stream_audio.download_failed", &[("err", &err)]),
                );
                return true;
            }
        };
        let credentials = stream_auth_site_key(&normalized_url)
            .as_deref()
            .and_then(|site| load_saved_stream_site_credentials(parent, site));
        StreamSaveContext {
            url: normalized_url.clone(),
            title: None,
            dialog_data: StreamDialogResult {
                favorite_media_action: None,
                url: normalized_url,
                format: StreamOutputFormat::Auto,
                quality: StreamQualitySelection::Original,
                direct_play: true,
                search_type: 0,
                reopen_collection_page: None,
                reopen_selected_label: None,
                previous_input: None,
                previous_collection_page: None,
                previous_selected_label: None,
            },
            selected_audio_format: None,
            prefer_video: true,
            ytdlp_path,
            credentials,
        }
    };

    download_stream_context_for_audio_description(
        parent,
        context,
        language,
        "youtube_audio_description",
        youtube_context_menu,
    )
}

pub(crate) fn download_active_streaming_audio_media_for_transcription(
    parent: HWND,
    active_url: &str,
    language: Language,
) -> Option<PathBuf> {
    let context = active_stream_save_context_for_url(active_url)?;
    let cache_dir = settings_dir().join("podcast cache");
    if let Err(err) = std::fs::create_dir_all(&cache_dir) {
        show_error(
            parent,
            language,
            &i18n::tr_f(
                language,
                "stream_audio.download_failed",
                &[("err", &err.to_string())],
            ),
        );
        return None;
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    let prefix = format!("stream_transcribe_{}_{}", std::process::id(), stamp);
    let output_template = cache_dir.join(format!("{prefix}.%(ext)s"));
    let mut progress = open_progress_dialog(
        parent,
        language,
        "stream_audio.progress_title",
        "stream_audio.progress_downloading",
        true,
    );
    report_progress_status(
        progress,
        &i18n::tr(language, "stream_audio.progress_downloading"),
    );
    let mut active_credentials = context.credentials.clone();
    let mut attempt = match run_ytdlp_stream_download_attempt(YtdlpDownloadRequest {
        parent,
        progress,
        language,
        ytdlp_path: &context.ytdlp_path,
        url: &context.url,
        cache_dir: &cache_dir,
        prefix: &prefix,
        output_template: &output_template,
        dialog_data: &context.dialog_data,
        selected_audio_format: context.selected_audio_format.as_deref(),
        prefer_video: false,
        ytdlp_debug: ytdlp_debug_enabled(),
        credentials: active_credentials.as_ref(),
    }) {
        Ok(attempt) => attempt,
        Err(message) => {
            if !message.is_empty() {
                close_progress_dialog(progress);
                show_error(parent, language, &message);
            }
            return None;
        }
    };
    let mut downloaded_path = attempt.primary_path.take();
    if downloaded_path.is_none() {
        let err = if attempt.stderr_capture.trim().is_empty() {
            "yt-dlp failed".to_string()
        } else {
            attempt.stderr_capture.trim().to_string()
        };
        if !is_login_required_stream_error(&err) {
            close_progress_dialog(progress);
            show_error(
                parent,
                language,
                &i18n::tr_f(language, "stream_audio.download_failed", &[("err", &err)]),
            );
            return None;
        }
        close_progress_dialog(progress);
        let site_key = stream_auth_site_key(&context.url);
        let saved_credentials_failed = active_credentials.is_some();
        let saved_username = active_credentials
            .as_ref()
            .map(|credentials| credentials.username.clone())
            .unwrap_or_default();
        if let Some(site) = site_key.as_deref()
            && saved_credentials_failed
        {
            clear_stream_site_credentials(parent, site);
        }
        let prompted = prompt_ytdlp_credentials(
            parent,
            language,
            &saved_username,
            site_key.is_some(),
            saved_credentials_failed,
        )?;
        if let Some(site) = site_key.as_ref() {
            if prompted.save_credentials {
                save_stream_site_credentials(parent, site, &prompted.credentials);
            } else {
                clear_stream_site_credentials(parent, site);
            }
        }
        active_credentials = Some(prompted.credentials);
        progress = open_progress_dialog(
            parent,
            language,
            "stream_audio.progress_title",
            "stream_audio.progress_downloading",
            true,
        );
        attempt = match run_ytdlp_stream_download_attempt(YtdlpDownloadRequest {
            parent,
            progress,
            language,
            ytdlp_path: &context.ytdlp_path,
            url: &context.url,
            cache_dir: &cache_dir,
            prefix: &prefix,
            output_template: &output_template,
            dialog_data: &context.dialog_data,
            selected_audio_format: context.selected_audio_format.as_deref(),
            prefer_video: false,
            ytdlp_debug: ytdlp_debug_enabled(),
            credentials: active_credentials.as_ref(),
        }) {
            Ok(attempt) => attempt,
            Err(message) => {
                if !message.is_empty() {
                    close_progress_dialog(progress);
                    show_error(parent, language, &message);
                }
                return None;
            }
        };
        downloaded_path = attempt.primary_path.take();
    }
    let Some(downloaded_path) = downloaded_path else {
        close_progress_dialog(progress);
        show_error(
            parent,
            language,
            &i18n::tr(language, "stream_audio.no_output"),
        );
        return None;
    };
    if let Some(convert_settings) = context
        .dialog_data
        .format
        .as_audio_convert_settings(context.dialog_data.quality)
    {
        let target_ext = context.dialog_data.format.extension().unwrap_or("mp3");
        let same_extension = downloaded_path
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| value.eq_ignore_ascii_case(target_ext))
            .unwrap_or(false);
        let must_reencode_mp3 = matches!(
            (context.dialog_data.format, context.dialog_data.quality),
            (
                StreamOutputFormat::Mp3,
                StreamQualitySelection::BitrateKbps(_)
            )
        );
        if same_extension && !must_reencode_mp3 {
            close_progress_dialog(progress);
            return Some(downloaded_path);
        }
        report_progress_status(
            progress,
            &i18n::tr(language, "stream_audio.progress_converting"),
        );
        let converted_path = cache_dir.join(format!("{prefix}_converted.{target_ext}"));
        match convert_stream_audio_responsive(
            parent,
            progress,
            &downloaded_path,
            &converted_path,
            convert_settings,
            false,
        ) {
            Ok(()) => {
                crate::log_if_err!(std::fs::remove_file(&downloaded_path));
                close_progress_dialog(progress);
                Some(converted_path)
            }
            Err(err) => {
                close_progress_dialog(progress);
                show_error(
                    parent,
                    language,
                    &i18n::tr_f(language, "stream_audio.convert_failed", &[("err", &err)]),
                );
                None
            }
        }
    } else {
        close_progress_dialog(progress);
        Some(downloaded_path)
    }
}

pub fn play_streaming_audio_from_url(parent: HWND) {
    log_stream_transition("play_streaming_audio.start", parent);
    start_ytdlp_update_check(parent);
    let (language, default_format) = {
        with_state(parent, |state| {
            (
                state.settings.language,
                StreamOutputFormat::from_settings_value(
                    &state.settings.stream_audio_default_format,
                ),
            )
        })
    }
    .unwrap_or((Language::default(), StreamOutputFormat::Auto));
    let Some(dialog_data) = show_stream_dialog(parent, language, default_format) else {
        post_focus_editor(parent);
        return;
    };
    let input = dialog_data.url.trim().to_string();
    if input.is_empty() {
        show_error(
            parent,
            language,
            &i18n::tr(language, "stream_audio.invalid_url"),
        );
        return;
    }

    let labels_data = labels(language);
    let ytdlp_debug = ytdlp_debug_enabled();
    if ytdlp_debug {
        crate::log_debug("yt-dlp debug mode enabled for streaming (SONARPAD_YTDLP_DEBUG=1)");
    }

    let needs_stream_selection =
        !looks_like_valid_stream_url(&input) || is_youtube_collection_url(&input);
    if needs_stream_selection {
        crate::set_active_youtube_return_context(parent, Some(input.clone()), None);
    } else {
        crate::set_active_youtube_return_context(parent, None, None);
    }
    let mut url = input.clone();
    let mut collection_url: Option<String> = None;
    let mut collection_page: Option<usize> = None;
    let mut selected_label = dialog_data.reopen_selected_label.clone();
    let mut selected_title: Option<String> = None;
    let mut previous_input = dialog_data.previous_input.clone();
    let mut previous_collection_page = dialog_data.previous_collection_page;
    let mut previous_selected_label = dialog_data.previous_selected_label.clone();
    let mut ytdlp_path = None;
    if needs_stream_selection {
        let bootstrap_progress = open_progress_dialog(
            parent,
            language,
            "stream_audio.progress_title",
            "podcasts.loading",
            false,
        );
        // A missing yt-dlp must not block opening the built-in catalog.
        let path = playlist_extractor_path();
        let resolved = match resolve_stream_input_url(
            parent,
            language,
            &path,
            &input,
            dialog_data.search_type,
            StreamSelectionResolveOptions {
                initial_collection_page: dialog_data.reopen_collection_page,
                initial_selected_label: dialog_data.reopen_selected_label.as_deref(),
                initial_progress: Some(bootstrap_progress),
                playlist_download_options: PlaylistDownloadOptions {
                    format: dialog_data.format,
                    quality: dialog_data.quality,
                },
            },
        ) {
            Ok(Some(selection)) => selection,
            Ok(None) => {
                if take_context_transcription_unwind(parent) {
                    return;
                }
                if take_context_audio_description_unwind(parent) {
                    return;
                }
                if let Some(previous_input) = dialog_data.previous_input.clone() {
                    set_pending_stream_reopen_context(Some(crate::YouTubeReturnContext {
                        input: Some(previous_input),
                        collection_page: dialog_data.previous_collection_page,
                        selected_label: dialog_data.previous_selected_label.clone(),
                        previous_input: None,
                        previous_collection_page: None,
                        previous_selected_label: None,
                    }));
                    play_streaming_audio_from_url(parent);
                    return;
                }
                post_focus_editor(parent);
                return;
            }
            Err(err) => {
                let message =
                    i18n::tr_f(language, "stream_audio.download_failed", &[("err", &err)]);
                show_error(parent, language, &message);
                return;
            }
        };
        url = resolved.url;
        collection_url = resolved.collection_url;
        collection_page = resolved.collection_page;
        selected_label = resolved.selected_label;
        selected_title = resolved.selected_title;
        previous_input = resolved.previous_input;
        previous_collection_page = resolved.previous_collection_page;
        previous_selected_label = resolved.previous_selected_label;
        crate::log_debug(&format!(
            "stream transition [resolved_selection]: url={} collection_url={} collection_page={:?}",
            url,
            collection_url.as_deref().unwrap_or(""),
            collection_page
        ));
        update_youtube_return_context_from_selection(
            parent,
            StreamReturnContextUpdate {
                original_input: &input,
                collection_url: collection_url.as_deref(),
                collection_page,
                selected_label: selected_label.as_deref(),
                previous_input: previous_input.as_deref(),
                previous_collection_page,
                previous_selected_label: previous_selected_label.as_deref(),
            },
        );
        if let Some(batch) = resolved.playlist {
            crate::stream_playlist::start(parent, batch, path);
            return;
        }
        ytdlp_path = path.is_file().then_some(path);
    }
    if collection_page.is_none()
        && let Some(initial_page) = dialog_data.reopen_collection_page
        && collection_url
            .as_deref()
            .map(is_youtube_collection_url)
            .unwrap_or(false)
    {
        collection_page = Some(initial_page);
        update_youtube_return_context_from_selection(
            parent,
            StreamReturnContextUpdate {
                original_input: &input,
                collection_url: collection_url.as_deref(),
                collection_page,
                selected_label: selected_label.as_deref(),
                previous_input: previous_input.as_deref(),
                previous_collection_page,
                previous_selected_label: previous_selected_label.as_deref(),
            },
        );
    }
    // Reopen a previous YouTube/search level only when one really exists.
    // A direct watch URL may contain a YouTube Mix `list=RD...` parameter and therefore
    // initially require yt-dlp selection/probing. If that probe falls back to a single
    // video without exposing a collection/search page, Esc must stop playback and return
    // to the editor instead of reopening the same URL forever.
    let should_reopen_selection = !looks_like_valid_stream_url(&input)
        || collection_url.is_some()
        || collection_page.is_some()
        || previous_input.is_some();
    crate::log_debug(&format!(
        "stream transition [return_context_policy]: input_is_url={} collection_url={} collection_page={:?} previous_input={} reopen={}",
        looks_like_valid_stream_url(&input),
        collection_url.as_deref().unwrap_or(""),
        collection_page,
        previous_input.as_deref().unwrap_or(""),
        should_reopen_selection
    ));

    if dialog_data.direct_play && !should_play_streaming_audio_with_mpv() {
        let stream_path = PathBuf::from(&url);
        crate::queue_audio_files_and_play(parent, vec![stream_path.clone()]);
        crate::editor_manager::mark_current_document_from_rss(parent, true);
        let episode_title = stream_path
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string())
            .or_else(|| Some(url.clone()));
        crate::set_active_podcast_episode_info(
            parent,
            Some(url),
            None,
            episode_title,
            None,
            Some(stream_path),
        );
        if should_reopen_selection {
            update_youtube_return_context_from_selection(
                parent,
                StreamReturnContextUpdate {
                    original_input: &input,
                    collection_url: collection_url.as_deref(),
                    collection_page,
                    selected_label: selected_label.as_deref(),
                    previous_input: previous_input.as_deref(),
                    previous_collection_page,
                    previous_selected_label: previous_selected_label.as_deref(),
                },
            );
        } else {
            crate::set_active_youtube_return_context(parent, None, None);
        }
        crate::menu::update_playback_menu(parent, true);
        return;
    }

    let ytdlp_path = match ytdlp_path {
        Some(path) => path,
        None => match ensure_ytdlp_available(parent, language, &labels_data, None) {
            Ok(Some(path)) => path,
            Ok(None) => {
                post_focus_editor(parent);
                return;
            }
            Err(err) => {
                let message =
                    i18n::tr_f(language, "stream_audio.download_failed", &[("err", &err)]);
                show_error(parent, language, &message);
                return;
            }
        },
    };
    if should_play_streaming_audio_with_mpv() {
        let is_youtube = is_youtube_stream_url(&url);
        let site_key = stream_auth_site_key(&url);
        let mut active_credentials = site_key
            .as_deref()
            .and_then(|site| load_saved_stream_site_credentials(parent, site));
        if FORCE_YTDLP_AUTH_PROMPT_FOR_TESTING && active_credentials.is_none() {
            let Some(prompted) =
                prompt_ytdlp_credentials(parent, language, "", site_key.is_some(), false)
            else {
                post_focus_editor(parent);
                return;
            };
            if let Some(site) = site_key.as_ref() {
                if prompted.save_credentials {
                    save_stream_site_credentials(parent, site, &prompted.credentials);
                } else {
                    clear_stream_site_credentials(parent, site);
                }
            }
            active_credentials = Some(prompted.credentials);
        }
        let selected_audio_format = if is_youtube {
            None
        } else {
            let mut track_probe = probe_stream_audio_tracks_responsive(
                parent,
                language,
                &ytdlp_path,
                &url,
                active_credentials.as_ref(),
            );
            restore_stream_parent_after_selection(parent);
            if let Err(err) = &track_probe
                && is_login_required_stream_error(err)
            {
                let saved_credentials_failed = active_credentials.is_some();
                let saved_username = active_credentials
                    .as_ref()
                    .map(|credentials| credentials.username.clone())
                    .unwrap_or_default();
                if let Some(site) = site_key.as_deref()
                    && saved_credentials_failed
                {
                    clear_stream_site_credentials(parent, site);
                }
                let Some(prompted) = prompt_ytdlp_credentials(
                    parent,
                    language,
                    &saved_username,
                    site_key.is_some(),
                    saved_credentials_failed,
                ) else {
                    post_focus_editor(parent);
                    return;
                };
                if let Some(site) = site_key.as_ref() {
                    if prompted.save_credentials {
                        save_stream_site_credentials(parent, site, &prompted.credentials);
                    } else {
                        clear_stream_site_credentials(parent, site);
                    }
                }
                active_credentials = Some(prompted.credentials);
                track_probe = probe_stream_audio_tracks_responsive(
                    parent,
                    language,
                    &ytdlp_path,
                    &url,
                    active_credentials.as_ref(),
                );
                restore_stream_parent_after_selection(parent);
            }
            match track_probe {
                Ok(tracks) if tracks.len() > 1 => {
                    match choose_stream_audio_track(parent, language, tracks) {
                        Some(chosen) => chosen,
                        None => {
                            post_focus_editor(parent);
                            return;
                        }
                    }
                }
                Ok(_) => None,
                Err(err) => {
                    crate::log_debug(&format!("Stream audio track probe failed: {}", err));
                    None
                }
            }
        };
        reclaim_stream_modal_parent_foreground(parent, "play_streaming_audio.before_mpv_title");
        let stream_title = if is_youtube {
            selected_title.clone().or_else(|| selected_label.clone())
        } else {
            probe_stream_media_title(&ytdlp_path, &url)
        };
        let ytdl_format = if is_youtube {
            Some(YOUTUBE_MPV_STREAM_FORMAT)
        } else {
            selected_audio_format.as_deref()
        };
        match crate::launch_stream_url_in_mpv(
            parent,
            &url,
            stream_title.as_deref(),
            Some(&ytdlp_path),
            ytdl_format,
            active_credentials
                .as_ref()
                .map(|credentials| (credentials.username.as_str(), credentials.password.as_str())),
        ) {
            Ok(()) => {
                // Playback and saving intentionally retain separate choices:
                // mpv owns YouTube playback selection, while Save media asks
                // for format/quality only when the user actually saves.
                let save_selected_audio_format = if is_youtube {
                    None
                } else {
                    selected_audio_format.clone()
                };
                let save_prefer_video = if is_youtube {
                    true
                } else {
                    crate::is_local_mpv_video_mode_active(parent)
                };
                crate::log_debug(&format!(
                    "YouTube save context isolated from playback: youtube={} selected_audio_format={} prefer_video={}",
                    is_youtube,
                    save_selected_audio_format.as_deref().unwrap_or(""),
                    save_prefer_video
                ));
                set_active_stream_save_context(StreamSaveContext {
                    url: url.clone(),
                    title: stream_title.clone(),
                    dialog_data: dialog_data.clone(),
                    selected_audio_format: save_selected_audio_format,
                    prefer_video: save_prefer_video,
                    ytdlp_path: ytdlp_path.clone(),
                    credentials: active_credentials.clone(),
                });
                crate::menu::update_playback_menu(parent, true);
                if should_reopen_selection {
                    update_youtube_return_context_from_selection(
                        parent,
                        StreamReturnContextUpdate {
                            original_input: &input,
                            collection_url: collection_url.as_deref(),
                            collection_page,
                            selected_label: selected_label.as_deref(),
                            previous_input: previous_input.as_deref(),
                            previous_collection_page,
                            previous_selected_label: previous_selected_label.as_deref(),
                        },
                    );
                } else {
                    crate::set_active_youtube_return_context(parent, None, None);
                }
            }
            Err(err) => {
                let message =
                    i18n::tr_f(language, "stream_audio.download_failed", &[("err", &err)]);
                show_error(parent, language, &message);
            }
        }
        return;
    }
    'select_video: loop {
        let selected_audio_format =
            match probe_stream_audio_tracks_responsive(parent, language, &ytdlp_path, &url, None) {
                Ok(tracks) if tracks.len() > 1 => {
                    match choose_stream_audio_track(parent, language, tracks) {
                        Some(chosen) => chosen,
                        None => {
                            post_focus_editor(parent);
                            return;
                        }
                    }
                }
                Ok(_) => None,
                Err(err) => {
                    crate::log_debug(&format!("Stream audio track probe failed: {}", err));
                    if is_members_only_stream_error(&err)
                        && let Some(source_collection_url) = collection_url.as_deref()
                    {
                        show_error(parent, language, &members_only_stream_message(language));
                        let next_selection = match choose_youtube_collection_entry(
                            parent,
                            language,
                            &ytdlp_path,
                            source_collection_url,
                            StreamSelectionResolveOptions {
                                initial_collection_page: collection_page,
                                initial_selected_label: None,
                                initial_progress: None,
                                playlist_download_options: PlaylistDownloadOptions {
                                    format: dialog_data.format,
                                    quality: dialog_data.quality,
                                },
                            },
                        ) {
                            Ok(Some(selection)) => selection,
                            Ok(None) => {
                                post_focus_editor(parent);
                                return;
                            }
                            Err(next_err) => {
                                let message = i18n::tr_f(
                                    language,
                                    "stream_audio.download_failed",
                                    &[("err", &next_err)],
                                );
                                show_error(parent, language, &message);
                                return;
                            }
                        };
                        url = next_selection.url;
                        collection_url = next_selection.collection_url;
                        collection_page = next_selection.collection_page;
                        selected_label = next_selection.selected_label;
                        previous_input = next_selection.previous_input;
                        previous_collection_page = next_selection.previous_collection_page;
                        previous_selected_label = next_selection.previous_selected_label;
                        update_youtube_return_context_from_selection(
                            parent,
                            StreamReturnContextUpdate {
                                original_input: &input,
                                collection_url: collection_url.as_deref(),
                                collection_page,
                                selected_label: selected_label.as_deref(),
                                previous_input: previous_input.as_deref(),
                                previous_collection_page,
                                previous_selected_label: previous_selected_label.as_deref(),
                            },
                        );
                        if let Some(batch) = next_selection.playlist {
                            crate::stream_playlist::start(parent, batch, ytdlp_path.clone());
                            return;
                        }
                        continue 'select_video;
                    }
                    None
                }
            };

        reclaim_stream_modal_parent_foreground(
            parent,
            "play_streaming_audio.before_final_progress",
        );
        let cache_dir = settings_dir().join("podcast cache");
        if let Err(err) = std::fs::create_dir_all(&cache_dir) {
            let message = i18n::tr_f(
                language,
                "stream_audio.download_failed",
                &[("err", &err.to_string())],
            );
            show_error(parent, language, &message);
            return;
        }
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let prefix = format!("stream_{}_{}", std::process::id(), stamp);
        let output_template = cache_dir.join(format!("{prefix}.%(ext)s"));
        let progress = open_progress_dialog(
            parent,
            language,
            "stream_audio.progress_title",
            "stream_audio.progress_downloading",
            true,
        );
        keep_stream_progress_focus(progress);
        std::thread::sleep(std::time::Duration::from_millis(15));
        keep_stream_progress_focus(progress);
        log_stream_focus_snapshot("play_streaming_audio.progress_opened", progress);
        let downloading_status = i18n::tr(language, "stream_audio.progress_downloading");
        report_progress_status(progress, &downloading_status);
        crate::screen_reader_speak(&downloading_status);
        let stream_title = probe_stream_media_title(&ytdlp_path, &url);
        if let Some(title) = stream_title.as_deref() {
            let status_with_title = format!("{} {}", downloading_status, title);
            report_progress_status(progress, &status_with_title);
        }

        let mut progress = progress;
        let site_key = stream_auth_site_key(&url);
        let saved_credentials = site_key
            .as_deref()
            .and_then(|site| load_saved_stream_site_credentials(parent, site));
        let forced_credentials = if FORCE_YTDLP_AUTH_PROMPT_FOR_TESTING {
            if let Some(credentials) = saved_credentials.clone() {
                Some(credentials)
            } else {
                let Some(prompted) =
                    prompt_ytdlp_credentials(parent, language, "", site_key.is_some(), false)
                else {
                    close_progress_dialog(progress);
                    post_focus_editor(parent);
                    return;
                };
                if let Some(site) = site_key.as_ref() {
                    if prompted.save_credentials {
                        save_stream_site_credentials(parent, site, &prompted.credentials);
                    } else {
                        clear_stream_site_credentials(parent, site);
                    }
                }
                Some(prompted.credentials)
            }
        } else {
            None
        };
        let mut attempt = match run_ytdlp_stream_download_attempt(YtdlpDownloadRequest {
            parent,
            progress,
            language,
            ytdlp_path: &ytdlp_path,
            url: &url,
            cache_dir: &cache_dir,
            prefix: &prefix,
            output_template: &output_template,
            dialog_data: &dialog_data,
            selected_audio_format: selected_audio_format.as_deref(),
            prefer_video: false,
            ytdlp_debug,
            credentials: forced_credentials.as_ref().or(saved_credentials.as_ref()),
        }) {
            Ok(attempt) => attempt,
            Err(message) => {
                if !message.is_empty() {
                    close_progress_dialog(progress);
                    show_error(parent, language, &message);
                }
                return;
            }
        };
        let mut primary_path = attempt.primary_path.take();
        let mut stderr_capture = attempt.stderr_capture;
        let mut stalled = attempt.stalled;
        if primary_path.is_none() {
            let err = if stderr_capture.trim().is_empty() {
                "yt-dlp failed".to_string()
            } else {
                stderr_capture.trim().to_string()
            };
            if is_login_required_stream_error(&err) {
                let saved_credentials_failed = saved_credentials.is_some();
                let saved_username = saved_credentials
                    .as_ref()
                    .map(|credentials| credentials.username.clone())
                    .unwrap_or_default();
                if let Some(site) = site_key.as_deref()
                    && saved_credentials_failed
                {
                    clear_stream_site_credentials(parent, site);
                }
                close_progress_dialog(progress);
                let Some(prompted) = prompt_ytdlp_credentials(
                    parent,
                    language,
                    &saved_username,
                    site_key.is_some(),
                    saved_credentials_failed,
                ) else {
                    post_focus_editor(parent);
                    return;
                };
                if let Some(site) = site_key.as_ref() {
                    if prompted.save_credentials {
                        save_stream_site_credentials(parent, site, &prompted.credentials);
                    } else {
                        clear_stream_site_credentials(parent, site);
                    }
                }
                let auth_prefix = format!("{prefix}_auth");
                let auth_output_template = cache_dir.join(format!("{auth_prefix}.%(ext)s"));
                progress = open_progress_dialog(
                    parent,
                    language,
                    "stream_audio.progress_title",
                    "stream_audio.progress_downloading",
                    true,
                );
                keep_stream_progress_focus(progress);
                attempt = match run_ytdlp_stream_download_attempt(YtdlpDownloadRequest {
                    parent,
                    progress,
                    language,
                    ytdlp_path: &ytdlp_path,
                    url: &url,
                    cache_dir: &cache_dir,
                    prefix: &auth_prefix,
                    output_template: &auth_output_template,
                    dialog_data: &dialog_data,
                    selected_audio_format: selected_audio_format.as_deref(),
                    prefer_video: false,
                    ytdlp_debug,
                    credentials: Some(&prompted.credentials),
                }) {
                    Ok(attempt) => attempt,
                    Err(message) => {
                        if !message.is_empty() {
                            close_progress_dialog(progress);
                            show_error(parent, language, &message);
                        }
                        return;
                    }
                };
                primary_path = attempt.primary_path.take();
                stderr_capture = attempt.stderr_capture;
                stalled = attempt.stalled;
            }
        }
        if ytdlp_debug
            && youtube_cookie_browser(&url).is_none()
            && !stderr_capture.trim().is_empty()
        {
            crate::log_debug(&format!(
                "yt-dlp combined stderr: {}",
                truncate_debug_text(stderr_capture.trim(), 5000)
            ));
        }

        report_progress_status(progress, &i18n::tr(language, "podcasts.loading"));
        log_stream_focus_snapshot("stream_download.after_download_before_finalize", progress);
        let downloaded_path = if primary_path.is_some() {
            primary_path
        } else {
            let err = if stderr_capture.trim().is_empty() {
                "yt-dlp failed".to_string()
            } else {
                stderr_capture.trim().to_string()
            };
            if is_drm_not_supported_stream_error(&err) {
                close_progress_dialog(progress);
                show_error(
                    parent,
                    language,
                    &drm_not_supported_stream_message(language),
                );
                return;
            }
            let should_retry = should_retry_youtube_download_failure(&err, stalled);
            if ytdlp_debug && youtube_cookie_browser(&url).is_none() {
                crate::log_debug(&format!(
                    "yt-dlp primary output missing: stalled={} should_retry={} err={}",
                    stalled,
                    should_retry,
                    truncate_debug_text(&err, 1000)
                ));
                log_stream_cache_snapshot(&cache_dir, &prefix, "primary-missing");
            }
            if should_retry {
                crate::log_debug("Stream download failed/stalled: retrying with fallback profiles");
                report_progress(progress, 95);
                let retry_profiles: [(&str, Option<&str>); 2] = [
                    ("audio-autoip", Some("bestaudio/best")),
                    ("auto-autoip", None),
                ];
                let mut retry_path: Option<PathBuf> = None;
                let mut retry_error = String::new();
                'retry_rounds: for round in 0..2 {
                    for (idx, (profile_name, profile)) in retry_profiles.iter().enumerate() {
                        let retry_prefix = format!("{prefix}_retry{}_{}", round + 1, idx + 1);
                        let retry_template = cache_dir.join(format!("{retry_prefix}.%(ext)s"));
                        let mut retry = ytdlp_command(&ytdlp_path);
                        // First retry keeps the standard Android client; the
                        // second lets yt-dlp choose alternate supported clients.
                        // This also helps public videos which work in browsers
                        // but return HTTP 403 through a specific extractor client.
                        configure_ytdlp_youtube_client(&mut retry, &url, round == 0);
                        retry
                            .arg("--no-playlist")
                            .arg("--socket-timeout")
                            .arg(YTDLP_SOCKET_TIMEOUT_SECS)
                            .arg("--no-warnings")
                            .arg("--progress-template")
                            .arg(ytdlp_download_progress_template())
                            .arg("--extractor-retries")
                            .arg("3")
                            .arg("--fragment-retries")
                            .arg("3");
                        if let Some(profile) = profile {
                            retry.arg("-f").arg(profile);
                        }
                        retry
                            .arg("-o")
                            .arg(retry_template.to_string_lossy().to_string())
                            .arg("--")
                            .arg(&url)
                            .stdout(Stdio::null())
                            .stderr(Stdio::null());
                        if ytdlp_debug {
                            crate::log_debug(&format!(
                                "yt-dlp retry start: round={} profile={} format={:?} output_template={}",
                                round + 1,
                                profile_name,
                                profile,
                                retry_template.to_string_lossy()
                            ));
                        }
                        let mut cookies = YoutubeCookieLog::command(&retry, "download_retry");
                        match retry.spawn() {
                            Ok(mut retry_child) => {
                                let retry_start = std::time::Instant::now();
                                let mut retry_focus_keepalive = std::time::Instant::now();
                                let mut status_opt = None;
                                loop {
                                    match retry_child.try_wait() {
                                        Ok(Some(status)) => {
                                            status_opt = Some(status);
                                            break;
                                        }
                                        Ok(None) => {
                                            if pump_messages_detect_stream_cancel(parent, progress)
                                            {
                                                close_progress_dialog(progress);
                                                let _unused = retry_child.kill();
                                                return;
                                            }
                                            if retry_focus_keepalive.elapsed()
                                                > std::time::Duration::from_millis(300)
                                            {
                                                keep_stream_progress_focus(progress);
                                                retry_focus_keepalive = std::time::Instant::now();
                                            }
                                            if retry_start.elapsed()
                                                > std::time::Duration::from_secs(
                                                    STREAM_RETRY_TIMEOUT_SECS,
                                                )
                                            {
                                                let _unused = retry_child.kill();
                                                retry_error = format!(
                                                    "yt-dlp retry timeout (round={}, profile={}) after {}s",
                                                    round + 1,
                                                    profile_name,
                                                    STREAM_RETRY_TIMEOUT_SECS
                                                );
                                                crate::log_debug(&retry_error);
                                                break;
                                            }
                                            std::thread::sleep(std::time::Duration::from_millis(
                                                30,
                                            ));
                                        }
                                        Err(e) => {
                                            retry_error = format!(
                                                "yt-dlp retry wait error (round={}, profile={}): {}",
                                                round + 1,
                                                profile_name,
                                                e
                                            );
                                            crate::log_debug(&retry_error);
                                            break;
                                        }
                                    }
                                }
                                let status = status_opt;
                                if ytdlp_debug {
                                    crate::log_debug(&format!(
                                        "yt-dlp retry status: round={} profile={} format={:?} success={} code={:?}",
                                        round + 1,
                                        profile_name,
                                        profile,
                                        status.map(|s| s.success()).unwrap_or(false),
                                        status.and_then(|s| s.code())
                                    ));
                                }
                                if let Some(found) =
                                    find_latest_downloaded_stream_file(&cache_dir, &retry_prefix)
                                {
                                    if ytdlp_debug {
                                        log_stream_cache_snapshot(
                                            &cache_dir,
                                            &retry_prefix,
                                            "retry-found",
                                        );
                                    }
                                    cookies.outcome = "success";
                                    retry_path = Some(found);
                                    break 'retry_rounds;
                                }
                                if let Some(status) = status
                                    && !status.success()
                                {
                                    retry_error = format!(
                                        "yt-dlp retry failed (round={}, profile={}) exit_code={:?}",
                                        round + 1,
                                        profile_name,
                                        status.code()
                                    );
                                    crate::log_debug(&retry_error);
                                }
                            }
                            Err(e) => {
                                crate::log_debug(&format!(
                                    "yt-dlp retry spawn/output error (round={}, profile={}): {}",
                                    round + 1,
                                    profile_name,
                                    e
                                ));
                                if ytdlp_debug {
                                    crate::log_debug(&format!(
                                        "yt-dlp retry spawn/output error (round={}, profile={}): {}",
                                        round + 1,
                                        profile_name,
                                        e
                                    ));
                                }
                                retry_error = e.to_string();
                            }
                        }
                    }
                }
                if retry_path.is_none() {
                    if ytdlp_debug {
                        log_stream_cache_snapshot(&cache_dir, &prefix, "retry-missing");
                    }
                    let msg = if retry_error.trim().is_empty() {
                        err
                    } else {
                        retry_error
                    };
                    let message =
                        i18n::tr_f(language, "stream_audio.download_failed", &[("err", &msg)]);
                    close_progress_dialog(progress);
                    show_error(parent, language, &message);
                    return;
                }
                retry_path
            } else {
                let message =
                    i18n::tr_f(language, "stream_audio.download_failed", &[("err", &err)]);
                close_progress_dialog(progress);
                show_error(parent, language, &message);
                return;
            }
        };

        let Some(downloaded_path) = downloaded_path else {
            close_progress_dialog(progress);
            show_error(
                parent,
                language,
                &i18n::tr(language, "stream_audio.no_output"),
            );
            return;
        };
        let final_path = if let Some(convert_settings) = dialog_data
            .format
            .as_audio_convert_settings(dialog_data.quality)
        {
            let target_ext = dialog_data.format.extension().unwrap_or("mp3");
            let same_extension = downloaded_path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case(target_ext))
                .unwrap_or(false);
            let must_reencode_mp3 = matches!(
                (dialog_data.format, dialog_data.quality),
                (
                    StreamOutputFormat::Mp3,
                    StreamQualitySelection::BitrateKbps(_)
                )
            );
            if same_extension && !must_reencode_mp3 {
                crate::log_debug(&format!(
                    "stream conversion skipped: downloaded_path={} target_ext={} same_extension={} must_reencode_mp3={}",
                    downloaded_path.to_string_lossy(),
                    target_ext,
                    same_extension,
                    must_reencode_mp3
                ));
                close_progress_dialog(progress);
                downloaded_path.clone()
            } else {
                let converted_path = downloaded_path.with_extension(target_ext);
                crate::log_debug(&format!(
                    "stream conversion start: input={} output={} target_ext={} quality={:?} format={:?}",
                    downloaded_path.to_string_lossy(),
                    converted_path.to_string_lossy(),
                    target_ext,
                    dialog_data.quality,
                    dialog_data.format
                ));
                report_progress_status(
                    progress,
                    &i18n::tr(language, "stream_audio.progress_converting"),
                );
                report_progress(progress, 0);
                log_stream_focus_snapshot("stream_conversion.started", progress);
                let convert_result = convert_stream_audio_responsive(
                    parent,
                    progress,
                    &downloaded_path,
                    &converted_path,
                    convert_settings,
                    false,
                );
                crate::log_debug(&format!(
                    "stream conversion result: success={} output_exists={} output={}",
                    convert_result.is_ok(),
                    converted_path.exists(),
                    converted_path.to_string_lossy()
                ));
                report_progress(progress, 100);
                close_progress_dialog(progress);
                match convert_result {
                    Ok(()) => {
                        crate::log_if_err!(std::fs::remove_file(&downloaded_path));
                        converted_path
                    }
                    Err(err) => {
                        if err == "Conversion canceled." {
                            crate::log_debug("stream conversion cancelled by user");
                            crate::log_if_err!(std::fs::remove_file(&converted_path));
                            return;
                        }
                        show_error(
                            parent,
                            language,
                            &i18n::tr_f(language, "stream_audio.convert_failed", &[("err", &err)]),
                        );
                        return;
                    }
                }
            }
        } else {
            report_progress(progress, 100);
            close_progress_dialog(progress);
            downloaded_path
        };

        let playback_path = if let Some(title) = stream_title.as_ref() {
            let ext = final_path
                .extension()
                .and_then(|e| e.to_str())
                .filter(|e| !e.trim().is_empty())
                .unwrap_or("mp3");
            let target = unique_stream_named_path(&cache_dir, title, ext);
            if target != final_path {
                match std::fs::rename(&final_path, &target) {
                    Ok(()) => target,
                    Err(err) => {
                        crate::log_debug(&format!(
                            "Stream title rename failed ({} -> {}): {}",
                            final_path.to_string_lossy(),
                            target.to_string_lossy(),
                            err
                        ));
                        final_path.clone()
                    }
                }
            } else {
                final_path.clone()
            }
        } else {
            final_path.clone()
        };

        let cache_limit_bytes = with_state(parent, |state| {
            state.settings.podcast_cache_limit_mb as u64 * 1024 * 1024
        })
        .unwrap_or(500 * 1024 * 1024);
        crate::app_windows::podcasts_window::enforce_podcast_cache_limit(
            &cache_dir,
            cache_limit_bytes,
            Some(&playback_path),
        );

        crate::queue_audio_files_and_play(parent, vec![playback_path.clone()]);
        crate::editor_manager::mark_current_document_from_rss(parent, true);
        let episode_title = stream_title.or_else(|| {
            playback_path
                .file_stem()
                .and_then(|s| s.to_str())
                .map(|s| s.to_string())
        });
        crate::set_active_podcast_episode_info(
            parent,
            Some(url),
            None,
            episode_title,
            None,
            Some(playback_path),
        );
        if should_reopen_selection {
            update_youtube_return_context_from_selection(
                parent,
                StreamReturnContextUpdate {
                    original_input: &input,
                    collection_url: collection_url.as_deref(),
                    collection_page,
                    selected_label: selected_label.as_deref(),
                    previous_input: previous_input.as_deref(),
                    previous_collection_page,
                    previous_selected_label: previous_selected_label.as_deref(),
                },
            );
        } else {
            crate::set_active_youtube_return_context(parent, None, None);
        }
        crate::menu::update_playback_menu(parent, true);
        return;
    }
}

fn ensure_ytdlp_available(
    hwnd: HWND,
    language: Language,
    labels: &Labels,
    initial_progress: Option<HWND>,
) -> Result<Option<PathBuf>, String> {
    restore_stream_parent_focus(hwnd);
    let local_path = settings_dir().join(YTDLP_EXE_NAME);
    if local_path.exists() {
        let progress = initial_progress;
        if let Some(progress) = progress {
            report_progress_status(progress, &i18n::tr(language, "podcasts.loading"));
            keep_stream_progress_focus(progress);
        }
        // Update checks run asynchronously when the streaming dialog opens.
        if let Some(progress) = progress {
            keep_stream_progress_focus(progress);
        }
        restore_stream_parent_focus(hwnd);
        return Ok(Some(local_path));
    }
    if let Some(path_in_system) = find_ytdlp_in_path() {
        let progress = initial_progress;
        if let Some(progress) = progress {
            report_progress_status(progress, &i18n::tr(language, "podcasts.loading"));
            keep_stream_progress_focus(progress);
        }
        crate::log_debug(&format!(
            "{} {}",
            labels.ytdlp_found_in_path,
            path_in_system.display()
        ));
        let selected_path = path_in_system;
        if let Some(progress) = progress {
            keep_stream_progress_focus(progress);
        }
        restore_stream_parent_focus(hwnd);
        return Ok(Some(selected_path));
    }
    if let Some(progress) = initial_progress {
        close_progress_dialog(progress);
    }
    let title = to_wide(&confirm_title(language));
    let message = to_wide(&labels.ytdlp_prompt_download);
    let response = crate::message_box_w_safe(
        hwnd,
        PCWSTR(message.as_ptr()),
        PCWSTR(title.as_ptr()),
        MB_YESNO | MB_ICONQUESTION,
    );
    restore_stream_parent_focus(hwnd);
    if response != IDYES {
        return Ok(None);
    }
    let progress = open_progress_dialog(
        hwnd,
        language,
        "stream_audio.ytdlp_progress_title",
        "stream_audio.ytdlp_progress_downloading",
        false,
    );
    let download_result = download_ytdlp_responsive(hwnd, progress, &local_path);
    close_progress_dialog(progress);
    restore_stream_parent_focus(hwnd);
    match download_result {
        Ok(()) => Ok(Some(local_path)),
        Err(err) => Err(err),
    }
}

fn find_ytdlp_in_path() -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(YTDLP_EXE_NAME);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub(crate) const YTDLP_UPDATE_TIMER_ID: usize = 0xD0F3;
struct YtdlpUpdateNotice {
    installed: String,
    latest: String,
    external: bool,
    target: PathBuf,
}
type YtdlpUpdateResult = Result<Option<YtdlpUpdateNotice>, String>;
static YTDLP_UPDATE_RESULT: Mutex<Option<YtdlpUpdateResult>> = Mutex::new(None);

fn claim_ytdlp_update_check(checked: &AtomicBool) -> bool {
    !checked.swap(true, Ordering::SeqCst)
}

fn start_ytdlp_update_check(parent: HWND) {
    if !claim_ytdlp_update_check(&YTDLP_UPDATE_CHECKED) {
        return;
    }
    crate::log_debug("yt-dlp asynchronous update check started (once per session)");
    if unsafe { SetTimer(parent, YTDLP_UPDATE_TIMER_ID, 500, None) } == 0 {
        crate::log_debug("yt-dlp update notification timer unavailable");
        return;
    }
    std::thread::spawn(|| {
        let started = std::time::Instant::now();
        let result = (|| -> YtdlpUpdateResult {
            let target = settings_dir().join(YTDLP_EXE_NAME);
            let external = !target.is_file();
            let path = if external {
                let Some(path) = find_ytdlp_in_path() else {
                    return Ok(None);
                };
                path
            } else {
                target.clone()
            };
            let installed = ytdlp_installed_version(&path)?;
            let latest = fetch_latest_ytdlp_version()?;
            if compare_versions(&installed, &latest) != Some(CmpOrdering::Less) {
                return Ok(None);
            }
            Ok(Some(YtdlpUpdateNotice {
                installed,
                latest,
                external,
                target,
            }))
        })();
        crate::log_debug(&format!(
            "yt-dlp asynchronous update check completed: {} ms",
            started.elapsed().as_millis()
        ));
        if let Ok(mut pending) = YTDLP_UPDATE_RESULT.lock() {
            *pending = Some(result);
        }
    });
}

pub(crate) fn poll_ytdlp_update_check(parent: HWND) {
    // Never interrupt a modal search/input dialog or steal focus from another app.
    // Only the worker probes versions; this UI timer merely consumes its result.
    if !unsafe { IsWindowEnabled(parent).as_bool() } || unsafe { GetForegroundWindow() } != parent {
        return;
    }
    let result = YTDLP_UPDATE_RESULT
        .lock()
        .ok()
        .and_then(|mut result| result.take());
    let Some(result) = result else {
        return;
    };
    crate::log_if_err!(unsafe { KillTimer(parent, YTDLP_UPDATE_TIMER_ID) });
    let notice = match result {
        Ok(Some(notice)) => notice,
        Ok(None) => return,
        Err(err) => {
            crate::log_debug(&format!("yt-dlp asynchronous update check failed: {err}"));
            return;
        }
    };
    let language = with_state(parent, |state| state.settings.language).unwrap_or_default();
    if notice.external {
        let labels = labels(language);
        crate::log_debug(&format!(
            "{} / {}",
            labels.ytdlp_path_update_download_local, labels.ytdlp_path_update_keep_system
        ));
    }
    let prompt = i18n::tr_f(
        language,
        if notice.external {
            "youtube.ytdlp_path_update_prompt"
        } else {
            "youtube.ytdlp_update_prompt"
        },
        &[("current", &notice.installed), ("latest", &notice.latest)],
    );
    let title = to_wide(&confirm_title(language));
    let message = to_wide(&prompt);
    let response = crate::message_box_w_safe(
        parent,
        PCWSTR(message.as_ptr()),
        PCWSTR(title.as_ptr()),
        MB_YESNO | MB_ICONQUESTION,
    );
    restore_stream_parent_focus(parent);
    if response != IDYES {
        return;
    }
    let progress = open_progress_dialog(
        parent,
        language,
        "stream_audio.ytdlp_progress_title",
        "stream_audio.ytdlp_progress_downloading",
        false,
    );
    let result = download_ytdlp_responsive(parent, progress, &notice.target);
    close_progress_dialog(progress);
    restore_stream_parent_focus(parent);
    if let Err(err) = result {
        crate::log_debug(&format!("yt-dlp update failed: {err}"));
        show_error(parent, language, &labels(language).ytdlp_update_failed);
    } else {
        crate::log_debug("yt-dlp update completed successfully");
        crate::show_info(
            parent,
            language,
            &i18n::tr(language, "youtube.ytdlp_update_success"),
        );
    }
}

#[cfg(test)]
mod ytdlp_session_check_tests {
    use super::*;
    #[test]
    fn check_is_claimed_once_even_by_concurrent_openings() {
        let flag = Arc::new(AtomicBool::new(false));
        let threads: Vec<_> = (0..12)
            .map(|_| {
                let flag = Arc::clone(&flag);
                std::thread::spawn(move || claim_ytdlp_update_check(&flag))
            })
            .collect();
        assert_eq!(
            threads
                .into_iter()
                .filter_map(|thread| thread.join().ok())
                .filter(|claimed| *claimed)
                .count(),
            1
        );
        assert!(!claim_ytdlp_update_check(&flag));
    }
    #[test]
    fn new_session_can_check_again() {
        let first = AtomicBool::new(false);
        let next = AtomicBool::new(false);
        assert!(claim_ytdlp_update_check(&first));
        assert!(!claim_ytdlp_update_check(&first));
        assert!(claim_ytdlp_update_check(&next));
    }
}

fn ytdlp_installed_version(path: &Path) -> Result<String, String> {
    let output = ytdlp_command(path)
        .arg("--version")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|err| err.to_string())?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(stderr.trim().to_string());
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let version = stdout.trim();
    if version.is_empty() {
        return Err("Empty yt-dlp version".to_string());
    }
    Ok(version.to_string())
}

fn fetch_latest_ytdlp_version() -> Result<String, String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(YTDLP_USER_AGENT)
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|err| err.to_string())?;
    let resp = client
        .get(YTDLP_LATEST_API_URL)
        .send()
        .map_err(|err| err.to_string())?;
    let resp = resp.error_for_status().map_err(|err| err.to_string())?;
    let value: serde_json::Value = resp.json().map_err(|err| err.to_string())?;
    let tag = value
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let version = tag.trim_start_matches('v');
    if version.is_empty() {
        return Err("Missing yt-dlp tag_name".to_string());
    }
    Ok(version.to_string())
}

fn compare_versions(current: &str, latest: &str) -> Option<CmpOrdering> {
    let parse = |input: &str| {
        input
            .split('.')
            .map(|part| part.trim().parse::<u32>())
            .collect::<Result<Vec<_>, _>>()
            .ok()
    };
    let a = parse(current)?;
    let b = parse(latest)?;
    let max_len = a.len().max(b.len());
    for idx in 0..max_len {
        let left = *a.get(idx).unwrap_or(&0);
        let right = *b.get(idx).unwrap_or(&0);
        match left.cmp(&right) {
            CmpOrdering::Equal => {}
            other => return Some(other),
        }
    }
    Some(CmpOrdering::Equal)
}

// Network reads run off the UI thread so painting and accessibility stay responsive.
fn download_ytdlp_responsive(parent: HWND, dialog: HWND, target: &Path) -> Result<(), String> {
    let target = target.to_path_buf();
    let progress = Arc::new(AtomicU32::new(0));
    let worker_progress = Arc::clone(&progress);
    let worker = std::thread::Builder::new()
        .name("ytdlp-download".to_string())
        .spawn(move || {
            download_tool_with_progress(YTDLP_DOWNLOAD_URL, &target, |pct| {
                worker_progress.store(pct, Ordering::Relaxed);
            })
        })
        .map_err(|err| err.to_string())?;
    crate::app_windows::podcast_save_window::enable_accessible_progress_context(dialog);
    crate::app_windows::podcast_save_window::focus_primary_control(dialog);
    let mut last_reported = u32::MAX;
    let mut last_focus_keepalive = std::time::Instant::now();
    while !worker.is_finished() {
        ignore_bool(pump_messages_detect_stream_cancel(parent, dialog));
        let pct = progress.load(Ordering::Relaxed);
        if pct != last_reported {
            report_progress(dialog, pct);
            last_reported = pct;
        }
        if last_focus_keepalive.elapsed() >= std::time::Duration::from_millis(300) {
            keep_stream_progress_focus(dialog);
            last_focus_keepalive = std::time::Instant::now();
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let result = worker
        .join()
        .map_err(|_| "yt-dlp download worker panicked".to_string())?;
    if result.is_ok() {
        report_progress(dialog, 100);
    }
    result
}

fn download_tool_with_progress<F: FnMut(u32)>(
    url: &str,
    target: &Path,
    mut progress_cb: F,
) -> Result<(), String> {
    let _power_awake = crate::power_awake::acquire("download");
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    let temp_path = target.with_extension("download");
    let client = reqwest::blocking::Client::builder()
        .user_agent(YTDLP_USER_AGENT)
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|err| err.to_string())?;
    let mut resp = client.get(url).send().map_err(|err| err.to_string())?;
    resp = resp.error_for_status().map_err(|err| err.to_string())?;
    let expected_len = resp.content_length();
    let mut file = std::fs::File::create(&temp_path).map_err(|err| err.to_string())?;
    let mut written = 0u64;
    let mut buf = [0u8; 64 * 1024];
    let mut last_reported = 0u32;
    loop {
        let read = std::io::Read::read(&mut resp, &mut buf).map_err(|err| err.to_string())?;
        if read == 0 {
            break;
        }
        std::io::Write::write_all(&mut file, &buf[..read]).map_err(|err| err.to_string())?;
        written = written.saturating_add(read as u64);
        if let Some(expected) = expected_len
            && expected > 0
        {
            let pct = ((written.saturating_mul(100)) / expected).min(100) as u32;
            if pct > last_reported {
                last_reported = pct;
                progress_cb(pct);
            }
        }
    }
    file.sync_all().map_err(|err| err.to_string())?;
    if last_reported < 100 {
        progress_cb(100);
    }
    if let Some(expected) = expected_len
        && written != expected
    {
        crate::log_if_err!(std::fs::remove_file(&temp_path));
        return Err("Incomplete tool download".to_string());
    }
    if target.exists()
        && let Err(err) = std::fs::remove_file(target)
    {
        crate::log_if_err!(std::fs::remove_file(&temp_path));
        return Err(err.to_string());
    }
    std::fs::rename(&temp_path, target).map_err(|err| err.to_string())?;
    Ok(())
}

fn fetch_transcript_list_with_ytdlp(
    ytdlp_path: &Path,
    url: &str,
) -> Result<Vec<YtSubtitleOption>, ImportError> {
    let mut command = ytdlp_command(ytdlp_path);
    configure_ytdlp_youtube_client(&mut command, url, true);
    command
        .arg("--no-playlist")
        .arg("--socket-timeout")
        .arg(YTDLP_SOCKET_TIMEOUT_SECS)
        .arg("--skip-download")
        .arg("--ignore-no-formats-error")
        .arg("--list-subs")
        .arg("--no-warnings")
        .arg("--force-ipv4")
        .arg(url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut cookies = YoutubeCookieLog::command(&command, "transcript_list");
    let output = cookies
        .output(&mut command)
        .map_err(|err| ImportError::Other(err.to_string()))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = format!("{stdout}\n{stderr}");

    if !output.status.success() {
        if combined.to_lowercase().contains("no subtitles") {
            cookies.outcome = "no_transcript";
            return Err(ImportError::NoTranscript);
        }
        return Err(ImportError::Other(if cookies.browser.is_some() {
            "yt-dlp failed with browser cookies".to_string()
        } else {
            combined.trim().to_string()
        }));
    }

    let mut items = parse_ytdlp_subtitle_list(&combined);
    if items.is_empty() && combined.to_lowercase().contains("no subtitles") {
        cookies.outcome = "no_transcript";
        return Err(ImportError::NoTranscript);
    }

    items.sort_by(|a, b| {
        a.is_generated
            .cmp(&b.is_generated)
            .then(a.language.cmp(&b.language))
            .then(a.code.cmp(&b.code))
    });
    cookies.outcome = if items.is_empty() { "empty" } else { "success" };
    Ok(items)
}

fn parse_ytdlp_subtitle_list(output: &str) -> Vec<YtSubtitleOption> {
    let mut items = Vec::new();
    let mut mode_generated = None;
    for raw in output.lines() {
        let line = raw.trim();
        if line.is_empty() {
            mode_generated = None;
            continue;
        }
        let lower = line.to_lowercase();
        if lower.contains("available subtitles") {
            mode_generated = Some(false);
            continue;
        }
        if lower.contains("available automatic captions") {
            mode_generated = Some(true);
            continue;
        }
        let Some(is_generated) = mode_generated else {
            continue;
        };
        if line.starts_with("Language") {
            continue;
        }
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.is_empty() {
            continue;
        }
        let code = tokens[0].trim();
        if code.is_empty() || code.eq_ignore_ascii_case("language") {
            continue;
        }
        let mut name_parts = Vec::new();
        for token in tokens.iter().skip(1) {
            if is_subtitle_format_token(token) {
                break;
            }
            name_parts.push(*token);
        }
        let language = if name_parts.is_empty() {
            code.to_string()
        } else {
            name_parts.join(" ")
        };
        items.push(YtSubtitleOption {
            language,
            code: code.to_string(),
            caption_url: None,
            is_generated,
        });
    }
    items
}

fn is_subtitle_format_token(token: &str) -> bool {
    let trimmed = token.trim_matches(|c: char| c == ',' || c == ';');
    let lower = trimmed.to_lowercase();
    matches!(
        lower.as_str(),
        "vtt" | "srt" | "ttml" | "srv3" | "srv2" | "srv1" | "json3" | "ass" | "ssa" | "lrc"
    ) || lower.contains(',')
}

#[derive(Debug)]
enum ImportError {
    InvalidUrl,
    NoTranscript,
    RateLimited,
    YtdlpUnavailable,
    Other(String),
}

fn fetch_transcript_text_with_fallback(
    transcript: &YtSubtitleOption,
    include_timestamps: bool,
    ytdlp_path: Option<&Path>,
    download_url: Option<&str>,
) -> Result<String, ImportError> {
    // The second pass already has yt-dlp, so do not repeat the same failed URL.
    if ytdlp_path.is_none()
        && let Some(url) = &transcript.caption_url
    {
        match fetch_transcript_text_innertube(url, include_timestamps) {
            Ok(text) => return Ok(text),
            Err(ImportError::RateLimited) => return Err(ImportError::RateLimited),
            Err(_) => crate::log_debug("InnerTube transcript unavailable, falling back to yt-dlp"),
        }
    }

    // Fallback to yt-dlp
    let ytdlp_path = ytdlp_path.ok_or(ImportError::YtdlpUnavailable)?;
    let download_url = download_url.ok_or(ImportError::InvalidUrl)?;
    fetch_transcript_text_with_ytdlp(
        ytdlp_path,
        download_url,
        &transcript.code,
        transcript.is_generated,
        include_timestamps,
    )
}

fn fetch_transcript_text_with_ytdlp(
    ytdlp_path: &Path,
    url: &str,
    language_code: &str,
    is_generated: bool,
    include_timestamps: bool,
) -> Result<String, ImportError> {
    let temp_dir = std::env::temp_dir().join(format!("sonarpad_ytdlp_{}", std::process::id()));
    if let Err(err) = std::fs::create_dir_all(&temp_dir) {
        return Err(ImportError::Other(format!(
            "Failed to create temp dir: {err}"
        )));
    }
    let output_template = temp_dir.join("yt_transcript_%(id)s.%(ext)s");
    let output_template_str = output_template.to_string_lossy().to_string();
    let mut cmd = ytdlp_command(ytdlp_path);
    configure_ytdlp_youtube_client(&mut cmd, url, true);
    cmd.arg("--no-playlist")
        .arg("--socket-timeout")
        .arg(YTDLP_SOCKET_TIMEOUT_SECS)
        .arg("--skip-download")
        .arg("--ignore-no-formats-error");

    // Use --write-sub for manual subtitles, --write-auto-sub for auto-generated
    if is_generated {
        cmd.arg("--write-auto-sub");
    } else {
        cmd.arg("--write-sub");
    }

    cmd.arg("--sub-lang")
        .arg(language_code)
        .arg("--sub-format")
        .arg("vtt/srt")
        .arg("--no-warnings")
        .arg("--force-ipv4")
        .arg("-o")
        .arg(output_template_str)
        .arg(url);

    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut cookies = YoutubeCookieLog::command(&cmd, "transcript_text");
    let output = cookies
        .output(&mut cmd)
        .map_err(|err| ImportError::Other(err.to_string()))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        let combined = format!("{stdout}\n{stderr}");
        if combined.contains("No subtitles") || combined.contains("no subtitles") {
            cleanup_ytdlp_temp_dir(&temp_dir);
            cookies.outcome = "no_transcript";
            return Err(ImportError::NoTranscript);
        }
        if combined.contains("HTTP Error 429")
            || combined.contains("Too Many Requests")
            || combined.contains("too many requests")
        {
            cookies.outcome = "rate_limited";
            cleanup_ytdlp_temp_dir(&temp_dir);
            return Err(ImportError::RateLimited);
        }
        cleanup_ytdlp_temp_dir(&temp_dir);
        return Err(ImportError::Other(if cookies.browser.is_some() {
            "yt-dlp failed with browser cookies".to_string()
        } else {
            combined.trim().to_string()
        }));
    }

    let mut subtitle_path = parse_ytdlp_subtitle_path(&stdout)
        .or_else(|| parse_ytdlp_subtitle_path(&stderr))
        .filter(|path| path.exists());
    if subtitle_path.is_none() {
        subtitle_path = find_ytdlp_subtitle_in_dir(&temp_dir, language_code);
    }

    let subtitle_path = match subtitle_path {
        Some(path) => path,
        None => {
            cleanup_ytdlp_temp_dir(&temp_dir);
            cookies.outcome = "no_transcript";
            return Err(ImportError::NoTranscript);
        }
    };

    let content = std::fs::read_to_string(&subtitle_path)
        .map_err(|err| ImportError::Other(err.to_string()))?;
    let text = parse_subtitle_text(&content, include_timestamps);
    if text.trim().is_empty() {
        cleanup_ytdlp_temp_dir(&temp_dir);
        cookies.outcome = "no_transcript";
        return Err(ImportError::NoTranscript);
    }
    cleanup_ytdlp_temp_dir(&temp_dir);
    cookies.outcome = "success";
    Ok(text)
}

fn error_message(language: Language, err: &ImportError) -> String {
    let labels = labels(language);
    match err {
        ImportError::InvalidUrl => labels.invalid_url,
        ImportError::NoTranscript => labels.no_transcript,
        ImportError::RateLimited => labels.rate_limited,
        ImportError::YtdlpUnavailable => labels.ytdlp_download_failed,
        ImportError::Other(msg) => {
            crate::log_debug(&format!("YouTube transcript import error: {}", msg));
            labels.import_error
        }
    }
}

fn clean_transcript_text(text: &str) -> String {
    let trimmed = text.trim_start();
    let cleaned = trimmed.strip_prefix(">>").unwrap_or(trimmed).trim_start();
    let stripped = strip_vtt_inline_tags(cleaned);
    let decoded = decode_html_entities(&stripped);
    decoded.trim().to_string()
}

fn strip_vtt_inline_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ => {
                if !in_tag {
                    out.push(ch);
                }
            }
        }
    }
    out
}

fn decode_html_entities(input: &str) -> String {
    input
        .replace("&gt;", ">")
        .replace("&lt;", "<")
        .replace("&amp;", "&")
        .replace("&nbsp;", " ")
}

fn format_timestamp(seconds: f64) -> String {
    let total = seconds.max(0.0).floor() as u64;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let secs = total % 60;
    if hours > 0 {
        format!("{hours:02}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes:02}:{secs:02}")
    }
}

fn parse_ytdlp_subtitle_path(output: &str) -> Option<PathBuf> {
    for line in output.lines() {
        if let Some(idx) = line.find("Writing video subtitles to:") {
            let path = line[(idx + "Writing video subtitles to:".len())..].trim();
            if !path.is_empty() {
                return Some(PathBuf::from(path));
            }
        }
    }
    None
}

fn find_ytdlp_subtitle_in_dir(dir: &Path, language_code: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                crate::log_debug(&format!("yt-dlp temp dir entry error: {}", err));
                continue;
            }
        };
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = match path.file_name().and_then(|s| s.to_str()) {
            Some(name) => name,
            None => continue,
        };
        if !name.contains(language_code) {
            continue;
        }
        if name.ends_with(".vtt") || name.ends_with(".srt") {
            return Some(path);
        }
    }
    None
}

fn parse_subtitle_text(content: &str, include_timestamps: bool) -> String {
    // First pass: collect all unique text segments with their timestamps
    let mut segments: Vec<(Option<String>, String)> = Vec::new();
    let mut current_stamp: Option<String> = None;
    let mut seen_texts: std::collections::HashSet<String> = std::collections::HashSet::new();

    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("WEBVTT")
            || line.starts_with("NOTE")
            || line.starts_with("STYLE")
            || line.starts_with("REGION")
            || line.starts_with("Kind:")
            || line.starts_with("Language:")
            || line.starts_with("X-TIMESTAMP-MAP")
        {
            continue;
        }
        if line.contains("-->") {
            current_stamp = parse_subtitle_timestamp(line);
            continue;
        }
        if line.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let preferred = select_vtt_payload_line(line);
        let cleaned = clean_transcript_text(preferred);
        if cleaned.is_empty() {
            continue;
        }

        // Skip if we've already seen this exact text
        if seen_texts.contains(&cleaned) {
            continue;
        }
        seen_texts.insert(cleaned.clone());
        segments.push((current_stamp.clone(), cleaned));
    }

    // Build output, merging consecutive segments without repeating text
    let mut lines_out: Vec<String> = Vec::new();
    let mut current_text = String::new();
    let mut current_ts: Option<String> = None;

    for (stamp, text) in segments {
        // Check if this text is a continuation (previous text is prefix of current)
        if !current_text.is_empty() && text.starts_with(&current_text) {
            // This is a continuation, extract only the new part
            let new_part = text[current_text.len()..].trim();
            if !new_part.is_empty() {
                current_text = text;
            }
        } else if !current_text.is_empty() && current_text.starts_with(&text) {
            // Current text already contains this, skip
            continue;
        } else {
            // New segment, flush previous
            if !current_text.is_empty() {
                if include_timestamps {
                    if let Some(ts) = &current_ts {
                        lines_out.push(format!("[{ts}] {current_text}"));
                    } else {
                        lines_out.push(current_text.clone());
                    }
                } else {
                    lines_out.push(current_text.clone());
                }
            }
            current_text = text;
            current_ts = stamp;
        }
    }

    // Flush last segment
    if !current_text.is_empty() {
        if include_timestamps {
            if let Some(ts) = &current_ts {
                lines_out.push(format!("[{ts}] {current_text}"));
            } else {
                lines_out.push(current_text);
            }
        } else {
            lines_out.push(current_text);
        }
    }

    if include_timestamps {
        collapse_repeated_lines(&lines_out).join("\n")
    } else {
        collapse_repeated_phrases(&lines_out.join(" "))
    }
}

/// Remove consecutive duplicate lines (ignoring timestamps for comparison)
fn collapse_repeated_lines(lines: &[String]) -> Vec<String> {
    if lines.is_empty() {
        return Vec::new();
    }
    let mut result = Vec::with_capacity(lines.len());
    let mut last_text = String::new();

    for line in lines {
        // Extract text without timestamp for comparison
        let text = if line.starts_with('[') {
            line.find("] ").map(|i| &line[i + 2..]).unwrap_or(line)
        } else {
            line.as_str()
        };

        if text != last_text {
            result.push(line.clone());
            last_text = text.to_string();
        }
    }
    result
}

fn select_vtt_payload_line(line: &str) -> &str {
    if let Some(idx) = line.rfind('>') {
        let tail = line[idx + 1..].trim();
        if !tail.is_empty() {
            return tail;
        }
    }
    line
}

fn parse_subtitle_timestamp(line: &str) -> Option<String> {
    let start = line.split("-->").next()?.trim();
    let time = start.split_whitespace().next()?.trim();
    let time = time.split(',').next().unwrap_or(time);
    let parts: Vec<&str> = time.split(':').collect();
    let (hours, minutes, seconds) = match parts.len() {
        3 => {
            let hours = parts[0].parse::<u64>().ok()?;
            let minutes = parts[1].parse::<u64>().ok()?;
            let seconds = parse_seconds(parts[2])?;
            (hours, minutes, seconds)
        }
        2 => {
            let minutes = parts[0].parse::<u64>().ok()?;
            let seconds = parse_seconds(parts[1])?;
            (0, minutes, seconds)
        }
        _ => return None,
    };
    let total = (hours * 3600) + (minutes * 60) + seconds;
    Some(format_timestamp(total as f64))
}

fn parse_seconds(part: &str) -> Option<u64> {
    let main = part.split('.').next().unwrap_or(part);
    main.parse::<u64>().ok()
}

fn collapse_repeated_phrases(text: &str) -> String {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    if tokens.len() < 2 {
        return text.to_string();
    }
    let normalized: Vec<String> = tokens.iter().map(|t| normalize_token(t)).collect();
    let mut out: Vec<&str> = Vec::with_capacity(tokens.len());
    let mut i = 0;
    let max_k = 20usize;
    while i < tokens.len() {
        let mut matched = false;
        let max_len = (tokens.len() - i) / 2;
        let upper = max_k.min(max_len);
        // Check phrases from longest to shortest, including single words (k >= 1)
        for k in (1..=upper).rev() {
            if i + 2 * k <= tokens.len() && normalized[i..i + k] == normalized[i + k..i + 2 * k] {
                out.extend_from_slice(&tokens[i..i + k]);
                i += k;
                // Skip all subsequent repetitions
                while i + k <= tokens.len() && normalized[i - k..i] == normalized[i..i + k] {
                    i += k;
                }
                matched = true;
                break;
            }
        }
        if !matched {
            out.push(tokens[i]);
            i += 1;
        }
    }
    out.join(" ")
}

fn normalize_token(token: &str) -> String {
    let mut out = String::with_capacity(token.len());
    for ch in token.chars() {
        if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
        }
    }
    out
}

fn cleanup_ytdlp_temp_dir(dir: &Path) {
    if !dir.exists() {
        return;
    }
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(err) => {
                    crate::log_debug(&format!("yt-dlp temp cleanup entry error: {}", err));
                    continue;
                }
            };
            let path = entry.path();
            if path.is_file() {
                crate::log_if_err!(std::fs::remove_file(&path));
            }
        }
    }
    crate::log_if_err!(std::fs::remove_dir(dir));
}

fn fetch_transcript_list_with_retry(
    ytdlp_path: &Path,
    url: &str,
    cancelled: &Arc<AtomicBool>,
) -> Result<Vec<YtSubtitleOption>, ImportError> {
    let mut attempts = 0;
    loop {
        if cancelled.load(Ordering::Relaxed) {
            return Err(ImportError::Other("Cancelled".to_string()));
        }
        match fetch_transcript_list_with_ytdlp(ytdlp_path, url) {
            Ok(list) => return Ok(list),
            Err(e) => {
                attempts += 1;
                if attempts >= 5 {
                    return Err(e);
                }
                match e {
                    ImportError::Other(_) => {
                        std::thread::sleep(std::time::Duration::from_millis(
                            500 * 2u64.pow(attempts - 1),
                        ));
                    }
                    _ => return Err(e),
                }
            }
        }
    }
}

fn fetch_transcript_text_with_retry(
    transcript: &YtSubtitleOption,
    include_timestamps: bool,
    cancelled: &Arc<AtomicBool>,
    ytdlp_path: Option<&Path>,
    download_url: Option<&str>,
) -> Result<String, ImportError> {
    let mut attempts = 0;
    loop {
        if cancelled.load(Ordering::Relaxed) {
            return Err(ImportError::Other("Cancelled".to_string()));
        }
        match fetch_transcript_text_with_fallback(
            transcript,
            include_timestamps,
            ytdlp_path,
            download_url,
        ) {
            Ok(text) => return Ok(text),
            Err(e) => {
                attempts += 1;
                if attempts >= 5 {
                    return Err(e);
                }
                match e {
                    ImportError::Other(_) => {
                        std::thread::sleep(std::time::Duration::from_millis(
                            500 * 2u64.pow(attempts - 1),
                        ));
                    }
                    _ => return Err(e),
                }
            }
        }
    }
}

// ============================================================================
// YouTube InnerTube API (direct access - faster and cleaner transcripts)
// ============================================================================

/// Fetch transcript list using YouTube's InnerTube API directly
/// Returns None if the API fails (will fallback to yt-dlp)
fn fetch_transcript_list_innertube(video_id: &str) -> Option<Vec<YtSubtitleOption>> {
    let data = crate::sonarmusic::youtube_caption_player(video_id)
        .map_err(|error| crate::log_debug(&format!("YouTube caption lookup failed: {error}")))
        .ok()?;
    parse_innertube_caption_tracks(&data)
}

fn parse_innertube_caption_tracks(data: &serde_json::Value) -> Option<Vec<YtSubtitleOption>> {
    let caption_tracks =
        data["captions"]["playerCaptionsTracklistRenderer"]["captionTracks"].as_array()?;
    let mut items = Vec::new();
    for track in caption_tracks {
        // Get required fields - skip track if missing
        let language_code = match track.get("languageCode").and_then(|c| c.as_str()) {
            Some(c) => c,
            None => continue,
        };

        let Some(url) = track["baseUrl"]
            .as_str()
            .and_then(|s| reqwest::Url::parse(s).ok())
        else {
            continue;
        };
        if url.scheme() != "https"
            || !url
                .host_str()
                .is_some_and(|host| host == "youtube.com" || host.ends_with(".youtube.com"))
        {
            continue;
        }

        // Filter out non-subtitle tracks (like live_chat)
        let vss_id = track.get("vssId").and_then(|v| v.as_str()).unwrap_or("");
        if vss_id.contains("live_chat") || language_code.contains("live_chat") {
            crate::log_debug(&format!(
                "InnerTube: skipping non-subtitle track: {}",
                vss_id
            ));
            continue;
        }

        let is_generated = track.get("kind").and_then(|k| k.as_str()) == Some("asr");

        // Extract language name
        let language = track
            .get("name")
            .and_then(|n| {
                n.get("runs")
                    .and_then(|r| r.as_array())
                    .and_then(|arr| arr.first())
                    .and_then(|first| first.get("text"))
                    .and_then(|t| t.as_str())
                    .or_else(|| n.get("simpleText").and_then(|s| s.as_str()))
            })
            .unwrap_or(language_code);

        // Filter out non-language entries
        let lang_lower = language.to_lowercase();
        if lang_lower.contains("live chat")
            || lang_lower.contains("livechat")
            || lang_lower.contains("json")
        {
            crate::log_debug(&format!(
                "InnerTube: skipping non-subtitle language: {}",
                language
            ));
            continue;
        }

        items.push(YtSubtitleOption {
            language: language.to_string(),
            code: language_code.to_owned(),
            caption_url: Some(url),
            is_generated,
        });
    }

    if items.is_empty() {
        crate::log_debug("InnerTube: no valid subtitle tracks found");
        return None;
    }

    crate::log_debug(&format!("InnerTube: found {} subtitle tracks", items.len()));

    // Sort: manual first, then by language
    items.sort_by(|a, b| {
        a.is_generated
            .cmp(&b.is_generated)
            .then(a.language.cmp(&b.language))
    });

    Some(items)
}

/// Fetch transcript text using YouTube's InnerTube API directly
fn fetch_transcript_text_innertube(
    base_url: &reqwest::Url,
    include_timestamps: bool,
) -> Result<String, ImportError> {
    let mut url = base_url.clone();
    url.query_pairs_mut()
        .clear()
        .extend_pairs(base_url.query_pairs().filter(|(key, _)| key != "fmt"))
        .append_pair("fmt", "json3");
    let response = reqwest::blocking::Client::new()
        .get(url)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .map_err(|_| ImportError::Other("Caption request failed".into()))?;
    let status = response.status();
    crate::log_debug(&format!("YouTube direct captions HTTP {status}"));
    if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
        return Err(ImportError::RateLimited);
    }
    if !status.is_success() {
        return Err(ImportError::NoTranscript);
    }
    let body = response.text().map_err(|_| ImportError::NoTranscript)?;
    let text = parse_innertube_transcript(&body, include_timestamps);
    if text.is_empty() {
        return Err(ImportError::NoTranscript);
    }
    crate::log_debug("InnerTube transcript fetch successful");
    Ok(text)
}

fn parse_innertube_transcript(body: &str, include_timestamps: bool) -> String {
    let mut segments: Vec<(f64, String)> = Vec::new();
    if body.trim_start().starts_with('{') {
        let Ok(data) = serde_json::from_str::<serde_json::Value>(body) else {
            return String::new();
        };
        for event in data["events"].as_array().into_iter().flatten() {
            let text = event["segs"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|segment| segment["utf8"].as_str())
                .collect::<String>();
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            if !text.is_empty() {
                let start = event["tStartMs"].as_f64().unwrap_or_default() / 1000.0;
                segments.push((start, text));
            }
        }
    } else {
        // Older caption responses use srv3 XML.
        for line in body.lines() {
            let line = line.trim();
            if !line.starts_with("<p ") || !line.contains("t=") {
                continue;
            }

            // Extract timestamp (in milliseconds)
            let start_ms = extract_xml_attr(line, "t").unwrap_or(0.0);
            let start_sec = start_ms / 1000.0;

            // Extract text from <s> tags or directly from <p>
            let text = extract_transcript_text(line);
            let text = decode_xml_entities(&text);
            let text = text.trim().to_string();

            if !text.is_empty() {
                segments.push((start_sec, text));
            }
        }
    }
    if segments.is_empty() {
        return String::new();
    }

    if include_timestamps {
        segments
            .iter()
            .map(|(start, text)| format!("[{}] {}", format_timestamp(*start), text))
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        let full_text = segments
            .iter()
            .map(|(_, t)| t.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        collapse_repeated_phrases(&full_text)
    }
}

/// Extract text content from a <p> line (handles <s> sub-elements)
fn extract_transcript_text(line: &str) -> String {
    // Find the first '>' which ends the opening <p ...> tag
    let start = match line.find('>') {
        Some(pos) => pos + 1,
        None => return String::new(),
    };

    // Find </p> to get the end
    let end = line.rfind("</p>").unwrap_or(line.len());

    if start >= end {
        return String::new();
    }

    let content = &line[start..end];

    // Remove all tags and keep only text
    let mut result = String::new();
    let mut in_tag = false;

    for c in content.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => result.push(c),
            _ => {}
        }
    }

    result
}

fn extract_xml_attr(line: &str, attr: &str) -> Option<f64> {
    let pattern = format!("{}=\"", attr);
    let start = line.find(&pattern)?;
    let after = &line[start + pattern.len()..];
    let end = after.find('"')?;
    after[..end].parse().ok()
}

fn decode_xml_entities(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .replace("&apos;", "'")
}

#[cfg(test)]
mod youtube_caption_tests {
    use super::*;

    #[test]
    fn caption_list_does_not_require_video_formats_or_display_signed_urls() {
        let data = serde_json::json!({"captions":{"playerCaptionsTracklistRenderer":{
            "captionTracks":[
                {"languageCode":"it","baseUrl":"https://www.youtube.com/api/timedtext?v=example",
                 "name":{"runs":[{"text":"Italian"}]},"kind":"asr"},
                {"languageCode":"en","baseUrl":"https://example.org/caption"},
                {"languageCode":"live_chat","baseUrl":"https://www.youtube.com/api/timedtext"}
            ]
        }}});
        let tracks = parse_innertube_caption_tracks(&data).unwrap();
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].code, "it");
        assert_eq!(tracks[0].language, "Italian");
        assert!(tracks[0].is_generated);
        assert!(tracks[0].caption_url.is_some());
    }

    #[test]
    fn json3_keeps_word_spacing_and_optional_timestamps() {
        let body = r#"{"events":[
            {"tStartMs":0,"wWinId":1},
            {"tStartMs":1500,"segs":[{"utf8":"Ciao"},{"utf8":" a tutti."}]},
            {"tStartMs":2400,"segs":[{"utf8":"\n"}]},
            {"tStartMs":3661300,"segs":[{"utf8":"È una prova."}]}
        ]}"#;
        assert_eq!(
            parse_innertube_transcript(body, true),
            "[00:01] Ciao a tutti.\n[01:01:01] È una prova."
        );
        assert_eq!(
            parse_innertube_transcript(body, false),
            "Ciao a tutti. È una prova."
        );
    }

    #[test]
    fn older_captions_and_empty_responses_are_handled() {
        let xml = r#"<p t="62000"><s>Uno</s><s> &amp; due</s></p>"#;
        assert_eq!(parse_innertube_transcript(xml, true), "[01:02] Uno & due");
        for invalid in ["", "{}", "{invalid", "<html>error</html>"] {
            assert!(parse_innertube_transcript(invalid, false).is_empty());
        }
    }
}

#[cfg(test)]
mod stream_search_return_tests {
    use super::ResolvedStreamSelection;
    fn selection(collection: Option<&str>) -> ResolvedStreamSelection {
        ResolvedStreamSelection {
            playlist: None,
            url: "https://www.youtube.com/watch?v=4K6cvc27_CE".into(),
            collection_url: collection.map(str::to_owned),
            collection_page: collection.map(|_| 3),
            selected_label: Some("Track".into()),
            selected_title: Some("Track".into()),
            previous_input: None,
            previous_collection_page: None,
            previous_selected_label: None,
        }
    }
    #[test]
    fn playback_from_second_search_page_keeps_page_and_selection() {
        let mut s = selection(None);
        s.remember_search_page("query", 1, "Second page video".into());
        assert_eq!(s.collection_page, Some(1));
        assert_eq!(s.selected_label.as_deref(), Some("Second page video"));
        assert!(s.previous_input.is_none());
        assert_eq!(s.collection_page.map(|p| p.saturating_sub(1)), Some(0));
    }
    #[test]
    fn collection_return_remembers_parent_search_page() {
        let mut s = selection(Some("https://www.youtube.com/playlist?list=PLtest"));
        s.remember_search_page("query", 2, "Playlist result".into());
        assert_eq!(s.collection_page, Some(3));
        assert_eq!(s.selected_label.as_deref(), Some("Track"));
        assert_eq!(s.previous_collection_page, Some(2));
        assert_eq!(s.previous_input.as_deref(), Some("query"));
        assert_eq!(
            s.previous_selected_label.as_deref(),
            Some("Playlist result")
        );
    }
    #[test]
    fn first_search_page_remains_first_page() {
        let mut s = selection(None);
        s.remember_search_page("query", 0, "First video".into());
        assert_eq!(s.collection_page, Some(0));
    }
}

#[cfg(test)]
mod media_result_tests {
    use super::*;
    use serde_json::json;
    #[test]
    #[ignore = "Requires access to the live YouTube catalog"]
    fn live_turkish_series_search_shows_publication_age() {
        let page = crate::sonartube::search_page("Gönül Dağı TRT", "en", 0, 1)
            .unwrap()
            .unwrap();
        assert!(page.entries.iter().any(|entry| {
            let Some(age) = entry["published"].as_str() else {
                return false;
            };
            let label = format_stream_entry_label(entry, Language::English);
            age.contains("ago")
                && label.contains(age)
                && entry["duration_string"].as_str().is_some_and(|clock| {
                    clock.contains(':')
                        && label.contains(&crate::result_labels::media_duration(
                            clock,
                            Language::English,
                        ))
                })
        }));
    }
    #[test]
    fn repeated_video_results_are_deduplicated_without_dropping_distinct_playlists() {
        let entries = vec![
            json!({"title":"Italia","kind":"video","url":"https://www.youtube.com/watch?v=4K6cvc27_CE","duration":42,"view_count":100}),
            json!({"title":"Italia","kind":"video","url":"https://www.youtube.com/watch?v=4K6cvc27_CE&list=PLabc","duration":42,"view_count":100}),
            json!({"title":"Other","kind":"video","url":"https://www.youtube.com/watch?v=abcdefghijk","view_count":100}),
            json!({"title":"Mix","kind":"playlist","url":"https://www.youtube.com/watch?v=4K6cvc27_CE&list=RD4K6cvc27_CE"}),
        ];
        let results = collect_stream_collection_entries(&entries, Language::Italian, false);
        assert_eq!(results.len(), 3);
        assert_eq!(
            results
                .iter()
                .map(|entry| entry.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Italia", "Other", "Mix"]
        );
        assert_eq!(results[1].position, 3);
    }

    #[test]
    fn duplicate_results_do_not_consume_page_slots_or_skip_next_page() {
        let mut raw = Vec::new();
        for number in 0..45 {
            raw.push(json!({"title":format!("Episode {number}"),"kind":"video","url":format!("https://www.youtube.com/watch?v={number:011}"),"view_count":100}));
            raw.push(json!({"title":"Playlist Italia","kind":"video","url":"https://www.youtube.com/watch?v=Ol5SaA-d16Q","duration":42,"view_count":100}));
        }
        let mut visited = Vec::new();
        for (page, count, has_more) in [(0, 20, true), (1, 20, true), (2, 6, false), (3, 0, false)]
        {
            let (entries, more) = unique_stream_results_page(
                page,
                |limit| Ok(raw.iter().take(limit).cloned().collect()),
                |entries| collect_stream_collection_entries(entries, Language::Italian, false),
            )
            .unwrap();
            assert_eq!(entries.len(), count);
            assert_eq!(more, has_more);
            visited.extend(entries.into_iter().map(|entry| entry.url));
        }
        let expected = collect_stream_collection_entries(&raw, Language::Italian, false);
        assert_eq!(
            visited,
            expected
                .into_iter()
                .map(|entry| entry.url)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn native_video_keeps_text_views_and_expands_duration() {
        let label = format_stream_entry_label(
            &json!({"title":"Example", "kind":"video", "url":"https://www.youtube.com/watch?v=4K6cvc27_CE", "duration_string":"1:02:03", "published":"4 ore fa", "view_count":"1,2 M di visualizzazioni"}),
            Language::Italian,
        );
        assert!(label.contains("1 ora, 2 minuti e 3 secondi"));
        assert!(label.contains("4 ore fa - 1,2 M di visualizzazioni"));
    }
    #[test]
    fn ytdlp_numeric_metadata_is_preserved() {
        let label = format_stream_entry_label(
            &json!({"title":"Example", "duration":65, "upload_date":"20261127", "view_count":12345}),
            Language::Italian,
        );
        assert!(label.contains("1 minuto e 5 secondi"));
        assert!(label.contains("12.345"));
        assert!(label.contains("27/11/2026"));
        assert_eq!(
            format_stream_entry_view_count(&json!({"view_count":"0"}), Language::English).unwrap(),
            "Views 0"
        );
    }
    #[test]
    fn collections_have_explicit_types_even_without_author_metadata() {
        let channel = format_stream_entry_label(
            &json!({"title":"Example", "url":"https://www.youtube.com/channel/UCabc", "subscriber_count":"10 mila iscritti"}),
            Language::Italian,
        );
        assert!(channel.contains("Canale"));
        assert!(channel.contains("10 mila iscritti"));
        let playlist = format_stream_entry_label(
            &json!({"title":"Mix", "kind":"playlist", "url":"https://www.youtube.com/watch?v=4K6cvc27_CE&list=RD4K6cvc27_CE"}),
            Language::Italian,
        );
        assert!(playlist.contains("Playlist"));
        let old_playlist = format_stream_entry_label(
            &json!({"title":"Mix", "url":"https://www.youtube.com/playlist?list=PLabc"}),
            Language::English,
        );
        assert!(old_playlist.contains("Playlist"));
    }
}

/// Inspect only completed WEBM downloads, never .part fragments or other jobs.
fn webm_download_tracks(directory: &Path, prefix: &str) -> Result<(PathBuf, PathBuf), String> {
    completed_download_tracks(directory, prefix, &["webm"])
}

fn completed_download_tracks(
    directory: &Path,
    prefix: &str,
    extensions: &[&str],
) -> Result<(PathBuf, PathBuf), String> {
    let mut video = None;
    let mut audio = None;
    for entry in std::fs::read_dir(directory).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if !path.is_file()
            || !path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| extensions.contains(&e))
            || !path
                .file_name()
                .and_then(|n| n.to_str())
                .and_then(|n| n.strip_prefix(&format!("{prefix}.f")))
                .is_some_and(|tail| {
                    tail.split_once('.')
                        .is_some_and(|(id, ext)| !id.is_empty() && !ext.contains('.'))
                })
        {
            continue;
        }
        if crate::ffmpeg_source::has_real_video_stream(&path)? {
            if video.is_some() {
                return Err("Download contains multiple video tracks; cannot choose safely".into());
            }
            video = Some(path.clone());
        }
        if !crate::ffmpeg_source::list_audio_streams(&path)?.is_empty() {
            if audio.is_some() {
                return Err("Download contains multiple audio tracks; cannot choose safely".into());
            }
            audio = Some(path);
        }
    }
    video
        .zip(audio)
        .ok_or_else(|| "Download is missing a complete video or audio track".into())
}

#[cfg(test)]
mod webm_download_tests {
    use super::*;
    #[test]
    fn automatic_recovery_rejects_partial_and_unrelated_tracks() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("auto-tracks-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir)?;
        for name in [
            "test.f137.mp4.part",
            "test.f251.webm.ytdl",
            "other.f137.mp4",
            "test2.f251.webm",
        ] {
            std::fs::write(dir.join(name), b"not complete media")?;
        }
        assert!(completed_download_tracks(&dir, "test", &["mp4", "webm"]).is_err());
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    #[ignore = "Uses generated H264/Opus fixtures and installed FFmpeg DLLs"]
    fn automatic_recovery_muxes_mixed_mp4_webm_tracks() -> Result<(), Box<dyn std::error::Error>> {
        let dir = PathBuf::from(std::env::var("SONARPAD_MIXED_TRACK_TEST_DIR")?);
        let (video, audio) = completed_download_tracks(&dir, "test", &["mp4", "webm"])?;
        assert_eq!(
            video.file_name(),
            Some(std::ffi::OsStr::new("test.f137.mp4"))
        );
        assert_eq!(
            audio.file_name(),
            Some(std::ffi::OsStr::new("test.f251.webm"))
        );
        assert!(find_latest_downloaded_stream_file(&dir, "test").is_none());
        let output = dir.join("test.mkv");
        crate::ffmpeg_export::remux_media_file_to_mp4_with_external_audio_stream(
            &video, &audio, &output, None, None,
        )?;
        assert!(crate::ffmpeg_source::has_real_video_stream(&output)?);
        assert_eq!(crate::ffmpeg_source::list_audio_streams(&output)?.len(), 1);
        assert_eq!(
            find_latest_downloaded_stream_file(&dir, "test"),
            Some(output)
        );
        Ok(())
    }

    fn options() -> StreamDialogResult {
        StreamDialogResult {
            favorite_media_action: None,
            url: String::new(),
            format: StreamOutputFormat::Webm,
            quality: StreamQualitySelection::Original,
            direct_play: false,
            search_type: 0,
            reopen_collection_page: None,
            reopen_selected_label: None,
            previous_input: None,
            previous_collection_page: None,
            previous_selected_label: None,
        }
    }
    #[test]
    fn webm_is_offered_persisted_and_not_audio_converted() {
        assert!(youtube_save_media_formats().contains(&StreamOutputFormat::Webm));
        assert_eq!(
            StreamOutputFormat::from_settings_value("webm"),
            StreamOutputFormat::Webm
        );
        assert_eq!(StreamOutputFormat::Webm.settings_value(), "webm");
        assert_eq!(stream_save_target_ext(StreamOutputFormat::Webm), "webm");
        assert!(
            StreamOutputFormat::Webm
                .as_audio_convert_settings(StreamQualitySelection::Original)
                .is_none()
        );
        assert_eq!(
            normalized_stream_save_format(StreamOutputFormat::Webm, true),
            StreamOutputFormat::Webm
        );
    }
    #[test]
    fn webm_download_keeps_full_resolution_and_avoids_external_merging() {
        let mut cmd = Command::new("yt-dlp.exe");
        configure_ytdlp_stream_download_command(
            &mut cmd,
            "https://www.youtube.com/watch?v=svx3cRL0TiQ",
            Path::new("test.%(ext)s"),
            &options(),
            None,
            true,
            None,
        );
        let args: Vec<_> = cmd
            .get_args()
            .map(|s| s.to_string_lossy().into_owned())
            .collect();
        assert!(
            args.iter()
                .any(|s| s == "(bestvideo[ext=webm],bestaudio[ext=webm])/best[ext=webm]")
        );
        assert!(args.iter().any(|s| s == "test.f%(format_id)s.%(ext)s"));
        assert!(!args.iter().any(|s| s.contains("height<=")
            || s == "--merge-output-format"
            || s == YOUTUBE_STANDARD_PLAYER_EXTRACTOR_ARGS));
    }
    #[test]
    fn webm_is_a_strict_webm_request_even_for_non_youtube_sites() {
        for url in [
            "https://www.dailymotion.com/video/example",
            "https://www.tiktok.com/@creator/video/1234567890",
        ] {
            let mut cmd = Command::new("yt-dlp.exe");
            configure_ytdlp_stream_download_command(
                &mut cmd,
                url,
                Path::new("test.%(ext)s"),
                &options(),
                None,
                true,
                None,
            );
            let args: Vec<_> = cmd
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect();
            assert!(
                args.windows(2).any(|pair| {
                    pair[0] == "-f"
                        && pair[1] == "(bestvideo[ext=webm],bestaudio[ext=webm])/best[ext=webm]"
                }),
                "WebM must not silently become automatic: {url}"
            );
            assert!(!args.iter().any(|arg| arg == "--merge-output-format"));
        }
    }

    #[test]
    fn youtube_video_downloads_use_separate_tracks_for_dll_muxing() {
        for (format, quality, selected_audio, expected) in [
            (
                StreamOutputFormat::Mp4,
                StreamQualitySelection::Mp4High,
                None,
                "(bestvideo[ext=mp4],bestaudio[ext=m4a])/best[ext=mp4]",
            ),
            (
                StreamOutputFormat::Mp4,
                StreamQualitySelection::Mp4Medium,
                Some("140-1"),
                "(bestvideo[ext=mp4][height<=720],140-1)/best[ext=mp4]",
            ),
            (
                StreamOutputFormat::Mp4,
                StreamQualitySelection::Mp4Low,
                None,
                "(bestvideo[ext=mp4][height<=480],bestaudio[ext=m4a])/best[ext=mp4]",
            ),
            (
                StreamOutputFormat::Auto,
                StreamQualitySelection::Original,
                None,
                "(bestvideo,bestaudio)/best",
            ),
        ] {
            let mut options = options();
            options.format = format;
            options.quality = quality;
            let mut cmd = Command::new("yt-dlp.exe");
            configure_ytdlp_stream_download_command(
                &mut cmd,
                "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
                Path::new("test.%(ext)s"),
                &options,
                selected_audio,
                true,
                None,
            );
            let args: Vec<_> = cmd
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect();
            assert!(
                args.windows(2)
                    .any(|pair| pair[0] == "-f" && pair[1] == expected)
            );
            assert!(args.iter().any(|arg| arg == "test.f%(format_id)s.%(ext)s"));
            assert!(
                args.windows(2)
                    .any(|pair| pair[0] == "--fixup" && pair[1] == "never")
            );
            assert!(args.iter().any(|arg| arg.ends_with("no-external-tools")));
            assert!(!args.iter().any(|arg| arg == "--merge-output-format"));
        }
    }
    #[test]
    fn selected_audio_is_not_silently_replaced_and_parts_are_not_complete() {
        let mut cmd = Command::new("yt-dlp.exe");
        configure_ytdlp_stream_download_command(
            &mut cmd,
            "https://www.youtube.com/watch?v=svx3cRL0TiQ",
            Path::new("test.%(ext)s"),
            &options(),
            Some("251-1"),
            true,
            None,
        );
        assert!(
            cmd.get_args()
                .any(|s| s == "bestvideo[ext=webm],251-1[ext=webm]")
        );
        let dir = std::env::temp_dir().join(format!("webm-incomplete-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("test.f248.webm.part"), b"partial").unwrap();
        std::fs::write(dir.join("other.f248.webm"), b"other job").unwrap();
        assert!(webm_download_tracks(&dir, "test").is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    #[ignore = "Downloads audio/video natively with no yt-dlp executable, using FFmpeg DLLs"]
    fn real_native_youtube_download_before_ytdlp() -> Result<(), Box<dyn std::error::Error>> {
        let directory =
            std::env::temp_dir().join(format!("sonarpad-native-download-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&directory)?;
        let missing_ytdlp = directory.join("no-yt-dlp.exe");
        let url = std::env::var("SONARPAD_TEST_NATIVE_URL")
            .unwrap_or_else(|_| "https://www.youtube.com/watch?v=qV4exXbKOsQ".into());
        for (format, video) in [
            (StreamOutputFormat::Mp3, false),
            (StreamOutputFormat::Mp4, true),
        ] {
            let mut options = options();
            options.format = format;
            options.quality = StreamQualitySelection::Original;
            let prefix = if video { "video" } else { "audio" };
            let template = directory.join(format!("{prefix}.%(ext)s"));
            let attempt = run_ytdlp_stream_download_attempt(YtdlpDownloadRequest {
                parent: HWND(0),
                progress: HWND(0),
                language: Language::English,
                ytdlp_path: &missing_ytdlp,
                url: &url,
                cache_dir: &directory,
                prefix,
                output_template: &template,
                dialog_data: &options,
                selected_audio_format: None,
                prefer_video: video,
                ytdlp_debug: false,
                credentials: None,
            })?;
            let output = attempt.primary_path.ok_or("Missing native download")?;
            assert!(
                output
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .contains(".native.")
            );
            assert!(!crate::ffmpeg_source::list_audio_streams(&output)?.is_empty());
            if video {
                assert!(crate::ffmpeg_source::has_real_video_stream(&output)?);
            } else {
                let mp3 = directory.join("audio.mp3");
                let settings = options
                    .format
                    .as_audio_convert_settings(options.quality)
                    .ok_or("Missing MP3 settings")?;
                crate::ffmpeg_export::convert_audio_file(&output, &mp3, &settings, None, None)?;
                assert!(!crate::ffmpeg_source::list_audio_streams(&mp3)?.is_empty());
            }
            println!(
                "Native download without yt-dlp video={video}: {}",
                output.display()
            );
        }
        Ok(())
    }
    #[test]
    #[ignore = "Downloads the reported YouTube audio with yt-dlp and checks both client attempts"]
    fn real_youtube_audio_save_client_fallback() -> Result<(), Box<dyn std::error::Error>> {
        let directory =
            std::env::temp_dir().join(format!("sonarpad-save-retry-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&directory)?;
        let ytdlp = PathBuf::from(std::env::var("SONARPAD_TEST_YTDLP")?);
        let mut options = options();
        options.format = StreamOutputFormat::Mp3;
        options.quality = StreamQualitySelection::Original;
        let template = directory.join("test.%(ext)s");
        let mut attempt = run_ytdlp_stream_download_attempt(YtdlpDownloadRequest {
            parent: HWND(0),
            progress: HWND(0),
            language: Language::English,
            ytdlp_path: &ytdlp,
            url: "https://www.youtube.com/watch?v=FRHIrtaCauI",
            cache_dir: &directory,
            prefix: "test",
            output_template: &template,
            dialog_data: &options,
            selected_audio_format: None,
            prefer_video: true,
            ytdlp_debug: false,
            credentials: None,
        })?;
        if attempt.primary_path.is_none() {
            assert!(
                should_retry_youtube_download_failure(&attempt.stderr_capture, attempt.stalled),
                "Unexpected first client error: {}",
                attempt.stderr_capture
            );
            remove_stream_cache_files_for_prefix(&directory, "test");
            attempt = run_ytdlp_stream_download_attempt_with_client(
                YtdlpDownloadRequest {
                    parent: HWND(0),
                    progress: HWND(0),
                    language: Language::English,
                    ytdlp_path: &ytdlp,
                    url: "https://www.youtube.com/watch?v=FRHIrtaCauI",
                    cache_dir: &directory,
                    prefix: "test",
                    output_template: &template,
                    dialog_data: &options,
                    selected_audio_format: None,
                    prefer_video: true,
                    ytdlp_debug: false,
                    credentials: None,
                },
                true,
            )?;
        }
        let output = attempt
            .primary_path
            .ok_or_else(|| format!("No audio downloaded: {}", attempt.stderr_capture))?;
        assert!(!crate::ffmpeg_source::list_audio_streams(&output)?.is_empty());
        let mp3 = directory.join("result.mp3");
        let settings = options
            .format
            .as_audio_convert_settings(options.quality)
            .ok_or("Missing MP3 conversion settings")?;
        crate::ffmpeg_export::convert_audio_file(&output, &mp3, &settings, None, None)?;
        assert!(!crate::ffmpeg_source::list_audio_streams(&mp3)?.is_empty());
        println!(
            "Reported video downloaded and converted to MP3 using DLLs: {}",
            mp3.display()
        );
        Ok(())
    }
    #[test]
    #[ignore = "Downloads the user-provided video and uses the installed Sonarpad FFmpeg DLLs"]
    fn real_webm_download_and_library_mux() {
        let dir =
            PathBuf::from(std::env::var("SONARPAD_WEBM_TEST_DIR").expect("test output directory"));
        std::fs::create_dir_all(&dir).unwrap();
        let ytdlp = PathBuf::from(std::env::var("SONARPAD_WEBM_TEST_YTDLP").unwrap());
        let url = std::env::var("SONARPAD_WEBM_TEST_URL").unwrap();
        let mut cmd = ytdlp_command(&ytdlp);
        configure_ytdlp_stream_download_command(
            &mut cmd,
            &url,
            &dir.join("test.%(ext)s"),
            &options(),
            None,
            true,
            None,
        );
        let output = cmd.output().unwrap();
        std::fs::write(dir.join("download.log"), &output.stderr).unwrap();
        assert!(
            output.status.success(),
            "yt-dlp failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let (video, audio) = webm_download_tracks(&dir, "test").unwrap();
        let target = dir.join("result.webm");
        crate::ffmpeg_export::remux_media_file_to_mp4_with_external_audio_stream(
            &video, &audio, &target, None, None,
        )
        .unwrap();
        assert!(crate::ffmpeg_source::has_real_video_stream(&target).unwrap());
        assert_eq!(
            crate::ffmpeg_source::list_audio_streams(&target)
                .unwrap()
                .len(),
            1
        );
        println!("WEBM saved without re-encoding: {}", target.display());
    }
}

#[cfg(test)]
mod stream_search_keyboard_tests {
    use super::*;
    use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
    use windows::Win32::UI::WindowsAndMessaging::{GetNextDlgTabItem, WM_SETTEXT, WNDCLASSW};
    #[test]
    fn search_category_is_tabbable_with_empty_query_and_url() {
        unsafe {
            let class = to_wide("SonarTubeKeyboardTest");
            let instance = HINSTANCE(crate::get_module_handle_raw_default());
            RegisterClassW(&WNDCLASSW {
                hInstance: instance,
                lpszClassName: PCWSTR(class.as_ptr()),
                lpfnWndProc: Some(stream_dialog_wndproc),
                ..Default::default()
            });
            let init = Box::new(StreamDialogInit {
                dailyemotion: false,
                parent: HWND(0),
                language: Language::Italian,
                default_format: StreamOutputFormat::Auto,
                result: Arc::new(Mutex::new(None)),
            });
            let hwnd = CreateWindowExW(
                WS_EX_CONTROLPARENT,
                PCWSTR(class.as_ptr()),
                PCWSTR::null(),
                WS_CAPTION,
                0,
                0,
                470,
                265,
                HWND(0),
                HMENU(0),
                instance,
                Some(Box::into_raw(init) as *const _),
            );
            assert_ne!(hwnd.0, 0);
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut StreamDialogState;
            assert!(!ptr.is_null());
            SendMessageW(
                (*ptr).url_edit,
                WM_SETTEXT,
                WPARAM(0),
                LPARAM(to_wide("Doctor Who").as_ptr() as isize),
            );
            for selected in 0..=5 {
                // CB_SETCURSEL changes the control without CBN_SELCHANGE. The
                // submitted result must use the control, not a stale preference.
                SendMessageW(
                    (*ptr).search_type_combo,
                    CB_SETCURSEL,
                    WPARAM(selected),
                    LPARAM(0),
                );
                let submitted = capture_stream_dialog_result(&*ptr);
                assert_eq!(submitted.url, "Doctor Who");
                assert_eq!(submitted.search_type, selected as u8);
                SendMessageW((*ptr).search_type_combo, CB_SETCURSEL, WPARAM(0), LPARAM(0));
                assert_eq!(submitted.search_type, selected as u8);
            }
            for input in [
                "",
                "Pink Floyd",
                "https://www.youtube.com/watch?v=jQ-fv86Cz5g",
            ] {
                SendMessageW(
                    (*ptr).url_edit,
                    WM_SETTEXT,
                    WPARAM(0),
                    LPARAM(to_wide(input).as_ptr() as isize),
                );
                update_stream_open_comments_button(&*ptr);
                assert!(IsWindowEnabled((*ptr).search_type_combo).as_bool());
                assert_eq!(
                    GetNextDlgTabItem(hwnd, (*ptr).favorites_combo, false),
                    (*ptr).search_type_combo
                );
                assert_eq!(
                    GetNextDlgTabItem(hwnd, (*ptr).search_type_combo, true),
                    (*ptr).favorites_combo
                );
            }
            crate::destroy_window_safe(hwnd).unwrap();
        }
    }
}

pub(crate) mod dailyemotion_ui;
pub(crate) mod js_runtime;
