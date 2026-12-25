//! The requests in `fixtures/project.json` must get the same answers here and in the browser.
use docgit_core::{
    project::Project,
    store::{Memory, Sqlite, Store},
};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

mod common;
use common::{fresh, paragraph, text, write};

const STEPS: &str = include_str!("../fixtures/project.json");

fn request(mut request: Value) -> Value {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    request["seed"] = json!(format!("{:032x}", COUNT.fetch_add(1, Relaxed)));
    request["who"] = json!("Chair");
    request["time"] = json!(1_790_000_000);
    request
}

fn project(text: &str) -> Project<Memory> {
    let first = request(json!({"title": "Draft", "text": text, "message": "Start"}));
    Project::create(Memory::default(), &first).unwrap()
}

#[test]
fn the_scenario_gets_the_expected_answers() {
    let steps: Vec<[Value; 2]> = serde_json::from_str(STEPS).unwrap();
    let path = std::env::temp_dir().join(format!("docgit-project-{}", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut memory = Project::create(Memory::default(), &steps[0][0]).unwrap();
    let mut file = Project::create(Sqlite::create(&path).unwrap(), &steps[0][0]).unwrap();
    for (i, [request, expected]) in steps.iter().enumerate() {
        let state = json!({"do": "state"});
        if request["do"] == "open" {
            drop(file);
            file = Project::open(Sqlite::open(&path).unwrap()).unwrap();
            memory = Project::open(memory.into_store().into_backend()).unwrap();
        }
        let whole = i == 0 || request["do"] == "open";
        let request = if whole { &state } else { request };
        let answer = file.run(request);
        assert_eq!(answer, memory.run(request), "step {i}");
        assert_eq!(answer, *expected, "step {i}: {request}");
    }
    drop(file);
    std::fs::remove_file(path).unwrap();
}

/// The ID of each line, read from the saved files.
fn ids(project: &Project<Memory>) -> Vec<String> {
    let files = project.store().current("main").unwrap();
    let section = files.iter().find(|f| f.0.starts_with("sections/")).unwrap();
    let section: Value = serde_json::from_slice(section.1).unwrap();
    let ids = section["blocks"].as_array().unwrap();
    ids.iter().map(|id| id.as_str().unwrap().into()).collect()
}

#[test]
fn random_editing_keeps_the_text_and_commits_what_was_previewed() {
    let mut n = 7u32;
    let mut dice = |max: usize| {
        n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (n >> 8) as usize % max
    };
    let mut p = project("");
    let mut lines = vec![String::new()];
    for step in 0..400 {
        for _ in 0..1 + dice(4) {
            let i = dice(lines.len());
            match dice(6) {
                0 => lines.insert(i, format!("Clause {} is new.", dice(9))),
                1 if lines.len() > 1 => drop(lines.remove(i)),
                2 => lines.push(lines[i].clone()),
                3 => lines.reverse(),
                4 => lines[i] += " and so on",
                _ => lines[i] = lines[i].replace("new", "old"),
            }
        }
        lines.truncate(30);
        let text = lines.join("\n");
        let before = p.run(&json!({"do": "state"}));
        let saved = write(&mut p, "main", &text);
        let state = p.run(&json!({"do": "state"}));
        assert_eq!(common::text(&state), text, "step {step}: {saved} {state}");
        assert_eq!(saved["uncommitted"], state["uncommitted"]);
        ids(&p);
        if step % 5 == 0 && state["uncommitted"] == true {
            let changes = p.run(&json!({"do": "prepare"}));
            assert!(!changes["changes"].as_array().unwrap().is_empty());
            let done = p.run(&request(json!({"do": "commit", "message": "Next"})));
            assert_eq!(
                (common::text(&done), &done["uncommitted"]),
                (text.clone(), &json!(false))
            );
            if step % 3 == 0 {
                let undone = p.run(&request(json!({"do": "undo"})));
                assert_eq!(common::text(&undone), text);
                assert_eq!(undone["history"], before["history"]);
            }
        }
    }
    assert_eq!(p.run(&json!({"do": "verify"})), json!({"damaged": 0}));
}

#[test]
fn a_refused_request_changes_nothing() {
    let mut p = project("One\nTwo");
    write(&mut p, "main", "One\nThree");
    let before = p.run(&json!({"do": "state"}));
    let one = |line: &str| paragraph(&fresh(), line);
    let again = one("twice");
    let long = "x".repeat((2 << 20) + 1);
    for (mut wrong, code) in [
        (json!({"do": "save", "doc": [one("a\rb")]}), "name"),
        (json!({"do": "save", "doc": [one("a\0b")]}), "name"),
        (json!({"do": "save", "doc": [one(&long)]}), "limit"),
        (
            json!({"do": "save", "doc": [one("a")], "branch": "no"}),
            "unknown",
        ),
        (json!({"do": "save"}), "name"),
        (json!({"do": "save", "doc": []}), "name"),
        (json!({"do": "save", "doc": ["0123456789abcdef"]}), "name"),
        (json!({"do": "save", "doc": [again, again]}), "name"),
        (json!({"do": "commit", "message": "Not previewed"}), "moved"),
        (json!({"do": "branch", "name": "main"}), "exists"),
        (json!({"do": "branch", "name": "two words"}), "name"),
        (json!({"do": "delete"}), "last"),
        (json!({"do": "rename", "name": "two words"}), "name"),
        (json!({"do": "rename", "name": "main"}), "exists"),
        (
            json!({"do": "tag", "name": "sent", "commit": "no"}),
            "unknown",
        ),
        (json!({"do": "untag", "name": "sent"}), "unknown"),
        (json!({"do": "restore", "commit": "no"}), "unknown"),
        (json!({"do": "undo"}), "undo"),
        (json!({"do": "read", "commit": "no"}), "unknown"),
        (json!({"do": "other"}), "unknown"),
        (json!(3), "name"),
    ] {
        if wrong.is_object() {
            wrong = request(wrong);
        }
        assert_eq!(p.run(&wrong), json!({"error": code}));
        assert_eq!(p.run(&json!({"do": "state"})), before);
    }
    // A preview is good for the next step only.
    assert!(p.run(&json!({"do": "prepare"}))["changes"].is_array());
    write(&mut p, "main", "One\nFour");
    let late = request(json!({"do": "commit", "message": "Late"}));
    assert_eq!(p.run(&late), json!({"error": "moved"}));
    p.run(&json!({"do": "prepare"}));
    let blank = request(json!({"do": "commit", "message": " \n"}));
    assert_eq!(p.run(&blank), json!({"error": "name"}));
}

#[test]
fn content_this_version_cannot_edit_is_refused_and_kept() {
    let plain = project("One\nTwo").into_store();
    let files = plain.current("main").unwrap();
    let who = docgit_core::store::Signature {
        name: "Chair".into(),
        time: 0,
        offset: 0,
    };
    let block = files.keys().find(|k| k.starts_with("blocks/")).unwrap();
    for (path, data) in [
        ("notes", "Something newer"),
        ("outline", "a\nb\n"),
        ("docgit.json", "{\"format\":2,\"title\":\"Draft\"}\n"),
        (block, "{\"kind\":\"table\"}\nx\n"),
        (block, "{\"kind\":\"paragraph\"}\nx\ny\n"),
    ] {
        let mut files = files.clone();
        files.insert(path.into(), data.into());
        let store = Store::create(Memory::default(), &files, &who, "Start\n").unwrap();
        let mut p = Project::open(store.into_backend()).unwrap();
        let save = request(json!({"do": "save", "doc": [paragraph(&fresh(), "Lost")]}));
        for request in [json!({"do": "state"}), save] {
            assert_eq!(p.run(&request), json!({"error": "unsupported"}), "{path}");
        }
        assert_eq!(p.store().current("main").unwrap(), files);
    }
}

#[test]
fn undoing_a_restore_keeps_what_was_typed_since() {
    let mut p = project("One\nTwo\nThree");
    let first = p.run(&json!({"do": "state"}))["history"][0]["id"].clone();
    write(&mut p, "main", "One\nTwo, changed");
    p.run(&json!({"do": "prepare"}));
    p.run(&request(json!({"do": "commit", "message": "Shorter"})));
    let restore = json!({"do": "restore", "commit": first});
    assert_eq!(text(&p.run(&request(restore.clone()))), "One\nTwo\nThree");
    assert_eq!(p.run(&request(restore))["error"], "nothing");
    // The new line sits beside one that only the restored commit has.
    let typed = "One\nTwo\nThree\nFour";
    write(&mut p, "main", typed);
    let back = p.run(&request(json!({"do": "undo"})));
    assert_eq!(
        (text(&back).as_str(), &back["uncommitted"]),
        (typed, &true.into())
    );
    assert_eq!(back["history"].as_array().unwrap().len(), 2);
    // Without anything typed, the text goes back too.
    write(&mut p, "main", "One\nTwo, changed");
    p.run(&request(json!({"do": "restore", "commit": first})));
    let back = p.run(&request(json!({"do": "undo"})));
    assert_eq!(
        (text(&back).as_str(), &back["uncommitted"]),
        ("One\nTwo, changed", &false.into())
    );
}

#[test]
fn redo_survives_reopen_and_never_discards_typing() {
    let mut p = project("First");
    let first = p.run(&json!({"do":"state"}))["history"][0]["id"].clone();
    let run = |p: &mut Project<Memory>, action: Value| {
        let result = p.run(&request(action.clone()));
        assert!(result["error"].is_null(), "{action}: {result}");
        result
    };
    write(&mut p, "main", "Second");
    run(&mut p, json!({"do":"prepare"}));
    run(&mut p, json!({"do":"commit","message":"Second"}));
    run(&mut p, json!({"do":"restore","commit":first}));
    run(&mut p, json!({"do":"branch","name":"draft"}));
    run(
        &mut p,
        json!({"do":"rename","branch":"draft","name":"team"}),
    );
    run(
        &mut p,
        json!({"do":"tag","commit":first,"branch":"team","name":"sent"}),
    );
    run(&mut p, json!({"do":"untag","name":"sent"}));
    write(&mut p, "team", "Uncommitted");
    run(&mut p, json!({"do":"delete","branch":"team"}));
    for action in [
        "delete", "untag", "tag", "rename", "branch", "restore", "commit",
    ] {
        let result = run(&mut p, json!({"do":"undo"}));
        assert_eq!(result["redo"]["kind"], action);
    }
    let mut p = Project::open(p.into_store().into_backend()).unwrap();
    for action in [
        "commit", "restore", "branch", "rename", "tag", "untag", "delete",
    ] {
        let result = run(&mut p, json!({"do":"redo"}));
        assert_eq!(result["undo"]["kind"], action);
    }
    run(&mut p, json!({"do":"undo"}));
    assert_eq!(
        text(&run(&mut p, json!({"do":"state","branch":"team"}))),
        "Uncommitted"
    );
    run(&mut p, json!({"do":"tag","commit":first,"name":"new"}));
    assert_eq!(p.run(&request(json!({"do":"redo"})))["error"], "undo");
    assert!(p.store().verify().unwrap().is_empty());
}
