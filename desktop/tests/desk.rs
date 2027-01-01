//! The desktop host on real files: locks, sync conflicts, ordinary documents and watched folders.
use base64::{Engine, engine::general_purpose::STANDARD};
use docgit_core::{
    formats::{docx, markdown},
    project::Project,
    store::{Sqlite, Store},
};
use docgit_desktop::Desk;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering::Relaxed},
};

struct Place(PathBuf);
impl Place {
    fn new() -> Self {
        static COUNT: AtomicU64 = AtomicU64::new(0);
        let n = COUNT.fetch_add(1, Relaxed);
        let path = std::env::temp_dir().join(format!("docgit-desk-{}-{n}", std::process::id()));
        fs::create_dir_all(path.join("files")).unwrap();
        Self(path.canonicalize().unwrap())
    }
    fn desk(&self) -> Desk {
        Desk::new(&self.0.join("app")).unwrap()
    }
    fn at(&self, name: &str) -> PathBuf {
        self.0.join("files").join(name)
    }
    fn names(&self) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(self.0.join("files"))
            .unwrap()
            .map(|f| f.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn stamp(rest: Value) -> Value {
    let mut out = json!({"who": "Ana", "time": 1767600000, "offset": 60, "seed": "0123456789abcdef0123456789abcdef"});
    out.as_object_mut()
        .unwrap()
        .extend(rest.as_object().unwrap().clone());
    out
}
/// Send a message, choose `path` in the dialog it asks for, and expect success.
fn send(desk: &mut Desk, window: u64, message: Value, path: Option<&Path>) -> Value {
    let answer = attempt(desk, window, message, path);
    assert_eq!(answer["error"], Value::Null, "{answer}");
    answer
}
fn attempt(desk: &mut Desk, window: u64, message: Value, path: Option<&Path>) -> Value {
    let answer = desk.call(window, &message, None);
    match path {
        Some(path) => {
            assert!(answer["ask"].is_object(), "{answer}");
            desk.call(window, &message, Some(path))
        }
        None => {
            assert!(answer["ask"].is_null(), "{answer}");
            answer
        }
    }
}
fn create(desk: &mut Desk, window: u64, path: &Path) -> Value {
    let request = stamp(json!({"title": "Traité", "text": "One\nTwo", "message": "First"}));
    send(
        desk,
        window,
        json!({"action": "create", "request": request}),
        Some(path),
    )
}
fn run(file: &Value, request: Value) -> Value {
    json!({"action": "run", "file": file, "request": stamp(request)})
}
/// Change the last paragraph, as the page does.
fn edit(desk: &mut Desk, window: u64, state: &Value, text: &str) -> Value {
    let mut doc = state["doc"].clone();
    *doc.as_array_mut()
        .unwrap()
        .last_mut()
        .unwrap()
        .get_mut("runs")
        .unwrap() = json!([[text]]);
    let save = json!({"do": "save", "branch": state["branch"], "doc": doc});
    desk.call(window, &run(&state["file"], save), None)
}
fn text(path: &Path) -> String {
    let mut project = Project::open(Sqlite::open(path).unwrap()).unwrap();
    project.run(&json!({"do": "state"}))["doc"].to_string()
}

#[test]
fn a_project_is_an_ordinary_file_with_one_writer() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("Traité.docgit");
    let state = create(&mut desk, 1, &path);
    assert_eq!(edit(&mut desk, 1, &state, "Deux")["uncommitted"], true);

    // Another window or another program cannot write at the same time.
    let other = desk.call(2, &run(&state["file"], json!({"do": "state"})), None);
    assert_eq!(
        (&other["error"], &other["window"]),
        (&json!("elsewhere"), &json!(1))
    );
    let mut second = Desk::new(&place.0.join("app2")).unwrap();
    let open = json!({"action": "openProject"});
    let refused = attempt(&mut second, 1, open.clone(), Some(&path));
    assert_eq!(refused["error"], "locked");

    // Closing frees it, with everything in one file.
    desk.leave(1);
    assert_eq!(place.names(), ["Traité.docgit"]);
    let there = send(&mut second, 1, open, Some(&path));
    assert_eq!(there["history"], state["history"]);
    assert!(there["doc"].to_string().contains("Deux"));
    assert_eq!(there["damaged"], 0);
}

#[test]
fn the_page_cannot_name_a_path() {
    let place = Place::new();
    let mut desk = place.desk();
    let request = stamp(json!({"title": "../a/b:c", "text": "x", "message": "m"}));
    let message = json!({"action": "create", "path": "/etc/passwd", "request": request});
    let answer = desk.call(1, &message, None);
    assert_eq!(
        answer["ask"],
        json!({"kind": "save", "name": "-a-b-c.docgit"})
    );
    for file in ["/etc/passwd", "../x"] {
        let answer = desk.call(1, &json!({"action": "run", "file": file}), None);
        assert_eq!(answer["error"], "unknown");
    }
}

#[test]
fn a_copy_has_the_same_history_and_never_lands_on_an_open_project() {
    let place = Place::new();
    let mut desk = place.desk();
    let (a, b) = (place.at("a.docgit"), place.at("b.docgit"));
    let state = create(&mut desk, 1, &a);
    let export = json!({"action": "export", "file": state["file"]});
    send(&mut desk, 1, export.clone(), Some(&b));
    let head = |path: &Path| {
        let store = Store::open(Sqlite::open(path).unwrap()).unwrap();
        assert!(store.verify().unwrap().is_empty());
        store.branches().unwrap()
    };
    let copied = head(&b);
    assert_eq!(attempt(&mut desk, 1, export, Some(&a))["error"], "exists");
    // The lock survives making the copy.
    assert!(Sqlite::hold(&a).is_err());
    // So it does while another project of the list is copied, which nobody has open afterwards.
    let c = place.at("c.docgit");
    let other = create(&mut desk, 2, &c);
    desk.leave(2);
    let export = json!({"action": "export", "file": other["file"]});
    send(&mut desk, 1, export, Some(&place.at("d.docgit")));
    assert!(!head(&place.at("d.docgit")).is_empty());
    assert!(Sqlite::hold(&a).is_err());
    assert!(Sqlite::hold(&c).is_ok());
    // The sizes come without opening anything, and a file that is away has none.
    fs::rename(&c, place.at("away.docgit")).unwrap();
    let sizes = send(&mut desk, 1, json!({"action": "storage"}), None)["sizes"].clone();
    let size = |id: &Value| {
        let all = sizes.as_array().unwrap();
        all.iter().find(|s| &s["file"] == id).unwrap()["size"].clone()
    };
    assert_eq!(size(&state["file"]), fs::metadata(&a).unwrap().len());
    assert_eq!(size(&other["file"]), Value::Null);
    desk.leave(1);
    assert_eq!(head(&a), copied);
}

#[test]
#[cfg(unix)]
fn a_file_replaced_by_a_sync_service_keeps_both_versions() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("Plan.docgit");
    let state = create(&mut desk, 1, &path);
    let theirs = place.at("incoming");
    send(
        &mut desk,
        1,
        json!({"action": "export", "file": state["file"]}),
        Some(&theirs),
    );
    edit(&mut desk, 1, &state, "Ours before");
    fs::rename(&theirs, &path).unwrap();
    // The next save goes to a copy beside it, and says so.
    let saved = edit(&mut desk, 1, &state, "Ours after");
    assert_eq!(saved["conflict"], "Plan (DocGit).docgit");
    assert_eq!(saved["error"], Value::Null);
    assert_eq!(
        edit(&mut desk, 1, &state, "Ours last")["conflict"],
        Value::Null
    );
    let list = desk.call(1, &json!({"action": "list"}), None);
    assert_eq!(list["projects"].as_array().unwrap().len(), 2);
    desk.leave(1);
    assert!(text(&place.at("Plan (DocGit).docgit")).contains("Ours last"));
    assert!(text(&path).contains("Two"));
    assert_eq!(place.names(), ["Plan (DocGit).docgit", "Plan.docgit"]);
}

