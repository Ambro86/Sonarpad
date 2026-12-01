use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use unicode_segmentation::UnicodeSegmentation;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{DEFAULT_GUI_FONT, GetStockObject};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use crate::accessibility::to_wide;
use crate::editor_manager::{Document, get_edit_text};
use crate::i18n::tr;
use crate::settings::{FileFormat, Language};

const PARTS: &[usize] = &[2, 3, 4, 5, 6, 7, 8, 9, 10];
const CHARACTERS: &[usize] = &[100, 200, 500, 1000, 2000, 5000, 10000];
const METHOD: i32 = 101;
const VALUE_LABEL: i32 = 102;
const VALUE: i32 = 103;
const CUSTOM_LABEL: i32 = 104;
const CUSTOM: i32 = 105;

pub(crate) fn available(doc: &Document) -> bool {
    doc.format != FileFormat::Audiobook
        && !doc
            .path
            .as_deref()
            .is_some_and(crate::file_handler::is_audio_path)
        && crate::get_window_text_length_w_safe(doc.hwnd_edit) > 0
}

struct Source {
    language: Language,
    folder: PathBuf,
    name: String,
    text: String,
    length: usize,
}

pub(crate) fn open(parent: HWND) {
    let Some((language, folder, name, editor)) = crate::with_state(parent, |state| {
        let doc = state.docs.get(state.current).filter(|doc| available(doc))?;
        let path = doc.path.as_deref();
        let folder = path
            .and_then(Path::parent)
            .filter(|dir| !dir.as_os_str().is_empty())
            .map(Path::to_owned)
            .unwrap_or_else(|| PathBuf::from(&state.settings.documents_save_folder));
        let name = path
            .and_then(Path::file_stem)
            .and_then(|name| name.to_str())
            .unwrap_or(&doc.title);
        Some((
            state.settings.language,
            folder,
            crate::sanitize_filename(name),
            doc.hwnd_edit,
        ))
    })
    .flatten() else {
        return;
    };
    let text = get_edit_text(editor);
    let source = Source {
        language,
        folder,
        name,
        length: text.graphemes(true).count(),
        text,
    };
    if source.length == 0 {
        return;
    }
    // A standard modal dialog supplies Tab, Shift+Tab, Enter and Escape handling.
    #[repr(C, align(4))]
    struct Template {
        header: DLGTEMPLATE,
        menu_class_title: [u16; 3],
    }
    let template = Template {
        header: DLGTEMPLATE {
            style: (WS_POPUP | WS_CAPTION | WS_SYSMENU).0 | (DS_MODALFRAME | DS_CENTER) as u32,
            cx: 248,
            cy: 134,
            ..Default::default()
        },
        menu_class_title: [0; 3],
    };
    crate::watchdog::enter_modal_dialog();
    let result = unsafe {
        DialogBoxIndirectParamW(
            HINSTANCE(crate::get_module_handle_raw_default()),
            &template.header,
            parent,
            Some(dialog_proc),
            LPARAM(&source as *const Source as isize),
        )
    };
    crate::watchdog::exit_modal_dialog();
    if result == 1 {
        crate::show_info(
            parent,
            language,
            &tr(language, "media_split.success")
                .replace("{folder}", &source.folder.display().to_string()),
        );
    }
}

fn save_parts(source: &Source, by_parts: bool, value: usize) -> io::Result<()> {
    let count = if by_parts {
        value
    } else {
        source.length.div_ceil(value)
    };
    let width = count.to_string().len();
    fs::create_dir_all(&source.folder)?;
    let mut created = Vec::new();
    let result = (|| {
        let mut rest = source.text.as_str();
        for index in 0..count {
            let size = if by_parts {
                source.length / count + usize::from(index < source.length % count)
            } else {
                value
            };
            let end = rest
                .grapheme_indices(true)
                .nth(size)
                .map_or(rest.len(), |(offset, _)| offset);
            let (part, tail) = rest.split_at(end);
            let stem = format!("{} - {:0width$}", source.name, index + 1);
            let path = crate::app_windows::youtube_transcript_window::unique_stream_media_path(
                &source.folder,
                &stem,
                "txt",
            );
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)?;
            created.push(path);
            file.write_all(part.as_bytes())?;
            rest = tail;
        }
        Ok(())
    })();
    if result.is_err() {
        for path in created {
            if let Err(err) = fs::remove_file(path) {
                crate::log_debug(&err.to_string());
            }
        }
    }
    result
}

pub(crate) fn control(
    hwnd: HWND,
    class: PCWSTR,
    text: &str,
    id: i32,
    style: WINDOW_STYLE,
    bounds: [i32; 4],
) -> HWND {
    unsafe {
        let [left, top, right, bottom] = bounds;
        let mut rect = RECT {
            left,
            top,
            right,
            bottom,
        };
        let _mapped = MapDialogRect(hwnd, &mut rect);
        let child = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            PCWSTR(to_wide(text).as_ptr()),
            WS_CHILD | WS_VISIBLE | style,
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            hwnd,
            HMENU(id as isize),
            HINSTANCE(crate::get_module_handle_raw_default()),
            None,
        );
        SendMessageW(
            child,
            WM_SETFONT,
            WPARAM(GetStockObject(DEFAULT_GUI_FONT).0 as usize),
            LPARAM(0),
        );
        child
    }
}

