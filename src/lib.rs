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
    // Reserve unique, byte-identical anchors before comparing weaker candidates.
    // A word in a locked passage cannot make an unrelated addition ambiguous.
    let mut anchors = vec![None; after.len()];
    let mut locked = vec![false; before.len()];
    for (i, text) in after.iter().enumerate() {
        let mut originals = before.iter().enumerate().filter(|(_, old)| *old == text);
        if let Some((j, _)) = originals.next()
            && originals.next().is_none()
            && after.iter().filter(|other| *other == text).count() == 1
        {
            anchors[i] = Some(j);
            locked[j] = true;
        }
    }
    let scores: Vec<Vec<f32>> = after
        .iter()
        .enumerate()
        .map(|(i, new)| {
            before
                .iter()
                .enumerate()
                .map(|(j, old)| {
                    if anchors[i].is_some() || locked[j] {
                        return if anchors[i] == Some(j) { 1.0 } else { 0.0 };
                    }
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

/// A choice applies to one returned line. Line numbers start at one.
/// Zero restores automatic matching and 255 explicitly marks a new line.
pub const NEW_LINE: u8 = 255;

fn rows(old: &[&str], new: &[&str], choices: &[u8]) -> Result<Value, &'static str> {
    if !choices.is_empty() && choices.len() != new.len() {
        return Err("invalid");
    }
    let mut matches = pair(old, new);
    let mut used = vec![false; old.len()];
    for m in &matches {
        if let Match::Pair(i) = m {
            used[*i] = true;
        }
    }
    for (m, &choice) in matches.iter_mut().zip(choices) {
        if choice == 0 {
            continue;
        }
        if matches!(m, Match::Pair(_)) {
            return Err("invalid");
        }
        if choice == NEW_LINE {
            *m = Match::Added;
            continue;
        }
        let index = usize::from(choice) - 1;
        if index >= old.len() || used[index] {
            return Err("invalid");
        }
        used[index] = true;
        *m = Match::Pair(index);
    }
    let rows: Vec<_> = matches
        .into_iter()
        .zip(new)
        .enumerate()
        .map(|(index, (m, text))| {
            let mut row = match m {
                Match::Pair(i) => json!({"from":i,"runs":compare(old[i],text)}),
                Match::Review => json!({"review":true}),
                Match::Added => json!({"runs":[["ins",text]]}),
            };
            if let Some(&choice) = choices.get(index)
                && choice != 0
            {
                row["choice"] = json!(choice);
            }
            row
        })
        .collect();
    Ok(Value::Array(rows))
}

pub fn compare_text(before: &str, after: &str) -> Result<Value, &'static str> {
    review_text(before, after, &[])
}

pub fn review_text(before: &str, after: &str, choices: &[u8]) -> Result<Value, &'static str> {
    fn lines(text: &str) -> Result<Vec<&str>, &'static str> {
        if text.len() > 8192 {
            return Err("limit");
        }
        if text.trim().is_empty() {
            return Err("empty");
        }
        let lines: Vec<_> = text.split('\n').collect();
        if lines.len() > 80 || lines.iter().any(|line| line.chars().count() > 512) {
            return Err("limit");
        }
        Ok(lines)
    }
    let old = lines(before)?;
    let new = lines(after)?;
    Ok(json!({"before":old,"after":new,"rows":rows(&old,&new,choices)?}))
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
        draft["rows"] = rows(&old, &new, &[]).unwrap();
    }
    drafts
}

// All pointers belong to this instance. The worker copies the result before disposal.
#[cfg(target_arch = "wasm32")]
mod web {
    use std::{cell::RefCell, sync::LazyLock};
    thread_local! {
        static INPUT: RefCell<[u8; 16384 + 80]> = const { RefCell::new([0; 16384 + 80]) };
        static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn input_ptr() -> *mut u8 {
        INPUT.with_borrow_mut(|bytes| bytes.as_mut_ptr())
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn run_comparison(first: usize, second: usize, count: usize) -> *const u8 {
        let result = INPUT
            .with_borrow(|bytes| {
                if first > 8192 || second > 8192 || count > 80 {
                    return Err("limit");
                }
                let before = std::str::from_utf8(&bytes[..first]).map_err(|_| "invalid")?;
                let after =
                    std::str::from_utf8(&bytes[first..first + second]).map_err(|_| "invalid")?;
                super::review_text(
                    before,
                    after,
                    &bytes[first + second..first + second + count],
                )
            })
            .unwrap_or_else(|error| serde_json::json!({"error":error}));
        OUTPUT.with_borrow_mut(|data| {
            *data = result.to_string();
            data.as_ptr()
        })
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn output_len() -> usize {
        OUTPUT.with_borrow(String::len)
    }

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
