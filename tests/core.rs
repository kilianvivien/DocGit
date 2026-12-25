use docgit_core::{Match::*, compare, pair, samples};
use serde_json::{Value, json};

#[test]
fn bilingual_drafts() {
    let expected: Value = serde_json::from_str(include_str!("../fixtures/expected.json")).unwrap();
    let drafts = samples();
    assert_eq!(drafts.as_array().unwrap().len(), 4);
    for (i, d) in drafts.as_array().unwrap().iter().enumerate() {
        let actual: Vec<_> = d["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                if r["review"] == true {
                    json!("review")
                } else if r["from"].is_null() {
                    json!("added")
                } else {
                    r["from"].clone()
                }
            })
            .collect();
        assert_eq!(json!(actual), expected[i]);
    }
}

#[test]
fn uncertain_pairs() {
    assert_eq!(pair(&["a b c"], &["a b d"]), [Review]);
    assert_eq!(pair(&["one"], &["one", "one"]), [Review, Review]);
    assert_eq!(pair(&["a b c d", "a b c e"], &["a b c f"]), [Review]);
    assert_eq!(pair(&["one", "two"], &["two", "one"]), [Pair(1), Pair(0)]);
    assert_eq!(pair(&[], &["one"]), [Added]);
}

#[test]
fn atomic_amounts_and_punctuation() {
    for (a, b) in [
        ("1 145 000", "1 150 000"),
        ("1,145,000", "1,150,000"),
        ("1 145 000", "1 150 000"),
    ] {
        assert_eq!(
            compare(a, b),
            [("del", a.to_owned()), ("ins", b.to_owned())]
        );
    }
    assert_eq!(
        compare("housing", "housing, first"),
        [("same", "housing".into()), ("ins", ", first".into())]
    );
}

#[test]
fn round_trip() {
    let mut seed = 42u32;
    let parts = [
        "", " ", "é", "\n", "’", "水", "30", "e\u{301}", ",", "€", "foo",
    ];
    let mut random = || {
        (0..20)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                parts[seed as usize % parts.len()]
            })
            .collect::<String>()
    };
    for _ in 0..500 {
        let (a, b) = (random(), random());
        let runs = compare(&a, &b);
        let read = |skip: &str| {
            runs.iter()
                .filter(|(k, _)| *k != skip)
                .map(|(_, s)| s.as_str())
                .collect::<String>()
        };
        assert_eq!(read("ins"), a);
        assert_eq!(read("del"), b);
    }
}

#[test]
fn pasted_text_uses_the_same_comparisons() {
    for draft in samples().as_array().unwrap() {
        let text = |key: &str| {
            draft[key]
                .as_array()
                .unwrap()
                .iter()
                .map(|line| line.as_str().unwrap())
                .collect::<Vec<_>>()
                .join("\n")
        };
        let result = docgit_core::compare_text(&text("before"), &text("after")).unwrap();
        assert_eq!(result["rows"], draft["rows"]);
    }
    let result = docgit_core::compare_text("A\n\nB\n", "B\nA").unwrap();
    assert_eq!(result["before"], json!(["A", "", "B", ""]));
    assert_eq!(result["rows"][0]["from"], 2);
}

#[test]
fn reject_invalid_drafts_without_truncating() {
    use docgit_core::compare_text;
    assert_eq!(compare_text(" \n", "text"), Err("empty"));
    for oversized in [
        "a".repeat(513),
        "x\n".repeat(80),
        ("é".repeat(512) + "\n").repeat(8),
    ] {
        assert_eq!(compare_text("text", &oversized), Err("limit"));
        assert_eq!(compare_text(&oversized, "text"), Err("limit"));
    }
}
