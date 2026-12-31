//! DocGit for Linux and Windows: windows, dialogs and the room screen around the shared page and
//! the shared host. The Mac has its own app in `mac/`.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod room;
mod system;

use docgit_desktop::{Desk, update};
use room::Room;
use serde_json::{Value, json};
use std::{
    borrow::Cow,
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    sync::mpsc::{Receiver, Sender, channel},
    thread,
    time::Duration,
};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget},
    window::{Window, WindowBuilder, WindowId},
};
use wry::{
    NewWindowResponse, WebContext, WebView, WebViewBuilder,
    http::{Response, header},
};

/// The files of the page, made by `npm run build`. It needs no WebAssembly here.
const FILES: [(&str, &str, &[u8]); 9] = [
    (
        "/index.html",
        "text/html",
        include_bytes!("../../../../dist/index.html"),
    ),
    (
        "/app.js",
        "text/javascript",
        include_bytes!("../../../../dist/app.js"),
    ),
    (
        "/chunk.js",
        "text/javascript",
        include_bytes!("../../../../dist/chunk.js"),
    ),
    (
        "/later.js",
        "text/javascript",
        include_bytes!("../../../../dist/later.js"),
    ),
    (
        "/tutorial.js",
        "text/javascript",
        include_bytes!("../../../../dist/tutorial.js"),
    ),
    (
        "/licences.js",
        "text/javascript",
        include_bytes!("../../../../dist/licences.js"),
    ),
    (
        "/style.css",
        "text/css",
        include_bytes!("../../../../dist/style.css"),
    ),
    (
        "/editor.css",
        "text/css",
        include_bytes!("../../../../dist/editor.css"),
    ),
    (
        "/LICENSES.txt",
        "text/plain",
        include_bytes!("../../../../dist/LICENSES.txt"),
    ),
];
const RULES: &str = "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'none'; \
                     img-src blob:; base-uri 'none'; form-action 'none'";

/// For the thread that owns the files.
enum Job {
    /// A message of the page, as JSON.
    Page(u64, String),
    /// The answer of a dialog. Nothing: the person cancelled.
    Chosen(u64, Value, Option<PathBuf>),
    /// Open this file in a window as soon as its page asks for one.
    Next(u64, PathBuf),
    Left(u64),
    Look,
    /// Close every project, then say so. A new version may take the place of this one.
    End(Sender<()>, bool),
}

/// For the thread that owns the windows.
enum Tell {
    Page(u64, Value),
    /// From the page, for its window.
    Window(u64, Value),
    Focus(u64),
    Open(PathBuf),
    CloseLate(u64),
    Close(u64),
    /// Close every window, then come back as a new version.
    Restart,
    /// The person kept a window open after all.
    Stay,
    Tick,
}

fn other<T>(error: T) -> String
where
    T: std::fmt::Display,
{
    error.to_string()
}

/// Answer the page, one message at a time. Dialogs run apart, so that other windows still save.
fn serve(mut desk: Desk, jobs: Receiver<Job>, again: Sender<Job>, ui: EventLoopProxy<Tell>) {
    let mut next: HashMap<u64, PathBuf> = HashMap::new();
    let tell = |message| drop(ui.send_event(message));
    for job in jobs {
        let (window, message, chosen) = match job {
            Job::Page(window, text) => match serde_json::from_str::<Value>(&text) {
                Ok(message) if message["id"].is_u64() => (window, message, None),
                Ok(message) => {
                    tell(Tell::Window(window, message));
                    continue;
                }
                Err(_) => continue,
            },
            Job::Chosen(window, message, Some(path)) => (window, message, Some(path)),
            Job::Chosen(window, message, None) => {
                let reply = json!({"id": message["id"], "reply": {"error": "cancelled"}});
                tell(Tell::Page(window, reply));
                continue;
            }
            Job::Next(window, path) => {
                next.insert(window, path);
                continue;
            }
            Job::Left(window) => {
                next.remove(&window);
                desk.leave(window);
                continue;
            }
            Job::End(done, update) => {
                if update {
                    desk.restart();
                }
                drop(desk);
                let _ = done.send(());
                return;
            }
            Job::Look => {
                let mut found: HashMap<u64, Vec<Value>> = HashMap::new();
                for new in desk.arrivals() {
                    let window = new["window"].as_u64().unwrap_or_default();
                    found.entry(window).or_default().push(new);
                }
                for (window, new) in found {
                    tell(Tell::Page(window, json!({"arrived": new})));
                }
                continue;
            }
        };
        let text = message.to_string();
        let path = chosen.as_deref().map(|p| p.to_string_lossy().into_owned());
        let mut reply = desk.answer(window, text.as_bytes(), path.as_deref().map(str::as_bytes));
        let ask = reply["ask"].take();
        if ask["kind"] == "trash" {
            let gone = ask["path"].as_str().map(Path::new).map(system::trash);
            reply = match gone {
                Some(true) => desk.answer(window, text.as_bytes(), None),
                _ => json!({"error": "storage"}),
            };
        } else if ask.is_object() {
            // A file that was opened from outside already answers the question.
            let ready = (ask["kind"] == "open").then(|| next.remove(&window));
            if let Some(path) = ready.flatten() {
                let _ = again.send(Job::Chosen(window, message, Some(path)));
                continue;
            }
            let again = again.clone();
            thread::spawn(move || {
                let path = system::choose(&ask);
                let _ = again.send(Job::Chosen(window, message, path));
            });
            continue;
        }
        if reply["restart"] == true {
            tell(Tell::Restart);
        }
        if reply["error"] == "elsewhere"
            && let Some(window) = reply["window"].as_u64()
        {
            tell(Tell::Focus(window));
        }
        tell(Tell::Page(
            window,
            json!({"id": message["id"], "reply": reply}),
        ));
    }
}

