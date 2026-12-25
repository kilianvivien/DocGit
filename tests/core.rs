use docgit_core::{Match::*, compare, pair};
use serde_json::{Value, json};

#[test]
fn bilingual_drafts() {
    let expected: Value = serde_json::from_str(include_str!("../fixtures/expected.json")).unwrap();
    let drafts: Vec<Value> = serde_json::from_str(include_str!("../fixtures/drafts.json")).unwrap();
    assert_eq!(drafts.len(), 4);
    for (draft, expected) in drafts.iter().zip(expected.as_array().unwrap()) {
        let lines = |name: &str| -> Vec<&str> {
            let lines = draft[name].as_array().unwrap();
            lines.iter().map(|line| line.as_str().unwrap()).collect()
        };
        let actual: Vec<_> = (pair(&lines("before"), &lines("after")).into_iter())
            .map(|found| match found {
                Pair(i) => json!(i),
                Review => json!("review"),
                Added => json!("added"),
            })
            .collect();
        assert_eq!(json!(actual), *expected);
    }
}

#[test]
fn uncertain_pairs() {
    assert_eq!(pair(&["a b c"], &["a b d"]), [Review]);
    assert_eq!(pair(&["one"], &["one", "one"]), [Review, Review]);
    assert_eq!(pair(&["a b c d", "a b c e"], &["a b c f"]), [Review]);
    assert_eq!(pair(&["one", "two"], &["two", "one"]), [Pair(1), Pair(0)]);
    assert_eq!(pair(&[], &["one"]), [Added]);
    // A known neighbour tells twins apart, from either side.
    assert_eq!(
        pair(&["a", "x", "x", "b"], &["a", "x", "b"]),
        [Pair(0), Pair(1), Pair(3)]
    );
    assert_eq!(
        pair(&["x", "x", "b"], &["x", "x", "b"]),
        [Pair(0), Pair(1), Pair(2)]
    );
}

#[test]
fn atomic_amounts_and_punctuation() {
    for (a, b) in [
        ("1 145 000", "1 150 000"),
        ("−1 145 000,50", "−1 145 000,75"),
        ("+1 145 000,50", "+1 145 000,75"),
        ("n° 12", "n° 14"),
        ("-1,200.00", "+1,200.00"),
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
fn word_groups_match_handwritten_runs() {
    let cases: Value = serde_json::from_str(include_str!("../fixtures/words.json")).unwrap();
    let mut failures = Vec::new();
    for case in cases.as_array().unwrap() {
        let expected = &case["runs"];
        let reconstruct = |skip: &str| {
            expected
                .as_array()
                .unwrap()
                .iter()
                .filter(|run| run[0] != skip)
                .map(|run| run[1].as_str().unwrap())
                .collect::<String>()
        };
        let old = reconstruct("ins");
        let new = reconstruct("del");
        if json!(compare(&old, &new)) != *expected {
            failures.push(case["case"].as_str().unwrap());
        }
    }
    assert!(failures.is_empty(), "Unexpected grouping in {failures:?}");
}