#[test]
#[cfg(unix)]
fn a_commit_and_a_restore_survive_a_replaced_file() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("Plan.docgit");
    let state = create(&mut desk, 1, &path);
    let theirs = place.at("incoming");
    let export = json!({"action": "export", "file": state["file"]});
    send(&mut desk, 1, export, Some(&theirs));
    let was = fs::read(&theirs).unwrap();
    edit(&mut desk, 1, &state, "Ours");
    fs::rename(&theirs, &path).unwrap();
    // The commit and its backup go to the copy beside it.
    let prepare = run(&state["file"], json!({"do": "prepare", "branch": "main"}));
    let ready = desk.call(1, &prepare, None);
    assert_eq!(ready["conflict"], "Plan (DocGit).docgit");
    let commit =
        json!({"do": "commit", "branch": "main", "message": "Next", "seed": "f".repeat(32)});
    let done = send(&mut desk, 1, run(&state["file"], commit), None);
    assert_eq!(done["backupFailed"], Value::Null);
    // A restored copy never lands on either of them.
    let list = send(&mut desk, 1, json!({"action": "backups"}), None);
    let restore = json!({"action": "backupRestore", "key": list["copies"][0]["key"]});
    send(&mut desk, 1, restore, None);
    desk.leave(1);
    assert_eq!(fs::read(&path).unwrap(), was);
    assert!(text(&place.at("Plan (DocGit).docgit")).contains("Ours"));
    assert_eq!(place.names().len(), 3, "{:?}", place.names());
}

#[test]
#[cfg(unix)]
fn a_file_overwritten_in_place_is_never_written_again() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("Plan.docgit");
    let state = create(&mut desk, 1, &path);
    fs::write(&path, b"something else entirely").unwrap();
    let saved = edit(&mut desk, 1, &state, "Ours");
    // SQLite may still hold every page. Then a copy is safe. Otherwise the save is refused.
    if saved["error"].is_null() {
        assert!(saved["conflict"].is_string());
    } else {
        assert_eq!(saved["error"], "replaced");
        assert_eq!(edit(&mut desk, 1, &state, "Again")["error"], "replaced");
    }
    assert_eq!(fs::read(&path).unwrap(), b"something else entirely");
}

#[test]
fn an_absent_disk_loses_nothing() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("Plan.docgit");
    let state = create(&mut desk, 1, &path);
    let away = place.0.join("away");
    if fs::rename(place.0.join("files"), &away).is_err() {
        return; // Windows keeps the folder of an open file.
    }
    assert_eq!(edit(&mut desk, 1, &state, "Ours")["error"], "replaced");
    fs::rename(&away, place.0.join("files")).unwrap();
    assert_eq!(edit(&mut desk, 1, &state, "Ours")["uncommitted"], true);
    desk.leave(1);
    assert!(text(&path).contains("Ours"));
}

