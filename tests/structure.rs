//! Documents with structure: how they are kept, and what a comparison says about them.
mod common;
use common::{fresh, line, paragraph};
use docgit_core::{project::Project, store::Memory};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn request(mut request: Value) -> Value {
    request["seed"] = json!("0".repeat(32));
    request["who"] = json!("Chair");
    request["time"] = json!(1_790_000_000);
    request
}
fn with(kind: Value, line: &str) -> Value {
    let mut block = paragraph(&fresh(), line);
    for (key, value) in kind.as_object().unwrap() {
        block[key] = value.clone();
    }
    block
}
fn article(title: &str) -> Value {
    with(
        json!({"kind": "heading", "level": 2, "numbered": true}),
        title,
    )
}
fn cell(line: &str) -> Value {
    with(json!({"kind": "cell"}), line)
}
fn table(rows: Value) -> Value {
    json!({"id": fresh(), "kind": "table", "rows": rows})
}
/// A project whose first commit after the start is this document.
fn project(doc: &[Value]) -> Project<Memory> {
    let first = request(json!({"title": "Draft", "text": "", "message": "Start"}));
    let mut p = Project::create(Memory::default(), &first).unwrap();
    save(&mut p, doc);
    commit(&mut p);
    p
}
fn save(p: &mut Project<Memory>, doc: &[Value]) -> Vec<Value> {
    let saved = p.run(&json!({"do": "save", "doc": doc}));
    assert!(saved["error"].is_null(), "{saved}");
    // What is read back is what was written.
    let state = p.run(&json!({"do": "state"}));
    assert_eq!(state["doc"], json!(doc));
    assert_eq!(state["changes"], saved["changes"]);
    saved["changes"].as_array().unwrap().clone()
}
fn commit(p: &mut Project<Memory>) -> Value {
    p.run(&json!({"do": "prepare"}));
    let done = p.run(&request(json!({"do": "commit", "message": "Next"})));
    assert!(done["error"].is_null(), "{done}");
    done["history"][0]["id"].clone()
}

/// The gate of Phase 03.
#[test]
fn a_moved_and_edited_article_is_one_move_with_one_edit_inside() {
    let doc = vec![
        paragraph(&fresh(), "Preamble"),
        article("Timetable"),
        paragraph(&fresh(), "Boats leave at noon."),
        paragraph(&fresh(), "No boat leaves on Sunday."),
        paragraph(&fresh(), "Night boats need a licence."),
        article("Payment"),
        paragraph(&fresh(), "Payment is due within 30 days."),
        paragraph(&fresh(), "Late payment bears interest."),
    ];
    let mut p = project(&doc);
    let before = p.run(&json!({"do": "state"}))["history"][0]["id"].clone();
    let order = [0, 5, 6, 7, 1, 2, 3, 4].map(|i| {
        let mut block = doc[i].clone();
        if i == 6 {
            block["runs"] = json!([["Payment is due within 45 days."]]);
        }
        block
    });
    let expected = json!([
        {
            "id": doc[5]["id"], "moved": true, "count": 3, "runs": [["same", "Payment"]],
            "style": {"kind": "heading", "level": 2, "numbered": true},
        },
        {
            "id": doc[6]["id"], "moved": false, "inside": true,
            "runs": [
                ["same", "Payment is due within "], ["del", "30"], ["ins", "45"], ["same", " days."],
            ],
        },
    ]);
    assert_eq!(json!(save(&mut p, &order)), expected);
    let after = commit(&mut p);
    let ask = json!({"do": "compare", "from": {"commit": before}, "to": {"commit": after}});
    assert_eq!(p.run(&ask)["changes"], expected);
    // A move alone rewrites the outline and nothing else.
    let mut again = order.to_vec();
    again[1..].rotate_left(3);
    save(&mut p, &again);
    let edits = p.store().working("main").unwrap();
    assert_eq!(edits.keys().collect::<Vec<_>>(), ["outline"]);
}

