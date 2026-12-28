//! Projects written by each published version open, keep their commits and carry on.
mod common;

use docgit_core::{
    project::Project,
    store::{Backend, Sqlite, VERSION},
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};

#[test]
fn projects_of_every_release_open_and_carry_on() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/projects");
    let expected = fs::read(fixtures.join("expected.json")).unwrap();
    let expected: BTreeMap<String, Value> = serde_json::from_slice(&expected).unwrap();
    let mut files = 0;
    for entry in fs::read_dir(&fixtures).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|end| end != "docgit") {
            continue;
        }
        files += 1;
        let name = path.file_stem().unwrap().to_str().unwrap();
        let known = &expected[name];
        assert!(known["version"].as_i64().unwrap() <= VERSION as i64);
        let folder = std::env::temp_dir().join(format!("docgit-{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let (ours, copy) = (folder.join("ours.docgit"), folder.join("copy.docgit"));
        fs::copy(&path, &ours).unwrap();
        fs::copy(&path, &copy).unwrap();
        let mut p = Project::open(Sqlite::open(&ours).unwrap()).unwrap();
        let mut run = |request: Value, file: &[u8]| {
            let mut whole = json!({"who": "Ana", "time": 1_800_000_000, "seed": "f".repeat(32), "branch": "main"});
            (whole.as_object_mut().unwrap()).extend(request.as_object().unwrap().clone());
            let answer = p.run_with(&whole, file);
            assert!(answer["error"].is_null(), "{name}: {request} {answer}");
            answer
        };

        // Nothing is damaged, and every reference is where the release left it.
        assert_eq!(run(json!({"do": "verify"}), &[])["damaged"], 0);
        let state = run(json!({"do": "state"}), &[]);
        assert_eq!(state["readonly"], false);
        assert_eq!(state["title"], "Traité du bac");
        assert_eq!(state["uncommitted"], true);
        assert!(common::text(&state).ends_with("\nFin, non validé."));
        let points = run(json!({"do": "points"}), &[]);
        assert!(points.to_string().contains("within 45 days"), "{points}");
        assert!(points.to_string().contains("within 60 days"), "{points}");
        run(json!({"do": "map"}), &[]);

        // It has no context, and can have one.
        assert_eq!(run(json!({"do": "context"}), &[])["documents"], json!([]));
        let added = run(json!({"do": "attach", "file": "a.md"}), b"# Context");
        assert_eq!(added["context"], 1);
        run(json!({"do": "undo"}), &[]);

        // Work goes on: commit, take back, and join another copy of the same project.
        run(json!({"do": "prepare"}), &[]);
        run(json!({"do": "commit", "message": "Later version"}), &[]);
        run(json!({"do": "undo"}), &[]);
        run(json!({"do": "redo"}), &[]);
        let other = Project::open(Sqlite::open(&copy).unwrap()).unwrap();
        let refs = other.store().backend().references().unwrap();
        let refs: BTreeMap<_, _> = refs.iter().map(|(n, id)| (n, id.to_string())).collect();
        assert_eq!(json!(refs), known["refs"], "{name}");
        let bundle = other.original(&json!({"do": "bundle"})).unwrap();
        let plan = run(json!({"do": "join", "suffix": "copy"}), &bundle);
        assert_eq!(plan["branches"].as_array().unwrap().len(), 1, "{plan}");
        assert_eq!(plan["branches"][0]["uncommitted"], true);
        run(json!({"do": "join", "confirm": true}), &[]);
        assert_eq!(run(json!({"do": "verify"}), &[])["damaged"], 0);
        drop((p, other));
        fs::remove_dir_all(&folder).unwrap();
    }
    assert_eq!(files, expected.len());
}
