//! The desktop host, the same on every system: projects as files, ordinary documents and watched
//! folders. A shell owns the windows and dialogs, and passes the messages of the page along.
mod abi;
mod agent;
mod backups;
mod files;
mod fonts;
mod library;
mod mcp;
mod ordinary;
mod service;
pub mod update;
mod watch;

use docgit_core::{
    project::{Project, code, inspect},
    store::{Error, Sqlite},
};
use files::{Seen, beside, place, safe_name, unique};
use library::{Entry, Library};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::{Path, PathBuf},
};

/// A short name for an error, translated by the page.
type Outcome = Result<Value, &'static str>;

fn short(error: Error) -> &'static str {
    code(&error)
}
fn disk(_: std::io::Error) -> &'static str {
    "storage"
}

struct Open {
    /// The window that shows it. Two windows would overwrite each other's text.
    window: u64,
    project: Project<Sqlite>,
    path: PathBuf,
    /// How the file looked after our last write.
    seen: Seen,
}

pub struct Desk {
    folder: PathBuf,
    library: Library,
    open: BTreeMap<String, Open>,
    /// Projects whose file was changed under us, so that nothing could be kept. The page still has
    /// its text, and must not save it over the other version.
    lost: BTreeSet<String>,
    /// Arrivals whose size may still change.
    settling: HashMap<PathBuf, watch::Mark>,
    /// The agent of each window.
    chats: BTreeMap<u64, agent::Chat>,
    /// The window whose tools are open to an agent that the person started.
    link: Option<agent::Link>,
    /// Questions to a service with a key of the person.
    requests: Vec<service::Request>,
    /// Keep keys in the Keychain of the Mac, and not in a file.
    keychain: bool,
    updates: update::Updates,
}

impl Desk {
    /// `folder` belongs to the app. Samples, recovery copies and the list of projects go there.
    pub fn new(folder: &Path) -> std::io::Result<Self> {
        Self::with_updates(folder, update::Source::default())
    }

    /// The same, with new versions from another place. Only for the tests.
    pub fn with_updates(folder: &Path, source: update::Source) -> std::io::Result<Self> {
        std::fs::create_dir_all(folder)?;
        fonts::offer();
        agent::sweep(folder);
        for own in ["", "Backups", "Drafts", "Samples", "Recovered"] {
            files::sweep(&folder.join(own));
        }
        Ok(Self {
            folder: folder.to_owned(),
            library: Library::read(folder)?,
            open: BTreeMap::new(),
            lost: BTreeSet::new(),
            settling: HashMap::new(),
            chats: BTreeMap::new(),
            link: None,
            requests: Vec::new(),
            keychain: false,
            updates: update::Updates::new(folder, source),
        })
    }

    /// Answer a message of the page. `chosen` is what a person picked in a dialog. The page itself
    /// can never name a path: an action that needs one answers `ask`, and the shell calls again.
    pub fn call(&mut self, window: u64, message: &Value, chosen: Option<&Path>) -> Value {
        let id = message["file"].as_str().unwrap_or_default().to_owned();
        let conflict = match self.replaced(&id) {
            Ok(conflict) => conflict,
            Err(error) => return json!({"error": error}),
        };
        let mut answer = match self.act(window, &id, message, chosen) {
            Ok(answer) => answer,
            Err("elsewhere") => {
                json!({"error": "elsewhere", "window": self.open[&id].window})
            }
            Err(error) => json!({"error": error}),
        };
        if let Some(open) = self.open.get_mut(&id) {
            open.seen = Seen::of(&open.path);
        }
        if let Some(name) = conflict {
            answer["conflict"] = json!(name);
        }
        answer
    }

