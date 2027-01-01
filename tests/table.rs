//! The comparison table: any versions side by side, and a final text that a person puts together.
use docgit_core::{
    formats::docx,
    project::Project,
    store::{Memory, Sqlite},
};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU64, Ordering};
mod common;
use common::{paragraph, text, write};
type P = Project<Memory>;

fn stamp(mut r: Value) -> Value {
    static N: AtomicU64 = AtomicU64::new(1);
    let n = N.fetch_add(1, Ordering::Relaxed);
    r["who"] = json!("Chair");
    r["time"] = json!(1700000000 + n);
    r["seed"] = json!(format!("{n:032x}"));
    r
}
fn project(body: &str) -> P {
    let request = json!({"title":"Agreement","message":"First","text":body});
    Project::create(Memory::default(), &stamp(request)).unwrap()
}
fn run(p: &mut P, r: Value) -> Value {
    let answer = p.run(&stamp(r.clone()));
    assert!(answer["error"].is_null(), "{r}: {answer}");
    answer
}
fn offer(p: &mut P, name: &str, body: &str) {
    run(p, json!({"do":"branch","branch":"main","name":name}));
    write(p, name, body);
    run(p, json!({"do":"prepare","branch":name}));
    run(p, json!({"do":"commit","branch":name,"message":name}));
}
fn at(branches: &[&str]) -> Value {
    (branches.iter())
        .map(|b| json!({"at":{"branch":b}, "name": b}))
        .collect()
}
fn table(p: &mut P, columns: &Value) -> Value {
    run(p, json!({"do":"table","columns":columns}))
}
/// The texts of each row, with `-` for an empty cell.
fn grid(answer: &Value) -> Vec<Vec<&str>> {
    let rows = answer["rows"].as_array().unwrap().iter();
    let cells = |r: &'_ Value| r["cells"].as_array().unwrap().len();
    rows.map(|r| {
        (0..cells(r))
            .map(|c| r["cells"][c]["text"].as_str().unwrap_or("-"))
            .collect()
    })
    .collect()
}
fn key(answer: &Value, row: usize) -> String {
    answer["rows"][row]["key"].as_str().unwrap().to_owned()
}

const START: &str = "Article 1 Scope\nThis agreement covers the river.\nArticle 2 Payment\nPay in 30 days.\nLate payment has a cost.";

#[test]
fn every_passage_has_a_row_and_additions_follow_the_one_before() {
    let mut p = project(START);
    offer(&mut p, "council", &START.replace("30", "45"));
    offer(
        &mut p,
        "assembly",
        &START.replace("cost.", "cost.\nBanks are told at once."),
    );
    let answer = table(&mut p, &at(&["main", "council", "assembly"]));
    let rows = grid(&answer);
    assert_eq!(rows.len(), 6);
    assert_eq!(rows[1], ["This agreement covers the river."; 3]);
    assert_eq!(
        rows[3],
        ["Pay in 30 days.", "Pay in 45 days.", "Pay in 30 days."]
    );
    assert_eq!(rows[5], ["-", "-", "Banks are told at once."]);
    // Titles are known by their words, also in a text without styles.
    let titles: Vec<_> = (0..6).map(|i| answer["rows"][i]["title"].clone()).collect();
    assert_eq!(json!(titles), json!([2, 0, 2, 0, 0, 0]));
    assert_eq!(answer["rows"][1]["cells"][1]["same"], true);
    assert_eq!(
        answer["rows"][3]["cells"][1]["runs"],
        json!([
            ["same", "Pay in "],
            ["del", "30"],
            ["ins", "45"],
            ["same", " days."]
        ])
    );
    assert!(answer["rows"][0]["cells"][0]["runs"].is_null());
}

#[test]
fn a_text_that_was_replaced_as_a_whole_keeps_its_passages_in_line() {
    // `write` gives the lines the IDs of the old ones in turn, as a paste can do.
    let mut p = project(START);
    let shorter = "Article 1 Scope\nArticle 2 Payment\nPay in 45 days.\nLate payment has a cost.";
    offer(&mut p, "council", shorter);
    let longer = START.replace("Article 2", "It has two parts.\nArticle 2");
    offer(&mut p, "assembly", &longer.replace("30", "60"));
    let answer = table(&mut p, &at(&["main", "council", "assembly"]));
    assert_eq!(
        grid(&answer),
        [
            ["Article 1 Scope"; 3],
            [
                "This agreement covers the river.",
                "-",
                "This agreement covers the river."
            ],
            ["-", "-", "It has two parts."],
            ["Article 2 Payment"; 3],
            ["Pay in 30 days.", "Pay in 45 days.", "Pay in 60 days."],
            ["Late payment has a cost."; 3],
        ]
    );
}

