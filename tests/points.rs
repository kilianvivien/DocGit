use docgit_core::{
    document::Page,
    formats::docx,
    project::Project,
    store::{Error, Memory},
};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU64, Ordering};
mod common;
use common::{fresh, paragraph, text, write};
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
    Project::create(Memory::default(),&json!({"title":"Agreement","message":"First","text":body,"seed":"12345678901234567890123456789012","who":"Chair","time":1700000000})).unwrap()
}
fn run(p: &mut P, r: Value) -> Value {
    let answer = p.run(&stamp(r.clone()));
    assert!(answer["error"].is_null(), "{r}: {answer}");
    answer
}
fn branch(p: &mut P, name: &str) {
    run(p, json!({"do":"branch","name":name}));
}
fn commit(p: &mut P, name: &str) {
    run(p, json!({"do":"prepare","branch":name}));
    run(p, json!({"do":"commit","branch":name,"message":"Edit"}));
}
fn edit(p: &mut P, name: &str, body: &str) {
    write(p, name, body);
    commit(p, name);
}
fn panel(p: &mut P, name: &str) -> Value {
    run(p, json!({"do":"points","branch":name}))
}
fn preview(p: &mut P, name: &str, mut r: Value) -> Value {
    r["head"] = panel(p, name)["head"].clone();
    r["branch"] = json!(name);
    r["do"] = json!("negotiate");
    p.run(&stamp(r))
}
fn save(p: &mut P, name: &str, r: Value) -> Value {
    let result = preview(p, name, r.clone());
    assert!(result["error"].is_null(), "{r}: {result}");
    let saved = run(
        p,
        json!({"do":"finish","branch":name,"token":result["token"],"message":"Session"}),
    );
    assert_eq!(saved["doc"], result["doc"]);
    let points = panel(p, name);
    assert_eq!(points["points"], result["points"]);
    points
}
#[test]
fn the_pane_can_read_the_points_while_a_commit_is_previewed() {
    let mut p = project("Pay in 30 days");
    branch(&mut p, "council");
    edit(&mut p, "council", "Pay in 45 days");
    write(&mut p, "main", "Pay in 60 days");
    let commit = json!({"do":"commit","branch":"main","message":"Edit"});
    run(&mut p, json!({"do":"prepare","branch":"main"}));
    panel(&mut p, "main");
    run(&mut p, json!({"do":"differ","branch":"main"}));
    run(&mut p, commit.clone());
    // Anything that changes the text still ends the preview.
    write(&mut p, "main", "Pay in 90 days");
    run(&mut p, json!({"do":"prepare","branch":"main"}));
    write(&mut p, "main", "Pay in 10 days");
    assert_eq!(p.run(&stamp(commit))["error"], "moved");
}
#[test]
fn agreement_is_a_snapshot_and_a_parked_point_can_reopen() {
    let mut p = project("Pay in 30 days");
    for (name, days) in [("council", 45), ("assembly", 60)] {
        branch(&mut p, name);
        edit(&mut p, name, &format!("Pay in {days} days"));
    }
    let first = save(
        &mut p,
        "main",
        json!({"mode":"take","sources":["council","assembly"]}),
    );
    let key = &first["points"][0]["key"];
    assert_eq!(first["points"][0]["options"].as_array().unwrap().len(), 2);
    assert!(matches!(
        p.export(&stamp(json!({"branch":"main"}))),
        Err(Error::Unknown(_))
    ));
    let copy = p
        .export(&stamp(json!({"branch":"main","bracketed":true})))
        .unwrap();
    assert_eq!(
        docx::read(&copy).unwrap().lines,
        ["[Pay in 30 days] [Pay in 60 days] [Pay in 45 days]"]
    );
    let received = p.run_with(&json!({"do":"receive","file":"bracketed.docx"}), &copy);
    assert_eq!(received["from"], first["head"]);
    let checked = run(
        &mut p,
        json!({"do":"review","from":received["from"],"answers":[]}),
    );
    assert_eq!(checked["changes"], json!([]));
    branch(&mut p, "session1");
    save(
        &mut p,
        "main",
        json!({"mode":"parked","key":key,"reason":"Waiting"}),
    );
    save(&mut p, "main", json!({"mode":"open","key":key}));
    assert!(preview(&mut p, "main", json!({"mode":"agreed","key":key}))["error"].is_string());
    save(
        &mut p,
        "main",
        json!({"mode":"proposed","key":key,"selected":["council"]}),
    );
    save(
        &mut p,
        "main",
        json!({"mode":"agreed","key":key,"condition":"After signature"}),
    );
    let mut p = Project::open(p.into_store().into_backend()).unwrap();
    edit(&mut p, "council", "Pay in 50 days");
    let updated = save(&mut p, "main", json!({"mode":"take","sources":["council"]}));
    let d = &updated["points"][0]["decision"];
    assert_eq!(d["value"]["text"], "Pay in 45 days");
    assert_eq!(d["condition"], "After signature");
    assert_eq!(d["moved"], json!(["council"]));
    assert_eq!(panel(&mut p, "session1"), first);
    let bytes = p.export(&stamp(json!({"branch":"main"}))).unwrap();
    assert_eq!(docx::read(&bytes).unwrap().lines, ["Pay in 45 days"]);
    assert!(!String::from_utf8_lossy(&bytes).contains("After signature"));
    edit(&mut p, "council", "Pay in 30 days");
    let withdrawn = save(&mut p, "main", json!({"mode":"take","sources":["council"]}));
    assert_eq!(
        withdrawn["points"][0]["options"].as_array().unwrap().len(),
        1
    );
    assert_eq!(withdrawn["points"][0]["decision"]["state"], "agreed");
    assert_eq!(withdrawn["clauses"][0]["text"], "Pay in 45 days");
}
#[test]
fn six_sources_are_commutative_and_idempotent() {
    for mut seed in 71u64..83 {
        let mut p = project("Climate\nTransport\nEnergy");
        branch(&mut p, "other");
        let mut names = vec![];
        for i in 0..6 {
            let name = format!("party{i}");
            branch(&mut p, &name);
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            edit(
                &mut p,
                &name,
                &format!("Climate\nTransport {}\nEnergy {}", seed % 100, seed % 17),
            );
            names.push(name);
        }
        let all = json!({"mode":"take","sources":names});
        save(&mut p, "main", all.clone());
        for name in names.iter().rev() {
            save(&mut p, "other", json!({"mode":"take","sources":[name]}));
        }
        let head = p.store().branches().unwrap();
        let tree = |name: &str| p.store().commit_at(head[name]).unwrap().tree;
        assert_eq!(tree("main"), tree("other"));
        assert_eq!(preview(&mut p, "main", all)["error"], "nothing");
        assert_eq!(p.store().commit_at(head["main"]).unwrap().parents.len(), 7);
    }
}
#[test]
fn merge_open_decisions_and_disjoint_changes() {
    let mut p = project("Payment 30\nPrice 10");
    for (name, body) in [("a", "Payment 45\nPrice 10"), ("b", "Payment 60\nPrice 12")] {
        branch(&mut p, name);
        edit(&mut p, name, body);
    }
    let merged = save(&mut p, "main", json!({"mode":"merge","sources":["a","b"]}));
    assert_eq!(merged["clauses"][1]["text"], "Price 12");
    let key = &merged["points"][0]["key"];
    branch(&mut p, "idea");
    for (name, terms) in [("main", "45 calendar days"), ("idea", "60 working days")] {
        save(
            &mut p,
            name,
            json!({"mode":"proposed","key":key,"wording":terms}),
        );
        save(
            &mut p,
            name,
            json!({"mode":"approved","key":key,"reason":"vote"}),
        );
    }
    let result = save(&mut p, "main", json!({"mode":"merge","sources":["idea"]}));
    assert_eq!(
        result["points"][0]["conflicts"].as_array().unwrap().len(),
        2
    );
    assert!(result["points"][0]["decision"].is_null());
    assert_eq!(result["clauses"][0]["text"], "Payment 30");
}
#[test]
fn stale_preview_and_origins() {
    let mut p = project("Here");
    branch(&mut p, "a");
    edit(&mut p, "a", "There");
    let block = panel(&mut p, "main")["clauses"][0]["id"].clone();
    let origin = json!({"do":"origin","block":block});
    let first = run(&mut p, origin.clone());
    assert_eq!(first["other"].as_array().unwrap().len(), 1);
    let merge = json!({"mode":"merge","sources":["a"]});
    let result = preview(&mut p, "main", merge.clone());
    edit(&mut p, "a", "There again");
    assert_eq!(
        p.run(&stamp(
            json!({"do":"finish","message":"stale","token":result["token"]})
        ))["error"],
        "moved"
    );
    save(&mut p, "main", merge);
    assert!(run(&mut p, origin)["other"].as_array().unwrap().is_empty());
    let back = run(&mut p, json!({"do":"undo"}));
    assert_eq!(text(&back), "There again");
    assert_eq!(back["uncommitted"], true);
    assert_eq!(run(&mut p, json!({"do":"redo"}))["uncommitted"], false);
}
#[test]
fn ordered_additions_and_deletion_against_edit() {
    let mut p = project("Start\nEnd");
    for name in ["housing", "finance"] {
        branch(&mut p, name);
        let doc = run(&mut p, json!({"do":"state"}))["doc"].clone();
        run(
            &mut p,
            json!({"do":"save","branch":name,"doc":[doc[0],paragraph(&fresh(),name),doc[1]]}),
        );
        commit(&mut p, name);
    }
    let points = save(
        &mut p,
        "main",
        json!({"mode":"take","sources":["housing","finance"]}),
    );
    let key = &points["points"][0]["key"];
    save(
        &mut p,
        "main",
        json!({"mode":"proposed","key":key,"selected":["housing","finance"]}),
    );
    assert_eq!(
        text(&run(&mut p, json!({"do":"state"}))),
        "Start\nhousing\nfinance\nEnd"
    );
    save(&mut p, "main", json!({"mode":"open","key":key}));
    assert_eq!(text(&run(&mut p, json!({"do":"state"}))), "Start\nEnd");
    let mut p = project("First\nLast");
    branch(&mut p, "omit");
    edit(&mut p, "omit", "Last");
    edit(&mut p, "main", "Changed\nLast");
    let merged = save(&mut p, "main", json!({"mode":"merge","sources":["omit"]}));
    let point = &merged["points"][0];
    assert!(point["key"].as_str().unwrap().ends_with(".presence"));
    assert!(
        point["options"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["value"]["empty"] == true)
    );
    assert_eq!(merged["clauses"][0]["text"], "First");
}

