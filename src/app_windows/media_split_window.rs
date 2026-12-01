use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{COLOR_WINDOW, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{PBM_SETPOS, PBM_SETRANGE, PROGRESS_CLASSW};
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus, VK_ESCAPE};
use windows::Win32::UI::WindowsAndMessaging::{
    BS_DEFPUSHBUTTON, CREATESTRUCTW, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, GWLP_USERDATA,
    GetWindowLongPtrW, GetWindowTextLengthW, GetWindowTextW, HMENU, IDC_ARROW, IsWindow,
    LoadCursorW, RegisterClassW, SendMessageW, SetForegroundWindow, SetWindowLongPtrW,
    SetWindowTextW, WINDOW_STYLE, WM_ACTIVATE, WM_APP, WM_CLOSE, WM_COMMAND, WM_CREATE, WM_DESTROY,
    WM_KEYDOWN, WM_NCDESTROY, WM_SETFOCUS, WNDCLASSW, WS_CAPTION, WS_CHILD, WS_EX_CLIENTEDGE,
    WS_EX_CONTROLPARENT, WS_EX_DLGMODALFRAME, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
};
use windows::core::{PCWSTR, w};

use crate::accessibility::{handle_accessibility, to_wide};
use crate::i18n;
use crate::settings::Language;
use crate::{log_debug, show_error, with_state};
use windows::Win32::UI::WindowsAndMessaging::{
    CB_ADDSTRING, CB_GETCURSEL, CB_SETCURSEL, CBN_SELCHANGE, CBS_DROPDOWNLIST, ES_NUMBER, SW_HIDE,
    SW_SHOW, ShowWindow,
};

const CLASS_NAME: &str = "SonarpadMediaSplit";
const ID_INPUT: usize = 9701;
const ID_CUSTOM: usize = 9704;
const ID_START: usize = 9702;
const ID_CLOSE: usize = 9703;
const WM_SPLIT_PROGRESS: u32 = WM_APP + 180;
const WM_SPLIT_DONE: u32 = WM_APP + 181;
const WM_SPLIT_CLOSE_AFTER_SUCCESS: u32 = WM_APP + 182;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MediaSplitMode {
    Parts,
    Time,
}

struct SplitDone {
    result: Result<PathBuf, SplitFailure>,
}

struct CompletionDialog {
    message: String,
    language: Language,
    success: bool,
    close_after: bool,
    owner: HWND,
}

enum SplitFailure {
    Message(String),
    Canceled,
    DurationUnavailable,
    InvalidInputFolder,
    TimeTooLong {
        part_duration: String,
        media_duration: String,
    },
}

struct SplitWindowState {
    parent: HWND,
    input_path: PathBuf,
    mode: MediaSplitMode,
    input: HWND,
    custom: HWND,
    custom_label: HWND,
    progress: HWND,
    status: HWND,
    start_button: HWND,
    close_button: HWND,
    cancel: Arc<AtomicBool>,
    running: bool,
    language: Language,
}

pub(crate) fn local_source(parent: HWND) -> Option<PathBuf> {
    let path = crate::current_local_playback_media_path(parent)?;
    with_state(parent, |state| {
        let doc = state.docs.get(state.current)?;
        (doc.format == crate::settings::FileFormat::Audiobook
            && doc.path.as_ref() == Some(&path)
            && !doc.from_rss
            && state.active_sonarmusic_stream_url.is_none()
            && state.active_podcast_episode_from_rai == crate::RaiAudioOrigin::None
            && !state
                .active_podcast_episode_url
                .as_deref()
                .is_some_and(|url| crate::is_direct_stream_url_path(Path::new(url))))
        .then_some(path)
    })
    .flatten()
}

