use super::super::route_map_export::pump_one_message;
use crate::com_guard::ComGuard;
use reqwest::Url;
use serde_json::Value;
use std::{
    cell::Cell,
    rc::Rc,
    sync::mpsc,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
        UI::WindowsAndMessaging::*,
    },
    core::w,
};
unsafe extern "system" fn host_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if msg == WM_CLOSE {
            ShowWindow(hwnd, SW_HIDE);
            return LRESULT(0);
        }
        DefWindowProcW(hwnd, msg, wp, lp)
    }
}
fn host() -> Result<Host, String> {
    let instance = HINSTANCE(crate::get_module_handle_raw_default());
    let name = w!("SonarpadConcertSession");
    unsafe {
        let class = WNDCLASSW {
            hInstance: instance,
            lpszClassName: name,
            lpfnWndProc: Some(host_proc),
            ..Default::default()
        };
        RegisterClassW(&class);
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            name,
            w!("TicketOne"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1100,
            800,
            HWND(0),
            None,
            instance,
            None,
        );
        if hwnd.0 == 0 {
            Err(windows::core::Error::from_win32().to_string())
        } else {
            Ok(Host(hwnd))
        }
    }
}

fn allowed(url: &str) -> bool {
    Url::parse(url).is_ok_and(|u| {
        u.scheme() == "https"
            && u.port().is_none()
            && u.username().is_empty()
            && u.password().is_none()
            && matches!(
                u.host_str(),
                Some("public-api.eventim.com" | "www.ticketone.it" | "auth.ticketone.it")
            )
    })
}
struct Host(HWND);
impl Drop for Host {
    fn drop(&mut self) {
        unsafe {
            let _destroyed = DestroyWindow(self.0);
        }
    }
}
pub(super) struct Session {
    web: webview2::WebView,
    controller: webview2::Controller,
    loaded: Rc<Cell<Option<bool>>>,
    ticket_flow: Rc<Cell<bool>>,
    host: Host,
    _com: ComGuard,
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
pub(super) fn receive<T>(rx: &mpsc::Receiver<T>, limit: Option<Duration>) -> Result<T, String> {
    let start = Instant::now();
    loop {
        match rx.try_recv() {
            Ok(v) => return Ok(v),
            Err(mpsc::TryRecvError::Disconnected) => return Err("closed".into()),
            _ => (),
        }
        if limit.is_some_and(|t| start.elapsed() > t) {
            return Err("TicketOne: timeout".into());
        }
        pump_one_message();
    }
}
impl Session {
    pub fn new() -> Result<Self, String> {
        let com = ComGuard::new_sta().map_err(err)?;
        let host = host()?;
        let hwnd = host.0.0 as winapi::shared::windef::HWND;
        let (tx, rx) = mpsc::channel();
        webview2::Environment::builder()
            .with_user_data_folder(&crate::settings::settings_dir().join("concerts_session"))
            .build(move |env| match env {
                Ok(env) => env.create_controller(hwnd, move |res| {
                    let _sent = tx.send(res.map_err(err));
                    Ok(())
                }),
                Err(e) => {
                    let _sent = tx.send(Err(err(e)));
                    Ok(())
                }
            })
            .map_err(err)?;
        let controller = receive(&rx, Some(Duration::from_secs(30)))??;
        controller
            .put_bounds(winapi::shared::windef::RECT {
                left: 0,
                top: 0,
                right: 1100,
                bottom: 800,
            })
            .map_err(err)?;
        controller.put_is_visible(true).map_err(err)?;
        let web = controller.get_webview().map_err(err)?;
        let loaded = Rc::new(Cell::new(None));
        let flag = loaded.clone();
        let ticket_flow = Rc::new(Cell::new(false));
        let interactive = ticket_flow.clone();
        web.add_navigation_starting(move |_, a| {
            flag.set(None);
            let uri = a.get_uri()?;
            // TicketOne may hand the user to a different HTTPS provider. The
            // native projection and all account scripts remain origin-scoped.
            let provider = interactive.get()
                && Url::parse(&uri).is_ok_and(|u| {
                    u.scheme() == "https" && u.username().is_empty() && u.password().is_none()
                });
            a.put_cancel(!(allowed(&uri) || provider))
        })
        .map_err(err)?;
        let flag = loaded.clone();
        web.add_navigation_completed(move |_, a| {
            flag.set(Some(a.get_is_success()?));
            Ok(())
        })
        .map_err(err)?;
        let browser_host = host.0;
        web.add_new_window_requested(move |_, a| {
            let from_visible_page =
                unsafe { IsWindowVisible(browser_host).as_bool() } && a.get_is_user_initiated()?;
            let https = Url::parse(&a.get_uri()?).is_ok_and(|u| {
                u.scheme() == "https" && u.username().is_empty() && u.password().is_none()
            });
            a.put_handled(!(from_visible_page && https))
        })
        .map_err(err)?;
        Ok(Self {
            web,
            controller,
            loaded,
            ticket_flow,
            host,
            _com: com,
        })
    }
    /// Optional, one-shot observation of the official page for a diagnostic run.
    pub fn observe_security_check(&self) {
        use std::io::{Read, Seek, SeekFrom};
        if std::env::var("SONARPAD_OBSERVE_TICKETONE").as_deref() != Ok("1") {
            return;
        }
        crate::log_debug("TicketOne: security check visible");
        let path = std::env::temp_dir().join(format!(
            "sonarpad-ticketone-check-{}.png",
            std::process::id()
        ));
        let stream = webview2::Stream::from_bytes(&[]);
        let mut reader = stream.clone();
        let result = self.web.capture_preview(
            webview2::CapturePreviewImageFormat::PNG,
            stream,
            move |result| {
                result?;
                reader.seek(SeekFrom::Start(0))?;
                let mut png = Vec::new();
                reader.read_to_end(&mut png)?;
                std::fs::write(path, png)?;
                Ok(())
            },
        );
        if let Err(e) = result {
            crate::log_debug(&format!("TicketOne: capture failed: {e}"));
        }
    }
    pub fn website(&self) -> Result<(), String> {
        let hwnd = self.host.0;
        unsafe {
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        }
        self.controller.put_is_visible(true).map_err(err)?;
        self.controller
            .notify_parent_window_position_changed()
            .map_err(err)?;
        self.controller
            .move_focus(webview2::MoveFocusReason::Programmatic)
            .map_err(err)?;
        let mut current = (0, 0);
        while unsafe { IsWindowVisible(hwnd).as_bool() } {
            let mut r = windows::Win32::Foundation::RECT::default();
            unsafe { GetClientRect(hwnd, &mut r) }.map_err(err)?;
            if current != (r.right, r.bottom) {
                current = (r.right, r.bottom);
                self.controller
                    .put_bounds(winapi::shared::windef::RECT {
                        left: 0,
                        top: 0,
                        right: r.right,
                        bottom: r.bottom,
                    })
                    .map_err(err)?;
            }
            pump_one_message();
        }
        Ok(())
    }
    pub fn go(&self, url: &str) -> Result<(), String> {
        if !allowed(url) {
            return Err("URL TicketOne".into());
        }
        self.ticket_flow
            .set(!url.starts_with("https://public-api.eventim.com/"));
        self.loaded.set(None);
        self.web.navigate(url).map_err(err)?;
        let start = Instant::now();
        while self.loaded.get().is_none() && start.elapsed() < Duration::from_secs(35) {
            pump_one_message()
        }
        if self.loaded.get() != Some(true) {
            return Err("TicketOne: navigation".into());
        }
        Ok(())
    }
    pub fn js(&self, s: &str) -> Result<Value, String> {
        let (tx, rx) = mpsc::channel();
        self.web
            .execute_script(s, move |r| {
                let _sent = tx.send(r);
                Ok(())
            })
            .map_err(err)?;
        serde_json::from_str(&receive(&rx, Some(Duration::from_secs(12)))?).map_err(err)
    }
    pub fn wait_ms(&self, ms: u64) {
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(ms) {
            pump_one_message()
        }
    }
    pub fn catalog(&self, url: &Url) -> Result<Value, String> {
        self.go(url.as_str())?;
        let data = self.js(
            "location.origin === 'https://public-api.eventim.com' ? document.body.innerText : ''",
        )?;
        serde_json::from_str(data.as_str().unwrap_or(""))
            .map_err(|_| "Eventim: catalog unavailable".into())
    }
}
