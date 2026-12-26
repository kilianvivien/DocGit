//! Discussions: they follow their words, or say that they lost them.
use docgit_core::{project::Project, store::Memory};
use serde_json::{Value, json};
mod common;
use common::fresh;

type P = Project<Memory>;

fn ask(p: &mut P, mut request: Value) -> Value {
    use std::sync::atomic::{AtomicI64, Ordering::Relaxed};
    static TIME: AtomicI64 = AtomicI64::new(1);
    let time = TIME.fetch_add(1, Relaxed);
    if request["who"].is_null() {
        request["who"] = json!("Chair");
    }
    request["time"] = json!(1700000000 + time);
    request["seed"] = json!(format!("{time:032x}"));
    p.run(&request)
}
fn run(p: &mut P, request: Value) -> Value {
    let answer = ask(p, request.clone());
    assert!(answer["error"].is_null(), "{request}: {answer}");
    answer
}
fn project(text: &str) -> P {
    let first = json!({"title": "Pact", "text": text, "message": "First", "who": "Chair",
        "time": 1700000000, "seed": format!("{:032x}", 0)});
    Project::create(Memory::default(), &first).unwrap()
}
fn doc(p: &mut P, branch: &str) -> Value {
    run(p, json!({"do": "state", "branch": branch}))["doc"].clone()
}
fn text(doc: &Value, at: usize) -> String {
    let runs = doc[at]["runs"].as_array().unwrap();
    runs.iter().map(|r| r[0].as_str().unwrap_or("")).collect()
}
fn save(p: &mut P, branch: &str, doc: &Value) -> Value {
    run(p, json!({"do": "save", "branch": branch, "doc": doc}))
}
fn write(p: &mut P, branch: &str, at: usize, words: &str) -> Value {
    let mut now = doc(p, branch);
    now[at]["runs"] = json!([[words]]);
    save(p, branch, &now)
}
fn commit(p: &mut P, branch: &str) {
    run(p, json!({"do": "prepare", "branch": branch}));
    run(
        p,
        json!({"do": "commit", "branch": branch, "message": "Edit"}),
    );
}
/// Comment on the nth time that a block says these words.
fn place(doc: &Value, at: usize, words: &str, nth: usize) -> Value {
    let line = text(doc, at);
    let byte = line.match_indices(words).nth(nth).unwrap().0;
    let from = line[..byte].chars().count();
    json!([{"block": doc[at]["id"], "from": from, "to": from + words.chars().count()}])
}
fn comment(p: &mut P, branch: &str, places: &Value, words: &str) -> String {
    let request =
        json!({"do": "discuss", "act": "start", "branch": branch, "places": places, "text": words});
    let all = run(p, request)["comments"].clone();
    let all = all.as_array().unwrap();
    let new = all.iter().find(|t| t["events"][0]["text"] == words);
    new.unwrap()["id"].as_str().unwrap().to_owned()
}
fn thread(p: &mut P, branch: &str, id: &str) -> Value {
    let state = run(p, json!({"do": "state", "branch": branch}));
    let all = state["comments"].as_array().cloned().unwrap_or_default();
    all.into_iter()
        .find(|t| t["id"] == id)
        .unwrap_or(Value::Null)
}
/// Where it is: the block and the words.
fn at(p: &mut P, branch: &str, id: &str) -> Option<(usize, String)> {
    let now = doc(p, branch);
    let place = thread(p, branch, id)["places"][0].clone();
    let block = now
        .as_array()
        .unwrap()
        .iter()
        .position(|b| b["id"] == place["block"])?;
    let (from, to) = (
        place["from"].as_u64()? as usize,
        place["to"].as_u64()? as usize,
    );
    let words = text(&now, block)
        .chars()
        .skip(from)
        .take(to - from)
        .collect();
    Some((block, words))
}
fn is(words: &str, block: usize) -> Option<(usize, String)> {
    Some((block, words.to_owned()))
}

const TWICE: &str = "Payment is due in 30 days after delivery.";

#[test]
fn a_comment_follows_the_second_of_two_equal_phrases() {
    let mut p = project(&format!("First\n{TWICE}\nSecond\n{TWICE}\nEnd"));
    let start = doc(&mut p, "main");
    let id = comment(
        &mut p,
        "main",
        &place(&start, 3, "30 days", 0),
        "Calendar days?",
    );
    // Its section moves, and the first phrase is edited.
    let mut now = start.clone();
    let moved = now
        .as_array_mut()
        .unwrap()
        .splice(2..4, [])
        .collect::<Vec<_>>();
    now.as_array_mut().unwrap().splice(0..0, moved);
    save(&mut p, "main", &now);
    write(
        &mut p,
        "main",
        3,
        "Payment is due in 45 days after delivery.",
    );
    assert_eq!(at(&mut p, "main", &id), is("30 days", 1));
    commit(&mut p, "main");
    // Opened again.
    let mut p = Project::open(p.into_store().into_backend()).unwrap();
    assert_eq!(at(&mut p, "main", &id), is("30 days", 1));
    // Without its paragraph, the other one is not taken for it, not even when it reads the same.
    let mut now = doc(&mut p, "main");
    let gone = now.as_array_mut().unwrap().remove(1);
    save(&mut p, "main", &now);
    write(&mut p, "main", 2, TWICE);
    let lost = thread(&mut p, "main", &id);
    assert_eq!(
        (&lost["lost"], &lost["quote"]),
        (&json!(true), &json!("30 days"))
    );
    // Pasted later, with an ID of its own, it is found again.
    let mut now = doc(&mut p, "main");
    let mut again = gone.clone();
    again["id"] = json!(fresh());
    now.as_array_mut().unwrap().push(again);
    save(&mut p, "main", &now);
    assert_eq!(at(&mut p, "main", &id), is("30 days", 4));
}