#[test]
fn foreign_and_damaged_files_are_refused_unchanged() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("a.docgit");
    create(&mut desk, 1, &path);
    desk.leave(1);
    let whole = fs::read(&path).unwrap();
    let cut = place.at("cut.docgit");
    for (bytes, errors) in [
        (&b"not a project"[..], &["project"][..]),
        (&[][..], &["project"][..]),
        (&whole[..whole.len() / 2], &["damaged", "project"][..]),
    ] {
        fs::write(&cut, bytes).unwrap();
        let answer = attempt(&mut desk, 1, json!({"action": "openProject"}), Some(&cut));
        assert!(
            errors.contains(&answer["error"].as_str().unwrap()),
            "{answer}"
        );
        assert_eq!(fs::read(&cut).unwrap(), bytes);
    }
    let list = desk.call(1, &json!({"action": "list"}), None);
    assert_eq!(list["projects"].as_array().unwrap().len(), 1);
}

#[test]
fn deleting_goes_through_the_trash_and_the_list_is_kept() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("a.docgit");
    let state = create(&mut desk, 1, &path);
    let delete = json!({"action": "delete", "file": state["file"]});
    let asked = desk.call(1, &delete, None);
    assert_eq!(asked["ask"]["kind"], "trash");
    assert!(path.exists());
    // The person or the system said no: it is still there after a restart.
    drop(desk);
    let mut desk = place.desk();
    let list = desk.call(1, &json!({"action": "list"}), None);
    assert_eq!(list["projects"][0]["title"], "Traité");
    fs::remove_file(asked["ask"]["path"].as_str().unwrap()).unwrap();
    let list = desk.call(1, &json!({"action": "list"}), None);
    assert_eq!(list["projects"][0]["error"], "missing");
    assert_eq!(desk.call(1, &delete, None), json!({}));
    let list = desk.call(1, &json!({"action": "list"}), None);
    assert_eq!(list["projects"], json!([]));
}

fn open_file(desk: &mut Desk, path: &Path) -> Value {
    let request = stamp(json!({"message": "Opened"}));
    send(
        desk,
        1,
        json!({"action": "openFile", "request": request}),
        Some(path),
    )
}
fn save(state: &Value, more: Value) -> Value {
    let request = stamp(json!({"branch": "main", "message": "Saved"}));
    let mut out = json!({"action": "saveFile", "file": state["file"], "request": request});
    out.as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    out
}

#[test]
fn an_ordinary_markdown_file_changes_only_on_save() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("terms.md");
    let original = "---\nauthor: x\n---\n# Terms\n\nPay in **30** days.\n";
    fs::write(&path, original).unwrap();
    let state = open_file(&mut desk, &path);
    assert_eq!(
        state["ordinary"],
        json!({"name": "terms.md", "markdown": true, "text": false})
    );
    assert_eq!(
        edit(&mut desk, 1, &state, "Pay in 45 days.")["uncommitted"],
        true
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), original);

    // What gets lost is said before anything is written.
    let warned = desk.call(1, &save(&state, json!({})), None);
    assert_eq!(
        (&warned["error"], &warned["found"]),
        (&json!("lossy"), &json!(["metadata"]))
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    let saved = send(&mut desk, 1, save(&state, json!({"accept": true})), None);
    assert_eq!(saved["uncommitted"], false);
    let after = fs::read_to_string(&path).unwrap();
    assert_eq!(after, "# Terms\n\nPay in 45 days.\n");
    let kept = place.at("terms (original).md");
    assert_eq!(fs::read_to_string(&kept).unwrap(), original);

    // Another program saves in between. Nothing is overwritten without an answer.
    edit(&mut desk, 1, &saved, "Pay in 60 days.");
    fs::write(&path, "Theirs\n").unwrap();
    assert_eq!(
        desk.call(1, &save(&state, json!({})), None)["error"],
        "external"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "Theirs\n");
    send(&mut desk, 1, save(&state, json!({"replace": true})), None);
    assert!(fs::read_to_string(&path).unwrap().contains("60"));
    let theirs = place.at("terms (original) (2).md");
    assert_eq!(fs::read_to_string(theirs).unwrap(), "Theirs\n");

    // A clean document leaves nothing behind in the app.
    desk.leave(1);
    let list = desk.call(1, &json!({"action": "list"}), None);
    assert_eq!(list["projects"], json!([]));
    assert_eq!(fs::read_dir(place.0.join("app/Drafts")).unwrap().count(), 0);
}