#[test]
fn withdrawal_survives_a_merge_from_an_older_session() {
    let mut p = project("Initial");
    branch(&mut p, "reviewer");
    edit(&mut p, "reviewer", "Revised");
    let take = json!({"mode":"take","sources":["reviewer"]});
    save(&mut p, "main", take.clone());
    assert_eq!(run(&mut p, json!({"do":"undo"}))["uncommitted"], false);
    assert_eq!(panel(&mut p, "main")["points"], json!([]));
    run(&mut p, json!({"do":"redo"}));
    branch(&mut p, "older");
    edit(&mut p, "older", "Chair's idea");
    edit(&mut p, "reviewer", "Initial");
    assert_eq!(save(&mut p, "main", take)["points"], json!([]));
    let merged = save(&mut p, "main", json!({"mode":"merge","sources":["older"]}));
    assert_eq!(merged["points"], json!([]));
    assert_eq!(merged["clauses"][0]["text"], "Chair's idea");
}

#[test]
fn identical_changes_keep_both_parents() {
    let mut p = project("Initial");
    branch(&mut p, "other");
    for name in ["main", "other"] {
        edit(&mut p, name, "Same");
    }
    let merge = json!({"mode":"merge","sources":["other"]});
    let result = save(&mut p, "main", merge.clone());
    assert_eq!(result["points"], json!([]));
    let heads = p.store().branches().unwrap();
    let parents = p.store().commit_at(heads["main"]).unwrap().parents;
    assert_eq!(parents.len(), 2);
    assert_eq!(parents[1], heads["other"]);
    assert_eq!(preview(&mut p, "main", merge)["error"], "nothing");
}