    fn act(&mut self, window: u64, id: &str, message: &Value, chosen: Option<&Path>) -> Outcome {
        let bytes = || files::decode(&message["bytes"]);
        // Other kinds of documents are read here first, and the core checks the result.
        let mut converted;
        let mut request = &message["request"];
        let name = request["file"].as_str().unwrap_or_default();
        let arrives = matches!(message["action"].as_str(), Some("inspect" | "create"))
            || message["action"] == "run"
                && matches!(request["do"].as_str(), Some("receive" | "add" | "attach"));
        if arrives && docgit_reader::reads(name) {
            let mut answer = docgit_reader::read(name, &bytes()?);
            if answer["error"].is_string() {
                return Ok(answer);
            }
            converted = request.clone();
            converted["read"] = answer["read"].take();
            request = &converted;
        }
        match message["action"].as_str().unwrap_or_default() {
            "backups" | "backupEnable" | "backupFolder" | "backupDelete" | "backupRestore" => {
                self.backups(message, chosen)
            }
            "storage" => {
                let sizes: Vec<_> = self
                    .library
                    .entries
                    .iter()
                    .map(|entry| {
                        let size = entry
                            .path
                            .metadata()
                            .ok()
                            .filter(|m| m.is_file())
                            .map(|m| m.len());
                        json!({"file":entry.id,"size":size})
                    })
                    .collect();
                Ok(json!({"sizes":sizes}))
            }
            "list" => {
                self.updates.started();
                Ok(self.list())
            }
            "inspect" => Ok(inspect(request, &bytes()?)),
            "create" => {
                let title = request["title"].as_str().unwrap_or_default().trim();
                let name = safe_name(title) + ".docgit";
                let sample = message["sample"].as_str();
                let path = match (sample, chosen) {
                    (Some(_), _) => {
                        let folder = self.folder.join("Samples");
                        std::fs::create_dir_all(&folder).map_err(disk)?;
                        unique(&folder, &name).map_err(disk)?
                    }
                    (None, Some(path)) => path.to_owned(),
                    (None, None) => return Ok(ask("save", &name)),
                };
                let kind = sample.filter(|s| {
                    s.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') && s.len() < 40
                });
                let mut answer = self.create(window, kind, &path, request, &bytes()?)?;
                if let Some(id) = answer["file"].as_str()
                    && self.backup(id, true).is_err()
                {
                    answer["backupFailed"] = json!(true);
                }
                Ok(answer)
            }
            "import" => {
                // A project dropped on the page arrives as bytes, without its place on the disk.
                let bytes = bytes()?;
                if !bytes.starts_with(b"SQLite format 3") {
                    return Err("project");
                }
                let name = message["name"].as_str().unwrap_or("DocGit");
                let Some(path) = chosen else {
                    return Ok(ask("save", &(safe_name(name) + ".docgit")));
                };
                self.free(path)?;
                files::write(path, &bytes).map_err(disk)?;
                let opened = self.adopt(window, path);
                if opened.is_err() {
                    let _ = std::fs::remove_file(path);
                }
                opened
            }
            "openProject" => match chosen {
                Some(path) => self.adopt(window, path),
                None => Ok(ask("open", "docgit")),
            },
            "run" => {
                let bytes = bytes()?;
                let kind = request["do"].as_str().unwrap_or_default();
                let open = self.hold(window, id)?;
                let mut answer = match kind {
                    "original" | "font" | "asset" => {
                        encoded(open.project.original(request).map_err(short)?)
                    }
                    "export" => encoded(open.project.export_with(request, &bytes).map_err(
                        |e| match e {
                            Error::Document(_) => "exportFailed",
                            error => code(&error),
                        },
                    )?),
                    // These would start another project over this one.
                    "create" | "open" => return Err("unknown"),
                    _ => open.project.run_with(request, &bytes),
                };
                if answer["error"].is_null()
                    && matches!(
                        kind,
                        "save"
                            | "commit"
                            | "finish"
                            | "discuss"
                            | "page"
                            | "branch"
                            | "tag"
                            | "rename"
                            | "delete"
                            | "undo"
                            | "redo"
                            | "attach"
                            | "detach"
                            | "index"
                    )
                    && self
                        .backup(id, matches!(kind, "commit" | "finish"))
                        .is_err()
                {
                    answer["backupFailed"] = json!(true);
                }
                // A conversation can quote the words that were just removed for good.
                if kind == "cleanup"
                    && answer["matches"].is_number()
                    && answer["removed"].is_number()
                {
                    self.forget_chats(id);
                }
                self.describe(id, &mut answer);
                Ok(answer)
            }
            // Another copy of the project, after a sync conflict for example. It is only read, and
            // the project keeps what is new in it until the person confirms.
            "join" => {
                if self
                    .library
                    .get(id)
                    .is_none_or(|entry| entry.plain.is_some())
                {
                    return Err("unknown");
                }
                let Some(other) = chosen else {
                    return Ok(ask("open", "docgit"));
                };
                self.hold(window, id)?;
                let copy = self.other(other)?;
                let mut request = request.clone();
                request["do"] = json!("join");
                request["confirm"] = Value::Null;
                Ok(self.hold(window, id)?.project.run_with(&request, &copy))
            }
            "export" => {
                let entry = self.library.get(id).ok_or("unknown")?;
                let Some(to) = chosen else {
                    return Ok(ask("save", &(safe_name(&entry.title) + ".docgit")));
                };
                let from = entry.path.clone();
                if self.is_open(to) || files::same(&from, to) {
                    return Err("exists");
                }
                if let Some(open) = self.open.get(id) {
                    if open.window != window {
                        return Err("elsewhere");
                    }
                    let backend = open.project.store().backend();
                    place(to, |new| backend.copy_to(new).map_err(short))?;
                    return Ok(json!({}));
                }
                if !from.exists() {
                    return Err("missing");
                }
                // The project on the page stays open while another one is copied.
                match Sqlite::hold(&from).and_then(Project::open) {
                    Ok(project) => place(to, |new| {
                        project.store().backend().copy_to(new).map_err(short)
                    })?,
                    // This version cannot show it, but the file can still be copied.
                    Err(_) => place(to, |new| std::fs::copy(&from, new).map(drop).map_err(disk))?,
                }
                Ok(json!({}))
            }
            "delete" => {
                let entry = self.library.get(id).ok_or("unknown")?;
                if self.open.get(id).is_some_and(|open| open.window != window) {
                    return Err("elsewhere");
                }
                if entry.path.exists() {
                    let path = entry.path.clone();
                    // Windows does not move a file that is still open.
                    self.open.remove(id);
                    return Ok(json!({"ask": {"kind": "trash", "path": path}}));
                }
                self.forget(id)?;
                Ok(json!({}))
            }
            "unlist" => {
                if self.open.get(id).is_some_and(|open| open.window != window) {
                    return Err("elsewhere");
                }
                self.forget(id)?;
                Ok(json!({}))
            }
            "openFile" => match chosen {
                Some(path) => self.open_file(window, path, request),
                None => Ok(ask("open", "document")),
            },
            "saveFile" => self.save_file(window, id, message, chosen),
            "reloadFile" => self.reload_file(window, id, request),
            "keepHistory" => self.keep_history(window, id, chosen),
            "saveAs" => {
                let name = message["name"].as_str().unwrap_or("DocGit");
                let Some(path) = chosen else {
                    let (stem, end) = name.rsplit_once('.').unwrap_or((name, "docx"));
                    return Ok(ask("save", &format!("{}.{end}", safe_name(stem))));
                };
                if self.is_open(path) {
                    return Err("exists");
                }
                files::write(path, &bytes()?).map_err(disk)?;
                self.ours(path);
                Ok(json!({}))
            }
            "watch" => {
                let Some(folder) = chosen else {
                    return Ok(ask("folder", ""));
                };
                self.watch(id, Some(folder))
            }
            "unwatch" => self.watch(id, None),
            "arrival" => self.arrival(id, message["name"].as_str().unwrap_or_default()),
            name if name.starts_with("update") => self.updates.act(name),
            name if name.starts_with("agent") => self.agent(window, message, chosen),
            name if name.starts_with("service") => self.service(window, message),
            _ => Err("unknown"),
        }
    }

