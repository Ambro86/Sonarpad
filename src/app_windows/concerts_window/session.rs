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
fn host(owner: HWND, title: &str) -> Result<Host, String> {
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
            windows::core::PCWSTR(crate::to_wide(title).as_ptr()),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1100,
            800,
            owner,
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
    fn create(owner: HWND, title: &str, profile: &str) -> Result<Self, String> {
        let com = ComGuard::new_sta().map_err(err)?;
        let host = host(owner, title)?;
        let hwnd = host.0.0 as winapi::shared::windef::HWND;
        let (tx, rx) = mpsc::channel();
        webview2::Environment::builder()
            .with_user_data_folder(&crate::settings::settings_dir().join(profile))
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
            loaded: Rc::new(Cell::new(None)),
            ticket_flow: Rc::new(Cell::new(false)),
            host,
            _com: com,
        })
    }
    pub fn new() -> Result<Self, String> {
        let session = Self::create(HWND(0), "TicketOne", "concerts_session")?;
        let flag = session.loaded.clone();
        let interactive = session.ticket_flow.clone();
        session
            .web
            .add_navigation_starting(move |_, a| {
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
        let flag = session.loaded.clone();
        session
            .web
            .add_navigation_completed(move |_, a| {
                flag.set(Some(a.get_is_success()?));
                Ok(())
            })
            .map_err(err)?;
        Ok(session)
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
    fn navigate_la7_episode(&self, url: &Url) -> Result<(), String> {
        let episode = url.clone();
        let script = format!(
            "({})({})",
            include_str!("../la7_autoplay.js"),
            serde_json::json!(url.as_str())
        );
        self.web
            .add_navigation_completed(move |web, args| {
                if args.get_is_success()?
                    && Url::parse(&web.get_source()?).is_ok_and(|current| {
                        current.origin() == episode.origin() && current.path() == episode.path()
                    })
                {
                    web.execute_script(&script, |_| Ok(()))?;
                }
                Ok(())
            })
            .map_err(err)?;
        self.web.navigate(url.as_str()).map_err(err)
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

pub(crate) fn open_la7_episode(owner: HWND, page: &str, title: &str) -> Result<(), String> {
    let url = Url::parse(page).map_err(err)?;
    if url.scheme() != "https"
        || !matches!(
            url.host_str(),
            Some("www.la7play.it" | "la7play.it" | "www.la7.it" | "la7.it")
        )
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return Err(crate::i18n::tr_la7_play("la7.page_error"));
    }
    let was_disabled = crate::enable_window_safe(owner, false).as_bool();
    let result = (|| {
        let session = Session::create(owner, &format!("LA7 Play – {title}"), "la7_browser")?;
        session.navigate_la7_episode(&url)?;
        session.website()
    })();
    if !was_disabled {
        crate::enable_window_safe(owner, true);
        crate::set_foreground_window_safe(owner);
    }
    result
}

#[cfg(test)]
mod la7_playback_tests {
    use super::*;

    #[test]
    #[ignore = "Opens the official LA7 episode in a real WebView2 window"]
    fn official_episode_autoplays_in_webview() {
        let profile = tempfile::tempdir().unwrap();

        let url = Url::parse(
            "https://www.la7play.it/p2-lombra-sulle-stragi/puntate/st-1-episodio-2-401319",
        )
        .unwrap();
        for visit in 1..=2 {
            let session = Session::create(
                HWND(0),
                "Sonarpad - LA7 playback test",
                profile.path().to_str().unwrap(),
            )
            .unwrap();
            let verified = Rc::new(Cell::new(false));
            let finished = verified.clone();
            let host = session.host.0;
            session
                .web
                .add_web_message_received(move |_, args| {
                    if args
                        .try_get_web_message_as_string()
                        .is_ok_and(|msg| msg == "la7-test-played-and-paused")
                    {
                        finished.set(true);
                        unsafe {
                            ShowWindow(host, SW_HIDE);
                        }
                    }
                    Ok(())
                })
                .unwrap();
            session.web.add_navigation_completed(|web, args| {
                if args.get_is_success()? && web.get_source()?.starts_with("https://www.la7play.it/p2-lombra-sulle-stragi/puntate/") {
                    // Observe the actual episode in the normal browser window. The observer never
                    // dismisses consent or starts playback, even in a brand-new profile.
                    web.execute_script(r#"(() => {
                        let playingFrom;
                        const timer = setInterval(() => {
                            const v = document.querySelector('main video');
                            if (!v || !(v.duration > 5000 && v.duration < 6000) || v.paused ||
                                v.muted || v.volume === 0 || v.readyState < 3 ||
                                document.querySelector('#btn_donotaccept')?.offsetWidth) {
                                playingFrom = undefined;
                                return;
                            }
                            playingFrom ??= v.currentTime;
                            if (v.currentTime - playingFrom < 12) return;
                            clearInterval(timer);
                            v.pause();
                            setTimeout(() => {
                                if (v.paused) chrome.webview.postMessage('la7-test-played-and-paused');
                            }, 1500);
                        }, 500);
                    })()"#, |_| Ok(()))?;
                }
                Ok(())
            }).unwrap();
            session.navigate_la7_episode(&url).unwrap();
            let (done, wait) = mpsc::channel::<()>();
            let hwnd = host.0;
            let timeout = std::thread::spawn(move || {
                if matches!(
                    wait.recv_timeout(Duration::from_secs(75)),
                    Err(mpsc::RecvTimeoutError::Timeout)
                ) {
                    unsafe {
                        let _result = PostMessageW(HWND(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                    }
                }
            });
            session.website().unwrap();
            if let Err(error) = done.send(()) {
                eprintln!("Test timeout notification failed: {error}");
            }
            timeout.join().unwrap();
            assert!(
                verified.get(),
                "Visit {visit}: the episode did not play audibly for 12 seconds and remain paused"
            );
            println!(
                "Visit {visit}: the full episode advanced for 12 seconds with sound enabled; pause held."
            );
        }
    }
}