#[test]
fn unsaved_text_of_an_ordinary_file_survives_a_crash_and_a_reload() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("note.md");
    fs::write(&path, "One\n").unwrap();
    let state = open_file(&mut desk, &path);
    edit(&mut desk, 1, &state, "Mine");
    std::mem::forget(std::mem::replace(
        &mut desk,
        Desk::new(&place.0.join("none")).unwrap(),
    ));
    // The lock of a process that really crashed is gone. Here, copy the folder in its place.
    let copied = place.0.join("again");
    copy(&place.0.join("app"), &copied);
    let list = fs::read_to_string(copied.join("projects.json")).unwrap();
    let moved = |p: &Path| serde_json::to_string(&p.to_string_lossy()).unwrap();
    let (from, to) = (moved(&place.0.join("app")), moved(&copied));
    let list = list.replace(from.trim_matches('"'), to.trim_matches('"'));
    fs::write(copied.join("projects.json"), list).unwrap();
    let mut desk = Desk::new(&copied).unwrap();
    fs::write(&path, "Theirs\n").unwrap();
    let state = open_file(&mut desk, &path);
    assert!(state["doc"].to_string().contains("Mine"));

    let request = stamp(json!({"message": "Opened"}));
    let reload = json!({"action": "reloadFile", "file": state["file"], "request": request});
    let fresh = send(&mut desk, 1, reload, None);
    assert!(fresh["doc"].to_string().contains("Theirs"));
    let list = desk.call(1, &json!({"action": "list"}), None);
    assert_eq!(list["projects"][0]["recovered"], true);
    let mine = json!({"do": "state"});
    let mine = send(&mut desk, 1, run(&list["projects"][0]["file"], mine), None);
    assert!(mine["doc"].to_string().contains("Mine"));
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for item in fs::read_dir(from).unwrap() {
        let item = item.unwrap();
        let to = to.join(item.file_name());
        match item.path().is_dir() {
            true => copy(&item.path(), &to),
            false => drop(fs::copy(item.path(), to).unwrap()),
        }
    }
}

#[test]
fn a_word_file_can_be_saved_elsewhere_or_become_a_project() {
    let place = Place::new();
    let mut desk = place.desk();
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/documents/");
    let path = place.at("ferry.docx");
    fs::copy(format!("{root}en-ferry-returned.docx"), &path).unwrap();
    let before = fs::read(&path).unwrap();
    let state = open_file(&mut desk, &path);
    edit(&mut desk, 1, &state, "Last words");
    let warned = desk.call(1, &save(&state, json!({"as": true})), None);
    assert_eq!(warned["error"], "lossy");
    let copy = place.at("copy.docx");
    let as_other = save(&state, json!({"as": true, "accept": true}));
    let saved = send(&mut desk, 1, as_other, Some(&copy));
    assert_eq!(saved["ordinary"]["name"], "copy.docx");
    assert_eq!(fs::read(&path).unwrap(), before);
    let read = docx::read(&fs::read(&copy).unwrap()).unwrap();
    assert_eq!(read.lines.last().unwrap(), "Last words");

    let target = place.at("ferry.docgit");
    let keep = json!({"action": "keepHistory", "file": state["file"]});
    let project = send(&mut desk, 1, keep, Some(&target));
    assert_eq!(project["ordinary"], Value::Null);
    assert_eq!(project["history"].as_array().unwrap().len(), 2);
    assert_eq!(
        desk.call(1, &save(&state, json!({})), None)["error"],
        "unknown"
    );
}

#[test]
fn markdown_refuses_to_drop_an_underline() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("a.md");
    fs::write(&path, "One\n").unwrap();
    let state = open_file(&mut desk, &path);
    let mut doc = state["doc"].clone();
    doc[0]["runs"] = json!([["One", "underline"]]);
    let request = json!({"do": "save", "branch": "main", "doc": doc});
    send(&mut desk, 1, run(&state["file"], request), None);
    let refused = desk.call(1, &save(&state, json!({"accept": true})), None);
    assert_eq!(refused["error"], "markdownSave");
    assert_eq!(
        markdown::read(&fs::read(&path).unwrap()).unwrap().lines,
        ["One"]
    );
}

#[test]
fn a_watched_folder_offers_new_documents_once() {
    let place = Place::new();
    let mut desk = place.desk();
    let state = create(&mut desk, 7, &place.0.join("p.docgit"));
    fs::write(place.at("old.md"), "old").unwrap();
    let watch = json!({"action": "watch", "file": state["file"]});
    let answer = send(&mut desk, 7, watch, Some(&place.0.join("files")));
    assert_eq!(answer["watch"], "files");
    fs::write(place.at("Council.md"), "new").unwrap();
    for name in ["~$Council.docx", ".hidden.md", "notes.txt"] {
        fs::write(place.at(name), "x").unwrap();
    }
    // The file may still be growing at the first look.
    assert!(desk.arrivals().is_empty());
    let new = json!({"window": 7, "file": state["file"], "name": "Council.md"});
    assert_eq!(desk.arrivals(), [new]);
    assert!(desk.arrivals().is_empty());
    let fetch = |name: &str| json!({"action": "arrival", "file": state["file"], "name": name});
    let got = desk.call(7, &fetch("Council.md"), None);
    assert_eq!(
        STANDARD.decode(got["bytes"].as_str().unwrap()).unwrap(),
        b"new"
    );
    for name in ["../p.docgit", "notes.txt", ""] {
        assert_eq!(desk.call(7, &fetch(name), None)["error"], "missing");
    }
    // Our own exports are not arrivals.
    let own = json!({"action": "saveAs", "name": "out.docx", "bytes": STANDARD.encode("x")});
    send(&mut desk, 7, own, Some(&place.at("out.docx")));
    assert!(desk.arrivals().is_empty());
    assert!(desk.arrivals().is_empty());
}