#[test]
fn a_comment_keeps_to_its_words_in_an_edited_paragraph() {
    let line = "We pay 30 days after delivery and 30 days after receipt.";
    let mut p = project(line);
    let start = doc(&mut p, "main");
    let id = comment(&mut p, "main", &place(&start, 0, "30 days", 1), "Why?");
    for (now, words) in [
        (
            "In May we pay 30 days after delivery and 30 days after receipt.",
            Some("30 days"),
        ),
        (
            "We pay 45 weeks after delivery and 30 days after receipt.",
            Some("30 days"),
        ),
        // What is added at its edge stays outside, and part of it can go.
        (
            "We pay 30 days after delivery and only 30 long days late after receipt.",
            Some("30 long days"),
        ),
        (
            "We pay 30 days after delivery and days after receipt.",
            Some("days"),
        ),
        // Nobody can say which of the two was taken away.
        ("We pay 30 days after receipt.", None),
        ("We pay.", None),
        // What was cut stays cut, and what is left is found again.
        (line, Some("days")),
    ] {
        write(&mut p, "main", 0, now);
        let there = at(&mut p, "main", &id).map(|a| a.1);
        assert_eq!(there.as_deref(), words, "{now}");
        let thread = thread(&mut p, "main", &id);
        assert_eq!(thread["lost"] == true, words.is_none());
        assert_eq!(thread["quote"], "30 days");
    }
    // Everything is as it was, but for the comment.
    let state = run(&mut p, json!({"do": "state"}));
    assert_eq!(state["changes"], json!([]));
    assert_eq!(state["uncommitted"], true);
}

#[test]
fn splitting_and_joining_take_the_comment_along() {
    let mut p = project("One\nPayment is due. Delivery takes ten weeks.\nEnd");
    let start = doc(&mut p, "main");
    let id = comment(&mut p, "main", &place(&start, 1, "ten weeks", 0), "Long");
    commit(&mut p, "main");
    let mut now = start.clone();
    now[1]["runs"] = json!([["Payment is due. "]]);
    let half = json!({"id": fresh(), "kind": "paragraph", "runs": [["Delivery takes ten weeks."]]});
    now.as_array_mut().unwrap().insert(2, half);
    save(&mut p, "main", &now);
    assert_eq!(at(&mut p, "main", &id), is("ten weeks", 2));
    // The half can be edited from there.
    write(
        &mut p,
        "main",
        2,
        "Delivery of all boats takes ten weeks at most.",
    );
    assert_eq!(at(&mut p, "main", &id), is("ten weeks", 2));
    // Joined again, everything is as committed, the comment too.
    save(&mut p, "main", &now);
    save(&mut p, "main", &start);
    assert_eq!(at(&mut p, "main", &id), is("ten weeks", 1));
    assert_eq!(run(&mut p, json!({"do": "state"}))["uncommitted"], false);
    // Joined to the paragraph before.
    let mut now = start.clone();
    now[0]["runs"] = json!([["OnePayment is due. Delivery takes ten weeks."]]);
    now.as_array_mut().unwrap().remove(1);
    save(&mut p, "main", &now);
    assert_eq!(at(&mut p, "main", &id), is("ten weeks", 0));
}

#[test]
fn a_discussion_is_answered_closed_and_committed_alone() {
    let mut p = project("One\nTwo");
    let start = doc(&mut p, "main");
    let whole = json!([{"block": start[1]["id"], "whole": true}]);
    let id = comment(&mut p, "main", &whole, "Is this right?");
    assert_eq!(thread(&mut p, "main", &id)["quote"], "Two");
    let ready = run(&mut p, json!({"do": "prepare"}));
    assert_eq!(
        (&ready["changes"], &ready["discussed"]),
        (&json!([]), &json!(1))
    );
    commit(&mut p, "main");
    assert_eq!(ask(&mut p, json!({"do": "prepare"}))["error"], "nothing");
    let act = |p: &mut P, act: &str, more: &str| {
        ask(
            p,
            json!({"do": "discuss", "act": act, "thread": id, "text": more, "who": "Zoé"}),
        )
    };
    assert_eq!(act(&mut p, "say", " ")["error"], "name");
    act(&mut p, "say", "Yes");
    act(&mut p, "resolve", "");
    let now = thread(&mut p, "main", &id);
    assert_eq!(
        (&now["state"], now["events"].as_array().unwrap().len()),
        (&json!("resolved"), 3)
    );
    assert_eq!(act(&mut p, "resolve", "")["error"], "unknown");
    // Undoing a commit keeps what was said, as it keeps what was typed.
    commit(&mut p, "main");
    run(&mut p, json!({"do": "undo"}));
    assert_eq!(thread(&mut p, "main", &id)["state"], "resolved");
    commit(&mut p, "main");
    // Its paragraph can go. A closed discussion does not ask for a place.
    save(&mut p, "main", &json!([start[0]]));
    assert_eq!(thread(&mut p, "main", &id)["lost"], Value::Null);
    act(&mut p, "reopen", "");
    assert_eq!(thread(&mut p, "main", &id)["lost"], true);
    let there = json!([{"block": start[0]["id"], "from": 0, "to": 3}]);
    run(
        &mut p,
        json!({"do": "discuss", "act": "place", "thread": id, "places": there}),
    );
    assert_eq!(at(&mut p, "main", &id), is("One", 0));
    act(&mut p, "remove", "");
    assert_eq!(thread(&mut p, "main", &id), Value::Null);
    for (places, text) in [
        (json!([]), "a"),
        (
            json!([{"block": "0000000000000000", "from": 0, "to": 1}]),
            "a",
        ),
        (json!([{"block": start[0]["id"], "from": 2, "to": 1}]), "a"),
        (json!([{"block": start[0]["id"], "from": 0, "to": 4}]), "a"),
        (there.clone(), ""),
    ] {
        let request = json!({"do": "discuss", "act": "start", "places": places, "text": text});
        assert!(ask(&mut p, request).get("error").is_some());
    }
}