struct View {
    number: u64,
    // The page goes before its window.
    page: WebView,
    window: Window,
    ready: bool,
    /// The project on screen, for the next start.
    file: String,
    french: bool,
    waits: Vec<String>,
}

impl View {
    fn send(&self, message: &Value) {
        // JSON text inside a JavaScript string. It is parsed there and never run.
        let text = Value::String(message.to_string());
        let _ = (self.page).evaluate_script(&format!("window.docgitReceive?.({text})"));
    }
    /// Let the page save first.
    fn close(&self, ui: &EventLoopProxy<Tell>) {
        let (ui, number) = (ui.clone(), self.number);
        if !self.ready {
            let _ = ui.send_event(Tell::Close(number));
            return;
        }
        self.send(&json!({"close": true}));
        thread::spawn(move || {
            thread::sleep(Duration::from_secs(6));
            let _ = ui.send_event(Tell::CloseLate(number));
        });
    }
    fn command(&mut self, command: String) {
        match self.ready {
            true => self.send(&json!({"command": command})),
            false => self.waits.push(command),
        }
    }
}

struct Shell {
    views: HashMap<WindowId, View>,
    context: WebContext,
    jobs: Sender<Job>,
    count: u64,
    room: Room,
    session: PathBuf,
    /// A new version is about to take over.
    leaving: bool,
}

impl Shell {
    fn view(&mut self, number: u64) -> Option<&mut View> {
        self.views.values_mut().find(|view| view.number == number)
    }

    fn open(&mut self, target: &EventLoopWindowTarget<Tell>) -> Result<u64, String> {
        self.count += 1;
        let number = self.count;
        let window = (WindowBuilder::new().with_title("DocGit"))
            .with_inner_size(LogicalSize::new(1180.0, 800.0))
            .with_min_inner_size(LogicalSize::new(420.0, 400.0))
            .build(target)
            .map_err(other)?;
        let jobs = self.jobs.clone();
        let platform = if cfg!(windows) { "windows" } else { "linux" };
        let script = format!(
            "window.docgitHost={{platform:'{platform}',post:t=>window.ipc.postMessage(t)}}"
        );
        let builder = WebViewBuilder::new_with_web_context(&mut self.context)
            .with_initialization_script_for_main_only(script, true)
            .with_ipc_handler(move |request| {
                if ours(&request.uri().to_string()) {
                    let _ = jobs.send(Job::Page(number, request.into_body()));
                }
            })
            // For “Paste” in the menu of the text. Only this page is ever shown.
            .with_clipboard(true)
            .with_navigation_handler(|to| ours(&to))
            // Nothing in a document opens a page or loads a file.
            .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
            .with_download_started_handler(|_, _| false);
        // One context can register the files only once, for all its windows.
        let builder = match number {
            1 => builder
                .with_custom_protocol("docgit".into(), |_, request| page(request.uri().path())),
            _ if cfg!(target_os = "linux") => builder,
            _ => builder
                .with_custom_protocol("docgit".into(), |_, request| page(request.uri().path())),
        };
        let page = system::attach(builder.with_url("docgit://app/"), &window)?;
        let view = View {
            number,
            page,
            window,
            ready: false,
            file: String::new(),
            french: false,
            waits: Vec::new(),
        };
        self.views.insert(view.window.id(), view);
        Ok(number)
    }

