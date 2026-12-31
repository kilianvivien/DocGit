//! A passage goes for good, with every wording it ever had. The rules come from the model in
//! `docs/experiments/removal_model.py`. The file itself is searched, also where SQLite no longer
//! looks, and so is a backup made afterwards.
mod common;

use docgit_core::{project::Project, store::Sqlite};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::atomic::{AtomicI64, Ordering::Relaxed},
};

const LOGO: &[u8] = include_bytes!("../fixtures/pictures/logo.png");
const FERRY: &[u8] = include_bytes!("../fixtures/pictures/ferry.jpg");
type P = Project<Sqlite>;

struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Self {
        let name = format!("docgit-removal-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn stamp(rest: Value) -> Value {
    static TIME: AtomicI64 = AtomicI64::new(1_700_000_000);
    let time = TIME.fetch_add(1, Relaxed);
    let mut out = json!({"who": "Chair", "time": time, "seed": common::fresh().repeat(2)});
    (out.as_object_mut().unwrap()).extend(rest.as_object().unwrap().clone());
    out
}
fn with(p: &mut P, request: Value, file: &[u8]) -> Value {
    let answer = p.run_with(&stamp(request.clone()), file);
    assert!(answer["error"].is_null(), "{request}: {answer}");
    answer
}
fn run(p: &mut P, request: Value) -> Value {
    with(p, request, &[])
}
fn doc(p: &mut P, branch: &str) -> Value {
    run(p, json!({"do": "state", "branch": branch}))["doc"].clone()
}
fn runs(p: &mut P, branch: &str, at: usize, runs: Value) {
    let mut now = doc(p, branch);
    now[at]["runs"] = runs;
    run(p, json!({"do": "save", "branch": branch, "doc": now}));
}
fn commit(p: &mut P, branch: &str, message: &str) {
    run(p, json!({"do": "prepare", "branch": branch}));
    run(
        p,
        json!({"do": "commit", "branch": branch, "message": message}),
    );
}
fn session(p: &mut P, mut request: Value) -> Value {
    let head = run(p, json!({"do": "points", "branch": "main"}))["head"].clone();
    request["do"] = json!("negotiate");
    request["branch"] = json!("main");
    request["head"] = head;
    let preview = run(p, request);
    run(
        p,
        json!({"do": "finish", "branch": "main", "token": preview["token"], "message": "Session"}),
    );
    run(p, json!({"do": "points", "branch": "main"}))
}
/// Preview, then confirm.
fn remove(p: &mut P, passage: &Value) -> Value {
    let ask = |more: Value| {
        let mut all = json!({"do": "cleanup", "passage": passage});
        (all.as_object_mut().unwrap()).extend(more.as_object().unwrap().clone());
        stamp(all)
    };
    let mut agreed = json!({"stripOriginals": true, "dropUnused": true});
    let plan = p.run(&ask(agreed.clone()));
    assert!(plan["token"].is_string(), "{plan}");
    agreed["confirm"] = plan["token"].clone();
    let done = p.run(&ask(agreed));
    assert_eq!(done["compacted"], true, "{done}");
    assert_eq!(done["matches"], plan["matches"]);
    plan
}

/// Every place of a file that still says one of these: as it is, or in a compressed stream at
/// any offset, whole or cut short.
fn search(path: &Path, texts: &[Vec<u8>]) -> Vec<String> {
    let raw = std::fs::read(path).unwrap();
    let mut found = Vec::new();
    let mut look = |data: &[u8], place: String| {
        for text in texts {
            if data.windows(text.len()).any(|w| w == text) {
                let text = String::from_utf8_lossy(&text[..text.len().min(40)]).into_owned();
                found.push(format!("{text:?} {place}"));
            }
        }
    };
    look(&raw, "plain".into());
    for at in 0..raw.len().saturating_sub(1) {
        let header = u16::from_be_bytes([raw[at], raw[at + 1]]);
        if raw[at] != 0x78 || !header.is_multiple_of(31) {
            continue;
        }
        let part = &raw[at..raw.len().min(at + (1 << 17))];
        let data = match miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(part, 1 << 20) {
            Ok(data) => data,
            Err(cut) => cut.output,
        };
        look(&data, format!("compressed at {at}"));
    }
    found
}

fn bytes(texts: &[String]) -> Vec<Vec<u8>> {
    let quoted = |t: &String| {
        let json = json!(t).to_string();
        json.as_bytes()[1..json.len() - 1].to_vec()
    };
    let all: BTreeSet<_> = (texts.iter())
        .flat_map(|t| [t.clone().into_bytes(), quoted(t)])
        .collect();
    all.into_iter().collect()
}

fn one(folder: &Folder, seed: usize) {
    let target = seed % 5;
    let path = folder.0.join(format!("{seed}.docgit"));
    let clause = |what: &str| format!("Clause {what} {seed} : le « délai » de \"{what}\" jours.");
    let [
        first,
        second,
        council,
        assembly,
        idea,
        draft,
        own,
        note,
        offer,
    ] = [
        "originale",
        "reprise",
        "conseil",
        "assemblée",
        "idée",
        "brouillon",
        "compromis",
        "notée",
        "offerte",
    ]
    .map(clause);
    let link = format!("https://secret-{seed}.example/annex");
    let mut lines: Vec<String> = (0..5)
        .map(|n| format!("Other passage {n} of {seed}."))
        .collect();
    lines[target] = first.clone();
    let request = stamp(json!({"title": "Pact", "message": "First", "file": "received.md"}));
    let file = lines.join("\n\n");
    let db = Sqlite::create(&path).unwrap();
    let mut p = Project::from_document(db, &request, file.as_bytes()).unwrap();
    let id = doc(&mut p, "main")[target]["id"].clone();
    let quoting = (target + 1) % 5;

    // It changes, with a note and a link, and others quote it.
    let foot = json!({"note": {"id": common::fresh(), "kind": "note", "runs": [[note]]}});
    let (head, tail) = second.split_at(second.char_indices().nth(9).unwrap().0);
    runs(
        &mut p,
        "main",
        target,
        json!([[head, "strong"], [tail, format!("link:{link}")], foot]),
    );
    runs(
        &mut p,
        "main",
        quoting,
        json!([[format!("As agreed: {second}")]]),
    );
    commit(&mut p, "main", &format!("Session\n\nWe now have: {second}"));
    let places = json!([{"block": id, "from": 0, "to": 6}]);
    for more in [
        json!({"places": places, "text": format!("Compare with {first}")}),
        json!({"places": places, "text": "Shorter", "instead": offer}),
    ] {
        let mut start = json!({"do": "discuss", "act": "start", "branch": "main"});
        (start.as_object_mut().unwrap()).extend(more.as_object().unwrap().clone());
        run(&mut p, start);
    }
    commit(&mut p, "main", "Comments");
    p.export(&stamp(json!({"branch": "main", "format": "docx"})))
        .unwrap();
    p.export(&stamp(json!({"branch": "main", "format": "odt"})))
        .unwrap();

    // Two parties answer. One answer is taken, then our own words are agreed.
    for (name, words) in [
        ("council", &council),
        ("assembly", &assembly),
        ("idea", &idea),
    ] {
        run(&mut p, json!({"do": "branch", "name": name}));
        runs(&mut p, name, target, json!([[words]]));
        commit(&mut p, name, "Answer");
    }
    run(&mut p, json!({"do": "delete", "branch": "idea"}));
    let points = session(
        &mut p,
        json!({"mode": "take", "sources": ["council", "assembly"]}),
    );
    let points = points["points"].as_array().unwrap();
    let wording = |p: &&Value| p["key"].as_str().unwrap().ends_with(".text");
    let key = points.iter().find(wording).unwrap()["key"].clone();
    session(
        &mut p,
        json!({"mode": "parked", "key": key, "reason": format!("Rather {council}")}),
    );
    session(
        &mut p,
        json!({"mode": "proposed", "key": key, "wording": own}),
    );
    session(&mut p, json!({"mode": "agreed", "key": key}));
    // Text that is not committed, and a picture that no text names.
    runs(&mut p, "council", target, json!([[draft]]));
    with(&mut p, json!({"do": "picture"}), LOGO);

    let before: Vec<Value> = ["main", "council", "assembly"]
        .map(|b| doc(&mut p, b))
        .into();
    let texts = [
        first, second, council, assembly, idea, draft, own, note, offer, link,
    ];
    let texts = bytes(&texts);
    assert!(!search(&path, &texts).is_empty());

    for (missing, agreed) in [
        ("unused", json!({})),
        ("originals", json!({"dropUnused": true})),
    ] {
        let mut ask = json!({"do": "cleanup", "passage": id});
        (ask.as_object_mut().unwrap()).extend(agreed.as_object().unwrap().clone());
        assert_eq!(p.run(&stamp(ask))["error"], missing);
    }
    let plan = remove(&mut p, &id);
    assert_eq!(plan["originals"], 1);
    assert!(plan["unused"].as_u64().unwrap() >= 1);
    assert!(plan["wordings"].as_u64().unwrap() >= 8, "{plan}");

    assert!(p.store().verify().unwrap().is_empty());
    for (branch, before) in ["main", "council", "assembly"].iter().zip(before) {
        let now = doc(&mut p, branch);
        for at in 0..5 {
            if at == target {
                let text = common::line(&now[at]);
                assert!(!text.is_empty() && text.chars().all(|c| c == '█'), "{text}");
                assert_eq!(now[at]["id"], id);
            } else if at == quoting {
                assert!(common::line(&now[at]).starts_with("As agreed: █"));
            } else {
                assert_eq!(now[at], before[at]);
            }
        }
    }
    let backup = folder.0.join(format!("{seed}-backup.docgit"));
    p.store().backend().copy_to(&backup).unwrap();
    // The project still works: a commit, a session and an undo.
    commit(&mut p, "council", "After");
    session(&mut p, json!({"mode": "take", "sources": ["council"]}));
    drop(p);
    for file in [&path, &backup] {
        assert_eq!(search(file, &texts), Vec::<String>::new());
    }
}

#[test]
fn a_passage_goes_with_every_wording() {
    let folder = Folder::new("wordings");
    for seed in 0..10 {
        one(&folder, seed);
    }
}

#[test]
fn a_picture_goes_and_the_other_stays() {
    let folder = Folder::new("picture");
    let path = folder.0.join("p.docgit");
    let first = stamp(json!({"title": "Ferry", "message": "First", "text": "One\nTwo\nThree"}));
    let mut p = Project::create(Sqlite::create(&path).unwrap(), &first).unwrap();
    let mut now = doc(&mut p, "main");
    for (at, file, alt) in [(1, LOGO, "The hidden emblem"), (2, FERRY, "A ferry at sea")] {
        let mut block = with(&mut p, json!({"do": "picture"}), file);
        block["id"] = json!(common::fresh());
        block["kind"] = json!("image");
        block["runs"] = json!([]);
        block["alt"] = json!(alt);
        now[at] = block;
    }
    // The same picture stands in two places.
    let mut again = now[1].clone();
    again["id"] = json!(common::fresh());
    now.as_array_mut().unwrap().push(again);
    // And in a cell beside the other one, and at the head of the pages.
    let small = |at: usize, alt: &str| {
        let asset = &now[at]["asset"];
        json!({"asset": asset, "width": 1000, "height": 500, "alt": alt})
    };
    let hidden = small(1, "The hidden emblem");
    let cell = json!({
        "id": common::fresh(), "kind": "cell", "runs": [["Kept words"]],
        "pictures": [hidden, small(2, "A ferry at sea")],
    });
    let page = {
        let mut page = docgit_core::document::Page::default().json();
        page["headerPictures"] = json!([hidden, null, null]);
        page["footerPictures"] = json!([hidden, small(2, "A ferry at sea"), null]);
        page
    };
    let table = json!({"id": common::fresh(), "kind": "table", "rows": [[cell]]});
    now.as_array_mut().unwrap().push(table);
    run(&mut p, json!({"do": "save", "doc": now}));
    run(&mut p, json!({"do": "page", "page": page}));
    commit(&mut p, "main", "Pictures");
    let places = json!([{"block": now[1]["id"], "from": 0, "to": 0, "whole": true}]);
    run(
        &mut p,
        json!({"do": "discuss", "act": "start", "places": places, "text": "Why?"}),
    );

    let plan = remove(&mut p, &now[1]["id"]);
    assert_eq!(plan["pictures"], 1, "{plan}");
    let after = run(&mut p, json!({"do": "state"}));
    assert_eq!(after["doc"][2], now[2]);
    for at in [1, 3] {
        assert_eq!(after["doc"][at]["kind"], "paragraph");
        assert_eq!(common::line(&after["doc"][at]), "████");
    }
    let cell = &after["doc"][4]["rows"][0][0];
    assert_eq!(cell["runs"], json!([["Kept words"]]));
    assert_eq!(cell["pictures"].as_array().unwrap().len(), 1);
    assert_eq!(cell["pictures"][0]["asset"], now[2]["asset"]);
    assert!(after["page"]["headerPictures"].is_null());
    assert!(after["page"]["footerPictures"][0].is_null());
    assert_eq!(after["page"]["footerPictures"][1]["alt"], "A ferry at sea");
    assert_eq!(
        p.original(&json!({"asset": now[2]["asset"]})).unwrap(),
        FERRY
    );
    assert!(p.original(&json!({"asset": now[1]["asset"]})).is_err());
    // A cell that goes takes its pictures along.
    let plan = remove(&mut p, &cell["id"]);
    assert_eq!(plan["pictures"], 1, "{plan}");
    let after = run(&mut p, json!({"do": "state"}));
    assert!(after["doc"][4]["rows"][0][0]["pictures"].is_null());
    assert!(after["page"]["footerPictures"].is_null());
    assert!(p.store().verify().unwrap().is_empty());
    drop(p);
    let gone = [
        FERRY[..80].to_vec(),
        LOGO[40..120].to_vec(),
        b"The hidden emblem".to_vec(),
    ];
    assert_eq!(search(&path, &gone), Vec::<String>::new());
}

#[test]
fn short_words_are_covered_in_their_passage_only() {
    let folder = Folder::new("short");
    let path = folder.0.join("p.docgit");
    let text = "30 days\nWithin 30 days";
    let first = stamp(json!({"title": "Pact", "message": "30 days", "text": text}));
    let mut p = Project::create(Sqlite::create(&path).unwrap(), &first).unwrap();
    let id = doc(&mut p, "main")[0]["id"].clone();
    let plan = remove(&mut p, &id);
    assert_eq!(
        (&plan["brief"], &plan["matches"]),
        (&json!(true), &json!(1))
    );
    let now = doc(&mut p, "main");
    assert_eq!(common::line(&now[0]), "███████");
    assert_eq!(common::line(&now[1]), "Within 30 days");
    // Nothing is left to cover, and an unknown passage is not an error of the project.
    for id in [id, json!("0".repeat(16))] {
        assert_eq!(
            p.run(&stamp(json!({"do": "cleanup", "passage": id})))["error"],
            "nothing"
        );
    }
}

#[test]
fn words_that_cannot_be_covered_stop_everything() {
    let folder = Folder::new("fixed");
    let path = folder.0.join("p.docgit");
    let first =
        stamp(json!({"title": "Pact", "message": "First", "text": "Project-Heron is secret"}));
    let mut p = Project::create(Sqlite::create(&path).unwrap(), &first).unwrap();
    run(&mut p, json!({"do": "branch", "name": "Project-Heron"}));
    let before = p.store().branches().unwrap();
    let answer = p.run(&stamp(json!({"do": "cleanup", "literal": "Project-Heron"})));
    assert_eq!(answer["error"], "fixed");
    // So does a picture whose file says it.
    let mut picture = LOGO.to_vec();
    picture.extend(b"Project-Swan");
    with(&mut p, json!({"do": "picture"}), &picture);
    let block = with(&mut p, json!({"do": "picture"}), &picture);
    let mut now = doc(&mut p, "main");
    now[0]["runs"] = json!([["Project-Swan is secret"]]);
    let mut image = block;
    image["id"] = json!(common::fresh());
    image["kind"] = json!("image");
    image["runs"] = json!([]);
    now.as_array_mut().unwrap().push(image);
    run(&mut p, json!({"do": "save", "doc": now}));
    commit(&mut p, "main", "Picture");
    let after = p.store().branches().unwrap();
    let answer = p.run(&stamp(json!({"do": "cleanup", "literal": "Project-Swan"})));
    assert_eq!(answer["error"], "fixed");
    assert_eq!(p.store().branches().unwrap(), after);
    assert_ne!(before, after);
}

#[test]
fn search_after_rename_and_permanent_removal() {
    use docgit_core::{document::Document, store::Signature};
    let folder = Folder::new("search");
    let path = folder.0.join("review.docgit");
    let first = stamp(
        json!({"title":"Agreement","message":"Start","text":"Earlier amount 214.50 EUR\nKept"}),
    );
    let mut store = Project::create(Sqlite::create(&path).unwrap(), &first)
        .unwrap()
        .into_store();
    let mut document = Document::read(&store.current("main").unwrap()).unwrap();
    let who = Signature {
        name: "Chair".into(),
        time: 1700000000,
        offset: 0,
    };
    store.rename_branch("main", "negotiation", &who).unwrap();
    // Build the fixture without rendering a history after every commit.
    for i in 1..500 {
        document.blocks[0].text = format!("Payment term {i}");
        let edits = document
            .files()
            .into_iter()
            .map(|(k, v)| (k, Some(v)))
            .collect();
        store.save("negotiation", &edits).unwrap();
        let next = store.candidate("negotiation", &[]).unwrap();
        store.commit(&next, &who, &who, "Revise\n").unwrap();
    }
    let mut p = Project::open(store.into_backend()).unwrap();
    let matches = |p: &mut P| {
        let map = run(p, json!({"do":"map"}));
        let all = map["stations"].as_array().unwrap();
        assert_eq!(all.len(), 500);
        all.iter().filter(|s|{
            let found=run(p,json!({"do":"snapshot","kind":"passages","commit":s["id"],"query":"214.50 eur"}));
            !found["rows"].as_array().unwrap().is_empty()
        }).count()
    };
    assert_eq!(matches(&mut p), 1);
    remove(&mut p, &json!(document.blocks[0].id));
    assert_eq!(matches(&mut p), 0);
}

#[test]
fn removing_an_equation_removes_its_xml_too() {
    let folder = Folder::new("equation");
    let path = folder.0.join("p.docgit");
    let first = stamp(json!({"title":"Ferry", "message":"First", "file":"objects.docx"}));
    let mut p = Project::from_document(
        Sqlite::create(&path).unwrap(),
        &first,
        include_bytes!("../fixtures/documents/en-objects.docx"),
    )
    .unwrap();
    let equation = doc(&mut p, "main")[2].clone();
    let asset = json!({"asset":equation["xml"]});
    assert!(p.original(&asset).is_ok());
    remove(&mut p, &equation["id"]);
    assert_eq!(doc(&mut p, "main")[2]["kind"], "paragraph");
    assert!(p.original(&asset).is_err());
    assert!(p.store().verify().unwrap().is_empty());
}
