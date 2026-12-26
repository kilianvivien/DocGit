//! Two copies of one project come together again: every position of the other copy arrives, and
//! nothing that was here moves.
mod common;

use docgit_core::{
    project::Project,
    store::{Edits, Id, Sqlite},
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::PathBuf};

struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("docgit-join-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn start(&self, seed: char) -> Project<Sqlite> {
        let path = self.0.join(format!("{seed}.docgit"));
        let request = stamp(json!({
            "title": "Traité", "message": "First", "text": "One\nTwo\nThree",
            "seed": seed.to_string().repeat(32),
        }));
        Project::create(Sqlite::create(&path).unwrap(), &request).unwrap()
    }
    /// What a sync service or a person does: copy the file.
    fn copy(&self, from: &Project<Sqlite>, name: &str) -> Project<Sqlite> {
        let path = self.0.join(name);
        from.store().backend().copy_to(&path).unwrap();
        Project::open(Sqlite::open(&path).unwrap()).unwrap()
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn stamp(rest: Value) -> Value {
    let mut out = json!({"who": "Ana", "time": 1_767_600_000, "offset": 60, "seed": common::fresh().repeat(2)});
    (out.as_object_mut().unwrap()).extend(rest.as_object().unwrap().clone());
    out
}
fn run(p: &mut Project<Sqlite>, request: Value) -> Value {
    let answer = p.run(&stamp(request.clone()));
    assert_eq!(answer["error"], Value::Null, "{request} {answer}");
    answer
}
/// Change one paragraph.
fn edit(p: &mut Project<Sqlite>, branch: &str, at: usize, line: &str) {
    let mut doc = run(p, json!({"do": "state", "branch": branch}))["doc"].clone();
    doc[at]["runs"] = json!([[line]]);
    run(p, json!({"do": "save", "branch": branch, "doc": doc}));
}
fn commit(p: &mut Project<Sqlite>, branch: &str, message: &str) {
    run(p, json!({"do": "prepare", "branch": branch}));
    run(
        p,
        json!({"do": "commit", "branch": branch, "message": message}),
    );
}
fn text(p: &mut Project<Sqlite>, branch: &str) -> String {
    common::text(&run(p, json!({"do": "state", "branch": branch})))
}
fn bundle(p: &Project<Sqlite>) -> Vec<u8> {
    p.original(&json!({"do": "bundle"})).unwrap()
}
fn look(ours: &mut Project<Sqlite>, bytes: &[u8]) -> Value {
    ours.run_with(&stamp(json!({"do": "join", "suffix": "copy"})), bytes)
}
fn join(ours: &mut Project<Sqlite>, theirs: &Project<Sqlite>) -> Value {
    let plan = look(ours, &bundle(theirs));
    assert_eq!(plan["error"], Value::Null, "{plan}");
    run(ours, json!({"do": "join", "confirm": true}));
    plan
}
type Seen = (
    BTreeMap<String, Id>,
    BTreeMap<String, Id>,
    BTreeMap<String, Edits>,
);
fn seen(p: &Project<Sqlite>) -> Seen {
    let s = p.store();
    let heads = s.branches().unwrap();
    let working = |b: &String| (b.clone(), s.working(b).unwrap());
    let edits = heads.keys().map(working).filter(|e| !e.1.is_empty());
    (heads.clone(), s.tags().unwrap(), edits.collect())
}

#[test]
fn both_versions_and_their_uncommitted_text_stay() {
    let folder = Folder::new("both");
    let mut ours = folder.start('a');
    let mut theirs = folder.copy(&ours, "theirs.docgit");
    edit(&mut ours, "main", 0, "One, ours");
    commit(&mut ours, "main", "Ours");
    edit(&mut ours, "main", 2, "Three, ours, typed");

    edit(&mut theirs, "main", 1, "Two, theirs");
    commit(&mut theirs, "main", "Theirs");
    let at = theirs.store().branches().unwrap()["main"].to_string();
    run(
        &mut theirs,
        json!({"do": "tag", "name": "sent", "commit": at}),
    );
    run(
        &mut theirs,
        json!({"do": "branch", "name": "new/idea", "at": at}),
    );
    edit(&mut theirs, "main", 2, "Three, theirs, typed");
    let (before, other) = (seen(&ours), seen(&theirs));

    let plan = look(&mut ours, &bundle(&theirs));
    assert_eq!(
        plan["branches"][0],
        json!({"from": "main", "name": "main-copy", "commits": 1, "uncommitted": true,
            "who": "Ana", "time": 1_767_600_000})
    );
    // Each branch is measured against what was here before.
    assert_eq!(plan["branches"][1]["name"], "new/idea");
    assert_eq!(plan["tags"], json!([{"from": "sent", "name": "sent"}]));
    assert_eq!(seen(&ours), before, "a preview writes nothing");
    let state = run(&mut ours, json!({"do": "join", "confirm": true}));
    assert_eq!(state["undo"], json!({"kind": "join", "name": "main-copy"}));

    let after = seen(&ours);
    assert_eq!(after.0["main"], before.0["main"]);
    assert_eq!(after.2["main"], before.2["main"]);
    assert_eq!(after.0["main-copy"], other.0["main"]);
    assert_eq!(after.2["main-copy"], other.2["main"]);
    assert_eq!(after.1, other.1);
    assert_eq!(
        text(&mut ours, "main-copy"),
        "One\nTwo, theirs\nThree, theirs, typed"
    );
    assert!(ours.store().verify().unwrap().is_empty());
    assert_eq!(seen(&theirs), other, "the other copy is only read");

    // Again: there is nothing left to add, and an empty plan cannot be confirmed.
    let again = look(&mut ours, &bundle(&theirs));
    assert_eq!(again["branches"], json!([]));
    assert_eq!(again["tags"], json!([]));
    assert_eq!(again["known"], json!(["main", "new/idea"]));
    let empty = ours.run(&stamp(json!({"do": "join", "confirm": true})));
    assert_eq!(empty["error"], "moved");

    // One action takes all of it away, and brings all of it back.
    run(&mut ours, json!({"do": "undo"}));
    assert_eq!(seen(&ours), before);
    run(&mut ours, json!({"do": "redo"}));
    assert_eq!(seen(&ours), after);
}

#[test]
fn joined_branches_merge_like_any_other() {
    let folder = Folder::new("merge");
    let mut ours = folder.start('a');
    let mut theirs = folder.copy(&ours, "theirs.docgit");
    edit(&mut ours, "main", 0, "One, ours");
    edit(&mut ours, "main", 2, "Three, ours");
    commit(&mut ours, "main", "Ours");
    edit(&mut theirs, "main", 1, "Two, theirs");
    edit(&mut theirs, "main", 2, "Three, theirs");
    commit(&mut theirs, "main", "Theirs");
    join(&mut ours, &theirs);
    let head = ours.store().branches().unwrap()["main"].to_string();
    let preview = run(
        &mut ours,
        json!({"do": "negotiate", "mode": "merge", "branch": "main", "head": head,
            "sources": ["main-copy"]}),
    );
    run(
        &mut ours,
        json!({"do": "finish", "branch": "main", "token": preview["token"], "message": "Merge"}),
    );
    let points = run(&mut ours, json!({"do": "points", "branch": "main"}));
    // Independent edits meet. The passage that both changed is an open point with both texts.
    let now = text(&mut ours, "main");
    assert!(now.starts_with("One, ours\nTwo, theirs\n"), "{now}");
    assert_eq!(points["points"].as_array().unwrap().len(), 1);
    let point = points["points"][0].to_string();
    assert!(point.contains("Three, ours") && point.contains("Three, theirs"));
    // The other copy can now take the result, which contains its own branch.
    let plan = join(&mut theirs, &ours);
    assert_eq!(plan["branches"].as_array().unwrap().len(), 1, "{plan}");
    assert_eq!(plan["known"], json!(["main-copy"]));
}

#[test]
fn records_of_exports_come_along() {
    let folder = Folder::new("exports");
    let mut ours = folder.start('a');
    let mut theirs = folder.copy(&ours, "theirs.docgit");
    let export = stamp(json!({"do": "export", "branch": "main", "format": "docx"}));
    ours.export(&export).unwrap();
    edit(&mut theirs, "main", 0, "One, sent by the other copy");
    commit(&mut theirs, "main", "Theirs");
    let sent = theirs.export(&export).unwrap();
    assert_eq!(join(&mut ours, &theirs)["exports"], 1);
    assert!(ours.store().verify().unwrap().is_empty());
    // A file sent from the other copy is recognized here.
    let request = stamp(json!({"do": "receive", "file": "returned.docx", "branch": "main"}));
    let back = ours.run_with(&request, &sent);
    assert_eq!(back["reason"], "receipt", "{back}");
    assert_eq!(
        back["from"],
        theirs.store().branches().unwrap()["main"].to_string()
    );
    assert_eq!(look(&mut ours, &bundle(&theirs))["exports"], 0);
}

#[test]
fn unsafe_copies_are_refused_and_change_nothing() {
    let folder = Folder::new("refused");
    let mut ours = folder.start('a');
    let other = folder.start('b');
    let mut theirs = folder.copy(&ours, "theirs.docgit");
    edit(&mut theirs, "main", 0, "One, theirs");
    commit(&mut theirs, "main", "Theirs");
    let before = seen(&ours);
    let objects = |p: &Project<Sqlite>| {
        use docgit_core::store::Backend;
        p.store().backend().object_ids().unwrap()
    };
    let count = objects(&ours);
    assert_eq!(look(&mut ours, &bundle(&other))["error"], "unrelated");
    assert_eq!(look(&mut ours, b"not a copy")["error"], "project");
    let good = bundle(&theirs);
    assert_eq!(
        look(&mut ours, &good[..good.len() - 9])["error"],
        "project",
        "cut short"
    );
    // Any changed byte is either noticed, or changes no text.
    let expected = look(&mut ours, &good);
    assert_eq!(expected["branches"][0]["name"], "main-copy");
    let step = (good.len() / 400).max(1);
    let mut refused = 0;
    for at in (14..good.len()).step_by(step) {
        let mut bad = good.clone();
        bad[at] ^= 0x15;
        let plan = look(&mut ours, &bad);
        refused += usize::from(plan["error"].is_string());
        for new in plan["branches"].as_array().into_iter().flatten() {
            assert_eq!(new["commits"], 1, "byte {at}: {plan}");
        }
    }
    assert!(refused > 200, "{refused}");
    assert_eq!((seen(&ours), objects(&ours)), (before, count));

    // The project moved between the preview and the answer.
    look(&mut ours, &good);
    let at = ours.store().branches().unwrap()["main"].to_string();
    run(
        &mut ours,
        json!({"do": "branch", "name": "main-copy", "at": at}),
    );
    let stale = ours.run(&stamp(json!({"do": "join", "confirm": true})));
    assert_eq!(stale["error"], "moved");
    // The next preview finds another name, beside a branch that is in the way.
    assert_eq!(look(&mut ours, &good)["branches"][0]["name"], "main-copy-2");
}

#[test]
fn a_removed_text_does_not_return() {
    let folder = Folder::new("removed");
    let mut ours = folder.start('a');
    edit(&mut ours, "main", 0, "Secret-CODE");
    commit(&mut ours, "main", "Secret");
    let mut old = folder.copy(&ours, "old.docgit");
    let plan = run(
        &mut ours,
        json!({"do": "cleanup", "literal": "Secret-CODE"}),
    );
    run(
        &mut ours,
        json!({"do": "cleanup", "literal": "Secret-CODE", "confirm": plan["token"]}),
    );
    assert_eq!(look(&mut ours, &bundle(&old))["error"], "removed");
    assert_eq!(look(&mut old, &bundle(&ours))["error"], "removed");
    // Copies made afterwards join as usual.
    let mut later = folder.copy(&ours, "later.docgit");
    edit(&mut later, "main", 1, "Two, later");
    commit(&mut later, "main", "Later");
    assert_eq!(join(&mut ours, &later)["branches"][0]["name"], "main-copy");
}

#[test]
fn a_copy_from_a_newer_version_is_refused() {
    let folder = Folder::new("newer");
    let mut ours = folder.start('a');
    let theirs = folder.copy(&ours, "theirs.docgit");
    drop(theirs);
    let path = folder.0.join("theirs.docgit");
    let db = rusqlite::Connection::open(&path).unwrap();
    db.pragma_update(None, "user_version", docgit_core::store::VERSION + 1)
        .unwrap();
    drop(db);
    let mut theirs = Project::open(Sqlite::open(&path).unwrap()).unwrap();
    let refused = theirs.original(&json!({"do": "bundle"}));
    assert_eq!(refused, Err(docgit_core::store::Error::Unsupported));
    // It can be read, but nothing can be added to it.
    assert_eq!(look(&mut theirs, &bundle(&ours))["error"], "readonly");
    let own = bundle(&ours);
    assert_eq!(look(&mut ours, &own)["known"], json!(["main"]));
}

struct Random(u32);
impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as usize % n
    }
}