#[test]
fn every_action_on_a_discussion_can_be_undone_and_redone() {
    let mut p = project("One\nTwo");
    let start = doc(&mut p, "main");
    let there = place(&start, 1, "Two", 0);
    let mut taken: Vec<Value> = Vec::new();
    let mut shown = vec![json!(null)];
    let mut id = Value::Null;
    for (act, more) in [
        ("start", json!({"places": there, "text": "Why?"})),
        ("say", json!({"text": "Because"})),
        ("resolve", json!({})),
        ("reopen", json!({})),
        ("place", json!({"places": place(&start, 0, "One", 0)})),
        ("remove", json!({})),
    ] {
        let mut request = json!({"do": "discuss", "act": act, "thread": id});
        for (key, value) in more.as_object().unwrap() {
            request[key] = value.clone();
        }
        let answer = run(&mut p, request);
        id = answer["step"]["thread"].clone();
        taken.push(answer["step"].clone());
        shown.push(thread(&mut p, "main", id.as_str().unwrap()));
    }
    let id = id.as_str().unwrap();
    let back = |step: &Value, from: &str, to: &str| {
        json!({"do": "discuss", "act": "back", "thread": id,
            "from": step[from], "to": step[to]})
    };
    assert_eq!(shown.last().unwrap(), &Value::Null);
    for (i, step) in taken.iter().enumerate().rev() {
        run(&mut p, back(step, "after", "before"));
        assert_eq!(thread(&mut p, "main", id), shown[i]);
    }
    for (i, step) in taken.iter().enumerate() {
        run(&mut p, back(step, "before", "after"));
        assert_eq!(thread(&mut p, "main", id), shown[i + 1]);
    }
    // Nobody's words are lost: with a new reply, the old step no longer fits.
    run(&mut p, back(&taken[5], "after", "before"));
    run(
        &mut p,
        json!({"do": "discuss", "act": "say", "thread": id, "text": "Wait"}),
    );
    let now = thread(&mut p, "main", id);
    let late = ask(&mut p, back(&taken[4], "after", "before"));
    assert_eq!(late["error"], "moved");
    assert_eq!(thread(&mut p, "main", id), now);
    // Only a discussion can be put back, and only in its own place.
    for (thread, to) in [("../title", "{}"), (id, "{}"), (id, "null")] {
        let request = json!({"do": "discuss", "act": "back", "thread": thread, "to": to});
        assert!(ask(&mut p, request).get("error").is_some());
    }
}

#[test]
fn a_change_of_any_kind_can_be_discussed() {
    let mut p = project("One\nTwo\nThree");
    let start = doc(&mut p, "main");
    let table = json!({"id": common::fresh(), "kind": "table", "rows": [
        [{"id": common::fresh(), "kind": "cell", "runs": [["a"]]}],
        [{"id": common::fresh(), "kind": "cell", "runs": [["b"]]}],
    ]});
    save(
        &mut p,
        "main",
        &json!([start[0], start[1], start[2], table]),
    );
    commit(&mut p, "main");

    // One passage is deleted, a table loses a row, and the page changes.
    let mut smaller = table.clone();
    smaller["rows"].as_array_mut().unwrap().pop();
    save(&mut p, "main", &json!([start[0], start[2], smaller]));
    let page = docgit_core::document::Page {
        landscape: true,
        ..Default::default()
    };
    run(&mut p, json!({"do": "page", "page": page.json()}));
    let about = |p: &mut P, id: &Value| {
        let changes = run(p, json!({"do": "state"}))["changes"].clone();
        let change = (changes.as_array().unwrap().iter()).find(|c| c["id"] == *id);
        let change = change.unwrap_or_else(|| panic!("{id} {changes}")).clone();
        let places = json!([{"block": id, "whole": true}]);
        let request = json!({"do": "discuss", "act": "start", "places": places, "text": id});
        // Without the change, nothing says what was there.
        let alone = ask(p, request.clone())["error"].clone();
        let mut request = request;
        request["change"] = change;
        let all = run(p, request)["comments"].clone();
        let known = |t: &&Value| t["events"][0]["text"] == *id && !t["change"].is_null();
        let thread = all.as_array().unwrap().iter().find(known).unwrap();
        (thread["id"].as_str().unwrap().to_owned(), alone)
    };
    let (deleted, alone) = about(&mut p, &start[1]["id"]);
    assert_eq!(alone, "unknown");
    let (shape, _) = about(&mut p, &table["id"]);
    let (paper, _) = about(&mut p, &json!("page"));
    let now = thread(&mut p, "main", &deleted);
    assert_eq!(
        (&now["gone"], &now["near"]),
        (&json!(true), &start[0]["id"])
    );
    assert_eq!((&now["quote"], &now["lost"]), (&json!("Two"), &Value::Null));
    assert_eq!(
        thread(&mut p, "main", &shape)["places"][0]["block"],
        table["id"]
    );
    assert_eq!(thread(&mut p, "main", &paper)["gone"], true);

    // They are committed, and stay where they are when the text around them changes.
    commit(&mut p, "main");
    write(&mut p, "main", 0, "One more");
    let now = thread(&mut p, "main", &deleted);
    assert_eq!((&now["gone"], &now["lost"]), (&json!(true), &Value::Null));
    // The passage comes back, by hand or from another place, and so does its discussion.
    let mut back = doc(&mut p, "main");
    let again = json!({"id": common::fresh(), "kind": "paragraph", "runs": [["Two"]]});
    back.as_array_mut().unwrap().push(again);
    save(&mut p, "main", &back);
    let now = thread(&mut p, "main", &deleted);
    assert_eq!(now["gone"], Value::Null, "{now}");
    assert_eq!(at(&mut p, "main", &deleted), is("Two", 3));
}