#[test]
fn a_closed_project_leaves_only_its_file() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("p.docgit");
    let state = create(&mut desk, 1, &path);
    desk.leave(1);
    assert_eq!(place.names(), ["p.docgit"]);
    // Opened again and changed, then closed with the app.
    let mut doc = state["doc"].clone();
    doc[0]["runs"] = json!([["Changed"]]);
    let request = json!({"do": "save", "branch": "main", "doc": doc});
    send(&mut desk, 1, run(&state["file"], request), None);
    drop(desk);
    assert_eq!(place.names(), ["p.docgit"]);
}

/// Windows does not let another file take the place of an open one.
#[cfg(unix)]
#[test]
fn the_journal_of_another_version_is_left_alone() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("p.docgit");
    create(&mut desk, 1, &path);
    let other = place.at("other");
    fs::copy(&path, &other).unwrap();
    fs::rename(&other, &path).unwrap();
    let journal = place.at("p.docgit-journal");
    fs::write(&journal, "theirs").unwrap();
    drop(desk);
    assert_eq!(fs::read(&journal).unwrap(), b"theirs");
}

#[test]
#[cfg(unix)]
fn both_versions_of_a_sync_conflict_join() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("Plan.docgit");
    let state = create(&mut desk, 1, &path);
    let join = |file: &Value| json!({"action": "join", "file": file, "request": stamp(json!({"suffix": "copy"}))});

    // Another computer wrote its own version, and the sync service put it in our place.
    let theirs = place.at("incoming.docgit");
    let export = json!({"action": "export", "file": state["file"]});
    send(&mut desk, 1, export, Some(&theirs));
    let mut second = Desk::new(&place.0.join("app2")).unwrap();
    let open = json!({"action": "openProject"});
    let there = send(&mut second, 1, open.clone(), Some(&theirs));
    edit(&mut second, 1, &there, "Theirs");
    // While the other program has the file, it cannot be read whole.
    let locked = attempt(&mut desk, 1, join(&state["file"]), Some(&theirs));
    assert_eq!(locked["error"], "locked");
    second.leave(1);
    edit(&mut desk, 1, &state, "Ours");
    fs::rename(&theirs, &path).unwrap();
    let saved = edit(&mut desk, 1, &state, "Ours, last");
    assert_eq!(saved["conflict"], "Plan (DocGit).docgit");

    // The two come together in the file of this window. The other one is only read.
    let bytes = fs::read(&path).unwrap();
    let plan = send(&mut desk, 1, join(&state["file"]), Some(&path));
    assert_eq!(plan["branches"][0]["name"], "main-copy", "{plan}");
    assert_eq!(plan["branches"][0]["uncommitted"], true);
    let confirm = run(&state["file"], json!({"do": "join", "confirm": true}));
    let joined = send(&mut desk, 1, confirm, None);
    assert_eq!(joined["branches"], json!(["main", "main-copy"]));
    assert!(joined["doc"].to_string().contains("Ours, last"));
    let look = run(
        &state["file"],
        json!({"do": "state", "branch": "main-copy"}),
    );
    let other = send(&mut desk, 1, look, None);
    assert!(other["doc"].to_string().contains("Theirs"));
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let list = desk.call(1, &json!({"action": "list"}), None);
    assert_eq!(list["projects"].as_array().unwrap().len(), 2);

    // Open in another window of this app, the copy can still be read.
    let there = send(&mut desk, 2, open, Some(&path));
    edit(&mut desk, 2, &there, "Theirs, later");
    let plan = send(&mut desk, 1, join(&state["file"]), Some(&path));
    assert_eq!(plan["branches"][0]["name"], "main-copy-2", "{plan}");
    desk.leave(1);
    desk.leave(2);
    assert_eq!(place.names(), ["Plan (DocGit).docgit", "Plan.docgit"]);
}

#[test]
fn only_a_whole_copy_of_the_same_project_joins() {
    let place = Place::new();
    let mut desk = place.desk();
    let state = create(&mut desk, 1, &place.at("Plan.docgit"));
    let join = json!({"action": "join", "file": state["file"], "request": stamp(json!({"suffix": "copy"}))});
    let copy = place.at("copy.docgit");
    let export = json!({"action": "export", "file": state["file"]});
    send(&mut desk, 1, export, Some(&copy));
    let whole = fs::read(&copy).unwrap();
    // The project itself has nothing to add.
    let own = place.at("Plan.docgit");
    let plan = send(&mut desk, 1, join.clone(), Some(&own));
    assert_eq!(plan["known"], json!(["main"]));
    for (bytes, errors) in [
        (&b"not a project"[..], &["project"][..]),
        (&whole[..whole.len() / 2], &["damaged", "project"][..]),
    ] {
        fs::write(&copy, bytes).unwrap();
        let answer = attempt(&mut desk, 1, join.clone(), Some(&copy));
        assert!(
            errors.contains(&answer["error"].as_str().unwrap()),
            "{answer}"
        );
        assert_eq!(fs::read(&copy).unwrap(), bytes);
    }
    let gone = attempt(&mut desk, 1, join, Some(&place.at("absent.docgit")));
    assert_eq!(gone["error"], "missing");
    assert!(!place.at("absent.docgit").exists());
}

#[test]
fn an_ordinary_text_file_keeps_its_line_ends() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("terms.txt");
    fs::write(&path, "Terms\r\n\r\nPay in 30 days.\r\n").unwrap();
    let state = open_file(&mut desk, &path);
    assert_eq!(state["ordinary"]["text"], true);
    let doc = state["doc"].as_array().unwrap();
    assert_eq!(doc.len(), 3, "{doc:?}");
    let saved = send(&mut desk, 1, save(&state, json!({"accept": true})), None);
    assert_eq!(saved["uncommitted"], false);
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "Terms\r\n\r\nPay in 30 days.\r\n"
    );
}