/// Actions may be refused, for example when a name is taken.
fn wander(p: &mut Project<Sqlite>, dice: &mut Random, label: &str) {
    for step in 0..12 {
        let all: Vec<_> = p.store().branches().unwrap().into_iter().collect();
        let (branch, head) = all[dice.below(all.len())].clone();
        let name = format!("idea-{}", dice.below(4));
        match dice.below(9) {
            0..=3 => {
                let at = dice.below(3);
                edit(p, &branch, at, &format!("{label} {step}"));
                if dice.below(3) > 0 {
                    commit(p, &branch, label);
                }
            }
            4 | 5 => {
                let request =
                    json!({"do": "branch", "branch": branch, "name": name, "at": head.to_string()});
                p.run(&stamp(request));
            }
            6 => {
                let request = json!({"do": "tag", "branch": branch, "name": name, "commit": head.to_string()});
                p.run(&stamp(request));
            }
            7 => drop(p.run(&stamp(
                json!({"do": "delete", "branch": branch, "name": branch}),
            ))),
            _ => drop(p.run(&stamp(json!({"do": "undo", "branch": branch})))),
        }
    }
}

#[test]
fn random_copies_lose_nothing_in_either_direction() {
    let mut arrived = 0;
    for seed in 1..=25 {
        let folder = Folder::new(&format!("random-{seed}"));
        let mut dice = Random(seed * 7_919);
        let mut ours = folder.start('a');
        wander(&mut ours, &mut dice, "both");
        let mut theirs = folder.copy(&ours, "theirs.docgit");
        wander(&mut ours, &mut dice, "ours");
        wander(&mut theirs, &mut dice, "theirs");
        let other = seen(&theirs);
        {
            let (into, from) = (&mut ours, &theirs);
            let before = seen(into);
            let plan = look(into, &bundle(from));
            assert_eq!(plan["error"], Value::Null, "{plan}");
            let news = plan["branches"].as_array().unwrap().len();
            arrived += news;
            if news + plan["tags"].as_array().unwrap().len() == 0 {
                continue;
            }
            run(into, json!({"do": "join", "confirm": true}));
            let after = seen(into);
            for (name, id) in &before.0 {
                assert_eq!(after.0[name], *id, "{seed}: ours moved");
                assert_eq!(after.2.get(name), before.2.get(name), "{seed}");
            }
            assert!(before.1.iter().all(|(name, id)| after.1[name] == *id));
            let heads: Vec<_> = after.0.values().copied().collect();
            let all = into.store().history(&heads).unwrap();
            for (name, id) in &other.0 {
                assert!(all.iter().any(|(at, _)| at == id), "{seed}: {name} is lost");
                if let Some(edits) = other.2.get(name) {
                    let kept = |(b, at): (&String, &Id)| at == id && after.2.get(b) == Some(edits);
                    assert!(after.0.iter().any(kept), "{seed}: text of {name} is lost");
                }
            }
            assert!(
                other
                    .1
                    .values()
                    .all(|id| after.1.values().any(|at| at == id))
            );
            assert!(into.store().verify().unwrap().is_empty());
            let again = look(into, &bundle(from));
            assert_eq!(again["branches"], json!([]), "{seed}");
            assert_eq!(again["tags"], json!([]), "{seed}");
            run(into, json!({"do": "undo"}));
            assert_eq!(seen(into), before, "{seed}: undo");
        }
    }
    assert!(arrived > 20, "{arrived}");
}

#[test]
fn masking_only_a_draft_also_blocks_older_copies() {
    let folder = Folder::new("masked-draft");
    let mut ours = folder.start('a');
    edit(&mut ours, "main", 0, "Secret-CODE");
    let mut old = folder.copy(&ours, "before.docgit");
    let mut req = json!({"do":"cleanup","literal":"Secret-CODE"});
    let plan = run(&mut ours, req.clone());
    assert_eq!(plan["affected"], json!([]));
    req["confirm"] = plan["token"].clone();
    run(&mut ours, req);
    assert_eq!(look(&mut ours, &bundle(&old))["error"], "removed");
    assert_eq!(look(&mut old, &bundle(&ours))["error"], "removed");
    let later = folder.copy(&ours, "after.docgit");
    assert!(look(&mut ours, &bundle(&later))["error"].is_null());
}