#[test]
fn branches_bring_their_discussions_together() {
    let mut p = project("One\nTwo\nThree");
    let start = doc(&mut p, "main");
    let ids: Vec<_> = (0..3)
        .map(|i| {
            let whole = json!([{"block": start[i]["id"], "whole": true}]);
            comment(&mut p, "main", &whole, &format!("About {i}"))
        })
        .collect();
    commit(&mut p, "main");
    run(
        &mut p,
        json!({"do": "branch", "branch": "main", "name": "talks"}),
    );
    let act = |p: &mut P, branch: &str, i: usize, act: &str, text: &str| {
        let request =
            json!({"do": "discuss", "branch": branch, "act": act, "thread": ids[i], "text": text});
        run(p, request);
    };
    act(&mut p, "talks", 0, "say", "From the talks");
    act(&mut p, "main", 0, "say", "From here");
    act(&mut p, "talks", 1, "resolve", "");
    act(&mut p, "main", 1, "say", "Not yet");
    act(&mut p, "talks", 2, "remove", "");
    let new = comment(&mut p, "talks", &place(&start, 2, "Three", 0), "New");
    commit(&mut p, "talks");
    commit(&mut p, "main");
    // A reply on one branch is not on the other.
    assert_eq!(
        thread(&mut p, "main", &ids[0])["events"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    let head = run(&mut p, json!({"do": "state"}))["history"][0]["id"].clone();
    let merge = json!({"do": "negotiate", "mode": "merge", "branch": "main", "head": head, "sources": ["talks"]});
    let token = run(&mut p, merge)["token"].clone();
    run(
        &mut p,
        json!({"do": "finish", "branch": "main", "token": token, "message": "Merge"}),
    );
    assert_eq!(
        thread(&mut p, "main", &ids[0])["events"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    let torn = thread(&mut p, "main", &ids[1]);
    assert_eq!(
        (&torn["state"], &torn["differs"]),
        (&json!("open"), &json!(true))
    );
    assert_eq!(thread(&mut p, "main", &ids[2]), Value::Null);
    assert_eq!(at(&mut p, "main", &new), is("Three", 2));
    act(&mut p, "main", 1, "resolve", "");
    assert_eq!(thread(&mut p, "main", &ids[1])["differs"], Value::Null);
}

#[test]
fn an_earlier_text_comes_back_without_losing_what_was_said() {
    let mut p = project("One");
    let first = run(&mut p, json!({"do": "state"}))["history"][0]["id"].clone();
    write(&mut p, "main", 0, "One and two");
    let now = doc(&mut p, "main");
    let id = comment(&mut p, "main", &place(&now, 0, "two", 0), "Which two?");
    commit(&mut p, "main");
    run(&mut p, json!({"do": "restore", "commit": first}));
    assert_eq!(text(&doc(&mut p, "main"), 0), "One");
    assert_eq!(thread(&mut p, "main", &id)["lost"], true);
    // Part of the changes can be committed, with every comment.
    write(&mut p, "main", 0, "One or two");
    let ready = run(&mut p, json!({"do": "prepare", "select": true}));
    assert_eq!(ready["discussed"], Value::Null);
}

#[test]
fn a_suggestion_waits_for_an_answer() {
    let mut p = project("We pay in 30 days.");
    let start = doc(&mut p, "main");
    let there = place(&start, 0, "30", 0);
    let request = |instead: &str| json!({"do": "discuss", "act": "start", "places": there, "instead": instead, "text": ""});
    assert_eq!(ask(&mut p, request("30"))["error"], "nothing");
    assert_eq!(ask(&mut p, request("4\n5"))["error"], "name");
    let all = run(&mut p, request("45"));
    let id = all["comments"][0]["id"].as_str().unwrap().to_owned();
    // The text is the same until someone takes it.
    assert_eq!(doc(&mut p, "main"), start);
    assert_eq!(all["comments"][0]["changed"], Value::Null);
    write(&mut p, "main", 0, "We pay in 60 days.");
    assert_eq!(thread(&mut p, "main", &id)["lost"], true);
    write(&mut p, "main", 0, "We pay in 45 days.");
    let accept = json!({"do": "discuss", "act": "accept", "thread": id, "places": there});
    run(&mut p, accept.clone());
    assert_eq!(thread(&mut p, "main", &id)["state"], "accepted");
    assert_eq!(at(&mut p, "main", &id), is("45", 0));
    assert_eq!(ask(&mut p, accept)["error"], "unknown");
}

// ---- Word ----

fn package(parts: &[(&str, String)]) -> Vec<u8> {
    use std::io::Write;
    use zip::{ZipWriter, write::SimpleFileOptions};
    let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, data) in parts {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(data.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}
/// A file as Word writes it: threaded comments, one settled, and one about deleted words.
fn foreign() -> Vec<u8> {
    let w = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml""#;
    let rel = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let rels = "http://schemas.openxmlformats.org/package/2006/relationships";
    let start = |id| format!(r#"<w:commentRangeStart w:id="{id}"/>"#);
    let end = |id| {
        format!(r#"<w:commentRangeEnd w:id="{id}"/><w:r><w:commentReference w:id="{id}"/></w:r>"#)
    };
    let t = |s: &str| format!(r#"<w:r><w:t xml:space="preserve">{s}</w:t></w:r>"#);
    let body = format!(
        r#"<w:p>{}{}{}{}{}{}{}</w:p><w:p>{}{}<w:del w:id="90" w:author="Ann" w:date="2026-01-02T00:00:00Z"><w:r><w:delText xml:space="preserve"> very</w:delText></w:r></w:del>{}{}</w:p><w:tbl><w:tr><w:tc><w:p>{}{}{}</w:p></w:tc></w:tr></w:tbl><w:p>{}{}{}</w:p><w:p>{}</w:p><w:p>{}{}</w:p>"#,
        t("Boats leave at "),
        start(4),
        start(5),
        t("noon"),
        end(4),
        end(5),
        t("."),
        t("It is"),
        start(6),
        end(6),
        t(" cold."),
        start(7),
        t("Fare"),
        end(7),
        start(8),
        t("One"),
        t(" passage"),
        t("over two."),
        end(8),
        t("Whole"),
    );
    let comment = |id, who: &str, name: &str, text: &str| {
        format!(
            r#"<w:comment w:id="{id}" w:author="{who}" w:date="2026-01-02T09:3{id}:00Z"><w:p w14:paraId="{name}"><w:r><w:annotationRef/></w:r>{}</w:p></w:comment>"#,
            t(text)
        )
    };
    let comments = [
        comment(4, "Ann", "00000004", "Which noon?"),
        comment(5, "Bo", "00000005", "Local."),
        comment(6, "Ann", "00000006", "Too strong"),
        comment(7, "Cy", "00000007", "In euros"),
        comment(8, "Cy", "00000008", "Done already"),
    ];
    package(&[
        (
            "_rels/.rels",
            format!(
                r#"<Relationships xmlns="{rels}"><Relationship Id="a" Type="{rel}/officeDocument" Target="word/document.xml"/></Relationships>"#
            ),
        ),
        (
            "word/_rels/document.xml.rels",
            format!(
                r#"<Relationships xmlns="{rels}"><Relationship Id="c" Type="{rel}/comments" Target="comments.xml"/><Relationship Id="d" Type="http://schemas.microsoft.com/office/2011/relationships/commentsExtended" Target="commentsExtended.xml"/></Relationships>"#
            ),
        ),
        (
            "word/document.xml",
            format!(r#"<w:document {w}><w:body>{body}</w:body></w:document>"#),
        ),
        (
            "word/comments.xml",
            format!(r#"<w:comments {w}>{}</w:comments>"#, comments.concat()),
        ),
        (
            "word/commentsExtended.xml",
            r#"<w15:commentsEx xmlns:w15="http://schemas.microsoft.com/office/word/2012/wordml"><w15:commentEx w15:paraId="00000004" w15:done="0"/><w15:commentEx w15:paraId="00000005" w15:paraIdParent="00000004" w15:done="0"/><w15:commentEx w15:paraId="00000008" w15:done="1"/></w15:commentsEx>"#.into(),
        ),
    ])
}
fn all(p: &mut P, branch: &str) -> Vec<Value> {
    let state = run(p, json!({"do": "state", "branch": branch}));
    state["comments"].as_array().cloned().unwrap_or_default()
}
fn first(thread: &Value) -> &str {
    thread["events"][0]["text"].as_str().unwrap()
}
fn stamped(mut request: Value, at: i64) -> Value {
    request["time"] = json!(1_800_000_000 + at);
    request["seed"] = json!(format!("{:032x}", 1_000_000 + at));
    request
}
/// Bring a returned file to a branch, a new one or one that is there.
fn receive(p: &mut P, file: &[u8], onto: &str, new: bool, from: &str) -> Value {
    let open = p.run_with(
        &stamped(json!({"do": "receive", "file": "back.docx"}), 1),
        file,
    );
    assert!(open["error"].is_null(), "{open}");
    let mut request = json!({"do": "review", "from": from, "answers": []});
    if !new {
        request["onto"] = json!(onto);
    }
    let review = p.run(&stamped(request, 2));
    assert!(review["error"].is_null(), "{onto} {new} {from}: {review}");
    let done = p.run(&stamped(
        json!({"do": "import", "branch": "main", "onto": onto, "who": "Chair",
            "source": "Council", "message": "Reply"}),
        3,
    ));
    assert!(done["error"].is_null(), "{done}");
    review
}

#[test]
fn comments_of_a_word_file_start_with_the_project() {
    let request = json!({"file": "a.docx", "title": "Pact", "message": "First", "who": "Chair",
        "time": 1_800_000_000, "offset": 60, "seed": format!("{:032x}", 7)});
    let mut p = Project::from_document(Memory::default(), &request, &foreign()).unwrap();
    let threads = all(&mut p, "main");
    let find = |text: &str| threads.iter().find(|t| first(t) == text).unwrap();
    assert_eq!(threads.len(), 4, "{threads:?}");
    let noon = find("Which noon?");
    assert_eq!(noon["quote"], "noon");
    assert_eq!(noon["places"][0]["from"], 15);
    // An answer is a message, with its own author.
    assert_eq!(noon["events"][1]["who"], "Bo");
    assert_eq!(noon["events"][1]["text"], "Local.");
    // Refused words are not in the text any more, so nobody guesses another place.
    assert_eq!(find("Too strong")["quote"], " very");
    assert_eq!(find("Too strong")["lost"], true);
    assert_eq!(find("In euros")["quote"], "Fare");
    assert_eq!(find("Done already")["quote"], "One passage\nover two.");
    assert_eq!(find("Done already")["state"], "resolved");
    let state = run(&mut p, json!({"do": "state", "branch": "main"}));
    assert_eq!(state["uncommitted"], false);
}

#[test]
fn a_comment_goes_to_word_and_back_once() {
    let mut p = project(&format!("First\n{TWICE}\nThe price is 400 euros."));
    let start = doc(&mut p, "main");
    let days = comment(&mut p, "main", &place(&start, 1, "30 days", 0), "Calendar?");
    let price = json!({"do": "discuss", "act": "start", "branch": "main", "text": "Too low",
        "instead": "450", "places": place(&start, 2, "400", 0)});
    run(&mut p, price);
    let closed = comment(&mut p, "main", &place(&start, 0, "First", 0), "Old");
    run(
        &mut p,
        json!({"do": "discuss", "act": "resolve", "branch": "main", "thread": closed}),
    );
    commit(&mut p, "main");
    let head = run(&mut p, json!({"do": "state", "branch": "main"}))["history"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let export = |p: &mut P, comments: bool, french: bool| {
        p.export(&stamped(
            json!({"branch": "main", "who": "Chair", "comments": comments, "french": french}),
            9,
        ))
        .unwrap()
    };
    // Nothing goes along unless it is asked for.
    let read = |file: &[u8]| docgit_core::formats::docx::read(file).unwrap();
    assert!(read(&export(&mut p, false, false)).remarks.is_empty());
    for french in [false, true] {
        let file = export(&mut p, true, french);
        if let (false, Ok(folder)) = (french, std::env::var("DOCGIT_COMMENTS")) {
            // To look at it in Word or Writer.
            std::fs::write(format!("{folder}/comments.docx"), &file).unwrap();
        }
        let word = read(&file);
        let said: Vec<_> = word.remarks.iter().map(|r| r.text.as_str()).collect();
        assert_eq!(said.len(), 2);
        assert_eq!(said[0], "Calendar?");
        assert!(said[1].contains("450") && said[1].ends_with("Too low"));
        assert_eq!(word.remarks[1].quote, "400");
        let branch = if french { "council" } else { "mayor" };
        let review = receive(&mut p, &file, branch, true, &head);
        assert!(review["comments"].is_null(), "{review}");
        assert_eq!(all(&mut p, branch).len(), 3);
        assert_eq!(all(&mut p, branch), all(&mut p, "main"));
    }

    // Somebody edits the text, answers, settles and adds one in Word.
    let mut blocks = read(&export(&mut p, true, false)).blocks;
    blocks[1].text = blocks[1].text.replace("Payment", "Full payment");
    let mut remarks = read(&export(&mut p, true, false)).remarks;
    for spot in &mut remarks[0].places {
        (spot.from, spot.to) = (spot.from + 5, spot.to + 5);
    }
    remarks[0].done = true;
    let mut answer = remarks[0].clone();
    (answer.who, answer.text) = ("Council".into(), "Working days".into());
    (answer.parent, answer.done) = (Some(0), false);
    let mut other = remarks[0].clone();
    (other.who, other.text, other.done) = ("Council".into(), "Full?".into(), false);
    other.places[0].from = 0;
    other.places[0].to = 4;
    let price = remarks.pop().unwrap();
    remarks.extend([answer, other, price]);
    for (i, block) in blocks.iter_mut().enumerate() {
        block.id = format!("{i:016}");
    }
    // Two copies of the same discussion, received on two branches that are merged later.
    let page = docgit_core::document::Page::default();
    for branch in ["mayor", "council"] {
        blocks[2].text += " ";
        let file = docgit_core::formats::export::commented(&blocks, &page, &remarks).unwrap();
        let review = receive(&mut p, &file, branch, false, &head);
        assert_eq!(review["comments"], 3, "{review}");
        let back = thread(&mut p, branch, &days);
        assert_eq!(back["state"], "resolved");
        assert_eq!(back["events"][1]["text"], "Working days");
        assert_eq!(all(&mut p, branch).len(), 4);
    }
    assert_eq!(at(&mut p, "council", &days), is("30 days", 1));
    let (one, two) = (all(&mut p, "mayor"), all(&mut p, "council"));
    assert_eq!(one, two);
    let new = one.iter().find(|t| first(t) == "Full?").unwrap();
    assert_eq!(new["quote"], "Full");
    // Once more, the same comments come in another file.
    blocks[0].text = "Premier".into();
    let file = docgit_core::formats::export::commented(&blocks, &page, &remarks).unwrap();
    let review = receive(&mut p, &file, "council", false, &head);
    assert!(review["comments"].is_null(), "{review}");
    assert_eq!(all(&mut p, "council").len(), 4);
}

#[test]
fn track_one_proposal_without_a_duplicate_comment() {
    let mut p = project("We pay in 30 days.");
    let start = doc(&mut p, "main");
    let there = place(&start, 0, "30", 0);
    let talk = run(
        &mut p,
        json!({"do":"discuss","act":"start","places":there,"instead":"45","who":"Zoé"}),
    );
    commit(&mut p, "main");
    let req = stamped(
        json!({"branch":"main","who":"Chair","suggestion":talk["comments"][0]["id"]}),
        7,
    );
    let bytes = p.export(&req).unwrap();
    let returned = docgit_core::formats::docx::read(&bytes).unwrap();
    assert!(returned.remarks.is_empty());
    assert_eq!(returned.lines, ["We pay in 45 days."]);
    assert_eq!(returned.rejected.unwrap(), ["We pay in 30 days."]);
    assert_eq!(doc(&mut p, "main"), start);
    assert!(
        p.run_with(&json!({"do":"receive","file":"returned.docx"}), &bytes)["already"].is_string()
    );
}

#[test]
fn writer_annotation_retains_its_range() {
    let mut p = project("Les parties acceptent.");
    let start = doc(&mut p, "main");
    comment(
        &mut p,
        "main",
        &place(&start, 0, "parties", 0),
        "Les deux parties ?",
    );
    commit(&mut p, "main");
    let bytes = p
        .export(&stamped(
            json!({"branch":"main","who":"Chair","format":"odt","comments":true}),
            7,
        ))
        .unwrap();
    let returned = docgit_core::formats::odt::read(&bytes).unwrap();
    assert_eq!(returned.remarks[0].quote, "parties");
    assert_eq!(returned.remarks[0].text, "Les deux parties ?");
}

#[test]
fn proposals_share_a_paragraph_without_changing_authors_or_accepting_edits() {
    use std::io::{Cursor, Read};
    let mut p = project("Échéance 30 days, puis 30 days.");
    let original = doc(&mut p, "main");
    for (nth, who, words) in [(1, "Ana", "60"), (0, "Zoé", "45")] {
        run(
            &mut p,
            json!({"do":"discuss","act":"start","places":place(&original,0,"30",nth),"instead":words,"who":who}),
        );
    }
    commit(&mut p, "main");
    let ids: Vec<_> = all(&mut p, "main")
        .into_iter()
        .map(|t| t["id"].clone())
        .collect();
    for (format, path) in [("docx", "word/document.xml"), ("odt", "content.xml")] {
        let bytes = p
            .export(&stamped(
                json!({"branch":"main","who":"Chair","suggestion":ids,"format":format}),
                7,
            ))
            .unwrap();
        let word = if format == "docx" {
            docgit_core::formats::docx::read(&bytes)
        } else {
            docgit_core::formats::odt::read(&bytes)
        }
        .unwrap();
        assert_eq!(word.lines, ["Échéance 45 days, puis 60 days."]);
        assert_eq!(word.rejected.unwrap(), ["Échéance 30 days, puis 30 days."]);
        assert!(word.remarks.is_empty());
        let mut content = String::new();
        zip::ZipArchive::new(Cursor::new(&bytes))
            .unwrap()
            .by_name(path)
            .unwrap()
            .read_to_string(&mut content)
            .unwrap();
        assert!(content.find("Zoé").unwrap() < content.find("Ana").unwrap());
        assert!(
            p.run_with(
                &json!({"do":"receive","file":format!("return.{format}")}),
                &bytes
            )["already"]
                .is_string()
        );
    }
    run(
        &mut p,
        json!({"do":"discuss","act":"start","places":place(&original,0,"30 days",0),"instead":"six semaines","who":"Jean"}),
    );
    commit(&mut p, "main");
    let ids: Vec<_> = all(&mut p, "main")
        .into_iter()
        .map(|t| t["id"].clone())
        .collect();
    assert!(
        matches!(p.export(&stamped(json!({"branch":"main","who":"Chair","suggestion":ids}),8)),Err(docgit_core::store::Error::Unknown(s)) if s=="overlap")
    );
    assert_eq!(doc(&mut p, "main"), original);
}

/// One part of a package, changed as a word processor would.
fn within(file: &[u8], change: impl Fn(&str) -> String) -> Vec<u8> {
    use std::io::{Cursor, Read, Write};
    let mut from = zip::ZipArchive::new(Cursor::new(file)).unwrap();
    let mut to = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for i in 0..from.len() {
        let mut part = from.by_index(i).unwrap();
        let way = zip::write::SimpleFileOptions::default().compression_method(part.compression());
        to.start_file(part.name().unwrap(), way).unwrap();
        let mut data = Vec::new();
        part.read_to_end(&mut data).unwrap();
        if matches!(&*part.name().unwrap(), "word/document.xml" | "content.xml") {
            data = change(&String::from_utf8(data).unwrap()).into_bytes();
        }
        to.write_all(&data).unwrap();
    }
    to.finish().unwrap().into_inner()
}
/// Take out everything from one text to another, or only those two.
fn cut(xml: &str, from: &str, to: &str, inside: bool) -> String {
    let start = xml.find(from).unwrap_or_else(|| panic!("{from}"));
    let end = start + xml[start..].find(to).unwrap() + to.len();
    let kept = match inside {
        true => "",
        false => {
            let open = start + xml[start..].find('>').unwrap() + 1;
            &xml[open..end - to.len()]
        }
    };
    format!("{}{kept}{}", &xml[..start], &xml[end..])
}
/// Accept or refuse what one person proposed, so that nothing shows that it was proposed.
fn decide(xml: &str, format: &str, who: &str, accept: bool) -> String {
    let mut xml = xml.to_owned();
    if format == "docx" {
        for kind in ["del", "ins"] {
            let start = (xml.match_indices(&format!("<w:{kind} ")).map(|(i, _)| i))
                .find(|i| xml[*i..].split('>').next().unwrap().contains(who))
                .unwrap();
            let open = xml[start..].split_inclusive('>').next().unwrap().to_owned();
            xml = cut(
                &xml,
                &open,
                &format!("</w:{kind}>"),
                (kind == "ins") != accept,
            );
        }
        return xml.replace("w:delText", "w:t");
    }
    let regions: Vec<String> = (xml.split("<text:changed-region").skip(1))
        .map(|r| r.split("</text:changed-region>").next().unwrap().to_owned())
        .filter(|r| r.contains(&format!("<dc:creator>{who}<")))
        .collect();
    assert_eq!(regions.len(), 2);
    for region in regions {
        let id = region.split("text:id=\"").nth(1).unwrap();
        let id = id.split('"').next().unwrap();
        let mark = |kind: &str| format!("<text:{kind} text:change-id=\"{id}\"/>");
        xml = cut(
            &xml,
            &format!("<text:changed-region{region}"),
            "</text:changed-region>",
            true,
        );
        if region.contains("<text:insertion>") {
            match accept {
                true => {
                    xml = xml
                        .replace(&mark("change-start"), "")
                        .replace(&mark("change-end"), "")
                }
                false => xml = cut(&xml, &mark("change-start"), &mark("change-end"), true),
            }
        } else if accept {
            xml = xml.replace(&mark("change"), "");
        } else {
            let old = region.split("<text:p").nth(1).unwrap();
            let old = old
                .split_once('>')
                .unwrap()
                .1
                .split("</text:p>")
                .next()
                .unwrap();
            xml = xml.replace(&mark("change"), old);
        }
    }
    xml
}

#[test]
fn an_edited_return_counts_no_suggestion_twice() {
    let texts = [
        (
            "Payment is due in 30 days.\nDelivery is free.\nThe end.",
            ["30", "free", "end"],
            ["45", "paid", "very end"],
        ),
        (
            "Le paiement est dû sous 30 jours.\nLa livraison est gratuite.\nLa fin.",
            ["30", "gratuite", "fin"],
            ["45", "payante", "toute fin"],
        ),
    ];
    for (text, [first, second, last], [one, two, more]) in texts {
        for format in ["docx", "odt"] {
            // Whether each was left alone, accepted or refused before the file came back.
            for (ana, zoe) in [
                (None, None),
                (Some(true), None),
                (Some(true), Some(false)),
                (Some(true), Some(true)),
            ] {
                let mut p = project(text);
                let start = doc(&mut p, "main");
                for (at, words, instead, who) in [(0, first, one, "Ana"), (1, second, two, "Zoé")]
                {
                    let there = place(&start, at, words, 0);
                    run(
                        &mut p,
                        json!({"do": "discuss", "act": "start", "places": there, "instead": instead, "who": who}),
                    );
                }
                commit(&mut p, "main");
                let ids: Vec<_> = all(&mut p, "main")
                    .iter()
                    .map(|t| t["id"].clone())
                    .collect();
                let request =
                    json!({"branch": "main", "who": "Chair", "suggestion": ids, "format": format});
                let sent = p.export(&stamped(request, 7)).unwrap();
                let back = within(&sent, |xml| {
                    let end = text.split('\n').next_back().unwrap();
                    let mut xml = xml.replace(end, &end.replace(last, more));
                    for (who, choice) in [("Ana", ana), ("Zoé", zoe)] {
                        if let Some(accept) = choice {
                            xml = decide(&xml, format, who, accept);
                        }
                    }
                    xml
                });
                let answer = p.run_with(
                    &json!({"do": "receive", "file": format!("back.{format}")}),
                    &back,
                );
                assert!(
                    answer["error"].is_null() && answer["already"].is_null(),
                    "{answer}"
                );
                let head = run(&mut p, json!({"do": "state"}))["history"][0]["id"].clone();
                // Once both are settled in a text this short, nothing tells the version, and a
                // person says it.
                let unsigned = zoe.is_some();
                let from = if unsigned { Value::Null } else { head.clone() };
                assert_eq!(answer["from"], from, "{format} {ana:?} {zoe:?}");
                let review = run(&mut p, json!({"do": "review", "from": head, "answers": []}));
                let changed: Vec<String> = (review["changes"].as_array().unwrap().iter())
                    .map(|c| {
                        let runs = c["runs"].as_array().unwrap().iter();
                        runs.filter(|r| r[0] != "del")
                            .map(|r| r[1].as_str().unwrap())
                            .collect()
                    })
                    .collect();
                let lines: Vec<&str> = text.split('\n').collect();
                let mut expected = Vec::new();
                if ana == Some(true) {
                    expected.push(lines[0].replace(first, one));
                }
                if zoe == Some(true) {
                    expected.push(lines[1].replace(second, two));
                }
                expected.push(lines[2].replace(last, more));
                assert_eq!(changed, expected, "{format} {ana:?} {zoe:?}: {review}");
                // They wait for our own answer, whatever the reviewer did.
                assert!(all(&mut p, "main").iter().all(|t| t["state"] == "open"));
            }
        }
    }
}
