//! A document that came back: which passage is which, and what its author changed.
use crate::{
    formats::docx::{Found, Word},
    matching::{Match, key, pair},
    plain::{Ids, Text},
    project::{Change, changes},
};
use serde_json::{Value, json};
use similar::{Algorithm, DiffOp, capture_diff_slices};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// A person's answer for one returned line: the original it continues, or none.
pub type Answers = BTreeMap<usize, Option<usize>>;

pub struct Review {
    pub text: Text,
    /// What the interface lists, in the order of the returned text.
    pub changes: Vec<Value>,
    /// Originals without a returned line. Each can still be the answer to a question.
    pub left: Vec<Value>,
    /// Questions without an answer. These lines count as new.
    pub open: usize,
    /// Blocks changed without a tracked change, in a file that has some.
    pub unmarked: Vec<String>,
}

fn lines(text: &Text) -> Vec<&str> {
    text.blocks.iter().map(|b| b.1.as_str()).collect()
}

fn matches(from: &[&str], to: &[&str]) -> Vec<Match> {
    if from == to {
        return (0..to.len()).map(Match::Pair).collect();
    }
    let mut found = pair(from, to);
    // Nobody can say which blank line is which, and nothing depends on it.
    for (m, line) in found.iter_mut().zip(to) {
        if *m == Match::Review && line.trim().is_empty() {
            *m = Match::Added;
        }
    }
    found
}

/// The blocks that the author changed without marking it, found in the text with every tracked
/// change rejected. It should be the text that was sent.
fn silent(from: &Text, rejected: &[&str], returned: &Text) -> BTreeSet<String> {
    let old = lines(from);
    if old == rejected {
        return BTreeSet::new();
    }
    let found = matches(&old, rejected);
    // A twin that could not be placed is still there, so its originals were not touched.
    let mut unplaced: HashMap<&str, usize> = HashMap::new();
    let mut added = Vec::new();
    let mut kept = vec![None; old.len()];
    for (m, line) in found.iter().zip(rejected) {
        match m {
            Match::Pair(j) => kept[*j] = Some(*line),
            _ => {
                *unplaced.entry(line).or_default() += 1;
                added.push(*line);
            }
        }
    }
    let mut silent = BTreeSet::new();
    for ((id, line), kept) in from.blocks.iter().zip(kept) {
        let same = kept == Some(line)
            || kept.is_none()
                && unplaced.get_mut(line.as_str()).is_some_and(|n| {
                    let left = *n > 0;
                    *n = n.saturating_sub(1);
                    left
                });
        if !same {
            silent.insert(id.clone());
        }
    }
    // A passage that stands elsewhere without the tracked changes was moved in silence.
    let order: Vec<_> = (found.iter())
        .filter_map(|m| match m {
            Match::Pair(j) => Some(*j),
            _ => None,
        })
        .collect();
    let start: Vec<_> = (0..old.len()).collect();
    for op in capture_diff_slices(Algorithm::Myers, &start, &order) {
        if !matches!(op, DiffOp::Equal { .. }) {
            let moved = &order[op.new_range()];
            silent.extend(moved.iter().map(|&j| from.blocks[j].0.clone()));
        }
    }
    // A new line that is there without the tracked changes was not marked as new.
    let known: BTreeSet<_> = from.blocks.iter().map(|b| &b.0).collect();
    let new: Vec<_> = (returned.blocks.iter())
        .filter(|b| !known.contains(&b.0) && !b.1.trim().is_empty())
        .collect();
    let texts: Vec<_> = new.iter().map(|b| b.1.as_str()).collect();
    for (m, (id, line)) in pair(&added, &texts).iter().zip(new) {
        if matches!(m, Match::Pair(_)) || added.contains(&line.as_str()) {
            silent.insert(id.clone());
        }
    }
    silent
}

