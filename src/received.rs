//! A document that came back: which passage is which, and what its author changed.
use crate::{
    document::{Block, Document, Ids, Style, changes, leaves},
    formats::docx::{Found, Word},
    matching::{Match, key, pair},
};
use serde_json::{Value, json};
use similar::{Algorithm, DiffOp, capture_diff_slices};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// A person's answer for one returned line: the original it continues, or none.
pub type Answers = BTreeMap<usize, Option<usize>>;

pub struct Review {
    pub text: Document,
    /// What the interface lists, in the order of the returned text.
    pub changes: Vec<Value>,
    /// Originals without a returned line. Each can still be the answer to a question.
    pub left: Vec<Value>,
    /// Questions without an answer. These lines count as new.
    pub open: usize,
    /// Blocks changed without a tracked change, in a file that has some.
    pub unmarked: Vec<String>,
    /// The ID of each returned line.
    pub lines: Vec<String>,
}

/// A paragraph, item or cell: its ID and its text.
type Line<'a> = (&'a str, String);

fn texts<'a>(lines: &'a [Line]) -> Vec<&'a str> {
    lines.iter().map(|l| l.1.as_str()).collect()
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

/// In a table that kept its shape, a cell is known by its place: "12" and "14" share no word.
fn cells(from: &Document, returned: &[Block], found: &mut [Match]) {
    let shape = |b: &Block| (b.rows.len(), b.rows.first().map_or(0, Vec::len));
    // Each table with the line of its first cell.
    let tables = |blocks: &[Block]| {
        let mut line = 0;
        let mut out = Vec::new();
        for block in blocks {
            if block.style == Style::Table {
                out.push((line, shape(block)));
            }
            line += leaves([block]).count();
        }
        out
    };
    let mut used: BTreeSet<_> = (found.iter())
        .filter_map(|m| match m {
            Match::Pair(j) => Some(*j),
            _ => None,
        })
        .collect();
    let old = tables(&from.blocks);
    for (at, size) in tables(returned) {
        let count = size.0 * size.1;
        let here = &mut found[at..at + count];
        let same = old.iter().find(|(start, was)| {
            let stays = |(i, m): (usize, &Match)| *m == Match::Pair(start + i);
            // Half of its cells are where they were.
            let kept = here.iter().enumerate().filter(|m| stays(*m)).count();
            *was == size && kept * 2 >= count
        });
        let Some((start, _)) = same else { continue };
        for (i, m) in here.iter_mut().enumerate() {
            if !matches!(m, Match::Pair(_)) && used.insert(start + i) {
                *m = Match::Pair(start + i);
            }
        }
    }
}

/// The blocks that the author changed without marking it, found in the text with every tracked
/// change rejected. It should be the text that was sent.
fn silent(from: &[Line], rejected: &[&str], returned: &[(String, String)]) -> BTreeSet<String> {
    let old = texts(from);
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
    for ((id, line), kept) in from.iter().zip(kept) {
        let same = kept == Some(line.as_str())
            || kept.is_none()
                && unplaced.get_mut(line.as_str()).is_some_and(|n| {
                    let left = *n > 0;
                    *n = n.saturating_sub(1);
                    left
                });
        if !same {
            silent.insert((*id).to_owned());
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
            silent.extend(moved.iter().map(|&j| from[j].0.to_owned()));
        }
    }
    // A new line that is there without the tracked changes was not marked as new.
    let known: BTreeSet<_> = from.iter().map(|b| b.0).collect();
    let new: Vec<_> = (returned.iter())
        .filter(|b| !known.contains(b.0.as_str()) && !b.1.trim().is_empty())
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
    from: &Document,
    last: Option<&Document>,
    answers: &Answers,
    ids: &mut Ids,
) -> Option<Review> {
    let start = from.lines();
    let old = texts(&start);
    let new: Vec<_> = word.lines.iter().map(String::as_str).collect();
    let mut found = matches(&old, &new);
    cells(from, &word.blocks, &mut found);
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

    let known: BTreeSet<_> = start.iter().map(|b| b.0).collect();
    let before: Vec<_> = (last.iter().flat_map(|t| t.lines()))
        .filter(|b| !known.contains(b.0))
        .collect();
    let mut blocks: Vec<_> = (found.iter().zip(&new))
        .map(|(m, line)| {
            let id = match m {
                Match::Pair(j) => Some(start[*j].0.to_owned()),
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
            blocks[i].0 = Some(before[*j].0.to_owned());
        }
    }
    let named: Vec<(String, String)> = (blocks.into_iter())
        .map(|(id, line)| (id.unwrap_or_else(|| ids.fresh()), line))
        .collect();
    let given: Vec<_> = named.iter().map(|(id, _)| id.clone()).collect();
    let text = from.arrange(last, &word.blocks, &given, ids);

    let silent = match &word.rejected {
        Some(rejected) => {
            let rejected: Vec<_> = rejected.iter().map(String::as_str).collect();
            silent(&start, &rejected, &named)
        }
        None => BTreeSet::new(),
    };
    let place: HashMap<_, _> = (named.iter().enumerate())
        .map(|(i, b)| (b.0.as_str(), i))
        .collect();
    let mut unmarked = Vec::new();
    let mut listed = Vec::new();
    for change in changes(Some(from), &text) {
        let mut row = change.json();
        // A move is listed once, for all the passages that moved together.
        let start = place
            .get(change.id.as_str())
            .copied()
            .unwrap_or(named.len());
        let together = named[start..].iter().map(|b| &b.0);
        let mut together = together
            .filter(|id| known.contains(id.as_str()))
            .take(change.count);
        let id = change.id;
        if silent.contains(&id) || change.moved && together.any(|id| silent.contains(id)) {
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
            listed.push(
                json!({"id": named[i].0, "moved": false, "runs": runs, "line": i, "answer": j}),
            );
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
        lines: given,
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
    let mut about = json!({"tracked": word.rejected.is_some(), "found": found});
    if !word.remarks.is_empty() {
        about["comments"] = json!(word.remarks.len());
    }
    about
}
