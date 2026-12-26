//! Writes a small negotiation with the released version it is compiled in. See README.md.
use docgit_core::{project::Project, store::Sqlite};
use serde_json::{Value, json};
use std::path::Path;

fn main() {
    let path = std::env::args().nth(1).expect("a path");
    let mut time = 1_767_600_000;
    let mut stamp = move |mut request: Value| {
        time += 60;
        let more = json!({"who": "Ana", "time": time, "offset": 60, "seed": format!("{time:032x}")});
        let fields = request.as_object_mut().unwrap();
        fields.extend(more.as_object().unwrap().clone());
        request
    };
    let first = stamp(json!({
        "title": "Traité du bac", "message": "First version",
        "text": "Agreement\nPayment is due within 30 days.\nThe ferry crosses twice a day.\nFin.",
    }));
    let mut p = Project::create(Sqlite::create(Path::new(&path)).unwrap(), &first).unwrap();
    let mut run = |request: Value| {
        let answer = p.run(&stamp(request.clone()));
        assert!(answer["error"].is_null(), "{request} {answer}");
        answer
    };
    let edit = |run: &mut dyn FnMut(Value) -> Value, branch: &str, at: usize, line: &str| {
        let mut doc = run(json!({"do": "state", "branch": branch}))["doc"].clone();
        doc[at]["runs"] = json!([[line]]);
        run(json!({"do": "save", "branch": branch, "doc": doc}));
    };
    let commit = |run: &mut dyn FnMut(Value) -> Value, branch: &str, message: &str| {
        run(json!({"do": "prepare", "branch": branch}));
        run(json!({"do": "commit", "branch": branch, "message": message}))
    };
    let start = run(json!({"do": "state"}))["history"][0]["id"].clone();
    run(json!({"do": "tag", "name": "sent", "commit": start}));
    for (branch, at, line) in [
        ("delegation-a", 1, "Payment is due within 45 days."),
        ("delegation-b", 1, "Payment is due within 60 days."),
        ("delegation-b", 2, "The ferry crosses three times a day."),
    ] {
        if run(json!({"do": "state"}))["branches"].as_array().unwrap().iter().all(|b| b != branch) {
            run(json!({"do": "branch", "branch": "main", "name": branch}));
        }
        edit(&mut run, branch, at, line);
        commit(&mut run, branch, line);
    }
    // Both positions are taken in. The payment stays an open point.
    let head = run(json!({"do": "state", "branch": "main"}))["history"][0]["id"].clone();
    let sources = json!(["delegation-a", "delegation-b"]);
    let preview = run(json!({"do": "negotiate", "mode": "take", "branch": "main", "head": head, "sources": sources}));
    run(json!({"do": "finish", "branch": "main", "token": preview["token"], "message": "Take in both"}));
    run(json!({"do": "branch", "branch": "main", "name": "given-up"}));
    run(json!({"do": "delete", "branch": "given-up"}));
    edit(&mut run, "main", 3, "Fin, non validé.");
}