pub fn open(parent: HWND, mode: MediaSplitMode) {
    let existing = with_state(parent, |state| state.media_split_window).unwrap_or(HWND(0));
    if existing.0 != 0 {
        unsafe {
            if IsWindow(existing).as_bool() {
                SetForegroundWindow(existing);
                return;
            }
        }
        with_state(parent, |state| state.media_split_window = HWND(0));
    }

    let Some(input_path) = local_source(parent) else {
        let language = with_state(parent, |state| state.settings.language).unwrap_or_default();
        show_error(
            parent,
            language,
            &i18n::tr(language, "media_split.error.no_local_media"),
        );
        return;
    };

    unsafe {
        let hinstance = HINSTANCE(GetModuleHandleW(None).unwrap_or_default().0);
        let class_name = to_wide(CLASS_NAME);
        let language = with_state(parent, |state| state.settings.language).unwrap_or_default();
        let title = match mode {
            MediaSplitMode::Parts => i18n::tr(language, "playback.split_media").replace('&', ""),
            MediaSplitMode::Time => i18n::tr(language, "media_split.time.title"),
        };
        let title_w = to_wide(&title);

        let wc = WNDCLASSW {
            hCursor: windows::Win32::UI::WindowsAndMessaging::HCURSOR(
                LoadCursorW(None, IDC_ARROW).unwrap_or_default().0,
            ),
            hInstance: hinstance,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            lpfnWndProc: Some(split_wndproc),
            hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as isize),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let state = Box::new(SplitWindowState {
            parent,
            input_path,
            mode,
            input: HWND(0),
            custom: HWND(0),
            custom_label: HWND(0),
            progress: HWND(0),
            status: HWND(0),
            start_button: HWND(0),
            close_button: HWND(0),
            cancel: Arc::new(AtomicBool::new(false)),
            running: false,
            language,
        });
        let state_ptr = Box::into_raw(state);
        let hwnd = CreateWindowExW(
            WS_EX_DLGMODALFRAME | WS_EX_CONTROLPARENT,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title_w.as_ptr()),
            WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            440,
            244,
            parent,
            HMENU(0),
            hinstance,
            Some(state_ptr as *const _),
        );
        if hwnd.0 == 0 {
            let _unused = Box::from_raw(state_ptr);
            return;
        }
        with_state(parent, |state| state.media_split_window = hwnd);
        EnableWindow(parent, false);
        SetForegroundWindow(hwnd);
    }
}

pub fn handle_navigation(hwnd: HWND, msg: &windows::Win32::UI::WindowsAndMessaging::MSG) -> bool {
    if msg.message == WM_KEYDOWN && msg.wParam.0 as u32 == VK_ESCAPE.0 as u32 {
        crate::log_if_err!(crate::post_message_w_safe(
            hwnd,
            WM_CLOSE,
            WPARAM(0),
            LPARAM(0),
        ));
        return true;
    }
    handle_accessibility(hwnd, msg)
}

unsafe extern "system" fn split_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    crate::panic_guard::guard(
        "media_split_wndproc",
        || crate::def_window_proc_w_safe(hwnd, msg, wparam, lparam),
        || split_wndproc_inner(hwnd, msg, wparam, lparam),
    )
}

