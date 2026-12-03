use crate::{accessibility::to_wide, document_split::control};
use std::{collections::BTreeMap, sync::mpsc};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::Controls::{BST_CHECKED, SetScrollInfo};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

pub(in crate::app_windows) type Options = Vec<(String, String)>;
pub(in crate::app_windows) type Values = BTreeMap<String, String>;
pub(in crate::app_windows) enum Kind {
    Edit,
    ReadOnlyText,
    Secret,
    Combo(Options),
    Check,
    Button,
    Note,
}
pub(in crate::app_windows) struct Field {
    key: String,
    label: String,
    kind: Kind,
    value: String,
    react: bool,
}
impl Field {
    fn make(key: &str, label: &str, kind: Kind, value: &str) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            kind,
            value: value.into(),
            react: false,
        }
    }
    pub fn edit(k: &str, l: &str, v: &str) -> Self {
        Self::make(k, l, Kind::Edit, v)
    }
    pub fn read_only_text(key: &str, paragraphs: &[&str]) -> Self {
        Self::make(key, "", Kind::ReadOnlyText, &paragraphs.join("\r\n\r\n"))
    }
    pub fn secret(k: &str, l: &str) -> Self {
        Self::make(k, l, Kind::Secret, "")
    }
    pub fn combo(k: &str, l: &str, o: Options, v: &str) -> Self {
        Self::make(k, l, Kind::Combo(o), v)
    }
    pub fn check(k: &str, l: &str, v: bool) -> Self {
        Self::make(k, l, Kind::Check, if v { "1" } else { "0" })
    }
    pub fn button(k: &str, l: &str) -> Self {
        Self::make(k, l, Kind::Button, "")
    }
    pub fn note(l: &str) -> Self {
        Self::make("", l, Kind::Note, "")
    }
    pub fn restore(&mut self, values: &Values) {
        if let Some(v) = values.get(&self.key) {
            self.value = v.clone();
        }
    }
    pub fn is_reactive(&self) -> bool {
        self.react
    }
    pub fn key(&self) -> &str {
        &self.key
    }
    pub fn react(mut self) -> Self {
        self.react = true;
        self
    }
}
pub(in crate::app_windows) struct Page {
    pub title: String,
    pub fields: Vec<Field>,
    pub focus: String,
    pub submit: String,
}
pub(in crate::app_windows) enum Event {
    Page(Page),
    Waiting,
    Done(Result<(), String>),
}
#[derive(Clone, PartialEq)]
pub(in crate::app_windows) struct Answer {
    pub action: String,
    pub values: Values,
}
struct State {
    events: mpsc::Receiver<Event>,
    answers: mpsc::Sender<Answer>,
    working: String,
    page: Option<Page>,
    children: Vec<(HWND, i32)>,
    handles: Vec<HWND>,
    offset: i32,
    max: i32,
    focus: HWND,
    error: Option<String>,
}
const BASE: i32 = 100;
impl State {
    fn clear(&mut self) {
        for (h, _) in self.children.drain(..) {
            unsafe {
                let _result = DestroyWindow(h);
            }
        }
        self.handles.clear();
        self.page = None;
        self.offset = 0;
        self.focus = HWND(0);
    }
    fn draw(&mut self, wnd: HWND, p: Page) {
        self.clear();
        unsafe {
            let _result = SetWindowTextW(wnd, PCWSTR(to_wide(&p.title).as_ptr()));
        }
        let mut y = 8;
        let mut first = HWND(0);
        for (i, f) in p.fields.iter().enumerate() {
            let id = BASE + i as i32;
            let input = matches!(f.kind, Kind::Edit | Kind::Secret | Kind::Combo(_));
            let x = if input { 140 } else { 8 };
            if input {
                let label = control(
                    wnd,
                    w!("STATIC"),
                    &f.label,
                    -1,
                    WINDOW_STYLE(0),
                    [8, y + 2, 138, y + 21],
                );
                self.children.push((label, y + 2));
            }
            let (class, style, text, height) = match &f.kind {
                Kind::ReadOnlyText => (
                    w!("EDIT"),
                    WS_TABSTOP
                        | WS_BORDER
                        | WS_VSCROLL
                        | WINDOW_STYLE((ES_READONLY | ES_MULTILINE | ES_AUTOVSCROLL) as u32),
                    f.value.as_str(),
                    153,
                ),
                Kind::Secret => (
                    w!("EDIT"),
                    WS_TABSTOP | WS_BORDER | WINDOW_STYLE((ES_PASSWORD | ES_AUTOHSCROLL) as u32),
                    "",
                    16,
                ),
                Kind::Edit => (
                    w!("EDIT"),
                    WS_TABSTOP | WS_BORDER | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                    f.value.as_str(),
                    16,
                ),
                Kind::Combo(_) => (
                    w!("COMBOBOX"),
                    WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
                    "",
                    145,
                ),
                Kind::Check => (
                    w!("BUTTON"),
                    WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
                    f.label.as_str(),
                    22,
                ),
                Kind::Button => (
                    w!("BUTTON"),
                    WS_TABSTOP
                        | WINDOW_STYLE(if f.key == p.submit {
                            BS_DEFPUSHBUTTON
                        } else {
                            BS_PUSHBUTTON
                        } as u32),
                    f.label.as_str(),
                    17,
                ),
                Kind::Note => (
                    w!("STATIC"),
                    WINDOW_STYLE(windows::Win32::System::SystemServices::SS_NOPREFIX.0),
                    f.label.as_str(),
                    16 * (1
                        + f.label
                            .lines()
                            .map(|l| l.chars().count() / 82)
                            .sum::<usize>()
                        + f.label.lines().count().saturating_sub(1))
                        as i32,
                ),
            };
            let h = control(wnd, class, text, id, style, [x, y, 350, y + height]);
            self.handles.push(h);
            self.children.push((h, y));
            unsafe {
                match &f.kind {
                    Kind::Combo(opts) => {
                        for (_, label) in opts {
                            SendMessageW(
                                h,
                                CB_ADDSTRING,
                                WPARAM(0),
                                LPARAM(to_wide(label).as_ptr() as isize),
                            );
                        }
                        if let Some(idx) = opts.iter().position(|(key, _)| key == &f.value) {
                            SendMessageW(h, CB_SETCURSEL, WPARAM(idx), LPARAM(0));
                        }
                    }
                    Kind::Check => {
                        SendMessageW(h, BM_SETCHECK, WPARAM((f.value == "1") as usize), LPARAM(0));
                    }
                    _ => {}
                }
            }
            if !matches!(f.kind, Kind::Note) && (first.0 == 0 || f.key == p.focus) {
                first = h;
            }
            if !p.submit.is_empty() && f.key == p.submit {
                unsafe {
                    SendMessageW(wnd, DM_SETDEFID, WPARAM(id as usize), LPARAM(0));
                }
            }
            y += if matches!(f.kind, Kind::Note | Kind::ReadOnlyText) {
                height + 4
            } else {
                23
            };
        }
        self.max = (y - 242).max(0);
        self.page = Some(p);
        self.scroll(wnd, 0);
        if first.0 != 0 {
            unsafe {
                SetFocus(first);
            }
        }
    }
    fn scroll(&mut self, wnd: HWND, pos: i32) {
        self.offset = pos.clamp(0, self.max);
        unsafe {
            let info = SCROLLINFO {
                cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
                fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
                nMin: 0,
                nMax: self.max + 241,
                nPage: 242,
                nPos: self.offset,
                ..Default::default()
            };
            SetScrollInfo(wnd, SB_VERT, &info, true);
            for &(h, y) in &self.children {
                let mut pt = RECT {
                    left: 0,
                    top: y - self.offset,
                    right: 0,
                    bottom: 0,
                };
                let _result = MapDialogRect(wnd, &mut pt);
                let mut rect = RECT::default();
                let _result = GetWindowRect(h, &mut rect);
                let mut xy = windows::Win32::Foundation::POINT {
                    x: rect.left,
                    y: rect.top,
                };
                windows::Win32::Graphics::Gdi::ScreenToClient(wnd, &mut xy);
                let _result = SetWindowPos(
                    h,
                    HWND(0),
                    xy.x,
                    pt.top,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
    }
    fn command(&mut self, _wnd: HWND, id: i32, notification: u32) {
        let Some(p) = self.page.as_ref() else { return };
        let Some(i) = id.checked_sub(BASE).and_then(|v| usize::try_from(v).ok()) else {
            return;
        };
        let Some(f) = p.fields.get(i) else { return };
        if !(matches!(f.kind, Kind::Button) && notification == BN_CLICKED
            || f.react
                && (matches!(f.kind, Kind::Combo(_)) && notification == CBN_SELCHANGE
                    || matches!(f.kind, Kind::Check) && notification == BN_CLICKED))
        {
            return;
        }
        let action = f.key.clone();
        let values = p
            .fields
            .iter()
            .zip(&self.handles)
            .filter_map(|(f, &h)| {
                let v = unsafe {
                    match &f.kind {
                        Kind::Edit | Kind::Secret => crate::editor_manager::get_edit_text(h),
                        Kind::Combo(opts) => opts
                            .get(SendMessageW(h, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as usize)
                            .map(|p| p.0.clone())
                            .unwrap_or_default(),
                        Kind::Check => (if SendMessageW(h, BM_GETCHECK, WPARAM(0), LPARAM(0)).0
                            == BST_CHECKED.0 as isize
                        {
                            "1"
                        } else {
                            "0"
                        })
                        .into(),
                        _ => return None,
                    }
                };
                Some((f.key.clone(), v))
            })
            .collect();
        self.page = None;
        let _result = self.answers.send(Answer { action, values });
    }
}
unsafe extern "system" fn proc(wnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> isize {
    unsafe {
        if msg == WM_INITDIALOG {
            SetWindowLongPtrW(wnd, GWLP_USERDATA, lp.0);
            SetTimer(wnd, 1, 50, None);
            return 1;
        }
        let ptr = GetWindowLongPtrW(wnd, GWLP_USERDATA) as *mut State;
        if ptr.is_null() {
            return 0;
        }
        // Child creation, destruction and repositioning send synchronous window messages.
        if !matches!(
            msg,
            WM_TIMER | WM_COMMAND | WM_VSCROLL | WM_MOUSEWHEEL | WM_CLOSE
        ) {
            return 0;
        }
        if msg == WM_COMMAND
            && (wp.0 >> 16) as u32 != BN_CLICKED
            && (wp.0 >> 16) as u32 != CBN_SELCHANGE
        {
            return 0;
        }
        let s = &mut *ptr;
        match msg {
            WM_TIMER => {
                while let Ok(event) = s.events.try_recv() {
                    match event {
                        Event::Page(p) => s.draw(wnd, p),
                        Event::Waiting => s.draw(
                            wnd,
                            Page {
                                title: s.working.clone(),
                                fields: vec![Field::note(&s.working)],
                                focus: String::new(),
                                submit: String::new(),
                            },
                        ),
                        Event::Done(result) => {
                            s.error = result.err();
                            let _result = EndDialog(wnd, 1);
                            return 1;
                        }
                    }
                }
                let focus = GetFocus();
                if focus != s.focus {
                    s.focus = focus;
                    if let Some(&(_, y)) = s.children.iter().find(|(h, _)| *h == focus) {
                        if y < s.offset {
                            s.scroll(wnd, y - 4);
                        } else if y > s.offset + 220 {
                            s.scroll(wnd, y - 215);
                        }
                    }
                }
                1
            }
            WM_CLOSE => {
                let _result = EndDialog(wnd, 0);
                1
            }
            WM_COMMAND => {
                let id = (wp.0 & 65535) as i32;
                if id == IDCANCEL.0 {
                    if s.page.take().is_some() {
                        let _sent = s.answers.send(Answer {
                            action: "escape".into(),
                            values: Values::new(),
                        });
                    }
                } else if id == IDOK.0 {
                    if let Some(p) = &s.page
                        && let Some(i) = p
                            .fields
                            .iter()
                            .position(|f| !p.submit.is_empty() && f.key == p.submit)
                    {
                        s.command(wnd, BASE + i as i32, 0);
                    }
                } else {
                    s.command(wnd, id, (wp.0 >> 16) as u32);
                }
                1
            }
            WM_VSCROLL => {
                let pos = match wp.0 & 65535 {
                    0 => s.offset - 14,
                    1 => s.offset + 14,
                    2 => s.offset - 200,
                    3 => s.offset + 200,
                    4 | 5 => (wp.0 >> 16) as i32,
                    _ => s.offset,
                };
                s.scroll(wnd, pos);
                1
            }
            WM_MOUSEWHEEL => {
                s.scroll(wnd, s.offset - ((wp.0 >> 16) as i16 as i32 / 120) * 42);
                1
            }
            _ => 0,
        }
    }
}
pub(in crate::app_windows) fn run(
    parent: HWND,
    working: String,
    events: mpsc::Receiver<Event>,
    answers: mpsc::Sender<Answer>,
) -> Result<(), String> {
    #[repr(C, align(4))]
    struct Template {
        header: DLGTEMPLATE,
        tail: [u16; 3],
    }
    let tmpl = Template {
        header: DLGTEMPLATE {
            style: (WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_VSCROLL).0
                | (DS_MODALFRAME | DS_CENTER) as u32,
            cx: 365,
            cy: 247,
            ..Default::default()
        },
        tail: [0; 3],
    };
    let mut state = State {
        events,
        answers,
        working,
        page: None,
        handles: vec![],
        children: vec![],
        offset: 0,
        max: 0,
        focus: HWND(0),
        error: None,
    };
    let ret = unsafe {
        DialogBoxIndirectParamW(
            HINSTANCE(crate::get_module_handle_raw_default()),
            &tmpl.header,
            parent,
            Some(proc),
            LPARAM(&mut state as *mut State as isize),
        )
    };
    if ret == -1 {
        return Err(windows::core::Error::from_win32().to_string());
    }
    state.error.map_or(Ok(()), Err)
}