#[test]
fn a_column_can_be_a_commit_and_be_compared_with_the_one_before() {
    let mut p = project("Pay in 30 days.");
    let first = table(&mut p, &at(&["main"]))["at"][0]["commit"].clone();
    write(&mut p, "main", "Pay in 40 days.");
    run(&mut p, json!({"do":"prepare","branch":"main"}));
    run(
        &mut p,
        json!({"do":"commit","branch":"main","message":"40"}),
    );
    // What is typed and not committed shows too, and says so.
    write(&mut p, "main", "Pay in 50 days.");
    let columns = json!([
        {"at":{"commit":first}},
        {"at":{"branch":"main"}},
        {"at":{"commit":first},"against":"previous"},
        {"at":{"commit":first},"against":"none"},
    ]);
    let answer = table(&mut p, &columns);
    assert_eq!(grid(&answer)[0][1], "Pay in 50 days.");
    assert_eq!(answer["at"][1]["uncommitted"], true);
    let cells = &answer["rows"][0]["cells"];
    assert_eq!(cells[2]["runs"][1], json!(["del", "50"]));
    assert!(cells[3]["runs"].is_null() && cells[3]["same"].is_null());
}

#[test]
fn the_final_text_is_put_together_on_a_new_branch_or_the_same_one() {
    let mut p = project(START);
    offer(&mut p, "council", &START.replace("30", "45"));
    offer(
        &mut p,
        "assembly",
        &START.replace("cost.", "cost.\nBanks are told at once."),
    );
    let columns = at(&["main", "council", "assembly", "main"]);
    let answer = table(&mut p, &columns);
    let mut request = json!({"do":"settle","columns":columns,"token":answer["token"],
        "message":"Compromise","name":"compromise","picks":{
        (key(&answer, 1)): {"text":"This agreement covers the river and its banks.\nIt has no end."},
        (key(&answer, 3)): {"from": 1},
        (key(&answer, 4)): {"gone": true},
        (key(&answer, 5)): {"from": 2},
    }});
    let done = run(&mut p, request.clone());
    assert_eq!(done["branch"], "compromise");
    let expected = "Article 1 Scope\nThis agreement covers the river and its banks.\nIt has no end.\nArticle 2 Payment\nPay in 45 days.\nBanks are told at once.";
    assert_eq!(text(&done), expected);
    assert_eq!(
        text(&run(&mut p, json!({"do":"state","branch":"main"}))),
        START
    );
    // The passages are still the same ones, so the next table lines up.
    let next = table(&mut p, &at(&["main", "compromise"]));
    assert_eq!(grid(&next).len(), 7);
    assert_eq!(key(&next, 3), key(&answer, 2));

    // One undo takes the branch away.
    run(&mut p, json!({"do":"undo","branch":"main"}));
    assert_eq!(p.run(&stamp(request.clone()))["error"], Value::Null);

    // The same on the branch where the final text starts.
    let columns = at(&["main", "council", "compromise"]);
    let answer = table(&mut p, &columns);
    let title = key(&answer, 0);
    request["columns"] = columns;
    request["token"] = answer["token"].clone();
    request["picks"] = json!({title: {"text": "Article 1 Subject"}});
    request.as_object_mut().unwrap().remove("name");
    let done = run(&mut p, request.clone());
    assert_eq!(done["branch"], "compromise");
    assert_eq!(done["uncommitted"], false);
    assert!(
        text(&done).starts_with("Article 1 Subject\n"),
        "{}",
        text(&done)
    );
    // The table is not the one that was looked at any more.
    assert_eq!(p.run(&stamp(request))["error"], "moved");
}

#[test]
fn nothing_is_lost_or_hidden_when_the_final_text_cannot_be_written() {
    let mut p = project("One is here.\nTwo is there.");
    offer(&mut p, "other", "One is here.\nTwo is everywhere.");
    let columns = at(&["main", "other", "main"]);
    let answer = table(&mut p, &columns);
    let mut request = json!({"do":"settle","columns":columns,"token":answer["token"],
        "message":"Final","name":"final","picks":{}});
    assert_eq!(p.run(&stamp(request.clone()))["error"], "nothing");
    request["picks"] = json!({(key(&answer, 1)): {"from": 1}});
    request["name"] = json!("other");
    assert_eq!(p.run(&stamp(request.clone()))["error"], "exists");
    // What is typed on the branch would come along without a word.
    write(&mut p, "main", "One is here.\nTwo is there.\nThree");
    request["name"] = json!("final");
    let answer = table(&mut p, &columns);
    request["token"] = answer["token"].clone();
    assert_eq!(p.run(&stamp(request))["error"], "uncommitted");
}