    /// Open a file from the command line or the file manager, in an unused window if there is one.
    fn show(&mut self, target: &EventLoopWindowTarget<Tell>, path: PathBuf) {
        let free = self
            .views
            .values()
            .find(|view| view.file.is_empty() && view.waits.is_empty())
            .map(|view| view.number);
        let Some(number) = free.or_else(|| self.open(target).ok()) else {
            return;
        };
        let project = (path.extension()).is_some_and(|end| end.eq_ignore_ascii_case("docgit"));
        let _ = self.jobs.send(Job::Next(number, path));
        if let Some(view) = self.view(number) {
            view.command(if project { "openProject" } else { "openFile" }.into());
            view.window.set_focus();
        }
    }

    /// Remember which projects are open, so that they come back at the next start.
    fn remember(&self) {
        // The windows close one by one now, and all of them come back.
        if self.leaving {
            return;
        }
        let mut open: Vec<_> = self.views.values().collect();
        open.sort_by_key(|view| view.number);
        let files: Vec<_> = (open.iter().map(|view| &view.file))
            .filter(|file| !file.is_empty())
            .collect();
        let _ = fs::write(&self.session, json!(files).to_string());
    }

    fn message(
        &mut self,
        target: &EventLoopWindowTarget<Tell>,
        ui: &EventLoopProxy<Tell>,
        number: u64,
        message: &Value,
    ) {
        let Some(view) = self.view(number) else {
            return;
        };
        match message["action"].as_str().unwrap_or_default() {
            "ready" => {
                view.ready = true;
                for command in std::mem::take(&mut view.waits) {
                    view.send(&json!({"command": command}));
                }
            }
            "chrome" => {
                let title = message["title"].as_str().unwrap_or_default();
                view.window.set_title(match title {
                    "" => "DocGit",
                    title => title,
                });
                view.french = message["language"] == "fr";
                let file = message["file"].as_str().unwrap_or_default();
                if view.file != file {
                    view.file = file.to_owned();
                    self.remember();
                }
            }
            "newWindow" => drop(self.open(target)),
            "room" => {
                let operator = view.window.current_monitor();
                let french = message["language"] == "fr";
                let html = message["html"].as_str().unwrap_or_default();
                self.room.publish(target, operator, html, french);
            }
            "roomClear" => self.room.clear(),
            "repository" => browse(),
            "closed" if message["ok"] == true => {
                let _ = ui.send_event(Tell::Close(number));
            }
            "closed" => {
                let (ui, french) = (ui.clone(), view.french);
                thread::spawn(move || {
                    let _ = ui.send_event(match system::close_anyway(french) {
                        true => Tell::Close(number),
                        false => Tell::Stay,
                    });
                });
            }
            _ => {}
        }
    }
}

/// Whether an address belongs to the app. Windows gives custom addresses another form.
/// Show the project of DocGit in the browser. The address is here and not in the message, so the
/// page can open no other.
fn browse() {
    let opener = if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    thread::spawn(move || {
        let _ = Command::new(opener)
            .arg("https://github.com/kilianvivien/DocGit")
            .status();
    });
}

fn ours(address: &str) -> bool {
    ["docgit://app", "http://docgit.app", "https://docgit.app"]
        .iter()
        .any(|start| {
            (address.strip_prefix(start))
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        })
}

fn page(path: &str) -> Response<Cow<'static, [u8]>> {
    let path = if path == "/" { "/index.html" } else { path };
    let found = FILES.iter().find(|(name, ..)| *name == path);
    let (status, kind, body) = match found {
        Some((_, kind, body)) => (200, *kind, *body),
        None => (404, "text/plain", &[][..]),
    };
    respond(status, kind, RULES, body.into())
}

fn respond(
    status: u16,
    kind: &str,
    rules: &str,
    body: Cow<'static, [u8]>,
) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, format!("{kind}; charset=utf-8"))
        .header(header::CONTENT_SECURITY_POLICY, rules)
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::CACHE_CONTROL, "no-store")
        .body(body)
        .expect("fixed headers")
}

fn main() -> ExitCode {
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // The reason only: no document, name or path of the person.
            eprintln!("DocGit could not start: {error}");
            system::failed(&error);
            ExitCode::FAILURE
        }
    }
}