#[test]
fn moving_and_styling_a_clause_preserves_an_independent_edit() {
    let mut p = project("Payment\nPrice\nDelivery");
    branch(&mut p, "layout");
    let mut doc = run(&mut p, json!({"do":"state"}))["doc"].clone();
    doc[0]["kind"] = json!("heading");
    doc[0]["level"] = json!(2);
    run(
        &mut p,
        json!({"do":"save","branch":"layout","doc":[doc[1],doc[2],doc[0]]}),
    );
    commit(&mut p, "layout");
    edit(&mut p, "main", "Payment 45\nPrice\nDelivery");
    let merged = save(&mut p, "main", json!({"mode":"merge","sources":["layout"]}));
    assert_eq!(merged["points"], json!([]));
    let state = run(&mut p, json!({"do":"state"}));
    assert_eq!(text(&state), "Price\nDelivery\nPayment 45");
    assert_eq!(state["doc"][2]["kind"], "heading");
}

#[test]
fn applying_every_change_reconstructs_the_other_document() {
    let mut seed = 451u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed >> 32
    };
    for _ in 0..32 {
        let mut p = project("A\nB\nC\nD\nE\nF");
        branch(&mut p, "edited");
        let initial = run(&mut p, json!({"do":"state"}));
        let mut blocks = initial["doc"].as_array().unwrap().clone();
        blocks.remove(next() as usize % 6);
        for i in 0..5 {
            blocks.swap(i, next() as usize % 5);
            if next() % 2 == 0 {
                blocks[i]["runs"] = json!([[format!("Rewritten {i}")]]);
            }
        }
        blocks.insert(next() as usize % 6, paragraph(&fresh(), "Extra"));
        run(&mut p, json!({"do":"save","branch":"edited","doc":blocks}));
        commit(&mut p, "edited");
        let merged = save(&mut p, "main", json!({"mode":"merge","sources":["edited"]}));
        assert_eq!(merged["points"], json!([]));
        assert_eq!(run(&mut p, json!({"do":"state"}))["doc"], json!(blocks));
    }
}

