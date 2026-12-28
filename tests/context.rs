//! The documents beside the text: they become Markdown, travel with the project, and stay out
//! of every branch and export.
mod common;

use docgit_core::{
    project::Project,
    store::{Backend, Sqlite},
};
use serde_json::{Value, json};
use std::path::PathBuf;

type P = Project<Sqlite>;

struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Self {
        let name = format!("docgit-context-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn project(&self) -> P {
        let request = stamp(json!({"title": "Traité", "message": "First", "text": "One\nTwo"}));
        let backend = Sqlite::create(&self.0.join("ours.docgit")).unwrap();
        Project::create(backend, &request).unwrap()
    }
    fn open(&self, name: &str) -> P {
        Project::open(Sqlite::open(&self.0.join(name)).unwrap()).unwrap()
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn stamp(rest: Value) -> Value {
    let mut out = json!({"who": "Ana", "time": 1_767_600_000, "seed": common::fresh().repeat(2)});
    (out.as_object_mut().unwrap()).extend(rest.as_object().unwrap().clone());
    out
}
fn raw(p: &mut P, request: Value, file: &[u8]) -> Value {
    p.run_with(&stamp(request), file)
}
fn run(p: &mut P, request: Value) -> Value {
    let answer = raw(p, request.clone(), &[]);
    assert!(answer["error"].is_null(), "{request}: {answer}");
    answer
}
fn attach(p: &mut P, name: &str, file: &[u8]) -> Value {
    let answer = raw(p, json!({"do": "attach", "file": name}), file);
    assert!(answer["error"].is_null(), "{name}: {answer}");
    answer["attached"].clone()
}
fn list(p: &mut P) -> Vec<Value> {
    let answer = run(p, json!({"do": "context"}));
    answer["documents"].as_array().unwrap().clone()
}
fn find(p: &mut P, query: &str) -> Value {
    run(p, json!({"do": "context", "act": "find", "query": query}))
}
fn index(p: &mut P, one: &Value, summary: &str, keywords: &[&str]) -> Value {
    let entry = json!({"id": one["id"], "of": one["of"], "summary": summary, "keywords": keywords});
    raw(
        p,
        json!({"do": "index", "by": "Test", "entries": [entry]}),
        &[],
    )
}

const RULES: &str = "# Règlement\n\nPréambule sur le marché.\n\n## Délais\n\nLe paiement a lieu sous trente jours.\n\n## Pénalités\n\nUn retard de paiement ouvre droit à des intérêts.\n";
const NOTE: &str = "# Note\n\nThe council met in Lisbon.\n\nNo decision on the budget.\n";

#[test]
fn documents_become_markdown_and_travel_with_the_file() {
    let folder = Folder::new("travel");
    let mut p = folder.project();
    let before = p.store().branches().unwrap();
    assert!(run(&mut p, json!({"do": "state"}))["context"].is_null());

    let rules = attach(&mut p, "règlement.md", RULES.as_bytes());
    assert_eq!(rules["name"], "règlement.md");
    assert_eq!(rules["found"], json!([]));
    assert_eq!(
        rules["headings"][1],
        json!({"line": 5, "level": 2, "text": "Délais"})
    );
    assert!(rules["markdown"].is_null());
    let word = include_bytes!("../fixtures/documents/en-mixed.docx");
    let ferry = attach(&mut p, "ferry.docx", word);
    // Tracked changes and comments are not in the Markdown, and it says so.
    assert_eq!(ferry["tracked"], true, "{ferry}");
    let writer = include_bytes!("../fixtures/documents/fr-styled.docx");
    let styled = attach(&mut p, "styled.docx", writer);
    assert!(!styled["found"].as_array().unwrap().is_empty(), "{styled}");
    // Marks of the first bytes and other line ends are not text.
    let note = attach(&mut p, "note.txt", b"\xef\xbb\xbfOne\r\nTwo *stays*");
    let read = |id: &Value| json!({"do": "context", "act": "read", "id": id});
    assert_eq!(
        run(&mut p, read(&note["id"]))["markdown"],
        "One\nTwo *stays*"
    );

    // Nothing of the text moved, and nothing of the context is in it.
    assert_eq!(p.store().branches().unwrap(), before);
    let state = run(&mut p, json!({"do": "state"}));
    assert_eq!(state["context"], 4);
    assert_eq!(state["uncommitted"], false);
    assert_eq!(state["undo"], json!({"kind": "context", "name": "context"}));
    let git = p.export(&json!({"do": "export", "format": "git", "branch": "main"}));
    let git = String::from_utf8_lossy(&git.unwrap()).into_owned();
    assert!(!git.contains("docgit/context"));

    // Saved, copied elsewhere, opened again.
    let kept = list(&mut p);
    (p.store().backend())
        .copy_to(&folder.0.join("sent.docgit"))
        .unwrap();
    drop(p);
    for name in ["ours.docgit", "sent.docgit"] {
        let mut p = folder.open(name);
        assert_eq!(list(&mut p), kept);
        assert_eq!(run(&mut p, read(&rules["id"]))["markdown"], RULES);
        assert_eq!(run(&mut p, json!({"do": "verify"}))["damaged"], 0);
    }
}

#[test]
fn what_cannot_be_kept_is_refused_and_changes_nothing() {
    let folder = Folder::new("refused");
    let mut p = folder.project();
    let first = attach(&mut p, "a.md", RULES.as_bytes());
    let refs = p.store().backend().references().unwrap();
    let mut refuse = |request: Value, file: &[u8], error: &str| {
        let answer = raw(&mut p, request.clone(), file);
        assert_eq!(answer["error"], error, "{request}");
        assert_eq!(p.store().backend().references().unwrap(), refs);
    };
    let add = |name: &str| json!({"do": "attach", "file": name});
    refuse(add("b.md"), RULES.as_bytes(), "exists");
    refuse(add("b.md"), b" \n", "document");
    refuse(add("b.md"), &vec![b'a'; (2 << 20) + 1], "file");
    refuse(add("b.docx"), b"no", "document");
    refuse(add(""), b"no", "name");
    // Its reader has not seen it.
    refuse(add("b.pdf"), b"%PDF", "document");
    refuse(
        json!({"do": "attach", "file": "b.md", "replace": "x"}),
        b"b",
        "context",
    );
    refuse(
        json!({"do": "context", "act": "read", "id": "x"}),
        &[],
        "context",
    );
    refuse(
        json!({"do": "context", "act": "find", "query": " ? "}),
        &[],
        "name",
    );
    refuse(json!({"do": "detach", "ids": ["x"]}), &[], "context");
    refuse(json!({"do": "detach", "ids": []}), &[], "nothing");
    let entry = |of: &Value, summary: &str| {
        let one = json!({"id": first["id"], "of": of, "summary": summary});
        json!({"do": "index", "by": "Test", "entries": [one]})
    };
    refuse(entry(&json!("0"), "Rules"), &[], "moved");
    refuse(entry(&first["of"], ""), &[], "name");
    refuse(entry(&first["of"], &"a".repeat(2001)), &[], "name");
    refuse(
        json!({"do": "index", "by": "Test", "entries": []}),
        &[],
        "nothing",
    );
}

#[test]
fn there_is_an_end_to_the_context() {
    let folder = Folder::new("full");
    let mut p = folder.project();
    for i in 0..8 {
        let text = format!("{i}{}", "a ".repeat((1 << 20) - 1));
        attach(&mut p, &format!("{i}.txt"), text.as_bytes());
    }
    let more = json!({"do": "attach", "file": "more.txt"});
    assert_eq!(
        raw(&mut p, more.clone(), &[b'b'; 100])["error"],
        "contextFull"
    );
    // A new version of one that is there takes its place.
    let first = list(&mut p)[0]["id"].clone();
    let mut replace = more.clone();
    replace["replace"] = first.clone();
    assert_eq!(raw(&mut p, replace, b"small")["attached"]["id"], first);
    assert!(raw(&mut p, more, &[b'b'; 100])["error"].is_null());
}

#[test]
fn every_change_can_be_undone_and_done_again() {
    let folder = Folder::new("undo");
    let mut p = folder.project();
    let one = attach(&mut p, "a.md", RULES.as_bytes());
    attach(&mut p, "b.md", NOTE.as_bytes());
    run(&mut p, json!({"do": "detach", "ids": [one["id"]]}));
    assert_eq!(list(&mut p).len(), 1);
    assert_eq!(run(&mut p, json!({"do": "undo"}))["context"], 2);
    assert_eq!(run(&mut p, json!({"do": "redo"}))["context"], 1);
    for left in [2, 1] {
        assert_eq!(run(&mut p, json!({"do": "undo"}))["context"], left);
    }
    // To nothing at all, and back.
    let state = run(&mut p, json!({"do": "undo"}));
    assert!(
        state["context"].is_null() && state["undo"].is_null(),
        "{state}"
    );
    assert_eq!(run(&mut p, json!({"do": "redo"}))["context"], 1);
    assert_eq!(list(&mut p)[0]["name"], "a.md");
    assert_eq!(run(&mut p, json!({"do": "verify"}))["damaged"], 0);
}

#[test]
fn the_index_says_which_text_it_is_about() {
    let folder = Folder::new("index");
    let mut p = folder.project();
    let one = attach(&mut p, "a.md", RULES.as_bytes());
    let done = index(
        &mut p,
        &one,
        " Payment\nrules ",
        &["Délai", "delai", "invoice"],
    );
    assert!(done["error"].is_null(), "{done}");
    let kept = &list(&mut p)[0]["index"];
    assert_eq!(kept["summary"], "Payment rules");
    assert_eq!(kept["keywords"], json!(["Délai", "invoice"]));
    assert_eq!(kept["by"], "Test");
    assert_eq!(kept["stale"], false);
    // A word that only the index has still leads to the document.
    let found = find(&mut p, "invoices");
    assert_eq!(found["total"], 0);
    assert_eq!(found["documents"][0]["name"], "a.md");

    let newer = json!({"do": "attach", "file": "a2.md", "replace": one["id"]});
    raw(&mut p, newer, NOTE.as_bytes());
    let kept = list(&mut p);
    assert_eq!((kept.len(), &kept[0]["index"]["stale"]), (1, &json!(true)));
    assert_eq!(index(&mut p, &one, "Old", &[])["error"], "moved");
    // It goes with its document.
    run(&mut p, json!({"do": "detach", "ids": [one["id"]]}));
    assert!(
        find(&mut p, "invoices")["documents"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn search_reads_both_languages() {
    let folder = Folder::new("search");
    let mut p = folder.project();
    let rules = attach(&mut p, "rules.md", RULES.as_bytes());
    let note = attach(&mut p, "note.md", NOTE.as_bytes());
    // Accents, case, plurals and small words do not matter. The best answer is first.
    let found = find(&mut p, "le DELAI de paiements ?");
    assert_eq!(
        found["passages"][0]["heading"], "Règlement › Délais",
        "{found}"
    );
    let found = find(&mut p, "retards de paiement");
    assert_eq!(found["passages"][0]["line"], 11);
    assert_eq!(found["passages"][0]["heading"], "Règlement › Pénalités");
    let found = find(&mut p, "decisions about budgets");
    assert_eq!(found["passages"][0]["text"], "No decision on the budget.");
    assert_eq!(found["passages"][0]["id"], note["id"]);
    // One document only, and fewer answers than there are.
    let ask = json!({"do": "context", "act": "find", "query": "paiement", "ids": [note["id"]]});
    assert_eq!(run(&mut p, ask)["total"], 0);
    let ask = json!({"do": "context", "act": "find", "query": "paiement", "ids": [rules["id"]], "most": 1});
    let found = run(&mut p, ask);
    assert_eq!(
        (found["passages"].as_array().unwrap().len(), &found["total"]),
        (1, &json!(2))
    );
    // A long paragraph is cut around what was asked, between whole characters.
    let long = format!("{} Zanzibar {}", "é ".repeat(2000), "à ".repeat(2000));
    attach(&mut p, "long.txt", long.as_bytes());
    let found = find(&mut p, "zanzibar");
    let text = found["passages"][0]["text"].as_str().unwrap();
    assert!(text.contains("Zanzibar") && text.chars().count() < 710);
}

#[test]
fn reading_the_context_keeps_a_preview() {
    let folder = Folder::new("preview");
    let mut p = folder.project();
    let mut doc = run(&mut p, json!({"do": "state"}))["doc"].clone();
    doc[0]["runs"] = json!([["Uno"]]);
    run(&mut p, json!({"do": "save", "doc": doc}));
    run(&mut p, json!({"do": "prepare"}));
    list(&mut p);
    run(&mut p, json!({"do": "commit", "message": "Second"}));
}

#[test]
fn a_removed_word_goes_from_the_context_too() {
    let folder = Folder::new("mask");
    let mut p = folder.project();
    let one = attach(
        &mut p,
        "a.md",
        b"# Heron\n\nThe agent \"Heron\" lives in Lisbon.\n",
    );
    index(&mut p, &one, "About Heron", &["Heron"]);
    // Also from what undo would bring back.
    attach(&mut p, "b.md", b"Only Heron");
    let last = list(&mut p)[1]["id"].clone();
    run(&mut p, json!({"do": "detach", "ids": [last]}));
    let mut ask =
        json!({"do": "cleanup", "literal": "Heron", "stripOriginals": true, "dropUnused": true});
    let plan = run(&mut p, ask.clone());
    ask["confirm"] = plan["token"].clone();
    run(&mut p, ask);
    let kept = run(
        &mut p,
        json!({"do": "context", "act": "read", "id": one["id"]}),
    );
    assert!(
        kept["markdown"]
            .as_str()
            .unwrap()
            .ends_with("lives in Lisbon.\n")
    );
    assert_eq!(kept["index"]["stale"], true);
    assert!(!kept.to_string().contains("Heron"), "{kept}");
    run(&mut p, json!({"do": "undo"}));
    assert_eq!(list(&mut p).len(), 2);
    let all = run(&mut p, json!({"do": "context", "act": "read", "id": last}));
    assert!(!all.to_string().contains("Heron"), "{all}");
    assert_eq!(run(&mut p, json!({"do": "verify"}))["damaged"], 0);
    drop(p);
    let bytes = std::fs::read(folder.0.join("ours.docgit")).unwrap();
    assert!(!bytes.windows(5).any(|w| w == b"Heron"));
}

#[test]
fn another_copy_brings_its_documents() {
    let folder = Folder::new("join");
    let mut p = folder.project();
    let shared = attach(&mut p, "a.md", RULES.as_bytes());
    let path = folder.0.join("theirs.docgit");
    p.store().backend().copy_to(&path).unwrap();
    let mut theirs = folder.open("theirs.docgit");
    let look = |p: &mut P, theirs: &P| {
        let bundle = theirs.original(&json!({"do": "bundle"})).unwrap();
        raw(p, json!({"do": "join", "suffix": "copy"}), &bundle)
    };
    assert_eq!(look(&mut p, &theirs)["context"], json!([]));
    // One is new there, and one was replaced there: here both versions stay.
    let note = attach(&mut theirs, "note.md", NOTE.as_bytes());
    index(&mut theirs, &note, "A meeting", &[]);
    let newer = json!({"do": "attach", "file": "a.md", "replace": shared["id"]});
    raw(&mut theirs, newer, b"# Newer rules");
    let plan = look(&mut p, &theirs);
    assert_eq!(plan["context"], json!(["a.md", "note.md"]), "{plan}");
    assert_eq!(list(&mut p).len(), 1, "a preview writes nothing");
    assert_eq!(
        run(&mut p, json!({"do": "join", "confirm": true}))["context"],
        3
    );
    let kept = list(&mut p);
    assert!(kept.iter().any(|d| d["index"]["summary"] == "A meeting"));
    assert_eq!(look(&mut p, &theirs)["context"], json!([]));
    assert_eq!(run(&mut p, json!({"do": "undo"}))["context"], 1);
    assert_eq!(run(&mut p, json!({"do": "verify"}))["damaged"], 0);
}
