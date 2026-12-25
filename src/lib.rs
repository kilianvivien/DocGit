//! Feasibility experiment for short, synthetic drafts.
use serde_json::{Value, json};
use similar::{Algorithm, ChangeTag, TextDiff};
use unicode_segmentation::UnicodeSegmentation;

fn tokens(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut boundaries = text.split_word_bound_indices().peekable();
    while let Some((start, word)) = boundaries.next() {
        let mut end = start + word.len();
        if word.chars().all(|c| c.is_ascii_digit()) {
            while let Some(&(_, " " | "\u{a0}" | "\u{202f}")) = boundaries.peek() {
                let Some((i, group)) = boundaries.clone().nth(1) else {
                    break;
                };
                if group.len() != 3 || !group.bytes().all(|b| b.is_ascii_digit()) {
                    break;
                }
                boundaries.next();
                boundaries.next();
                end = i + group.len();
            }
        }
        out.push(&text[start..end]);
    }
    out
}

pub fn compare(old: &str, new: &str) -> Vec<(&'static str, String)> {
    let (a, b) = (tokens(old), tokens(new));
    let diff = TextDiff::configure()
        .algorithm(Algorithm::Myers)
        .diff_slices(&a, &b);
    let mut runs: Vec<(&str, String)> = vec![];
    for change in diff.iter_all_changes() {
        let kind = match change.tag() {
            ChangeTag::Equal => "same",
            ChangeTag::Delete => "del",
            ChangeTag::Insert => "ins",
        };
        if let Some((last, text)) = runs.last_mut()
            && *last == kind
        {
            text.push_str(change.value())
        } else {
            runs.push((kind, change.value().to_owned()))
        }
    }
    runs
}

#[derive(Debug, PartialEq, Eq)]
pub enum Match {
    Pair(usize),
    Review,
    Added,
}

// Ignore article numbers for candidate selection only. Diff the original strings.
fn key(text: &str) -> &str {
    if let Some((number, title)) = text
        .strip_prefix("Article ")
        .and_then(|s| s.split_once(" · "))
        && number.parse::<u32>().is_ok()
    {
        return title;
    }
    text
}

pub fn pair(before: &[&str], after: &[&str]) -> Vec<Match> {
    let scores: Vec<Vec<f32>> = after
        .iter()
        .map(|new| {
            before
                .iter()
                .map(|old| {
                    let (a, b) = (key(old), key(new));
                    if a == b {
                        return 1.0;
                    }
                    let words =
                        |s: &str| s.unicode_words().map(str::to_lowercase).collect::<Vec<_>>();
                    let (x, y) = (words(a), words(b));
                    if x.is_empty() || y.is_empty() {
                        return 0.0;
                    }
                    TextDiff::from_slices(
                        &x.iter().map(String::as_str).collect::<Vec<_>>(),
                        &y.iter().map(String::as_str).collect::<Vec<_>>(),
                    )
                    .ratio()
                })
                .collect()
        })
        .collect();
    scores
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let Some((j, &best)) = row.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)) else {
                return Match::Added;
            };
            if best == 0.0 {
                return Match::Added;
            }
            // Require an unambiguous winner in both directions.
            let competes = |score: f32| score >= best || (best < 1.0 && score > best - 0.1);
            if best < 0.7
                || row.iter().enumerate().any(|(k, &s)| k != j && competes(s))
                || scores
                    .iter()
                    .enumerate()
                    .any(|(k, r)| k != i && competes(r[j]))
            {
                Match::Review
            } else {
                Match::Pair(j)
            }
        })
        .collect()
}

pub fn samples() -> Value {
    let mut drafts: Value = serde_json::from_str(include_str!("../fixtures/drafts.json")).unwrap();
    for draft in drafts.as_array_mut().unwrap() {
        let lines = |name: &str| {
            draft[name]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap())
                .collect::<Vec<_>>()
        };
        let (old, new) = (lines("before"), lines("after"));
        let rows: Vec<_> = pair(&old, &new)
            .into_iter()
            .zip(new)
            .map(|(m, text)| match m {
                Match::Pair(i) => json!({"from":i,"runs":compare(old[i],text)}),
                Match::Review => json!({"review":true}),
                Match::Added => json!({"runs":[["ins",text]]}),
            })
            .collect();
        draft["rows"] = json!(rows);
    }
    drafts
}

// Immutable UTF-8 data lives for the lifetime of the WebAssembly instance.
#[cfg(target_arch = "wasm32")]
mod web {
    use std::sync::LazyLock;
    static DATA: LazyLock<String> = LazyLock::new(|| super::samples().to_string());
    #[unsafe(no_mangle)]
    pub extern "C" fn samples_ptr() -> *const u8 {
        DATA.as_ptr()
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn samples_len() -> usize {
        DATA.len()
    }
}