/// Compare a file with the version it started from. `last` is the previous text of the same
/// source: a passage it had already added is the same passage now.
/// `None` when an answer does not fit, for example an original used twice.
pub fn review(
    word: &Word,
    from: &Text,
    last: Option<&Text>,
    answers: &Answers,
    ids: &mut Ids,
) -> Option<Review> {
    let old = lines(from);
    let new: Vec<_> = word.lines.iter().map(String::as_str).collect();
    let mut found = matches(&old, &new);
    let mut used = vec![false; old.len()];
    for m in &found {
        if let Match::Pair(j) = m {
            used[*j] = true;
        }
    }
    for (&i, answer) in answers {
        // Only a question or an addition can be answered.
        if matches!(found.get(i)?, Match::Pair(_)) {
            return None;
        }
        found[i] = match *answer {
            Some(j) if used.get(j) == Some(&false) => {
                used[j] = true;
                Match::Pair(j)
            }
            Some(_) => return None,
            None => Match::Added,
        };
    }

    let known: BTreeSet<_> = from.blocks.iter().map(|b| &b.0).collect();
    let mut before: Vec<_> = (last.iter().flat_map(|t| &t.blocks))
        .filter(|b| !known.contains(&b.0))
        .collect();
    let mut blocks: Vec<_> = (found.iter().zip(&new))
        .map(|(m, line)| {
            let id = match m {
                Match::Pair(j) => Some(from.blocks[*j].0.clone()),
                _ => None,
            };
            (id, line.to_string())
        })
        .collect();
    let fresh: Vec<_> = (0..blocks.len())
        .filter(|&i| blocks[i].0.is_none())
        .collect();
    let earlier: Vec<_> = before.iter().map(|b| b.1.as_str()).collect();
    let now: Vec<_> = fresh.iter().map(|&i| new[i]).collect();
    for (m, i) in matches(&earlier, &now).iter().zip(fresh) {
        if let Match::Pair(j) = m {
            blocks[i].0 = Some(before[*j].0.clone());
        }
    }
    before.clear();
    let blocks = (blocks.into_iter())
        .map(|(id, line)| (id.unwrap_or_else(|| ids.next()), line))
        .collect();
    let text = from.with(blocks);

    let silent = match &word.rejected {
        Some(rejected) => {
            let rejected: Vec<_> = rejected.iter().map(String::as_str).collect();
            silent(from, &rejected, &text)
        }
        None => BTreeSet::new(),
    };
    let place: HashMap<_, _> = (text.blocks.iter().enumerate())
        .map(|(i, b)| (b.0.as_str(), i))
        .collect();
    let mut unmarked = Vec::new();
    let mut listed = Vec::new();
    for Change { id, moved, runs } in changes(Some(from), &text) {
        let mut row = json!({"moved": moved, "runs": runs});
        if silent.contains(&id) {
            row["unmarked"] = true.into();
            unmarked.push(id.clone());
        }
        if let Some(&i) = place.get(id.as_str()) {
            row["line"] = i.into();
            if let Some(answer) = answers.get(&i) {
                row["answer"] = json!(answer.map_or(-1, |j| j as i64));
            }
            match found[i] {
                Match::Review => row["ask"] = true.into(),
                Match::Added => row["new"] = true.into(),
                Match::Pair(_) => {}
            }
        }
        listed.push(row);
    }
    // An answer that leaves no difference must stay in view, or it could not be changed.
    for (&i, answer) in answers {
        if let (Some(j), false) = (answer, listed.iter().any(|r| r["line"] == i)) {
            let runs = [("same", new[i])];
            listed.push(json!({"moved": false, "runs": runs, "line": i, "answer": j}));
        }
    }
    let left = (0..old.len())
        .filter(|&j| !used[j] && !old[j].trim().is_empty())
        .map(|j| json!({"line": j, "text": old[j]}))
        .collect();
    Some(Review {
        text,
        changes: listed,
        left,
        open: found.iter().filter(|m| **m == Match::Review).count(),
        unmarked,
    })
}

/// How much of the text two versions share, from 0 to 1, by lines that are identical apart from
/// their number. Moving one article renumbers the others.
/// As a fraction, so that equal scores are exactly equal.
#[derive(Clone, Copy, Debug)]
pub struct Share(usize, usize);

impl Share {
    pub fn new(a: &[&str], b: &[&str]) -> Self {
        let mut count: HashMap<&str, usize> = HashMap::new();
        let full = |t: &&&str| !t.trim().is_empty();
        for line in a.iter().filter(full) {
            *count.entry(key(line)).or_default() += 1;
        }
        let mut same = 0;
        for line in b.iter().filter(full) {
            if let Some(n) = count.get_mut(key(line)).filter(|n| **n > 0) {
                *n -= 1;
                same += 2;
            }
        }
        let all = a.iter().filter(full).count() + b.iter().filter(full).count();
        Self(same, all.max(1))
    }

    /// Below half, the file could as well come from somewhere else.
    pub fn enough(self) -> bool {
        self.0 * 2 >= self.1
    }
}
impl PartialEq for Share {
    fn eq(&self, other: &Self) -> bool {
        self.0 * other.1 == other.0 * self.1
    }
}
impl PartialOrd for Share {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        (self.0 * other.1).partial_cmp(&(other.0 * self.1))
    }
}

/// What the file holds, before anything is written.
pub fn describe(word: &Word) -> Value {
    let found: &Found = &word.found;
    json!({"text": word.lines.join("\n"), "tracked": word.rejected.is_some(), "found": found})
}