#[test]
fn returning_a_new_mandate_preserves_untouched_positions() {
    let initial = stamp(json!({"title":"River Marel","file":"proposal.md","message":"Start"}));
    let mut p = Project::from_document(
        Memory::default(),
        &initial,
        b"# Monitoring\n\nReport within 30 days\n\nAnnual review",
    )
    .unwrap();
    let from = panel(&mut p, "main")["head"].clone();
    for (i, copy) in [
        "# Monitoring\n\nReport within 40 days\n\nMonthly review",
        "# Monitoring\n\nReport within 45 days\n\nAnnual review",
    ]
    .iter()
    .enumerate()
    {
        let received = p.run_with(
            &json!({"do":"receive","file":"mandate.md"}),
            copy.as_bytes(),
        );
        assert!(received["error"].is_null(), "{received}");
        run(
            &mut p,
            json!({"do":"review","from":from,"onto":(i==1).then_some("council"),"answers":[]}),
        );
        run(
            &mut p,
            json!({"do":"import","source":"Council","onto":"council","message":"Mandate"}),
        );
        let result = save(&mut p, "main", json!({"mode":"take","sources":["council"]}));
        let choices = result["points"]
            .as_array()
            .unwrap()
            .iter()
            .map(|point| point["options"][0]["value"]["text"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(choices.len(), 2);
        assert!(choices.contains(&"Monthly review"));
        assert!(choices.contains(&["Report within 40 days", "Report within 45 days"][i]));
    }
}

#[test]
fn two_reviewers_move_payment_dispute_terms_and_correct_a_cell() {
    let mut p = project("Draft");
    let mut cell = paragraph(&fresh(), "10");
    cell["kind"] = json!("cell");
    let payment = paragraph(&fresh(), "Payment within 30 days");
    let table = json!({"id":fresh(),"kind":"table","rows":[[cell]]});
    let price = paragraph(&fresh(), "Price");
    let mut doc = json!([payment, price, table]);
    run(&mut p, json!({"do":"save","doc":doc}));
    commit(&mut p, "main");
    let sent = panel(&mut p, "main")["head"].clone();
    for name in ["reviewer1", "reviewer2"] {
        branch(&mut p, name);
    }
    doc[0]["runs"] = json!([["Payment within 45 days"]]);
    run(
        &mut p,
        json!({"do":"save","branch":"reviewer1","doc":[price,table,doc[0]]}),
    );
    commit(&mut p, "reviewer1");
    doc[0]["runs"] = json!([["Payment within 60 days"]]);
    doc[2]["rows"][0][0]["runs"] = json!([["12"]]);
    run(&mut p, json!({"do":"save","branch":"reviewer2","doc":doc}));
    commit(&mut p, "reviewer2");
    let result = save(
        &mut p,
        "main",
        json!({"mode":"merge","sources":["reviewer1","reviewer2"]}),
    );
    assert_eq!(result["points"].as_array().unwrap().len(), 1);
    let point = &result["points"][0];
    assert_eq!(point["options"].as_array().unwrap().len(), 3);
    assert_eq!(result["clauses"][1]["text"], "12");
    assert_eq!(result["clauses"][2]["text"], "Payment within 30 days");
    // Resume the conflict from disk-equivalent store state, without the preview.
    let mut p = Project::open(p.into_store().into_backend()).unwrap();
    assert_eq!(panel(&mut p, "main"), result);
    let resolved = save(
        &mut p,
        "main",
        json!({"mode":"proposed","key":point["key"],"wording":"Payment within 45 calendar days"}),
    );
    assert_eq!(
        resolved["clauses"][2]["text"],
        "Payment within 45 calendar days"
    );
    let agreed = save(
        &mut p,
        "main",
        json!({"mode":"agreed","key":point["key"],"condition":"Internal-Zebra-39"}),
    );
    assert!(agreed.to_string().contains("Internal-Zebra-39"));
    let clean = p.export(&stamp(json!({"branch":"main"}))).unwrap();
    let word = docx::read(&clean).unwrap();
    assert_eq!(
        word.lines,
        ["Price", "12", "Payment within 45 calendar days"]
    );
    assert!(word.remarks.is_empty());
    // Inspect even the parts the recipient does not see in the document body.
    use std::io::{Cursor, Read};
    let mut archive = zip::ZipArchive::new(Cursor::new(&clean)).unwrap();
    let marker = b"Internal-Zebra-39";
    for i in 0..archive.len() {
        let mut bytes = vec![];
        archive
            .by_index(i)
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        assert!(!bytes.windows(marker.len()).any(|w| w == marker));
    }
    let report = p.export(&json!({"branch":"main","format":"html","report":"comparison","since":sent,"french":true})).unwrap();
    let html = String::from_utf8(report).unwrap();
    assert!(html.contains("texte supprimé") && html.contains("calendar"));
    let original = p.export(&stamp(json!({"commit":sent}))).unwrap();
    assert_eq!(
        docx::read(&original).unwrap().lines,
        ["Payment within 30 days", "Price", "10"]
    );
}

#[test]
fn disagreeing_best_ancestors_keep_a_point_open() {
    let mut p = project("Draft");
    branch(&mut p, "right");
    edit(&mut p, "main", "Left text");
    branch(&mut p, "left_snapshot");
    edit(&mut p, "right", "Right text");
    save(&mut p, "main", json!({"mode":"merge","sources":["right"]}));
    save(
        &mut p,
        "right",
        json!({"mode":"merge","sources":["left_snapshot"]}),
    );
    let joined = save(&mut p, "main", json!({"mode":"merge","sources":["right"]}));
    assert_eq!(joined["points"].as_array().unwrap().len(), 1);
    let point = &joined["points"][0];
    assert!(point["decision"].is_null());
    for wording in ["Left text", "Right text"] {
        assert!(
            point["options"]
                .as_array()
                .unwrap()
                .iter()
                .any(|o| o["value"]["text"] == wording)
        );
    }
}

#[test]
fn five_departments_keep_three_additions_in_the_requested_order() {
    let mut p = project("Climate\nHomes 10");
    let names = ["Transport", "Housing", "Energy", "Finance", "Nature"];
    for (i, name) in names.iter().enumerate() {
        branch(&mut p, name);
        let mut doc = run(&mut p, json!({"do":"state"}))["doc"].clone();
        doc[1]["runs"] = json!([[format!("Homes {}", 20 + i)]]);
        if i < 3 {
            doc.as_array_mut()
                .unwrap()
                .insert(1, paragraph(&fresh(), &format!("Solar {name}")));
        }
        run(&mut p, json!({"do":"save","branch":name,"doc":doc}));
        commit(&mut p, name);
    }
    let result = save(&mut p, "main", json!({"mode":"take","sources":names}));
    let points = result["points"].as_array().unwrap();
    assert_eq!(points.len(), 2);
    let added = points
        .iter()
        .find(|pt| pt["key"].as_str().unwrap().starts_with("add-"))
        .unwrap();
    let key = &added["key"];
    save(
        &mut p,
        "main",
        json!({"mode":"proposed","key":key,"selected":["Energy","Transport","Housing"]}),
    );
    let approved = save(&mut p, "main", json!({"mode":"approved","key":key}));
    assert_eq!(
        text(&run(&mut p, json!({"do":"state"}))),
        "Climate\nSolar Energy\nSolar Transport\nSolar Housing\nHomes 10"
    );
    let homes = approved["points"]
        .as_array()
        .unwrap()
        .iter()
        .find(|pt| pt["key"] != *key)
        .unwrap();
    assert!(homes["decision"].is_null());
    assert_eq!(homes["options"].as_array().unwrap().len(), 5);
}

#[test]
fn shared_word_groups_and_landscape_receipt() {
    let mut p = project("Pay 30 days");
    for (name, terms) in [("A", "Pay 45 working days"), ("B", "Pay 60 days")] {
        branch(&mut p, name);
        edit(&mut p, name, terms);
    }
    let points = save(&mut p, "main", json!({"mode":"take","sources":["A","B"]}));
    for (i, option) in points["points"][0]["options"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        let text = points["points"][0]["groups"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| {
                format!(
                    "{}{}",
                    g["prefix"].as_str().unwrap(),
                    g["words"][i].as_str().unwrap()
                )
            })
            .collect::<String>();
        assert_eq!(text, option["value"]["text"]);
    }
    let first = save(&mut p, "main", json!({"mode":"close-session"}));
    let bytes = p
        .export(&stamp(
            json!({"branch":"main","columns":{"sources":["B","A"]}}),
        ))
        .unwrap();
    let word = docx::read(&bytes).unwrap();
    use std::io::{Cursor, Read};
    let mut archive = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let mut body = String::new();
    archive
        .by_name("word/document.xml")
        .unwrap()
        .read_to_string(&mut body)
        .unwrap();
    assert!(body.contains(r#"w:orient="landscape""#));
    assert!(body.contains("223D60") && body.contains("145D55") && body.contains("tblHeader"));
    assert!(word.blocks[0].rows[0][0].layout.column < word.blocks[0].rows[0][1].layout.column);
    assert_eq!(word.blocks[0].rows.len(), 2);
    let pdf = p
        .export(&stamp(
            json!({"branch":"main","format":"pdf","columns":{"sources":["B","A"]}}),
        ))
        .unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    assert_eq!(word.lines[2], "B");
    let received = p.run_with(&json!({"do":"receive","file":"table.docx"}), &bytes);
    assert_eq!(received["from"], first["head"]);
    let checked = run(
        &mut p,
        json!({"do":"review","from":received["from"],"answers":[]}),
    );
    assert_eq!(checked["changes"], json!([]));
    let next = save(
        &mut p,
        "main",
        json!({"mode":"parked","key":first["points"][0]["key"],"reason":"private"}),
    );
    assert_eq!(next["last"], first["head"]);
    assert_eq!(next["changed"], json!([]));
}
#[test]
fn partial_commit_leaves_unchecked_text_in_the_working_copy() {
    let mut p = project("First\nLast");
    write(&mut p, "main", "First edited\nLast edited");
    let review = run(&mut p, json!({"do":"prepare","select":true}));
    let state = run(
        &mut p,
        json!({"do":"commit","message":"First only","head":review["head"],"exclude":[review["changes"][1]["id"]]}),
    );
    assert_eq!(text(&state), "First edited\nLast edited");
    assert_eq!(state["uncommitted"], true);
    let at = panel(&mut p, "main")["head"].clone();
    assert_eq!(
        text(&run(&mut p, json!({"do":"read","commit":at}))),
        "First edited\nLast"
    );
    assert_eq!(
        text(&run(&mut p, json!({"do":"undo"}))),
        "First edited\nLast edited"
    );
}

#[test]
fn a_branch_starts_from_what_was_chosen_in_a_review() {
    let mut p = project("First\nLast");
    let from = panel(&mut p, "main")["head"].clone();
    edit(&mut p, "main", "First edited\nLast edited\nAdded");
    let to = panel(&mut p, "main")["head"].clone();
    let sides = json!({"from": {"commit": from}, "to": {"commit": to}});
    let mut ask = sides.clone();
    ask["do"] = json!("compare");
    ask["select"] = json!(true);
    let review = run(&mut p, ask);
    let last = &review["changes"][1]["id"];
    assert_eq!(review["common"].as_array().unwrap().len(), 2);

    let mut ask = sides.clone();
    ask["do"] = json!("choose");
    ask["name"] = json!("chosen");
    ask["message"] = json!("Only some");
    ask["exclude"] = json!([last]);
    let state = run(&mut p, ask.clone());
    assert_eq!(state["branch"], "chosen");
    assert_eq!(text(&state), "First edited\nLast\nAdded");
    assert_eq!(state["history"][1]["id"], from);
    // Both sides stay as they were.
    for (id, words) in [
        (&from, "First\nLast"),
        (&to, "First edited\nLast edited\nAdded"),
    ] {
        assert_eq!(text(&run(&mut p, json!({"do":"read","commit":id}))), words);
    }
    // One step to undo, for the branch and its commit.
    run(&mut p, json!({"do":"undo","branch":"main"}));
    let state = run(&mut p, json!({"do":"state","branch":"main"}));
    assert!(!state["branches"].to_string().contains("chosen"));

    // Leaving everything out makes no branch, and a name is used once.
    ask["exclude"] = json!([review["changes"][0]["id"], last, "structure"]);
    assert_eq!(p.run(&stamp(ask.clone()))["error"], "nothing");
    ask["name"] = json!("main");
    ask["exclude"] = json!([]);
    assert!(!p.run(&stamp(ask))["error"].is_null());
}

#[test]
fn three_sessions_with_word_and_writer_mandates_and_a_late_return() {
    use docgit_core::{
        document::{Block, Style},
        formats::export,
    };
    let mut p = project("River Marel\nReport within 30 days\nAnnual review");
    let start = panel(&mut p, "main")["head"].clone();
    let mandate = |p: &mut P, source: &str, days: u32, review: &str, from: &Value, known: bool| {
        let blocks = ["River Marel", &format!("Report within {days} days"), review]
            .map(|s| Block::new(fresh(), Style::Paragraph, s));
        let (name, file) = if source == "Assembly" {
            (
                "mandate.odt",
                docgit_core::formats::odt::write(&blocks, &Default::default(), &[], None)
                    .unwrap()
                    .unwrap(),
            )
        } else {
            (
                "mandate.docx",
                export::clean(&blocks, &Page::default()).unwrap(),
            )
        };
        let reply = p.run_with(&json!({"do":"receive","file":name}), &file);
        assert!(reply["error"].is_null());
        run(
            p,
            json!({"do":"review","from":from,"onto":known.then_some(source),"answers":[]}),
        );
        run(
            p,
            json!({"do":"import","source":source,"onto":source,"message":"Mandate"}),
        );
    };
    mandate(&mut p, "Council", 40, "Monthly review", &start, false);
    mandate(&mut p, "Assembly", 60, "Annual review", &start, false);
    let joint = save(
        &mut p,
        "main",
        json!({"mode":"take","sources":["Council","Assembly"]}),
    );
    let key = &joint["points"][0]["key"];
    save(
        &mut p,
        "main",
        json!({"mode":"proposed","key":key,"wording":"Report within 35 days"}),
    );
    let first = save(&mut p, "main", json!({"mode":"close-session"}));
    mandate(&mut p, "Council", 45, "Monthly review", &start, true);
    let update = save(&mut p, "main", json!({"mode":"take","sources":["Council"]}));
    assert_eq!(update["changed"], json!([key]));
    save(
        &mut p,
        "main",
        json!({"mode":"proposed","key":key,"wording":"Report within 45 calendar days"}),
    );
    save(
        &mut p,
        "main",
        json!({"mode":"agreed","key":key,"condition":"Private condition"}),
    );
    save(&mut p, "main", json!({"mode":"close-session"}));
    // Late mandate against session one, withdrawing the concession on the period.
    mandate(
        &mut p,
        "Council",
        30,
        "Quarterly review",
        &first["head"],
        true,
    );
    let late = save(&mut p, "main", json!({"mode":"take","sources":["Council"]}));
    assert_eq!(late["points"][0]["decision"]["moved"], json!(["Council"]));
    assert_eq!(late["points"][0]["options"].as_array().unwrap().len(), 1);
    let third = save(&mut p, "main", json!({"mode":"close-session"}));
    let mut p = Project::open(p.into_store().into_backend()).unwrap();
    assert_eq!(panel(&mut p, "main"), third);
    let file = p
        .export(&stamp(
            json!({"branch":"main","columns":{"sources":["Assembly","Council"],"fr":true}}),
        ))
        .unwrap();
    let mut table = docx::read(&file).unwrap();
    assert!(!table.lines.join(" ").contains("Private condition"));
    // The colours of an exported cell cover its old words only.
    let rewrite = |cell: &mut Block, text: &str| {
        for mark in cell.marks().into_iter().flatten().collect::<Vec<_>>() {
            cell.unmark(&mark);
        }
        cell.text = text.into();
    };
    rewrite(&mut table.blocks[0].rows[1][4], "Report within 50 days");
    let mut conflicting = table.blocks.clone();
    rewrite(&mut conflicting[0].rows[1][2], "Report within 15 days");
    let ambiguous = export::table(&conflicting, &wide()).unwrap();
    let receipt = p.run_with(&json!({"do":"receive","file":"two-cells.docx"}), &ambiguous);
    assert_eq!(
        p.run(&stamp(
            json!({"do":"review","from":receipt["from"],"answers":[]})
        ))["error"],
        "tableEdit"
    );
    assert_eq!(panel(&mut p, "main"), third);
    let edited = export::table(&table.blocks, &wide()).unwrap();
    let answer = p.run_with(&json!({"do":"receive","file":"table.docx"}), &edited);
    assert_eq!(answer["from"], third["head"]);
    let review = run(
        &mut p,
        json!({"do":"review","from":answer["from"],"answers":[]}),
    );
    assert_eq!(review["changes"].as_array().unwrap().len(), 1);
    run(
        &mut p,
        json!({"do":"import","source":"Reader","onto":"reader","message":"Table"}),
    );
    let next = save(&mut p, "main", json!({"mode":"take","sources":["reader"]}));
    assert_eq!(next["clauses"][1]["text"], "Report within 45 calendar days");
    assert_eq!(
        next["points"][0]["options"][1]["value"]["text"],
        "Report within 50 days"
    );
}

#[test]
fn three_separate_contributions_become_one_approved_chapter() {
    let mut p = project("Regional Climate Plan\nEnergy");
    let from = panel(&mut p, "main")["head"].clone();
    let names = ["Transport", "Housing", "Nature"];
    for name in names {
        let chapter = format!("Solar power for {name}");
        let received = p.run_with(
            &json!({"do":"receive","file":"chapter.md"}),
            chapter.as_bytes(),
        );
        assert!(received["error"].is_null());
        run(&mut p, json!({"do":"outline","from":from}));
        run(
            &mut p,
            json!({"do":"contribute","from":from,"onto":name,"source":name,"message":"Placed","receivedMessage":"Original","placements":[2]}),
        );
    }
    let joined = save(&mut p, "main", json!({"mode":"take","sources":names}));
    let key = &joined["points"][0]["key"];
    save(
        &mut p,
        "main",
        json!({"mode":"proposed","key":key,"selected":names}),
    );
    save(&mut p, "main", json!({"mode":"approved","key":key}));
    let file = p.export(&stamp(json!({"branch":"main"}))).unwrap();
    assert_eq!(
        docx::read(&file).unwrap().lines[2..],
        names.map(|name| format!("Solar power for {name}"))
    );
}

#[test]
fn wordings_from_the_table_are_one_commit_and_keep_reasons() {
    let mut p = project("Pay in 30 days\nDeliver in May");
    branch(&mut p, "council");
    edit(&mut p, "council", "Pay in 45 days\nDeliver in June");
    let first = save(&mut p, "main", json!({"mode":"take","sources":["council"]}));
    let keys: Vec<_> = (first["points"].as_array().unwrap().iter())
        .map(|point| point["key"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(keys.len(), 2);
    save(
        &mut p,
        "main",
        json!({"mode":"proposed","key":keys[0],"selected":["council"],"reason":"Budget"}),
    );
    let history = |p: &mut P| {
        let state = run(p, json!({"do":"state"}));
        state["history"].as_array().unwrap().len()
    };
    let before = history(&mut p);
    // One wrong wording refuses them all.
    let wrong = json!({"mode":"proposed","wordings":{&keys[0]:"One",&keys[1]:" "}});
    assert!(preview(&mut p, "main", wrong)["error"].is_string());
    let both = json!({"mode":"proposed","wordings":{&keys[0]:"One",&keys[1]:"Two"}});
    let saved = save(&mut p, "main", both);
    assert_eq!(history(&mut p), before + 1);
    let points = saved["points"].as_array().unwrap();
    assert!(points.iter().all(|x| x["decision"]["state"] == "proposed"));
    assert_eq!(points[0]["decision"]["reason"], "Budget");
}

#[test]
fn branches_are_compared_without_making_points() {
    let mut p = project("Pay in 30 days\nShips sail");
    let alone = run(&mut p, json!({"do":"differ"}));
    assert_eq!(alone["points"], json!([]));
    assert_eq!(alone["same"], json!(["main"]));
    branch(&mut p, "council");
    edit(&mut p, "council", "Pay in 45 days\nShips sail");
    branch(&mut p, "assembly");
    edit(
        &mut p,
        "assembly",
        "Pay in 60 days\nShips sail\nNo ship sails at night",
    );
    let before = run(&mut p, json!({"do":"state"}));
    // It says the same wherever it is asked, and starts from the version all share.
    for name in ["main", "council", "assembly"] {
        let live = run(&mut p, json!({"do":"differ","branch":name}));
        assert_eq!(live["sources"], json!(["assembly", "council"]));
        assert_eq!(live["same"], json!(["main"]));
        let points = live["points"].as_array().unwrap();
        assert_eq!(points.len(), 2);
        assert_eq!(points[0]["base"]["text"], "Pay in 30 days");
        let values: Vec<_> = (points[0]["options"].as_array().unwrap().iter())
            .map(|o| {
                (
                    o["source"].as_str().unwrap(),
                    o["value"]["text"].as_str().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            values,
            [
                ("assembly", "Pay in 60 days"),
                ("council", "Pay in 45 days")
            ]
        );
        assert_eq!(points[1]["options"].as_array().unwrap().len(), 1);
        assert_eq!(panel(&mut p, name)["points"], json!([]));
    }
    assert_eq!(
        run(&mut p, json!({"do":"state"}))["history"],
        before["history"]
    );
}

fn wide() -> Page {
    Page {
        landscape: true,
        margins: [720; 4],
        ..Page::default()
    }
}

#[test]
fn the_lines_and_the_joined_cells_of_a_table_merge_with_edits_of_its_text() {
    let cell = |text: &str| {
        let mut cell = paragraph(&fresh(), text);
        cell["kind"] = json!("cell");
        cell
    };
    let start = |p: &mut P| {
        let rows = json!([[cell("Lot"), cell("Price")], [cell("Boat"), cell("30")]]);
        let table = json!({"id": fresh(), "kind": "table", "rows": rows});
        let doc = json!([paragraph(&fresh(), "Prices"), table]);
        run(p, json!({"do":"save","branch":"main","doc":doc}));
        commit(p, "main");
        branch(p, "other");
        doc
    };
    let keep = |p: &mut P, name: &str, doc: &Value| {
        run(p, json!({"do":"save","branch":name,"doc":doc}));
        commit(p, name);
    };
    // Here the lines around the cells go, and there a price changes.
    let mut p = project("Prices");
    let doc = start(&mut p);
    let mut bare = doc.clone();
    bare[1]["bare"] = json!(true);
    keep(&mut p, "other", &bare);
    let mut dear = doc;
    dear[1]["rows"][1][1]["runs"] = json!([["45"]]);
    keep(&mut p, "main", &dear);
    let merged = save(&mut p, "main", json!({"mode":"merge","sources":["other"]}));
    assert_eq!(merged["points"], json!([]));
    let after = run(&mut p, json!({"do":"state","branch":"main"}));
    dear[1]["bare"] = json!(true);
    assert_eq!(after["doc"], dear);

    // Cells that are joined on both sides, but not in the same way, are a choice.
    let mut p = project("Prices");
    let doc = start(&mut p);
    let mut wide = doc.clone();
    wide[1]["rows"][1][0]["runs"] = json!([["Boat 30"]]);
    wide[1]["rows"][1][1] =
        json!({"id": doc[1]["rows"][1][1]["id"], "kind": "cell", "runs": [], "join": "left"});
    keep(&mut p, "other", &wide);
    let mut tall = doc;
    tall[1]["rows"][1][0] =
        json!({"id": tall[1]["rows"][1][0]["id"], "kind": "cell", "runs": [], "join": "up"});
    keep(&mut p, "main", &tall);
    let merged = save(&mut p, "main", json!({"mode":"merge","sources":["other"]}));
    assert_eq!(merged["points"].as_array().unwrap().len(), 1);
}

#[test]
fn one_change_keeps_its_source_without_merging() {
    let mut p = project("Pay 30\nReturn 10");
    branch(&mut p, "a");
    edit(&mut p, "a", "Pay 45\nReturn 15");
    let live = run(&mut p, json!({"do":"differ"}));
    let pos = &live["points"][0];
    let version = &pos["options"][0]["commit"];
    let next = save(
        &mut p,
        "main",
        json!({"mode":"pick","source":"a","key":pos["key"],"version":version}),
    );
    assert_eq!(text(&next), "Pay 45\nReturn 10");
    let head = p.store().branches().unwrap()["main"];
    let c = p.store().commit_at(head).unwrap();
    assert_eq!(c.parents.len(), 1);
    assert!(c.message.contains(version.as_str().unwrap()));
}
#[test]
fn ordered_series_is_atomic() {
    let mut p = project("Pay 30");
    let head = panel(&mut p, "main")["head"].clone();
    let req = stamp(
        json!({"do":"series","head":head,"onto":"versions","source":"Author","versions":[{"file":"b.md","size":6},{"file":"a.md","size":6}]}),
    );
    assert!(p.run_with(&req, b"Pay 40Pay")["error"].is_string());
    assert_eq!(p.store().branches().unwrap().len(), 1);
    let reply = p.run_with(&req, b"Pay 40Pay 50");
    assert_eq!(text(&reply), "Pay 30");
    let versions = run(&mut p, json!({"do":"state","branch":"versions"}));
    assert_eq!(text(&versions), "Pay 50");
    assert_eq!(versions["history"].as_array().unwrap().len(), 3);
    assert_eq!(
        p.original(&json!({"commit":versions["history"][1]["id"]}))
            .unwrap(),
        b"Pay 40"
    );
}

#[test]
fn static_reports_escape_text() {
    let mut p = project("Début");
    let from = panel(&mut p, "main")["head"].clone();
    edit(&mut p, "main", "<script>alert(1)</script>");
    for kind in ["comparison", "session", "sources"] {
        let file = p
            .export(
                &json!({"branch":"main","format":"html","report":kind,"since":from,"french":true}),
            )
            .unwrap();
        let html = String::from_utf8(file).unwrap();
        assert!(html.contains("texte supprimé"));
        assert!(!html.contains("<script>"));
        if kind != "session" {
            assert!(html.contains("&lt;script&gt;"));
        }
    }
}

#[test]
fn a_report_names_versions_and_says_what_it_leaves_out() {
    let mut p = project("Before");
    let from = panel(&mut p, "main")["head"].clone();
    edit(&mut p, "main", "Before\nAn added line");
    let ask = json!({"branch":"main","format":"html","report":"comparison","since":from});
    let bare = String::from_utf8(p.export(&ask).unwrap()).unwrap();
    assert!(bare.contains("Comments are left out of this report."));
    assert!(bare.contains("<h2>Beginning · Added</h2>"), "{bare}");
    // A version is named by its message, and not by its whole ID.
    assert!(!bare.contains(from.as_str().unwrap()));

    let state = p.run(&json!({"do": "state", "branch": "main"}));
    let id = state["doc"][0]["id"].clone();
    let place = json!({"block": id, "from": 0, "to": 6});
    let said = p.run(&stamp(json!({"do": "discuss", "branch": "main", "act": "start", "text": "Why <this>?", "places": [place]})));
    assert!(said["error"].is_null(), "{said}");
    commit(&mut p, "main");
    let mut full = ask.clone();
    full["comments"] = json!(true);
    let full = String::from_utf8(p.export(&full).unwrap()).unwrap();
    assert!(full.contains("Complete report"));
    assert!(full.contains("<blockquote>Before</blockquote>"), "{full}");
    assert!(full.contains("Why &lt;this&gt;?"));
    let bare = String::from_utf8(p.export(&ask).unwrap()).unwrap();
    assert!(!bare.contains("Why"));
}

#[test]
fn six_parties_with_two_hundred_open_points() {
    let wording = |party: usize| {
        (0..200)
            .map(|i| format!("Clause {i} — payment in {} days", 30 + party))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let mut p = project(&wording(0));
    let names: Vec<_> = (1..=6)
        .map(|party| {
            let name = format!("party-{party}");
            branch(&mut p, &name);
            edit(&mut p, &name, &wording(party));
            name
        })
        .collect();
    let result = save(&mut p, "main", json!({"mode":"take","sources":names}));
    let points = result["points"].as_array().unwrap();
    assert_eq!(points.len(), 200);
    assert!(
        points
            .iter()
            .all(|pt| pt["decision"].is_null() && pt["options"].as_array().unwrap().len() == 6)
    );
}

#[test]
fn minutes_keep_every_committed_state_and_no_uncommitted_wording() {
    let mut p = project("Pay in 30 days");
    branch(&mut p, "council");
    edit(&mut p, "council", "Pay in 45 days");
    let start = save(&mut p, "main", json!({"mode":"take","sources":["council"]}));
    let key = &start["points"][0]["key"];
    save(
        &mut p,
        "main",
        json!({"mode":"proposed","key":key,"selected":["council"]}),
    );
    let agreed = save(
        &mut p,
        "main",
        json!({"mode":"agreed","key":key,"condition":"After signature"}),
    );
    let reopened = save(&mut p, "main", json!({"mode":"open","key":key}));
    let parked = save(
        &mut p,
        "main",
        json!({"mode":"parked","key":key,"reason":"Waiting"}),
    );
    for (state, version) in [
        ("agreed", &agreed),
        ("open", &reopened),
        ("parked", &parked),
    ] {
        let reply = run(
            &mut p,
            json!({"do":"snapshot","kind":"minutes","commit":version["head"]}),
        );
        let item = &reply["points"][0];
        assert_eq!(item["state"], state);
        assert_eq!(item["key"], *key);
        assert_eq!(item["condition"] == "After signature", state == "agreed");
        assert_eq!(item["reason"] == "Waiting", state == "parked");
    }
    let found = run(
        &mut p,
        json!({"do":"snapshot","kind":"passages","commit":agreed["head"],"query":"PAY IN 45"}),
    );
    assert_eq!(found["rows"][0]["text"], "Pay in 45 days");
    assert!(p.run(&json!({"do":"snapshot","kind":"minutes","commit":"bad"}))["error"].is_string());
}