    /// A window has closed. Its project becomes free for others, and its agent ends.
    pub fn leave(&mut self, window: u64) {
        self.chats.remove(&window);
        self.link.take_if(|link| link.window == window);
        self.requests.retain(|request| request.window != window);
        self.release(window);
    }

    fn release(&mut self, window: u64) {
        let ids: Vec<_> = (self.open.iter())
            .filter(|(_, open)| open.window == window)
            .map(|(id, _)| id.clone())
            .collect();
        for id in ids {
            self.close(&id);
        }
    }

    /// The app ends now, and a new version takes its place. Answers whether one will.
    pub fn restart(&self) -> bool {
        self.updates.restart()
    }

    /// After a panic nothing in memory can be trusted. The files are complete.
    pub fn reset(&mut self) {
        self.open.clear();
        self.chats.clear();
        self.link = None;
        self.requests.clear();
    }

    /// The name of the file a window shows, for its title.
    pub fn path_of(&self, id: &str) -> Option<&Path> {
        self.library.get(id).map(|entry| &*entry.path)
    }

    fn list(&self) -> Value {
        let projects = self.library.entries.iter().map(|entry| {
            let mut out = json!({"file": entry.id, "title": entry.title});
            if !entry.path.exists() {
                out["error"] = json!("missing");
            }
            if let Some(plain) = &entry.plain {
                out["ordinary"] = json!(files::name(&plain.path));
            }
            if entry.recovered {
                out["recovered"] = json!(true);
            }
            out
        });
        json!({"projects": projects.collect::<Vec<_>>()})
    }

