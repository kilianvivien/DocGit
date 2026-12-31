//! A save, a commit with its backup, a restore and an ordinary file, stopped at each write, on a
//! full disk and on a drive that goes away. Run them with
//! `cargo test -p docgit-desktop --test interrupted -- --ignored`.
#![cfg(target_os = "linux")]
#[path = "../../tests/strace/mod.rs"]
mod strace;
use docgit_core::{project::Project, store::Sqlite};
use docgit_desktop::Desk;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};
use strace::{End, Fault};

struct Root(PathBuf);
impl Root {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("docgit-{name}-{}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path.canonicalize().unwrap())
    }
}
impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const PLAN: &str = "Plan.docgit";
fn desk(root: &Path) -> Desk {
    Desk::new(&root.join("app")).unwrap()
}
fn stamp(mut request: Value, seed: char) -> Value {
    request["who"] = json!("Ana");
    request["time"] = json!(1767600000);
    request["offset"] = json!(60);
    request["seed"] = json!(seed.to_string().repeat(32));
    request
}
fn send(desk: &mut Desk, message: Value, path: Option<&Path>) -> Value {
    let answer = desk.call(1, &message, path);
    assert_eq!(answer["error"], Value::Null, "{answer}");
    answer
}
fn run(desk: &mut Desk, file: &Value, request: Value, seed: char) -> Value {
    let request = stamp(request, seed);
    desk.call(
        1,
        &json!({"action": "run", "file": file, "request": request}),
        None,
    )
}
fn save(desk: &mut Desk, state: &Value, text: &str) -> Value {
    let mut doc = state["doc"].clone();
    doc.as_array_mut().unwrap().last_mut().unwrap()["runs"] = json!([[text]]);
    let request = json!({"do": "save", "branch": "main", "doc": doc});
    run(desk, &state["file"], request, '2')
}
fn commit(desk: &mut Desk, state: &Value) -> Value {
    let ready = run(
        desk,
        &state["file"],
        json!({"do": "prepare", "branch": "main"}),
        '3',
    );
    if !ready["error"].is_null() {
        return ready;
    }
    let request = json!({"do": "commit", "branch": "main", "message": "Next"});
    run(desk, &state["file"], request, '4')
}
fn open(desk: &mut Desk, root: &Path) -> Value {
    send(
        desk,
        json!({"action": "openProject"}),
        Some(&root.join("files").join(PLAN)),
    )
}
/// A project with one commit, one backup and a saved text.
fn set(root: &Path) {
    fs::create_dir_all(root.join("files")).unwrap();
    let mut desk = desk(root);
    let request = stamp(
        json!({"title": "Plan", "text": "One\nTwo", "message": "First"}),
        '1',
    );
    let path = root.join("files").join(PLAN);
    let state = send(
        &mut desk,
        json!({"action": "create", "request": request}),
        Some(&path),
    );
    assert_eq!(save(&mut desk, &state, "Saved")["error"], Value::Null);
}

/// The project is whole: the text on the page, and the messages of its commits.
fn whole(path: &Path) -> (String, Vec<String>) {
    let mut project = Project::open(Sqlite::open(path).unwrap()).unwrap();
    assert!(project.store().backend().sound().unwrap(), "{path:?}");
    assert!(project.store().verify().unwrap().is_empty(), "{path:?}");
    let state = project.run(&json!({"do": "state", "branch": "main"}));
    assert_eq!(state["error"], Value::Null, "{state}");
    let last = state["doc"].as_array().unwrap().last().unwrap().clone();
    let commits = state["history"].as_array().unwrap();
    let commits = (commits.iter()).map(|c| c["message"].as_str().unwrap().to_owned());
    (
        last["runs"][0][0].as_str().unwrap().to_owned(),
        commits.collect(),
    )
}
fn names(folder: &Path) -> Vec<String> {
    let files = fs::read_dir(folder).unwrap();
    let mut names: Vec<_> = (files.map(|f| f.unwrap().file_name().into_string().unwrap()))
        .filter(|name| !name.ends_with("-journal"))
        .collect();
    names.sort();
    names
}
/// What the person sees. A stopped program can leave a hidden file that no list shows.
fn visible(folder: &Path, fault: Fault) -> Vec<String> {
    let mut names = names(folder);
    if fault != Fault::Full {
        names.retain(|name| !name.starts_with(".docgit-"));
    }
    names
}
/// Each backup in the list opens, and there is at least the first one.
fn backups(desk: &mut Desk, root: &Path) -> usize {
    let list = send(desk, json!({"action": "backups"}), None);
    let copies = list["copies"].as_array().unwrap();
    assert!(!copies.is_empty());
    for copy in copies {
        assert_eq!(copy["available"], true);
        let name = format!("{}.docgit", copy["key"].as_str().unwrap());
        whole(&root.join("app/Backups").join(name));
    }
    copies.len()
}