#[test]
fn a_person_can_put_a_passage_on_another_row_or_on_its_own() {
    let mut p = project("The fee is due in March.\nAll records are public.");
    offer(
        &mut p,
        "other",
        "Payment happens every spring.\nAll records are public.",
    );
    let mut columns = at(&["main", "other"]);
    let answer = table(&mut p, &columns);
    let id = answer["rows"].as_array().unwrap().iter().find_map(|r| {
        (r["cells"][1]["text"] == "Payment happens every spring.")
            .then(|| r["cells"][1]["id"].clone())
    });
    let id = id.unwrap().as_str().unwrap().to_owned();
    let first = key(&answer, 0);
    columns[1]["links"] = json!({(id.clone()): first});
    assert_eq!(
        grid(&table(&mut p, &columns))[0],
        ["The fee is due in March.", "Payment happens every spring."]
    );
    columns[1]["links"] = json!({id: null});
    let apart = table(&mut p, &columns);
    assert_eq!(grid(&apart).len(), 3);
    assert_eq!(grid(&apart)[0], ["-", "Payment happens every spring."]);
}

#[test]
fn a_file_becomes_a_column_in_one_step() {
    let mut p = project(START);
    let source = table(&mut p, &at(&["main"]))["at"][0]["commit"].clone();
    let file = START.replace("30", "90");
    let request =
        json!({"do":"add","file":"council.txt","onto":"council","source":"council","from":source});
    let done = p.run_with(&stamp(request.clone()), file.as_bytes());
    assert_eq!(done["branch"], "main", "{done}");
    // It says what the reading found, for what a file loses on its way.
    assert_eq!(done["read"]["tracked"], false);
    assert!(done["read"]["found"].is_array());
    let rows = table(&mut p, &at(&["main", "council"]));
    assert_eq!(grid(&rows).len(), 5);
    assert_eq!(grid(&rows)[3][1], "Pay in 90 days.");
    // The same file again is the version that is already there.
    let again = p.run_with(&stamp(request), file.as_bytes());
    assert_eq!(again["already"], rows["at"][1]["commit"]);
}

#[test]
fn tables_of_the_text_are_taken_whole() {
    let mut p = project("Before");
    let mut state = run(&mut p, json!({"do":"state","branch":"main"}));
    let cell = |id: &str, line: &str| {
        let mut cell = paragraph(id, line);
        cell["kind"] = json!("cell");
        cell
    };
    let rows = |fee: &str| json!([[cell(&"a".repeat(16), "Fee"), cell(&"b".repeat(16), fee)]]);
    let doc = state["doc"].as_array_mut().unwrap();
    doc.push(json!({"id":"c".repeat(16),"kind":"table","rows":rows("10")}));
    let doc = state["doc"].clone();
    run(&mut p, json!({"do":"save","branch":"main","doc":doc}));
    run(&mut p, json!({"do":"prepare","branch":"main"}));
    run(
        &mut p,
        json!({"do":"commit","branch":"main","message":"Table"}),
    );
    run(
        &mut p,
        json!({"do":"branch","branch":"main","name":"other"}),
    );
    let mut doc = doc;
    doc[1]["rows"] = rows("12");
    run(&mut p, json!({"do":"save","branch":"other","doc":doc}));
    let columns = at(&["main", "other", "main"]);
    let answer = table(&mut p, &columns);
    assert_eq!(grid(&answer)[1], ["Fee | 10", "Fee | 12", "Fee | 10"]);
    assert_eq!(answer["rows"][1]["cells"][1]["fixed"], true);
    let done = run(
        &mut p,
        json!({"do":"settle","columns":columns,"token":answer["token"],
        "message":"Final","name":"final","picks":{(key(&answer, 1)): {"from":1}}}),
    );
    assert_eq!(done["doc"][1], doc[1]);
}

