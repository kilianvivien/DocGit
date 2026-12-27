//! The screen that other people see. It holds a published copy: no scripts, no link to the page
//! of the operator, and nothing it could show by itself.
use crate::{Tell, respond, system};
use std::{
    borrow::Cow,
    sync::{Arc, Mutex},
};
use tao::{
    dpi::LogicalSize,
    event_loop::EventLoopWindowTarget,
    monitor::MonitorHandle,
    window::{Fullscreen, Window, WindowBuilder, WindowId},
};
use wry::{NewWindowResponse, WebView, WebViewBuilder};

const RULES: &str =
    "default-src 'none'; style-src 'self'; base-uri 'none'; form-action 'none'; sandbox";
const STYLE: &[u8] = include_bytes!("../../../../dist/style.css");
const HOME: &str = "docgitroom://room/";

pub struct Room {
    shown: Arc<Mutex<String>>,
    window: Option<(WebView, Window)>,
    /// The second screen it covers. Without one it is an ordinary window.
    screen: Option<MonitorHandle>,
    /// The second screen went away. The window must not land on the screen of the operator.
    away: bool,
}

impl Room {
    pub fn new() -> Self {
        Self {
            shown: Arc::default(),
            window: None,
            screen: None,
            away: false,
        }
    }

    pub fn owns(&self, id: WindowId) -> bool {
        self.window.as_ref().is_some_and(|(_, w)| w.id() == id)
    }

    pub fn publish(
        &mut self,
        target: &EventLoopWindowTarget<Tell>,
        operator: Option<MonitorHandle>,
        html: &str,
        french: bool,
    ) {
        let (language, title) = if french {
            ("fr", "Salle")
        } else {
            ("en", "Room")
        };
        *self.shown.lock().unwrap() = format!(
            "<!doctype html><html lang=\"{language}\"><head><meta charset=\"utf-8\">\
             <title>{title}</title><link rel=\"stylesheet\" href=\"style.css\"></head>\
             <body class=\"projection\">{html}</body></html>"
        );
        if self.away {
            // Perhaps another projector: look for a screen again.
            self.window = None;
        }
        if let Some((page, _)) = &self.window {
            let _ = page.load_url(HOME);
            return;
        }
        let second = operator.and_then(|operator| {
            target
                .available_monitors()
                .find(|screen| *screen != operator)
        });
        self.open(target, second, title);
    }

    fn open(
        &mut self,
        target: &EventLoopWindowTarget<Tell>,
        screen: Option<MonitorHandle>,
        title: &str,
    ) {
        let mut builder = (WindowBuilder::new().with_title(title))
            .with_inner_size(LogicalSize::new(1000.0, 700.0))
            // Typing goes on in the window of the operator.
            .with_focused(false);
        if let Some(screen) = &screen {
            builder = builder
                .with_position(screen.position())
                .with_fullscreen(Some(Fullscreen::Borderless(Some(screen.clone()))));
        }
        let Ok(window) = builder.build(target) else {
            return;
        };
        let shown = self.shown.clone();
        let page = WebViewBuilder::new()
            .with_incognito(true)
            .with_javascript_disabled()
            .with_custom_protocol("docgitroom".into(), move |_, request| {
                match request.uri().path() {
                    "/" => {
                        let html = shown.lock().unwrap().clone().into_bytes();
                        respond(200, "text/html", RULES, Cow::Owned(html))
                    }
                    "/style.css" => respond(200, "text/css", RULES, STYLE.into()),
                    _ => respond(404, "text/plain", RULES, Cow::Borrowed(&[])),
                }
            })
            .with_navigation_handler(|to| {
                to.starts_with(HOME) || to.starts_with("http://docgitroom.room/")
            })
            .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
            .with_url(HOME);
        if let Ok(page) = system::attach(page, &window) {
            self.window = Some((page, window));
            self.screen = screen;
            self.away = false;
        }
    }

    pub fn clear(&mut self) {
        let mut shown = self.shown.lock().unwrap();
        if let Some(at) = shown.find("<body") {
            shown.truncate(at);
            shown.push_str("<body class=\"projection\"></body></html>");
        }
        drop(shown);
        if let Some((page, _)) = &self.window {
            let _ = page.load_url(HOME);
        }
    }

    pub fn close(&mut self) {
        self.window = None;
        self.screen = None;
        self.away = false;
        self.shown.lock().unwrap().clear();
    }

    /// Follow the second screen: hide without it. It comes back empty, because the text may have
    /// moved on while it was away, and only a new publication shows something again.
    pub fn check(&mut self, target: &EventLoopWindowTarget<Tell>) {
        let (Some((_, window)), Some(screen)) = (&self.window, &self.screen) else {
            return;
        };
        // A screen that comes back has a new handle, so its name and place tell which one it is.
        // One that comes back elsewhere waits until the operator shows something again.
        let back = target
            .available_monitors()
            .find(|m| m.name() == screen.name() && m.position() == screen.position());
        if back.is_none() && !self.away {
            window.set_fullscreen(None);
            window.set_visible(false);
            self.away = true;
            self.clear();
        } else if let Some(screen) = back.filter(|_| self.away) {
            window.set_outer_position(screen.position());
            window.set_visible(true);
            window.set_fullscreen(Some(Fullscreen::Borderless(Some(screen))));
            self.away = false;
        }
    }
}