fn split_wndproc_inner(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_CREATE => {
                let cs = lparam.0 as *const CREATESTRUCTW;
                let state_ptr = (*cs).lpCreateParams as *mut SplitWindowState;
                if state_ptr.is_null() {
                    return LRESULT(0);
                }
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
                let state = &mut *state_ptr;
                let language = state.language;
                let label = match state.mode {
                    MediaSplitMode::Parts => i18n::tr(language, "media_split.parts.label"),
                    MediaSplitMode::Time => i18n::tr(language, "media_split.time.label"),
                };
                let hint = match state.mode {
                    MediaSplitMode::Parts => i18n::tr(language, "media_split.parts.label"),
                    MediaSplitMode::Time => i18n::tr(language, "media_split.time.hint"),
                };
                let start = i18n::tr(language, "media_split.start");
                let close = i18n::tr(language, "media_split.close");
                let ready = i18n::tr(language, "media_split.status.ready");
                let hinstance = HINSTANCE(GetModuleHandleW(None).unwrap_or_default().0);

                CreateWindowExW(
                    Default::default(),
                    w!("STATIC"),
                    PCWSTR(to_wide(&label).as_ptr()),
                    WS_CHILD | WS_VISIBLE,
                    12,
                    14,
                    400,
                    18,
                    hwnd,
                    HMENU(0),
                    hinstance,
                    None,
                );
                let input = CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    if state.mode == MediaSplitMode::Parts {
                        w!("COMBOBOX")
                    } else {
                        w!("EDIT")
                    },
                    PCWSTR::null(),
                    WS_CHILD
                        | WS_VISIBLE
                        | WS_TABSTOP
                        | if state.mode == MediaSplitMode::Parts {
                            WINDOW_STYLE(CBS_DROPDOWNLIST as u32)
                                | windows::Win32::UI::WindowsAndMessaging::WS_VSCROLL
                        } else {
                            WINDOW_STYLE(0)
                        },
                    12,
                    36,
                    240,
                    if state.mode == MediaSplitMode::Parts {
                        220
                    } else {
                        24
                    },
                    hwnd,
                    HMENU(ID_INPUT as isize),
                    hinstance,
                    None,
                );
                if state.mode == MediaSplitMode::Parts {
                    for label in (2..=10)
                        .map(|v| v.to_string())
                        .chain(std::iter::once(i18n::tr(language, "document_split.custom")))
                    {
                        SendMessageW(
                            input,
                            CB_ADDSTRING,
                            WPARAM(0),
                            LPARAM(to_wide(&label).as_ptr() as isize),
                        );
                    }
                    SendMessageW(input, CB_SETCURSEL, WPARAM(0), LPARAM(0));
                } else {
                    crate::log_if_err!(SetWindowTextW(input, w!("00:30:00")));
                }
                let hint_label = CreateWindowExW(
                    Default::default(),
                    w!("STATIC"),
                    PCWSTR(to_wide(&hint).as_ptr()),
                    WS_CHILD | WS_VISIBLE,
                    12,
                    66,
                    400,
                    18,
                    hwnd,
                    HMENU(0),
                    hinstance,
                    None,
                );
                if state.mode == MediaSplitMode::Parts {
                    state.custom_label = hint_label;
                    ShowWindow(hint_label, SW_HIDE);
                    state.custom = CreateWindowExW(
                        WS_EX_CLIENTEDGE,
                        w!("EDIT"),
                        PCWSTR::null(),
                        WS_CHILD | WS_TABSTOP | WINDOW_STYLE(ES_NUMBER as u32),
                        12,
                        86,
                        240,
                        24,
                        hwnd,
                        HMENU(ID_CUSTOM as isize),
                        hinstance,
                        None,
                    );
                }
                let progress = CreateWindowExW(
                    Default::default(),
                    PROGRESS_CLASSW,
                    PCWSTR::null(),
                    WS_CHILD | WS_VISIBLE,
                    12,
                    116,
                    400,
                    22,
                    hwnd,
                    HMENU(0),
                    hinstance,
                    None,
                );
                SendMessageW(progress, PBM_SETRANGE, WPARAM(0), LPARAM(100isize << 16));
                SendMessageW(progress, PBM_SETPOS, WPARAM(0), LPARAM(0));
                let status = CreateWindowExW(
                    Default::default(),
                    w!("STATIC"),
                    PCWSTR(to_wide(&ready).as_ptr()),
                    WS_CHILD | WS_VISIBLE,
                    12,
                    144,
                    400,
                    18,
                    hwnd,
                    HMENU(0),
                    hinstance,
                    None,
                );
                let start_button = CreateWindowExW(
                    Default::default(),
                    w!("BUTTON"),
                    PCWSTR(to_wide(&start).as_ptr()),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_DEFPUSHBUTTON as u32),
                    160,
                    171,
                    120,
                    28,
                    hwnd,
                    HMENU(ID_START as isize),
                    hinstance,
                    None,
                );
                let close_button = CreateWindowExW(
                    Default::default(),
                    w!("BUTTON"),
                    PCWSTR(to_wide(&close).as_ptr()),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                    292,
                    171,
                    120,
                    28,
                    hwnd,
                    HMENU(ID_CLOSE as isize),
                    hinstance,
                    None,
                );
                state.input = input;
                state.progress = progress;
                state.status = status;
                state.start_button = start_button;
                state.close_button = close_button;
                SetFocus(input);
                LRESULT(0)
            }
            WM_COMMAND => {
                let id = wparam.0 & 0xffff;
                match id {
                    ID_INPUT if wparam.0 >> 16 == CBN_SELCHANGE as usize => {
                        with_split_state(hwnd, |state| {
                            let show =
                                if SendMessageW(state.input, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0
                                    == 9
                                {
                                    SW_SHOW
                                } else {
                                    SW_HIDE
                                };
                            ShowWindow(state.custom_label, show);
                            ShowWindow(state.custom, show);
                        });
                    }
                    ID_START => start_split(hwnd),
                    ID_CLOSE => {
                        crate::log_if_err!(crate::post_message_w_safe(
                            hwnd,
                            WM_CLOSE,
                            WPARAM(0),
                            LPARAM(0),
                        ));
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_KEYDOWN => {
                if wparam.0 as u32 == VK_ESCAPE.0 as u32 {
                    crate::log_if_err!(crate::post_message_w_safe(
                        hwnd,
                        WM_CLOSE,
                        WPARAM(0),
                        LPARAM(0),
                    ));
                    return LRESULT(0);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_ACTIVATE => {
                if (wparam.0 & 0xffff) != 0 {
                    focus_initial_input(hwnd);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_SETFOCUS => {
                focus_initial_input(hwnd);
                LRESULT(0)
            }
            WM_SPLIT_PROGRESS => {
                with_split_state(hwnd, |state| {
                    let pct = wparam.0.min(100);
                    SendMessageW(state.progress, PBM_SETPOS, WPARAM(pct), LPARAM(0));
                    let text = i18n::tr_f(
                        state.language,
                        "media_split.status.progress",
                        &[("pct", &pct.to_string())],
                    );
                    crate::log_if_err!(SetWindowTextW(
                        state.status,
                        PCWSTR(to_wide(&text).as_ptr()),
                    ));
                });
                LRESULT(0)
            }
            WM_SPLIT_DONE => {
                let done_ptr = lparam.0 as *mut SplitDone;
                if !done_ptr.is_null() {
                    log_debug("Media split: WM_SPLIT_DONE received");
                    let done = Box::from_raw(done_ptr);
                    let dialog = with_split_state(hwnd, |state| {
                        state.running = false;
                        EnableWindow(state.start_button, true);
                        match &done.result {
                            Ok(folder) => {
                                SendMessageW(state.progress, PBM_SETPOS, WPARAM(100), LPARAM(0));
                                let msg = i18n::tr_f(
                                    state.language,
                                    "media_split.success",
                                    &[("folder", &folder.to_string_lossy())],
                                );
                                crate::log_if_err!(SetWindowTextW(
                                    state.status,
                                    PCWSTR(to_wide(&msg).as_ptr()),
                                ));
                                Some(CompletionDialog {
                                    message: msg,
                                    language: state.language,
                                    success: true,
                                    close_after: true,
                                    owner: state.parent,
                                })
                            }
                            Err(SplitFailure::Message(err)) => {
                                let msg = i18n::tr_f(
                                    state.language,
                                    "media_split.error.failed",
                                    &[("err", err)],
                                );
                                crate::log_if_err!(SetWindowTextW(
                                    state.status,
                                    PCWSTR(to_wide(&msg).as_ptr()),
                                ));
                                Some(CompletionDialog {
                                    message: msg,
                                    language: state.language,
                                    success: false,
                                    close_after: false,
                                    owner: state.parent,
                                })
                            }
                            Err(SplitFailure::Canceled) => {
                                let msg = i18n::tr(state.language, "media_split.error.canceled");
                                crate::log_if_err!(SetWindowTextW(
                                    state.status,
                                    PCWSTR(to_wide(&msg).as_ptr()),
                                ));
                                Some(CompletionDialog {
                                    message: msg,
                                    language: state.language,
                                    success: false,
                                    close_after: true,
                                    owner: state.parent,
                                })
                            }
                            Err(SplitFailure::DurationUnavailable) => {
                                let msg = i18n::tr(
                                    state.language,
                                    "media_split.error.duration_unavailable",
                                );
                                crate::log_if_err!(SetWindowTextW(
                                    state.status,
                                    PCWSTR(to_wide(&msg).as_ptr()),
                                ));
                                Some(CompletionDialog {
                                    message: msg,
                                    language: state.language,
                                    success: false,
                                    close_after: false,
                                    owner: state.parent,
                                })
                            }
                            Err(SplitFailure::InvalidInputFolder) => {
                                let msg = i18n::tr(
                                    state.language,
                                    "media_split.error.invalid_input_folder",
                                );
                                crate::log_if_err!(SetWindowTextW(
                                    state.status,
                                    PCWSTR(to_wide(&msg).as_ptr()),
                                ));
                                Some(CompletionDialog {
                                    message: msg,
                                    language: state.language,
                                    success: false,
                                    close_after: false,
                                    owner: state.parent,
                                })
                            }
                            Err(SplitFailure::TimeTooLong {
                                part_duration,
                                media_duration,
                            }) => {
                                let msg = i18n::tr_f(
                                    state.language,
                                    "media_split.error.time_too_long",
                                    &[
                                        ("part_duration", part_duration),
                                        ("media_duration", media_duration),
                                    ],
                                );
                                crate::log_if_err!(SetWindowTextW(
                                    state.status,
                                    PCWSTR(to_wide(&msg).as_ptr()),
                                ));
                                Some(CompletionDialog {
                                    message: msg,
                                    language: state.language,
                                    success: false,
                                    close_after: true,
                                    owner: state.parent,
                                })
                            }
                        }
                    })
                    .flatten();
                    if let Some(dialog) = dialog {
                        if dialog.success {
                            crate::show_info_owned_by(
                                hwnd,
                                dialog.owner,
                                dialog.language,
                                &dialog.message,
                            );
                            log_debug("Media split: completion dialog closed, posting close");
                            crate::log_if_err!(crate::post_message_w_safe(
                                hwnd,
                                WM_SPLIT_CLOSE_AFTER_SUCCESS,
                                WPARAM(0),
                                LPARAM(0),
                            ));
                        } else {
                            show_error(dialog.owner, dialog.language, &dialog.message);
                            if dialog.close_after {
                                log_debug("Media split: error dialog closed, posting close");
                                crate::log_if_err!(crate::post_message_w_safe(
                                    hwnd,
                                    WM_SPLIT_CLOSE_AFTER_SUCCESS,
                                    WPARAM(0),
                                    LPARAM(0),
                                ));
                            }
                        }
                    }
                }
                LRESULT(0)
            }
            WM_SPLIT_CLOSE_AFTER_SUCCESS => {
                log_debug("Media split: close-after-success received");
                if with_split_state(hwnd, |state| state.running).unwrap_or(false) {
                    log_debug("Media split: close-after-success skipped while running");
                } else {
                    crate::log_if_err!(crate::destroy_window_safe(hwnd));
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                let can_close = with_split_state(hwnd, |state| {
                    if state.running {
                        state.cancel.store(true, Ordering::Relaxed);
                        let msg = i18n::tr(state.language, "media_split.status.canceling");
                        crate::log_if_err!(SetWindowTextW(
                            state.status,
                            PCWSTR(to_wide(&msg).as_ptr()),
                        ));
                        false
                    } else {
                        true
                    }
                })
                .unwrap_or(true);
                if can_close {
                    crate::log_if_err!(windows::Win32::UI::WindowsAndMessaging::DestroyWindow(
                        hwnd
                    ));
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                log_debug("Media split: WM_DESTROY");
                with_split_state(hwnd, |state| {
                    with_state(state.parent, |app_state| {
                        app_state.media_split_window = HWND(0)
                    });
                    EnableWindow(state.parent, true);
                    if IsWindow(state.parent).as_bool() {
                        SetForegroundWindow(state.parent);
                        crate::focus_editor(state.parent);
                        log_debug("Media split: parent re-enabled and foreground restored");
                    }
                });
                LRESULT(0)
            }
            WM_NCDESTROY => {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SplitWindowState;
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

fn focus_initial_input(hwnd: HWND) {
    with_split_state(hwnd, |state| {
        if state.input.0 != 0 {
            crate::set_focus_safe(state.input);
        }
    });
}

fn start_split(hwnd: HWND) {
    let params = with_split_state(hwnd, |state| {
        if state.running {
            return None;
        }
        let input_text = if state.mode == MediaSplitMode::Parts {
            let index =
                crate::send_message_w_safe(state.input, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
            if (0..9).contains(&index) {
                (index + 2).to_string()
            } else {
                get_window_text(state.custom)
            }
        } else {
            get_window_text(state.input)
        };
        let value = match state.mode {
            MediaSplitMode::Parts => match input_text.trim().parse::<u32>() {
                Ok(parts) if (2..=999).contains(&parts) => SplitValue::Parts(parts),
                _ => {
                    show_error(
                        state.parent,
                        state.language,
                        &i18n::tr(state.language, "media_split.error.invalid_parts"),
                    );
                    return None;
                }
            },
            MediaSplitMode::Time => match crate::audio_player::parse_time_input(&input_text) {
                Ok(seconds) if seconds > 0 => SplitValue::Seconds(seconds),
                _ => {
                    show_error(
                        state.parent,
                        state.language,
                        &i18n::tr(state.language, "media_split.error.invalid_time"),
                    );
                    return None;
                }
            },
        };
        state.running = true;
        state.cancel.store(false, Ordering::Relaxed);
        unsafe {
            EnableWindow(state.start_button, false);
            SendMessageW(state.progress, PBM_SETPOS, WPARAM(0), LPARAM(0));
            crate::log_if_err!(SetWindowTextW(
                state.status,
                PCWSTR(to_wide(&i18n::tr(state.language, "media_split.status.running")).as_ptr()),
            ));
        }
        Some((state.input_path.clone(), value, state.cancel.clone()))
    })
    .flatten();

    let Some((input_path, value, cancel)) = params else {
        return;
    };

    let hwnd_value = hwnd.0;
    thread::spawn(move || {
        let hwnd = HWND(hwnd_value);
        let result = split_media_file(&input_path, value, cancel, |pct| {
            crate::log_if_err!(crate::post_message_w_safe(
                hwnd,
                WM_SPLIT_PROGRESS,
                WPARAM(pct as usize),
                LPARAM(0),
            ));
        });
        let payload = Box::into_raw(Box::new(SplitDone { result }));
        if let Err(err) =
            crate::post_message_w_safe(hwnd, WM_SPLIT_DONE, WPARAM(0), LPARAM(payload as isize))
        {
            log_debug(&format!("Media split: failed to post done message: {err}"));
            let _unused = unsafe { Box::from_raw(payload) };
        }
    });
}

#[derive(Clone, Copy)]
enum SplitValue {
    Parts(u32),
    Seconds(u64),
}

fn split_media_file<F>(
    input_path: &Path,
    value: SplitValue,
    cancel: Arc<AtomicBool>,
    mut progress: F,
) -> Result<PathBuf, SplitFailure>
where
    F: FnMut(u32),
{
    if cancel.load(Ordering::Relaxed) {
        return Err(SplitFailure::Canceled);
    }
    let duration = crate::ffmpeg_export::media_duration_seconds(input_path)
        .or_else(|| crate::audio_player::audiobook_duration_secs(input_path).map(|d| d as f64))
        .filter(|d| d.is_finite() && *d > 0.0)
        .ok_or(SplitFailure::DurationUnavailable)?;
    let (interval, times) = match value {
        SplitValue::Parts(parts) => (
            1,
            Some(
                (1..parts)
                    .map(|i| format!("{:.6}", duration * f64::from(i) / f64::from(parts)))
                    .collect::<Vec<_>>()
                    .join(","),
            ),
        ),
        SplitValue::Seconds(seconds) if seconds as f64 >= duration => {
            return Err(SplitFailure::TimeTooLong {
                part_duration: format_duration(seconds),
                media_duration: format_duration(duration.ceil() as u64),
            });
        }
        SplitValue::Seconds(seconds) => (seconds.min(u32::MAX as u64) as u32, None),
    };
    let folder = output_folder(input_path)?;
    let parent = folder.parent().ok_or(SplitFailure::InvalidInputFolder)?;
    let io_error = |e: std::io::Error| SplitFailure::Message(e.to_string());
    let mut work = tempfile::tempdir_in(parent).map_err(io_error)?;
    let stem = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("media");
    let ext = input_path
        .extension()
        .and_then(|s| s.to_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("mp3");
    let stem = sanitize_name(stem);
    let pattern = work
        .path()
        .join(format!("{}_part_%03d.{ext}", stem.replace('%', "%%")));
    let copy_result = crate::ffmpeg_export::segment_media_file(
        input_path,
        &pattern,
        interval,
        times.as_deref(),
        &cancel,
        Some(&mut progress),
    );
    if cancel.load(Ordering::Relaxed) {
        return Err(SplitFailure::Canceled);
    }
    if let SplitValue::Parts(parts) = value {
        let expected = duration / f64::from(parts);
        let copied = copy_result.is_ok()
            && (1..=parts).all(|i| {
                let path = work.path().join(format!("{stem}_part_{i:03}.{ext}"));
                crate::ffmpeg_export::media_duration_seconds(&path)
                    .is_some_and(|d| d > 0.0 && (d - expected).abs() <= 0.15)
            });
        if !copied {
            // The segment muxer can cut video only at existing keyframes. Reuse
            // the editor's frame-accurate export when packet copying misses a cut.
            if crate::ffmpeg_source::list_audio_streams(input_path)
                .map_err(SplitFailure::Message)?
                .len()
                > 1
            {
                return Err(SplitFailure::Message(
                    "Cannot split at the requested boundaries while preserving all audio tracks."
                        .into(),
                ));
            }
            work = tempfile::tempdir_in(parent).map_err(io_error)?;
            for i in 0..parts {
                if cancel.load(Ordering::Relaxed) {
                    return Err(SplitFailure::Canceled);
                }
                let output = work.path().join(format!("{stem}_part_{:03}.{ext}", i + 1));
                let plan = crate::media_cutter_export::ExportPlan {
                    input: input_path.to_owned(),
                    output: output.clone(),
                    precise_audio: true,
                    still_video: None,
                    sources: Vec::new(),
                    track: None,
                    rotation: 0,
                    parts: vec![crate::media_cutter_model::MediaPart {
                        start: duration * f64::from(i) / f64::from(parts),
                        end: duration * f64::from(i + 1) / f64::from(parts),
                        keep: true,
                    }],
                };
                crate::media_cutter_export::export(&plan, cancel.clone(), &mut |pct| {
                    progress((100 * i + pct) / parts)
                })
                .map_err(|e| {
                    if cancel.load(Ordering::Relaxed) {
                        SplitFailure::Canceled
                    } else {
                        SplitFailure::Message(e)
                    }
                })?;
                if !crate::ffmpeg_export::media_duration_seconds(&output)
                    .is_some_and(|d| d > 0.0 && (d - expected).abs() <= 0.15)
                {
                    return Err(SplitFailure::Message(
                        "The requested part duration cannot be represented in this format.".into(),
                    ));
                }
            }
        }
    } else {
        copy_result.map_err(SplitFailure::Message)?;
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(SplitFailure::Canceled);
    }
    for n in 1.. {
        let target = if n == 1 {
            folder.clone()
        } else {
            parent.join(format!("{stem}_parts ({n})"))
        };
        if target.exists() {
            continue;
        }
        match std::fs::rename(work.path(), &target) {
            Ok(()) => {
                progress(100);
                return Ok(target);
            }
            Err(_) if target.exists() => continue,
            Err(e) => return Err(io_error(e)),
        }
    }
    unreachable!()
}

fn output_folder(input_path: &Path) -> Result<PathBuf, SplitFailure> {
    let parent = input_path
        .parent()
        .ok_or(SplitFailure::InvalidInputFolder)?;
    let stem = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("media");
    Ok(parent.join(format!("{}_parts", sanitize_name(stem))))
}

fn format_duration(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;
    if hours > 0 {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

fn sanitize_name(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
            out.push('_');
        } else {
            out.push(ch);
        }
    }
    if out.trim().is_empty() {
        "media".to_string()
    } else {
        out
    }
}

fn with_split_state<R>(hwnd: HWND, f: impl FnOnce(&mut SplitWindowState) -> R) -> Option<R> {
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SplitWindowState;
        if ptr.is_null() {
            None
        } else {
            Some(f(&mut *ptr))
        }
    }
}

fn get_window_text(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        let mut buf = vec![0u16; len as usize + 1];
        let read = GetWindowTextW(hwnd, &mut buf);
        String::from_utf16_lossy(&buf[..read as usize])
    }
}