fn dialog_error(hwnd: HWND, language: Language, message: &str) {
    unsafe {
        crate::show_blocking_modal_message_box_owned(
            GetParent(hwnd),
            hwnd,
            crate::BlockingModalKind::InfoDialog,
            PCWSTR(to_wide(message).as_ptr()),
            PCWSTR(to_wide(&crate::error_title(language)).as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}

fn add_option(combo: HWND, label: &str) {
    unsafe {
        SendMessageW(
            combo,
            CB_ADDSTRING,
            WPARAM(0),
            LPARAM(to_wide(label).as_ptr() as isize),
        );
    }
}

fn selection(hwnd: HWND, id: i32) -> usize {
    unsafe { SendMessageW(GetDlgItem(hwnd, id), CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as usize }
}

fn choices(hwnd: HWND) -> &'static [usize] {
    if selection(hwnd, METHOD) == 0 {
        PARTS
    } else {
        CHARACTERS
    }
}

fn show_custom(hwnd: HWND) {
    unsafe {
        let show = if selection(hwnd, VALUE) == choices(hwnd).len() {
            SW_SHOW
        } else {
            SW_HIDE
        };
        for id in [CUSTOM_LABEL, CUSTOM] {
            ShowWindow(GetDlgItem(hwnd, id), show);
        }
    }
}

fn fill_values(hwnd: HWND, language: Language) {
    unsafe {
        let values = choices(hwnd);
        let label = tr(
            language,
            if selection(hwnd, METHOD) == 0 {
                "document_split.parts"
            } else {
                "document_split.chars"
            },
        );
        let _label = SetDlgItemTextW(hwnd, VALUE_LABEL, PCWSTR(to_wide(&label).as_ptr()));
        let _custom = SetDlgItemTextW(hwnd, CUSTOM_LABEL, PCWSTR(to_wide(&label).as_ptr()));
        let combo = GetDlgItem(hwnd, VALUE);
        SendMessageW(combo, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
        for n in values {
            add_option(combo, &n.to_string());
        }
        add_option(combo, &tr(language, "document_split.custom"));
        SendMessageW(combo, CB_SETCURSEL, WPARAM(0), LPARAM(0));
        show_custom(hwnd);
    }
}

unsafe extern "system" fn dialog_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> isize {
    unsafe {
        if msg == WM_INITDIALOG {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, lp.0);
            let lang = (*(lp.0 as *const Source)).language;
            let title = tr(lang, "document_split.title");
            let _title = SetWindowTextW(hwnd, PCWSTR(to_wide(&title).as_ptr()));
            let label = WINDOW_STYLE(0);
            let combo = WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32);
            control(
                hwnd,
                w!("STATIC"),
                &tr(lang, "document_split.method"),
                -1,
                label,
                [8, 6, 240, 16],
            );
            let method = control(hwnd, w!("COMBOBOX"), "", METHOD, combo, [8, 17, 240, 110]);
            add_option(method, &tr(lang, "document_split.by_parts"));
            add_option(method, &tr(lang, "document_split.by_chars"));
            SendMessageW(method, CB_SETCURSEL, WPARAM(0), LPARAM(0));
            control(hwnd, w!("STATIC"), "", VALUE_LABEL, label, [8, 37, 240, 47]);
            control(hwnd, w!("COMBOBOX"), "", VALUE, combo, [8, 48, 240, 170]);
            control(
                hwnd,
                w!("STATIC"),
                "",
                CUSTOM_LABEL,
                label,
                [8, 69, 240, 79],
            );
            control(
                hwnd,
                w!("EDIT"),
                "",
                CUSTOM,
                WS_TABSTOP | WS_BORDER | WINDOW_STYLE(ES_NUMBER as u32),
                [8, 80, 240, 95],
            );
            control(
                hwnd,
                w!("BUTTON"),
                &title,
                IDOK.0,
                WS_TABSTOP | WINDOW_STYLE(BS_DEFPUSHBUTTON as u32),
                [42, 108, 151, 126],
            );
            control(
                hwnd,
                w!("BUTTON"),
                &tr(lang, "common.cancel"),
                IDCANCEL.0,
                WS_TABSTOP,
                [156, 108, 240, 126],
            );
            fill_values(hwnd, lang);
            SetFocus(method);
            return 0;
        }
        if msg != WM_COMMAND {
            return 0;
        }
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Source;
        if ptr.is_null() {
            return 0;
        }
        let source = &*ptr;
        let id = (wp.0 & 0xffff) as i32;
        let notification = (wp.0 >> 16) as u32;
        match id {
            METHOD if notification == CBN_SELCHANGE => fill_values(hwnd, source.language),
            VALUE if notification == CBN_SELCHANGE => show_custom(hwnd),
            id if id == IDCANCEL.0 => {
                let _closed = EndDialog(hwnd, 0);
            }
            id if id == IDOK.0 => {
                let by_parts = selection(hwnd, METHOD) == 0;
                let value = choices(hwnd)
                    .get(selection(hwnd, VALUE))
                    .copied()
                    .or_else(|| {
                        get_edit_text(GetDlgItem(hwnd, CUSTOM))
                            .trim()
                            .parse::<usize>()
                            .ok()
                    });

                let Some(value) = value.filter(|&v| v > 0 && (!by_parts || v <= source.length))
                else {
                    dialog_error(
                        hwnd,
                        source.language,
                        &tr(source.language, "document_split.range")
                            .replace("{max}", &source.length.to_string()),
                    );
                    SetFocus(GetDlgItem(
                        hwnd,
                        if selection(hwnd, VALUE) == choices(hwnd).len() {
                            CUSTOM
                        } else {
                            VALUE
                        },
                    ));
                    return 1;
                };
                match save_parts(source, by_parts, value) {
                    Ok(()) => {
                        let _closed = EndDialog(hwnd, 1);
                    }
                    Err(err) => dialog_error(
                        hwnd,
                        source.language,
                        &tr(source.language, "media_split.error.failed")
                            .replace("{err}", &err.to_string()),
                    ),
                }
            }
            _ => return 0,
        }
        1
    }
}