/// One request to the server of the tools, and the code of its answer.
fn knock(url: &str, token: &str) -> String {
    use std::io::{Read, Write};
    let port = url.split([':', '/']).nth(4).unwrap();
    let Ok(mut line) = std::net::TcpStream::connect(format!("127.0.0.1:{port}")) else {
        return "closed".into();
    };
    let body = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
    let request = format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    if line.write_all(request.as_bytes()).is_err() {
        return "closed".into();
    }
    line.set_read_timeout(Some(std::time::Duration::from_secs(5)))
        .unwrap();
    let mut answer = [0; 12];
    if line.read_exact(&mut answer).is_err() {
        return "closed".into();
    }
    String::from_utf8_lossy(&answer[9..]).into_owned()
}

#[test]
fn an_agent_from_outside_keeps_its_address_until_there_is_a_new_key() {
    let place = Place::new();
    let mut desk = place.desk();
    let ask = |more: Value| {
        let mut out = json!({"id": 1, "action": "agentLink", "tools": [], "instructions": ""});
        let more = more.as_object().unwrap().clone();
        out.as_object_mut().unwrap().extend(more);
        out
    };
    let first = send(&mut desk, 1, ask(json!({})), None);
    let part = |answer: &Value, key: &str| answer[key].as_str().unwrap().to_owned();
    let (url, token) = (part(&first, "url"), part(&first, "token"));
    assert_eq!(first["new"], true);
    assert_eq!(knock(&url, &token), "200");
    assert_ne!(knock(&url, "another"), "200");
    // The key of the person is not for others on the same computer.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(place.0.join("app/link")).unwrap();
        assert_eq!(mode.permissions().mode() & 0o777, 0o700);
    }
    // The next start has the same address, so the agent is added only once.
    desk.leave(1);
    assert_ne!(knock(&url, &token), "200");
    drop(desk);
    let mut desk = place.desk();
    let again = send(&mut desk, 1, ask(json!({})), None);
    assert_eq!(
        (&again["url"], &again["token"], &again["new"]),
        (&first["url"], &first["token"], &json!(false))
    );
    // Another window takes over. The first one no longer answers for the agent.
    let other = send(&mut desk, 2, ask(json!({})), None);
    assert_eq!(other["url"], first["url"]);
    let old = json!({"id": 1, "action": "agentNext", "chat": again["chat"]});
    assert_eq!(attempt(&mut desk, 1, old, None)["error"], "closed");
    // A new key shuts out the old one.
    let fresh = send(&mut desk, 2, ask(json!({"fresh": true})), None);
    assert_eq!(fresh["new"], true);
    assert_ne!(fresh["token"], first["token"]);
    assert_ne!(knock(&part(&fresh, "url"), &token), "200");
    assert_eq!(knock(&part(&fresh, "url"), &part(&fresh, "token")), "200");
    // When another program has the port, both change, because it may have seen the key.
    desk.leave(2);
    let port = part(&fresh, "url")
        .split([':', '/'])
        .nth(4)
        .unwrap()
        .to_owned();
    // The system may need a moment to free it.
    let taken = (0..100).find_map(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::net::TcpListener::bind(format!("127.0.0.1:{port}")).ok()
    });
    assert!(taken.is_some());
    let moved = send(&mut desk, 2, ask(json!({})), None);
    assert_eq!(moved["new"], true);
    assert_ne!(moved["url"], fresh["url"]);
    assert_ne!(moved["token"], fresh["token"]);
    drop(taken);
}

#[test]
fn another_kind_of_document_starts_a_project_and_keeps_its_original() {
    let place = Place::new();
    let mut desk = place.desk();
    let file = |name: &str| {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/kinds/");
        fs::read(folder.to_owned() + name).unwrap()
    };
    let bytes = file("orchard.doc");
    let request = stamp(json!({"file": "Orchard.DOC", "title": "Orchard", "message": "First"}));
    let new =
        json!({"id": 1, "action": "create", "request": request, "bytes": STANDARD.encode(&bytes)});
    let path = place.at("Orchard.docgit");
    let state = send(&mut desk, 1, new, Some(&path));
    assert!(state["doc"].to_string().contains("deux paniers"));
    let commit = state["history"][0]["id"].clone();
    let original = send(
        &mut desk,
        1,
        run(&state["file"], json!({"do": "original", "commit": commit})),
        None,
    );
    assert_eq!(
        STANDARD
            .decode(original["bytes"].as_str().unwrap())
            .unwrap(),
        bytes
    );
    // The next version comes back in the same way, with its warning.
    let mut back = run(
        &state["file"],
        json!({"do": "receive", "branch": "main", "file": "tracked.doc"}),
    );
    back["bytes"] = json!(STANDARD.encode(file("tracked.doc")));
    let found = send(&mut desk, 1, back.clone(), None);
    assert_eq!(found["found"], json!(["converted", "revisions"]));
    // A damaged one changes nothing.
    back["bytes"] = json!(STANDARD.encode(b"nothing"));
    assert_eq!(attempt(&mut desk, 1, back, None)["error"], "broken");
    // Beside the text, each kind becomes Markdown.
    for (count, name) in ["orchard.pdf", "orchard.csv", "orchard.pptx", "tracked.rtf"]
        .into_iter()
        .enumerate()
    {
        let mut add = run(&state["file"], json!({"do": "attach", "file": name}));
        add["bytes"] = json!(STANDARD.encode(file(name)));
        let answer = send(&mut desk, 1, add, None);
        assert_eq!(answer["context"], count + 1, "{answer}");
        let about = &answer["attached"];
        assert!(about["found"].to_string().contains("converted"), "{about}");
        assert!(about["characters"].as_u64().unwrap() > 20, "{about}");
    }
    let mut add = run(&state["file"], json!({"do": "attach", "file": "a.pdf"}));
    add["bytes"] = json!(STANDARD.encode(b"nothing"));
    assert_eq!(attempt(&mut desk, 1, add, None)["error"], "broken");
}