    /// What the page must know beyond the project itself.
    fn describe(&mut self, id: &str, answer: &mut Value) {
        if !answer["branches"].is_array() {
            return;
        }
        let Some(entry) = self.library.get_mut(id) else {
            return;
        };
        if let Some(plain) = &entry.plain {
            answer["ordinary"] = json!({
                "name": files::name(&plain.path),
                "markdown": files::markdown(&plain.path),
                "text": files::plain(&plain.path),
            });
        }
        if let Some(watch) = &entry.watch {
            answer["watch"] = json!(files::name(&watch.path));
        }
        answer["place"] = json!(files::name(&entry.path));
        if let Some(title) = answer["title"].as_str()
            && entry.title != title
        {
            entry.title = title.to_owned();
            // Only the list is stale if this fails.
            let _ = self.library.write();
        }
    }

    fn create(
        &mut self,
        window: u64,
        kind: Option<&str>,
        path: &Path,
        request: &Value,
        bytes: &[u8],
    ) -> Outcome {
        self.free(path)?;
        place(path, |new| {
            let start = Sqlite::create(new).and_then(|db| match bytes {
                [] => Project::create(db, request),
                bytes => Project::from_document(db, request, bytes),
            });
            start.map(drop).map_err(short)
        })?;
        let id = library::fresh(kind);
        let title = request["title"].as_str().unwrap_or_default();
        self.library.add(Entry::new(&id, path, title))?;
        self.state(window, &id)
    }

    /// Open a project file that a person chose. It may be new to the list.
    fn adopt(&mut self, window: u64, path: &Path) -> Outcome {
        let path = path.canonicalize().map_err(|_| "missing")?;
        if let Some(entry) = self.library.at(&path) {
            let id = entry.id.clone();
            return match self.hold(window, &id) {
                // The shell brings that window to the front.
                Err("elsewhere") => {
                    Ok(json!({"error": "elsewhere", "window": self.open[&id].window}))
                }
                Err(error) => Err(error),
                Ok(_) => self.state(window, &id),
            };
        }
        let db = Sqlite::hold(&path).map_err(|error| match error {
            Error::Storage(_) => "damaged",
            error => code(&error),
        })?;
        if !db.sound().map_err(|_| "damaged")? {
            return Err("damaged");
        }
        let mut project = Project::open(db).map_err(short)?;
        let checked = project.run(&json!({"do": "verify"}));
        let state = project.run(&json!({"do": "state"}));
        if let Some(error) = state["error"].as_str() {
            return Err(match error {
                "unsupported" => "unsupported",
                _ => "damaged",
            });
        }
        drop(project);
        let id = library::fresh(None);
        let title = state["title"].as_str().unwrap_or_default();
        self.library.add(Entry::new(&id, &path, title))?;
        let mut state = self.state(window, &id)?;
        state["damaged"] = checked["damaged"].clone();
        Ok(state)
    }