fn start() -> Result<(), String> {
    let mut given = std::env::args_os().skip(1);
    if given.next().is_some_and(|first| first == "--update") {
        if let Some(folder) = given.next() {
            update::finish(Path::new(&folder), update::PATIENCE);
        }
        return Ok(());
    }
    let folder = system::folder().ok_or("no folder for application data")?;
    fs::create_dir_all(&folder).map_err(other)?;
    let files: Vec<PathBuf> = std::env::args_os()
        .skip(1)
        .filter_map(|path| Path::new(&path).canonicalize().ok())
        .collect();
    // One app at a time owns the list of projects. A second one hands over its files.
    let inbox = folder.join("inbox");
    fs::create_dir_all(&inbox).map_err(other)?;
    let lock = (fs::File::options().create(true).truncate(false).write(true))
        .open(folder.join("lock"))
        .map_err(other)?;
    if lock.try_lock().is_err() {
        let name = format!("{}.json", std::process::id());
        let paths: Vec<_> = files.iter().map(|path| path.to_string_lossy()).collect();
        let new = inbox.join(format!("{name}.new"));
        fs::write(&new, json!(paths).to_string()).map_err(other)?;
        return fs::rename(&new, inbox.join(name)).map_err(other);
    }

    let events: EventLoop<Tell> = EventLoopBuilder::with_user_event().build();
    let ui = events.create_proxy();
    let (jobs, work) = channel();
    let desk = Desk::new(&folder).map_err(other)?;
    let (again, proxy) = (jobs.clone(), events.create_proxy());
    thread::spawn(move || serve(desk, work, again, proxy));
    let (look, proxy) = (jobs.clone(), events.create_proxy());
    thread::spawn(move || {
        loop {
            thread::sleep(Duration::from_secs(2));
            for path in handed_over(&inbox) {
                let _ = proxy.send_event(Tell::Open(path));
            }
            if look.send(Job::Look).is_err() || proxy.send_event(Tell::Tick).is_err() {
                break;
            }
        }
    });

    let session = folder.join("session.json");
    let last: Vec<String> = (fs::read(&session).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    let mut shell = Shell {
        views: HashMap::new(),
        context: WebContext::new(Some(folder.join("webview"))),
        jobs,
        count: 0,
        room: Room::new(),
        session,
        leaving: false,
    };
    for file in &last {
        let number = shell.open(&events)?;
        if let Some(view) = shell.view(number) {
            view.command(format!("open:{file}"));
        }
    }
    for path in files {
        shell.show(&events, path);
    }
    if shell.views.is_empty() {
        shell.open(&events)?;
    }

    events.run(move |event, target, flow| {
        *flow = ControlFlow::Wait;
        // Held as long as the app runs.
        let _ = &lock;
        match event {
            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if shell.room.owns(window_id) {
                    return shell.room.close();
                }
                let Some(view) = shell.views.get(&window_id) else {
                    return;
                };
                view.close(&ui);
            }
            Event::UserEvent(tell) => match tell {
                Tell::Page(number, message) => {
                    if let Some(view) = shell.view(number) {
                        view.send(&message);
                    }
                }
                Tell::Window(number, message) => shell.message(target, &ui, number, &message),
                Tell::Focus(number) => {
                    if let Some(view) = shell.view(number) {
                        view.window.set_minimized(false);
                        view.window.set_focus();
                    }
                }
                Tell::Open(path) if path.as_os_str().is_empty() => {
                    if let Some(view) = shell.views.values().next() {
                        view.window.set_focus();
                    }
                }
                Tell::Open(path) => shell.show(target, path),
                // The page did not answer. Its text was last saved seconds ago.
                Tell::CloseLate(number) => {
                    let late = json!({"action": "closed", "ok": false});
                    shell.message(target, &ui, number, &late);
                }
                Tell::Close(number) => {
                    if shell.views.len() > 1 {
                        shell.views.retain(|_, view| view.number != number);
                        let _ = shell.jobs.send(Job::Left(number));
                        shell.remember();
                    } else if shell.view(number).is_some() {
                        // The last window ends the app, and comes back at the next start.
                        shell.views.clear();
                        shell.room.close();
                        let (done, wait) = channel();
                        let _ = shell.jobs.send(Job::End(done, shell.leaving));
                        let _ = wait.recv_timeout(Duration::from_secs(5));
                        *flow = ControlFlow::Exit;
                    }
                }
                Tell::Restart => {
                    shell.leaving = true;
                    shell.views.values().for_each(|view| view.close(&ui));
                }
                Tell::Stay => {
                    shell.leaving = false;
                    shell.remember();
                }
                Tell::Tick => shell.room.check(target),
            },
            _ => {}
        }
    });
}

/// Files given by a second start of the app. An empty path only asks for attention.
fn handed_over(inbox: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for item in fs::read_dir(inbox).into_iter().flatten().flatten() {
        let path = item.path();
        if path.extension().is_none_or(|end| end != "json") {
            continue;
        }
        let paths: Vec<PathBuf> = (fs::read(&path).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let _ = fs::remove_file(&path);
        match paths.is_empty() {
            true => found.push(PathBuf::new()),
            false => found.extend(paths),
        }
    }
    found
}
