//! Published agreements, matched by hand before the matcher was run on them.
use docgit_core::{Match, pair};
use serde_json::Value;

struct Agreement {
    name: String,
    before: Vec<String>,
    after: Vec<String>,
    /// For each returned block, the originals a careful reader accepts. None is an addition.
    truth: Vec<Vec<Option<usize>>>,
}

fn read(name: &str) -> Vec<String> {
    let path = format!("{}/fixtures/public/{name}.txt", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap();
    text.lines().map(str::to_owned).collect()
}

fn agreements() -> Vec<Agreement> {
    let all: Value =
        serde_json::from_str(include_str!("../fixtures/public/expected.json")).unwrap();
    let index = |v: &Value, offset: usize| v.as_u64().map(|n| n as usize + offset);
    all.as_array()
        .unwrap()
        .iter()
        .map(|case| {
            let (from, to) = (
                case["original"].as_str().unwrap(),
                case["returned"].as_str().unwrap(),
            );
            let mut truth = Vec::new();
            for run in case["runs"].as_array().unwrap() {
                assert_eq!(run[0], truth.len(), "{to}: runs must be contiguous");
                for offset in 0..run[2].as_u64().unwrap() as usize {
                    truth.push(match &run[1] {
                        Value::Array(choices) => choices.iter().map(|v| index(v, 0)).collect(),
                        start => vec![index(start, offset)],
                    });
                }
            }
            let (before, after) = (read(from), read(to));
            assert_eq!(after.len(), truth.len(), "{to}");
            Agreement {
                name: format!("{from} → {to}"),
                before,
                after,
                truth,
            }
        })
        .collect()
}

fn refs(v: &[String]) -> Vec<&str> {
    v.iter().map(String::as_str).collect()
}

/// Count the questions. A wrong answer that nobody is asked about is a failure.
fn questions(name: &str, before: &[&str], after: &[&str], truth: &[Vec<Option<usize>>]) -> usize {
    let mut count = 0;
    for (i, found) in pair(before, after).into_iter().enumerate() {
        let answer = match found {
            Match::Review => {
                count += 1;
                continue;
            }
            Match::Pair(j) => Some(j),
            Match::Added => None,
        };
        assert!(
            truth[i].contains(&answer),
            "{name}, block {i}: {answer:?}, expected {:?}",
            truth[i]
        );
    }
    count
}

#[test]
fn no_wrong_match_goes_unflagged() {
    // Measured on 25 December 2026. Lower a number when matching improves. Never raise one
    // to make a change pass. The last agreement was not used to choose the thresholds.
    let expected = [2, 4, 7, 1, 12];
    let found: Vec<_> = agreements()
        .iter()
        .map(|a| questions(&a.name, &refs(&a.before), &refs(&a.after), &a.truth))
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn moved_and_renumbered_articles_keep_their_originals() {
    let mut found = Vec::new();
    for a in agreements() {
        let heading = |text: &str| {
            let rest = text.strip_prefix("Article ").unwrap_or(text);
            let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            let next = rest[digits..].chars().next();
            // "Article 5 - TITLE" and "5. Title", but neither "5.1 TITLE" nor "1. a list item".
            digits > 0
                && if rest.len() < text.len() {
                    next == Some(' ')
                } else {
                    next == Some('.') && {
                        let title = rest[digits + 1..].trim_start();
                        title.starts_with(char::is_uppercase)
                    }
                }
        };
        let starts: Vec<_> = (0..a.after.len())
            .filter(|&i| heading(&a.after[i]))
            .collect();
        assert!(starts.len() >= 11, "{}", a.name);
        let articles: Vec<_> = (0..starts.len())
            .map(|n| starts[n]..*starts.get(n + 1).unwrap_or(&a.after.len()))
            .collect();
        for step in [1, 5, articles.len() - 1] {
            // Every article moves. Only their headings are renumbered, as a hurried author would.
            let mut order: Vec<usize> = (0..starts[0]).collect();
            let mut after = a.after[..starts[0]].to_vec();
            for n in 0..articles.len() {
                let article = articles[(n + step) % articles.len()].clone();
                order.extend(article.clone());
                let title = &a.after[article.start];
                let from = title.find(|c: char| c.is_ascii_digit()).unwrap();
                let tail = title[from..].trim_start_matches(|c: char| c.is_ascii_digit());
                after.push(format!("{}{}{tail}", &title[..from], n + 1));
                after.extend_from_slice(&a.after[article][1..]);
            }
            let truth: Vec<_> = order.iter().map(|&i| a.truth[i].clone()).collect();
            found.push(questions(
                &format!("{} moved by {step}", a.name),
                &refs(&a.before),
                &refs(&after),
                &truth,
            ));
        }
    }
    // Neighbours change, so a few more questions are normal. Wrong answers are not.
    assert_eq!(found, [3, 3, 3, 10, 10, 10, 7, 7, 7, 1, 1, 1, 12, 12, 12]);
}