#[test]
#[ignore = "needs strace"]
fn a_save() {
    if let Some(root) = strace::child() {
        let mut desk = desk(&root);
        let state = open(&mut desk, &root);
        strace::ready();
        strace::end(save(&mut desk, &state, "Newer")["error"].is_null());
    }
    let root = Root::new("save");
    strace::each("a_save", &root.0, set, |root, fault, end| {
        let files = root.join("files");
        let (text, commits) = whole(&files.join(PLAN));
        // What the person was told is what is there.
        assert!(
            text == "Newer" || end != End::Done && text == "Saved",
            "{text}"
        );
        assert_eq!(commits, ["First"]);
        assert_eq!(visible(&files, fault), [PLAN]);
        let mut desk = desk(root);
        backups(&mut desk, root);
        let state = open(&mut desk, root);
        assert_eq!(save(&mut desk, &state, "Again")["error"], Value::Null);
        desk.leave(1);
        assert_eq!(whole(&files.join(PLAN)).0, "Again");
    });
}

#[test]
#[ignore = "needs strace"]
fn a_commit_and_its_backup() {
    if let Some(root) = strace::child() {
        let mut desk = desk(&root);
        let state = open(&mut desk, &root);
        strace::ready();
        let answer = commit(&mut desk, &state);
        // A commit without its backup is a commit, and says so. Here it counts as refused.
        strace::end(answer["error"].is_null() && answer["backupFailed"].is_null());
    }
    let root = Root::new("commit");
    strace::each(
        "a_commit_and_its_backup",
        &root.0,
        set,
        |root, fault, end| {
            let files = root.join("files");
            let (text, commits) = whole(&files.join(PLAN));
            assert_eq!(text, "Saved");
            let made = commits.len() == 2;
            assert!(commits.contains(&"First".into()) && (made || end != End::Done));
            assert_eq!(visible(&files, fault), [PLAN]);
            let mut desk = desk(root);
            let before = backups(&mut desk, root);
            assert!(end != End::Done || before == 2);
            let state = open(&mut desk, root);
            if made {
                assert_eq!(save(&mut desk, &state, "More")["error"], Value::Null);
            }
            let answer = commit(&mut desk, &state);
            assert_eq!(
                (&answer["error"], &answer["backupFailed"]),
                (&Value::Null, &Value::Null)
            );
            assert_eq!(backups(&mut desk, root), before + 1);
        },
    );
}

#[test]
#[ignore = "needs strace"]
fn a_restored_backup() {
    let restore = |desk: &mut Desk| {
        let list = desk.call(1, &json!({"action": "backups"}), None);
        json!({"action": "backupRestore", "key": list["copies"][0]["key"]})
    };
    if let Some(root) = strace::child() {
        let mut desk = desk(&root);
        let message = restore(&mut desk);
        strace::ready();
        strace::end(desk.call(1, &message, None)["error"].is_null());
    }
    let root = Root::new("restore");
    strace::each("a_restored_backup", &root.0, set, |root, fault, end| {
        let files = root.join("files");
        // The project that was there is not touched.
        assert_eq!(whole(&files.join(PLAN)).0, "Saved");
        let seen = visible(&files, fault);
        let new = "Plan (Restored).docgit";
        if seen.len() == 1 {
            assert!(end != End::Done && seen == [PLAN]);
        } else {
            assert_eq!(seen, [new, PLAN]);
            assert_eq!(whole(&files.join(new)).0, "Two");
        }
        let mut desk = desk(root);
        assert_eq!(backups(&mut desk, root), 1);
        let message = restore(&mut desk);
        send(&mut desk, message, None);
        assert_eq!(visible(&files, fault).len(), seen.len() + 1);
    });
}

#[test]
#[ignore = "needs strace"]
fn an_ordinary_file() {
    const WAS: &str = "---\nauthor: x\n---\n# Terms\n\nPay in 30 days.\n";
    const NOW: &str = "# Terms\n\nPay in 45 days.\n";
    let start = |desk: &mut Desk, root: &Path| {
        let request = stamp(json!({"message": "Opened"}), '1');
        let path = root.join("files/terms.md");
        let state = send(
            desk,
            json!({"action": "openFile", "request": request}),
            Some(&path),
        );
        assert_eq!(save(desk, &state, "Pay in 45 days.")["error"], Value::Null);
        let request = stamp(json!({"branch": "main", "message": "Saved"}), '3');
        json!({"action": "saveFile", "file": state["file"], "request": request, "accept": true})
    };
    if let Some(root) = strace::child() {
        let mut desk = desk(&root);
        let message = start(&mut desk, &root);
        strace::ready();
        strace::end(desk.call(1, &message, None)["error"].is_null());
    }
    let set = |root: &Path| {
        fs::create_dir_all(root.join("files")).unwrap();
        fs::write(root.join("files/terms.md"), WAS).unwrap();
    };
    let root = Root::new("ordinary");
    strace::each("an_ordinary_file", &root.0, set, |root, fault, end| {
        let files = root.join("files");
        let text = fs::read_to_string(files.join("terms.md")).unwrap();
        assert!(text == NOW || end != End::Done && text == WAS, "{text}");
        for name in visible(&files, fault) {
            let kept = fs::read_to_string(files.join(&name)).unwrap();
            assert!(name == "terms.md" || kept == WAS, "{name}: {kept}");
        }
        // The original is still somewhere once the file has changed.
        assert!(text == WAS || visible(&files, fault).len() == 2);
        // The words of the person are in the app until the file has them.
        let mut desk = desk(root);
        let list = send(&mut desk, json!({"action": "list"}), None);
        assert!(
            text == NOW || list["projects"].as_array().unwrap().len() == 1,
            "{list}"
        );
    });
}