#[test]
fn a_comparison_knows_who_edited_and_what_is_discussed() {
    let doc = ["One", "Two", "Three", "Four"].map(|line| paragraph(&fresh(), line));
    let mut p = project(&doc);
    let head = |p: &mut Project<Memory>| p.run(&json!({"do": "state"}))["history"][0]["id"].clone();
    let start = head(&mut p);
    let edit = |p: &mut Project<Memory>, branch: &str, who: &str, at: usize, words: &str| {
        let now = p.run(&json!({"do": "state", "branch": branch}))["doc"].clone();
        let mut now = now.as_array().unwrap().clone();
        now[at]["runs"] = json!([[words]]);
        let saved = p.run(&request(
            json!({"do": "save", "branch": branch, "doc": now}),
        ));
        assert!(saved["error"].is_null(), "{saved}");
        p.run(&request(json!({"do": "prepare", "branch": branch})));
        let mut ask = request(json!({"do": "commit", "branch": branch, "message": "Edit"}));
        ask["who"] = json!(who);
        assert!(p.run(&ask)["error"].is_null());
    };
    edit(&mut p, "main", "Ana", 0, "One by Ana");
    p.run(&request(json!({"do": "branch", "name": "other"})));
    edit(&mut p, "other", "Bo", 1, "Two by Bo");
    edit(&mut p, "main", "Cy", 0, "One by Ana and Cy");
    // The person who joins both edits nothing.
    let points = p.run(&json!({"do": "points", "branch": "main"}));
    let taken = p.run(&request(json!({
        "do": "negotiate", "branch": "main", "head": points["head"], "mode": "merge",
        "sources": ["other"],
    })));
    let done = p.run(&request(json!({
        "do": "finish", "branch": "main", "token": taken["token"], "message": "Join",
    })));
    assert!(done["error"].is_null(), "{done}");
    let mut now = done["doc"].as_array().unwrap().clone();
    now.swap(2, 3);
    p.run(&request(
        json!({"do": "save", "branch": "main", "doc": now}),
    ));
    let places = json!([{"block": doc[1]["id"], "from": 0, "to": 3}]);
    let said = p.run(&request(json!({
        "do": "discuss", "act": "start", "branch": "main", "places": places, "text": "Why?",
    })));
    assert!(said["error"].is_null(), "{said}");
    let about = |p: &mut Project<Memory>, from: Value| {
        p.run(&json!({"do": "about", "from": from, "to": {"branch": "main"}}))
    };
    let found = about(&mut p, json!({"commit": start}));
    let who = |found: &Value, at: usize| found["people"][doc[at]["id"].as_str().unwrap()].clone();
    assert_eq!(who(&found, 0), json!(["Ana", "Cy"]));
    assert_eq!(who(&found, 1), json!(["Bo"]));
    let moved = [who(&found, 2), who(&found, 3)];
    assert!(moved.contains(&json!([""])), "{found}");
    assert_eq!(found["discussed"], json!([doc[1]["id"]]));
    // Seen from the other branch, only what the two do not share counts.
    let found = about(&mut p, json!({"branch": "other"}));
    assert_eq!(who(&found, 0), json!(["Cy"]));
    // From nothing, everything has someone.
    let found = about(&mut p, json!(null));
    assert_eq!(who(&found, 1).as_array().unwrap().len(), 2);
}