    /// What a project file holds, without adding it to the list.
    fn other(&self, path: &Path) -> Result<Vec<u8>, &'static str> {
        let bundle = json!({"do": "bundle"});
        // A window of this app may have it open. Its connection is the only one that can read it.
        if let Some(open) = self.open.values().find(|o| files::same(&o.path, path)) {
            return open.project.original(&bundle).map_err(short);
        }
        if !path.exists() {
            return Err("missing");
        }
        let db = Sqlite::hold(path).map_err(|error| match error {
            Error::Storage(_) => "damaged",
            error => code(&error),
        })?;
        if !db.sound().map_err(|_| "damaged")? {
            return Err("damaged");
        }
        let project = Project::open(db).map_err(short)?;
        project.original(&bundle).map_err(short)
    }

    fn state(&mut self, window: u64, id: &str) -> Outcome {
        let open = self.hold(window, id)?;
        let mut state = open.project.run(&json!({"do": "state"}));
        state["file"] = json!(id);
        self.describe(id, &mut state);
        Ok(state)
    }

    /// The project of a window. Opening another one closes the last.
    fn hold(&mut self, window: u64, id: &str) -> Result<&mut Open, &'static str> {
        if self.open.get(id).is_some_and(|open| open.window != window) {
            return Err("elsewhere");
        }
        if !self.open.contains_key(id) {
            let entry = self.library.get(id).ok_or("unknown")?;
            if !entry.path.exists() {
                return Err("missing");
            }
            let path = entry.path.clone();
            let project = (Sqlite::hold(&path).and_then(Project::open)).map_err(short)?;
            self.release(window);
            if let Some(folder) = path.parent() {
                files::sweep(folder);
            }
            let seen = Seen::of(&path);
            let open = Open {
                window,
                project,
                path,
                seen,
            };
            self.open.insert(id.to_owned(), open);
        }
        self.open.get_mut(id).ok_or("unknown")
    }

    fn close(&mut self, id: &str) {
        let open = self.open.remove(id);
        // An ordinary file needs its recovery copy only while something is not in the file.
        if let Some(mut open) = open
            && self.library.get(id).is_some_and(|e| e.plain.is_some())
        {
            let state = open.project.run(&json!({"do": "state"}));
            drop(open);
            if state["uncommitted"] == false {
                let _ = self.discard(id);
            }
        }
    }

    /// Remove an entry together with the file that only DocGit knows about.
    fn discard(&mut self, id: &str) -> Result<(), &'static str> {
        self.open.remove(id);
        if let Some(entry) = self.library.get(id)
            && entry.path.starts_with(self.folder.join("Drafts"))
        {
            std::fs::remove_file(&entry.path).map_err(disk)?;
        }
        self.forget(id)
    }

    fn forget(&mut self, id: &str) -> Result<(), &'static str> {
        self.open.remove(id);
        self.forget_chats(id);
        self.library.remove(id)
    }

    fn is_open(&self, path: &Path) -> bool {
        self.open.values().any(|open| files::same(&open.path, path))
    }

    /// Make sure a new project can take this place. The person already agreed to replace a file.
    fn free(&mut self, path: &Path) -> Result<(), &'static str> {
        if self.is_open(path) {
            return Err("exists");
        }
        if let Ok(path) = path.canonicalize()
            && let Some(old) = self.library.at(&path)
        {
            let id = old.id.clone();
            self.forget(&id)?;
        }
        Ok(())
    }

    /// Another computer or program put a different file in the place of an open project. Keep what
    /// this window has in a file of its own beside it, and list both. Nothing is merged.
    fn replaced(&mut self, id: &str) -> Result<Option<String>, &'static str> {
        if self.lost.contains(id) {
            return Err("replaced");
        }
        let Some(open) = self.open.get(id) else {
            return Ok(None);
        };
        if Seen::of(&open.path) == open.seen {
            return Ok(None);
        }
        let (path, window) = (open.path.clone(), open.window);
        let title = self.library.get(id).map(|e| e.title.clone());
        let copy = beside(&path, "DocGit").map_err(|_| "replaced")?;
        open.project
            .store()
            .backend()
            .copy_to(&copy)
            .map_err(|_| "replaced")?;
        let ours = Sqlite::hold(&copy).and_then(|db| {
            // A file changed in place, not replaced, may have mixed the two.
            let sound = db.sound()?;
            let project = Project::open(db)?;
            match sound && project.store().verify()?.is_empty() {
                true => Ok(project),
                false => Err(Error::Storage("mixed".into())),
            }
        });
        let project = match ours {
            Ok(project) => project,
            Err(_) => {
                let _ = std::fs::remove_file(&copy);
                // With the disk away, wait for it: the page keeps the text and tries again.
                if path.exists() {
                    self.lost.insert(id.to_owned());
                    self.forget(id)?;
                    let title = title.unwrap_or_default();
                    let other = Entry::new(&library::fresh(None), &path, &title);
                    self.library.add(other)?;
                }
                return Err("replaced");
            }
        };
        let copy = copy.canonicalize().map_err(disk)?;
        if let Some(entry) = self.library.get_mut(id) {
            entry.path = copy.clone();
        }
        let name = files::name(&copy);
        let open = Open {
            window,
            project,
            seen: Seen::of(&copy),
            path: copy,
        };
        self.open.insert(id.to_owned(), open);
        if path.exists() {
            let other = Entry::new(&library::fresh(None), &path, &title.unwrap_or_default());
            self.library.add(other)?;
        } else {
            self.library.write()?;
        }
        Ok(Some(name))
    }
}

fn ask(kind: &str, name: &str) -> Value {
    json!({"ask": {"kind": kind, "name": name}})
}

fn encoded(bytes: Vec<u8>) -> Value {
    json!({"bytes": files::encode(&bytes)})
}
