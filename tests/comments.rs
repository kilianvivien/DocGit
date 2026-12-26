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
