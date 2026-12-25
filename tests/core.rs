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

#[test]
fn manual_review_is_reversible_and_preserves_both_drafts() {
    use docgit_core::{compare_text, review_text};
    let fixture: Value = serde_json::from_str(include_str!("../fixtures/review.json")).unwrap();
    let text = |key: &str| {
        fixture[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|line| line.as_str().unwrap())
            .collect::<Vec<_>>()
            .join("\n")
    };
    let (a, b) = (text("before"), text("after"));
    let choices: Vec<u8> = serde_json::from_value(fixture["choices"].clone()).unwrap();
    let initial = compare_text(&a, &b).unwrap();
    assert_eq!(initial["rows"][0]["review"], true);
    let reviewed = review_text(&a, &b, &choices).unwrap();
    assert_eq!(reviewed["before"], fixture["before"]);
    assert_eq!(reviewed["after"], fixture["after"]);
    let rows = &reviewed["rows"];
    assert_eq!(rows[0]["from"], 1);
    assert_eq!(rows[0]["runs"][1], json!(["del", fixture["removed"]]));
    assert_eq!(rows[0]["runs"][2], json!(["ins", fixture["inserted"]]));
    assert_eq!(
        rows[1],
        json!({"choice":255,"runs":[["ins",fixture["after"][1]]]})
    );
    assert_eq!(rows[2], initial["rows"][2]);
    assert_eq!(review_text(&a, &b, &[0, 0, 0]).unwrap(), initial);
}

#[test]
fn reject_conflicting_or_invalid_review_choices() {
    use docgit_core::review_text;
    for choices in [&[1, 1, 0][..], &[3, 0, 0], &[4, 0, 0], &[0, 0, 255], &[1]] {
        assert_eq!(review_text("A\nA\nB", "A\nA\nB", choices), Err("invalid"));
    }
}

#[test]
fn fictional_documents_match_expected_lines_and_edits() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/documents");
    let expected: Value =
        serde_json::from_str(include_str!("../fixtures/documents/expected.json")).unwrap();
    let cases = expected["changes"].as_object().unwrap();
    assert_eq!(cases.len(), 4);
    for (name, edits) in cases {
        let read = |variant: &str| {
            std::fs::read_to_string(root.join(format!("{name}-{variant}.txt"))).unwrap()
        };
        let (before, after) = (read("original"), read("returned"));
        let mut result = docgit_core::compare_text(&before, &after).unwrap();
        if expected["needsReview"]
            .as_array()
            .unwrap()
            .contains(&json!(name))
        {
            assert_eq!(result["rows"][7]["review"], true);
            let mut choices = vec![0; after.split('\n').count()];
            choices[7] = docgit_core::NEW_LINE;
            result = docgit_core::review_text(&before, &after, &choices).unwrap();
        }
        let rows = result["rows"].as_array().unwrap();
        let matches: Vec<_> = rows
            .iter()
            .map(|row| {
                assert_ne!(row["review"], true, "{name}");
                row.get("from").cloned().unwrap_or(json!("added"))
            })
            .collect();
        assert_eq!(json!(matches), expected["pairs"], "{name}");
        for (i, row) in [4, 6].iter().enumerate() {
            assert_eq!(rows[*row]["runs"][1], json!(["del", edits[i][0]]), "{name}");
            assert_eq!(rows[*row]["runs"][2], json!(["ins", edits[i][1]]), "{name}");
        }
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