#[test]
fn the_copy_has_a_row_for_each_passage_and_the_choices() {
    let mut p = project(START);
    offer(&mut p, "council", &START.replace("30", "45"));
    let mut columns = at(&["main", "council", "main"]);
    columns[2]["name"] = json!("Final text");
    let answer = table(&mut p, &columns);
    let (pay, late) = (key(&answer, 3), key(&answer, 4));
    let mut sheet = json!({"columns":columns,"final":true,"marking":"eu","status":true,
        "picks":{(pay.clone()):{"text":"Pay in 40 days."}},
        "rows":{(pay.clone()):{"status":"green","note":"Trilogue"},(late):{"status":"red"}}});
    let mut copy =
        |sheet: &Value, format: &str| p.export(&json!({"format":format,"table":sheet})).unwrap();
    let word = docx::read(&copy(&sheet, "docx")).unwrap();
    let all = word.lines.join("\n");
    assert!(all.contains("3-COLUMN DOCUMENT"));
    assert!(all.contains("Green: the text can be deemed") && !all.contains("Amber:"));
    let table = word.blocks.iter().find(|b| !b.rows.is_empty()).unwrap();
    assert_eq!((table.rows.len(), table.rows[0].len()), (6, 5));
    let row: Vec<_> = table.rows[4].iter().map(|c| c.bare()).collect();
    assert_eq!(row[0], "4\u{2028}Article 2");
    assert_eq!(row[1], "Pay in 30 days.");
    assert_eq!(row[2], "Pay in 3045 days.");
    assert_eq!(row[3], "Pay in 3040 days.");
    assert_eq!(row[4], "Agreed\u{2028}Trilogue");
    // An unchanged cell is empty, and the final text is always there.
    assert_eq!(table.rows[2][2].bare(), "");
    assert_eq!(table.rows[2][3].bare(), "This agreement covers the river.");
    assert!(copy(&sheet, "pdf").starts_with(b"%PDF-"));
    // Whole articles, and only what a filter shows.
    sheet["whole"] = json!(true);
    sheet["fr"] = json!(true);
    let word = docx::read(&copy(&sheet, "docx")).unwrap();
    let table = word.blocks.iter().find(|b| !b.rows.is_empty()).unwrap();
    assert_eq!(table.rows.len(), 3);
    sheet["whole"] = json!(false);
    sheet["keys"] = json!([pay]);
    let word = docx::read(&copy(&sheet, "docx")).unwrap();
    let table = word.blocks.iter().find(|b| !b.rows.is_empty()).unwrap();
    assert_eq!(table.rows.len(), 2);
}

#[test]
fn the_table_is_kept_in_the_project_and_forgets_what_is_removed() {
    let file = std::env::temp_dir().join(format!("{}.docgit", common::fresh()));
    let request = json!({"title":"Agreement","message":"First","text":"The secret price is 90."});
    let mut p = Project::create(Sqlite::create(&file).unwrap(), &stamp(request)).unwrap();
    let kept = json!({"picks":{"abc":{"text":"Say The secret price is 90. twice"}},"columns":[]});
    let answer = p.run(&stamp(json!({"do":"arrange","table":kept})));
    assert_eq!(answer["table"], kept);
    drop(p);
    let mut p = Project::open(Sqlite::open(&file).unwrap()).unwrap();
    assert_eq!(p.run(&json!({"do":"arrange"}))["table"], kept);
    let mut ask = json!({"do":"cleanup","literal":"The secret price is 90.","dropUnused":true});
    let preview = p.run(&stamp(ask.clone()));
    assert_eq!(preview["matches"], 2, "{preview}");
    let time = stamp(json!({}));
    ask["confirm"] = preview["token"].clone();
    ask["time"] = time["time"].clone();
    ask["who"] = json!("Chair");
    let done = p.run(&ask);
    assert!(done["error"].is_null(), "{done}");
    let after = p.run(&json!({"do":"arrange"}))["table"].to_string();
    assert!(!after.contains("secret") && after.contains("█"), "{after}");
    drop(p);
    let raw = std::fs::read(&file).unwrap();
    assert!(!raw.windows(16).any(|w| w == b"The secret price"));
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn a_change_of_style_invalidates_only_the_affected_row() {
    let mut p = project("One\nTwo\nThree\nFour\nFive");
    offer(&mut p, "north", "One\nTwo\nThree\nFour\nFive north");
    offer(&mut p, "south", "One\nTwo south\nThree\nFour\nFive");
    let columns = at(&["main", "north", "south", "main"]);
    let before = table(&mut p, &columns);
    let mut doc = run(&mut p, json!({"do":"state","branch":"north"}))["doc"].clone();
    doc[2]["runs"] = json!([["Three", "strong"]]);
    run(&mut p, json!({"do":"save","branch":"north","doc":doc}));
    let after = table(&mut p, &columns);
    assert_eq!(grid(&before), grid(&after));
    for i in 0..5 {
        let first = &before["rows"][i]["revision"];
        assert!(first.is_string());
        assert_eq!(first != &after["rows"][i]["revision"], i == 2);
    }
}