#[test]
fn style_marks_tables_and_footnotes_are_compared() {
    let note = with(json!({"kind": "note"}), "In summer only.");
    let mut text = paragraph(&fresh(), "");
    text["runs"] = json!([["Boats leave "], ["at noon", "strong"], {"note": note}, ["."]]);
    let doc = vec![
        text,
        paragraph(&fresh(), "Bring a coat"),
        table(json!([
            [cell("Adult"), cell("12")],
            [cell("Child"), cell("6")]
        ])),
    ];
    let mut p = project(&doc);
    let mut one = |edit: &dyn Fn(&mut Vec<Value>)| {
        let mut next = doc.clone();
        edit(&mut next);
        let found = save(&mut p, &next);
        // The committed text again: nothing is left of the edit.
        assert!(save(&mut p, &doc).is_empty());
        assert_eq!(p.run(&json!({"do": "state"}))["uncommitted"], false);
        found
    };

    let found = one(&|d| {
        d[1] = with(
            json!({"id": d[1]["id"], "kind": "item", "level": 1}),
            "Bring a coat",
        )
    });
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["was"], json!({"kind": "paragraph"}));
    assert_eq!(found[0]["style"], json!({"kind": "item", "level": 1}));

    let found = one(&|d| {
        d[0]["runs"][0] = json!(["Boats leave ", "em"]);
        d[0]["runs"][1] = json!(["at noon"]);
    });
    assert_eq!(
        found[0]["marks"],
        json!([["add", "em", "Boats leave "], ["drop", "strong", "at noon"]])
    );
    // A word typed in a bold passage is bold too, which says nothing new.
    let found = one(&|d| d[0]["runs"][1] = json!(["at about noon", "strong"]));
    assert_eq!(found.len(), 1);
    assert!(found[0]["marks"].is_null(), "{found:?}");

    let found = one(&|d| d[0]["runs"][2]["note"]["runs"] = json!([["In winter only."]]));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["style"], json!({"kind": "note"}));
    // Without its reference, a footnote is gone.
    let found = one(&|d| drop(d[0]["runs"].as_array_mut().unwrap().remove(2)));
    assert_eq!(found.len(), 2);
    assert_eq!(found[1]["runs"], json!([["del", "In summer only."]]));

    let found = one(&|d| d[2]["rows"][1][1]["runs"] = json!([["7"]]));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["runs"], json!([["del", "6"], ["ins", "7"]]));
    let found = one(&|d| {
        let rows = d[2]["rows"].as_array_mut().unwrap();
        rows.insert(1, json!([cell("Student"), cell("9")]));
    });
    assert_eq!(found.len(), 3);
    assert_eq!(found[0]["size"], json!([[2, 2], [3, 2]]));
    let found = one(&|d| d[2]["rows"].as_array_mut().unwrap().swap(0, 1));
    assert_eq!(
        (found.len(), &found[0]["count"]),
        (1, &json!(2)),
        "{found:?}"
    );
    // The same cells in another shape are not the same table.
    let found = one(&|d| {
        let rows = d[2]["rows"].as_array().unwrap();
        d[2]["rows"] = json!([[rows[0][0], rows[0][1], rows[1][0], rows[1][1]]]);
    });
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["size"], json!([[2, 2], [1, 4]]));
}

#[test]
fn blocks_that_do_not_hold_together_are_refused() {
    let doc = vec![paragraph(&fresh(), "One")];
    let mut p = project(&doc);
    let run = |run: Value| {
        let mut block = paragraph(&fresh(), "");
        block["runs"] = json!([run]);
        block
    };
    let known = &doc[0]["id"];
    let note = || json!({"note": with(json!({"kind": "note"}), "n")});
    let mut nested = with(json!({"kind": "note"}), "n");
    nested["runs"] = json!([note()]);
    for wrong in [
        json!(null),
        json!([]),
        json!([known, known]),
        json!([paragraph("../../outline", "x")]),
        json!([paragraph("ABCDEF0123456789", "x")]),
        json!([with(json!({"kind": "picture"}), "x")]),
        json!([with(json!({"kind": "heading", "level": 9}), "x")]),
        json!([with(json!({"kind": "heading"}), "x")]),
        // Cells and notes never stand alone.
        json!([cell("x")]),
        json!([with(json!({"kind": "note"}), "x")]),
        json!([table(json!([]))]),
        json!([table(json!([[]]))]),
        json!([table(json!([[cell("a")], [cell("b"), cell("c")]]))]),
        json!([table(json!([[paragraph(&fresh(), "x")]]))]),
        json!([run(json!({"note": nested}))]),
        json!([run(json!(["x", "blink"]))]),
        json!([run(json!(["x", "link:javascript:alert(1)"]))]),
        json!([run(json!(["x", "link:file:///etc/passwd"]))]),
        json!([run(json!([
            "x",
            "link:https://a.org",
            "link:https://b.org"
        ]))]),
        json!([run(json!(["\u{fffc}"]))]),
        json!([run(json!(["two\nlines"]))]),
    ] {
        let answer = p.run(&json!({"do": "save", "doc": wrong}));
        assert_eq!(answer, json!({"error": "name"}), "{wrong}");
        assert_eq!(p.run(&json!({"do": "state"}))["doc"], json!(doc));
    }
}