#[test]
fn the_key_of_a_service_stays_with_its_address() {
    let place = Place::new();
    let mut desk = place.desk();
    let ask = |more: Value| {
        let mut out = json!({"id": 1});
        let more = more.as_object().unwrap().clone();
        out.as_object_mut().unwrap().extend(more);
        out
    };
    let state = |desk: &mut Desk| {
        let now = send(desk, 1, ask(json!({"action": "serviceState"})), None);
        (now["url"].clone(), now["key"].clone())
    };
    assert_eq!(state(&mut desk), (json!(null), json!(false)));
    // A small service that says which key it saw.
    let service = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", service.local_addr().unwrap());
    std::thread::spawn(move || {
        use std::io::{BufRead, BufReader, Write};
        for line in service.incoming() {
            let mut line = line.unwrap();
            let head = BufReader::new(line.try_clone().unwrap()).lines();
            let head: Vec<_> = head
                .map(|l| l.unwrap())
                .take_while(|l| !l.is_empty())
                .collect();
            let key = head.iter().find(|l| l.starts_with("Authorization"));
            let key = key.map_or("none", |l| l);
            let answer = format!(
                "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{} {key}\n",
                head[0]
            );
            line.write_all(answer.as_bytes()).unwrap();
        }
    });
    let set = |url: &str, key: Value| ask(json!({"action": "serviceSet", "url": url, "key": key}));
    let heard = |desk: &mut Desk| {
        let new = ask(json!({"action": "serviceAsk", "path": "models"}));
        let id = send(desk, 1, new, None)["request"].clone();
        let next = ask(json!({"action": "serviceNext", "request": id}));
        // Another window cannot listen.
        assert_eq!(attempt(desk, 2, next.clone(), None)["error"], "closed");
        let mut all = vec![];
        while all.last().is_none_or(|event: &Value| event["done"] != true) {
            let more = send(desk, 1, next.clone(), None);
            all.extend(more["events"].as_array().unwrap().clone());
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(all[0]["status"], 200, "{all:?}");
        all[1]["line"].as_str().unwrap().to_owned()
    };
    send(&mut desk, 1, set(&url, json!("sk-one")), None);
    assert_eq!(state(&mut desk), (json!(url), json!(true)));
    assert_eq!(
        heard(&mut desk),
        "GET /v1/models HTTP/1.1 Authorization: Bearer sk-one"
    );
    // It is still there on the next day, and the page never gets it back.
    drop(desk);
    let mut desk = place.desk();
    send(&mut desk, 1, set(&url, json!(null)), None);
    assert!(heard(&mut desk).ends_with("Bearer sk-one"));
    // Another address does not get it, and neither does a wrong one change anything.
    for wrong in ["http://example.com/v1", "https://a@b\nurl"] {
        assert_eq!(
            attempt(&mut desk, 1, set(wrong, json!("x")), None)["error"],
            "address"
        );
    }
    assert_eq!(
        attempt(&mut desk, 1, set(&url, json!("a\"\nurl")), None)["error"],
        "key"
    );
    assert!(heard(&mut desk).ends_with("Bearer sk-one"));
    send(
        &mut desk,
        1,
        set(&(url.clone() + "/other"), json!(null)),
        None,
    );
    assert_eq!(state(&mut desk).1, false);
    assert!(heard(&mut desk).ends_with("none"));
    send(&mut desk, 1, set(&url, json!("sk-two")), None);
    let forget = send(&mut desk, 1, ask(json!({"action": "serviceForget"})), None);
    assert_eq!(forget["key"], false);
    assert_eq!(
        fs::read_dir(place.0.join("app/service")).unwrap().count(),
        0
    );
    let gone = ask(json!({"action": "serviceAsk", "path": "models"}));
    assert_eq!(attempt(&mut desk, 1, gone, None)["error"], "missing");
}

#[test]
fn backups_survive_damage_and_restore_beside_the_original() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("First.docgit");
    let state = create(&mut desk, 1, &path);
    let list = json!({"action":"backups"});
    let file = &state["file"];
    edit(&mut desk, 1, &state, "Two changed");
    assert_eq!(
        send(&mut desk, 1, list.clone(), None)["copies"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    send(
        &mut desk,
        1,
        run(file, json!({"do":"prepare","branch":"main"})),
        None,
    );
    send(
        &mut desk,
        1,
        run(
            file,
            json!({"do":"commit","branch":"main","message":"Next","seed":"f".repeat(32)}),
        ),
        None,
    );
    drop(desk);
    let mut desk = place.desk();
    let result = send(&mut desk, 1, list.clone(), None);
    let copies = result["copies"].as_array().unwrap();
    assert_eq!(copies.len(), 2);
    assert_eq!(copies[0]["branches"], json!(["main"]));
    let restore = |key: &Value| json!({"action":"backupRestore","key":key});
    let key = &copies[0]["key"];
    let broken = Path::new(result["folder"].as_str().unwrap())
        .join(format!("{}.docgit", key.as_str().unwrap()));
    fs::write(broken, b"broken").unwrap();
    assert_eq!(
        attempt(&mut desk, 1, restore(key), None)["error"],
        "damaged"
    );
    assert_eq!(place.names(), ["First.docgit"]);
    let old = &copies[1]["key"];
    send(&mut desk, 1, restore(old), None);
    assert!(text(&path).contains("Two changed"));
    assert!(!text(&place.at("First (Restored).docgit")).contains("Two changed"));
    send(
        &mut desk,
        1,
        json!({"action":"backupEnable","enabled":false}),
        None,
    );
    create(&mut desk, 1, &place.at("Other.docgit"));
    send(
        &mut desk,
        1,
        json!({"action":"backupDelete","key":key}),
        None,
    );
    assert_eq!(
        send(&mut desk, 1, list, None)["copies"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn what_a_stopped_app_left_is_removed_after_a_day() {
    let place = Place::new();
    let mut desk = place.desk();
    let path = place.at("Plan.docgit");
    let state = create(&mut desk, 1, &path);
    drop(desk);
    let key = "0123456789abcdef".repeat(2);
    let mut others = vec![
        format!(".docgit-{}", "f".repeat(32)),
        ".docgit-mine".into(),
        format!("docgit-{key}"),
        format!(".docgit-{key}.docx"),
    ];
    let mut gone = Vec::new();
    for folder in ["files", "app", "app/Backups"].map(|f| place.0.join(f)) {
        for name in [format!(".docgit-{key}"), format!(".docgit-{key}-journal")] {
            gone.push(folder.join(name));
        }
        for name in &others {
            fs::write(folder.join(name), b"kept").unwrap();
        }
    }
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 86400);
    let age = |path: &Path| {
        let file = fs::File::options().write(true).open(path).unwrap();
        file.set_modified(old).unwrap();
    };
    for path in &gone {
        fs::write(path, b"half").unwrap();
        age(path);
    }
    // The first of the others has such a name, but it is new. The rest are old.
    for name in &others[1..] {
        age(&place.at(name));
    }
    let mut desk = place.desk();
    send(
        &mut desk,
        1,
        run(&state["file"], json!({"do": "state"})),
        None,
    );
    assert!(gone.iter().all(|path| !path.exists()), "{gone:?}");
    others.push("Plan.docgit".into());
    others.sort();
    assert_eq!(place.names(), others);
}

fn backups(desk: &mut Desk, file: &Value) -> Vec<Value> {
    let list = send(desk, 1, json!({"action": "backups", "file": file}), None);
    list["copies"].as_array().unwrap().clone()
}

#[test]
fn a_project_knows_the_backups_of_its_other_files() {
    let place = Place::new();
    let mut desk = place.desk();
    let state = create(&mut desk, 1, &place.at("First.docgit"));
    let other = stamp(json!({"title": "Other", "text": "Three", "message": "First"}));
    let other = json!({"action": "create", "request": other});
    send(&mut desk, 1, other, Some(&place.at("Other.docgit")));
    let all = backups(&mut desk, &state["file"]);
    let own = |c: &&Value| c["same"] == json!(true);
    assert_eq!((all.len(), all.iter().filter(own).count()), (2, 1));
    // The project that comes from a copy has the same words, so the copy counts for it as well.
    let key = &all.iter().find(own).unwrap()["key"];
    let restore = json!({"action": "backupRestore", "key": key});
    let file = send(&mut desk, 1, restore, None)["file"].clone();
    assert_ne!(file, state["file"]);
    send(&mut desk, 1, run(&file, json!({"do": "state"})), None);
    let all = backups(&mut desk, &file);
    let mine: Vec<_> = all.iter().filter(own).collect();
    assert_eq!(mine.len(), 1);
    assert_eq!(&mine[0]["key"], key);
}

#[test]
fn a_backup_whose_file_is_gone_leaves_the_list_but_not_while_its_drive_is_away() {
    let place = Place::new();
    let mut desk = place.desk();
    let state = create(&mut desk, 1, &place.at("First.docgit"));
    let folder = place.0.join("app/Backups");
    let away = place.0.join("away");
    let key = backups(&mut desk, &state["file"])[0]["key"].clone();
    let delete = json!({"action": "backupDelete", "key": key});
    fs::rename(&folder, &away).unwrap();
    assert_eq!(backups(&mut desk, &state["file"])[0]["gone"], false);
    assert!(attempt(&mut desk, 1, delete.clone(), None)["error"].is_string());
    fs::rename(&away, &folder).unwrap();
    fs::remove_file(folder.join(format!("{}.docgit", key.as_str().unwrap()))).unwrap();
    assert_eq!(backups(&mut desk, &state["file"])[0]["gone"], true);
    send(&mut desk, 1, delete, None);
    assert!(backups(&mut desk, &state["file"]).is_empty());
}
