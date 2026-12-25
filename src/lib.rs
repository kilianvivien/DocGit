//! Feasibility experiment for short, synthetic drafts.
use serde_json::{Value, json};

pub mod map;
mod matching;
mod plain;
pub mod project;
pub mod store;
mod words;
pub use matching::{Match, pair};
pub use words::compare;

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

#[cfg(target_arch = "wasm32")]
mod bridge;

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