/// Edit distinct blocks at random. The comparison must list each edit once and nothing else.
#[test]
fn a_comparison_gives_exactly_the_edits_made() {
    let mut n = 11u32;
    let mut dice = |max: usize| {
        n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (n >> 8) as usize % max
    };
    for round in 0..150 {
        let mut doc = Vec::new();
        for a in 0..3 + dice(4) {
            doc.push(article(&format!("Article number {a}")));
            for c in 0..1 + dice(5) {
                doc.push(match dice(5) {
                    0 => with(
                        json!({"kind": "item", "level": 1 + dice(4)}),
                        &format!("item {a} {c}"),
                    ),
                    1 => table(json!([[cell(&format!("cell {a} {c}")), cell("x")]])),
                    _ => paragraph(&fresh(), &format!("Clause {a} {c} applies.")),
                });
            }
        }
        let mut p = project(&doc);
        let old: Vec<Value> = doc.clone();
        let mut expected: BTreeMap<String, &str> = BTreeMap::new();
        for _ in 0..1 + dice(5) {
            let i = dice(doc.len());
            let id = doc[i]["id"].as_str().unwrap().to_owned();
            if expected.contains_key(&id) || doc[i]["kind"] == "table" {
                continue;
            }
            match dice(4) {
                0 => {
                    let text = line(&doc[i]) + " again";
                    doc[i]["runs"] = json!([[text]]);
                    expected.insert(id, "edit");
                }
                1 => {
                    doc[i]["runs"][0].as_array_mut().unwrap().push(json!("em"));
                    expected.insert(id, "mark");
                }
                2 => {
                    let new = paragraph(&fresh(), "Something new.");
                    expected.insert(new["id"].as_str().unwrap().into(), "new");
                    doc.insert(i, new);
                }
                _ if doc.len() > 2 => {
                    doc.remove(i);
                    expected.insert(id, "gone");
                }
                _ => {}
            }
        }
        // Then move one article with all it holds.
        let starts: Vec<_> = (0..doc.len())
            .filter(|&i| doc[i]["kind"] == "heading")
            .collect();
        let mut moved = Vec::new();
        if starts.len() > 2 && dice(2) == 0 {
            let part: Vec<_> = doc.drain(starts[0]..starts[1]).collect();
            moved.extend(part.iter().map(|b| b["id"].clone()));
            doc.extend(part);
        }
        let found = save(&mut p, &doc);
        let mut seen = BTreeMap::new();
        let mut moves = 0;
        for change in &found {
            moves += usize::from(change["moved"] == true);
            let runs = change["runs"].as_array().unwrap();
            let kind = match runs
                .iter()
                .map(|r| r[0].as_str().unwrap())
                .collect::<Vec<_>>()[..]
            {
                ["ins"] => "new",
                ["del"] => "gone",
                ["same"] if !change["marks"].is_null() => "mark",
                ["same"] => continue,
                _ => "edit",
            };
            seen.insert(change["id"].as_str().unwrap().to_owned(), kind);
        }
        assert_eq!(seen, expected, "round {round}: {found:?}");
        let kept = |b: &&Value| old.iter().any(|o| o["id"] == b["id"]);
        let stays = doc.iter().filter(kept).any(|b| !moved.contains(&b["id"]));
        let went = doc.iter().filter(kept).any(|b| moved.contains(&b["id"]));
        assert_eq!(
            moves,
            usize::from(stays && went),
            "round {round}: {found:?}"
        );
    }
}
