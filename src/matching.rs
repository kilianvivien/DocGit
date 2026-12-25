//! Pair the blocks of a returned text with those of the text it started from.
//! A pair needs evidence. Anything doubtful is left for a person to answer.
use similar::{Algorithm, DiffOp, capture_diff_slices, get_diff_ratio};
use std::{collections::HashMap, ops::Range};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Match {
    Pair(usize),
    Review,
    Added,
}

/// Similar enough wherever the block now stands.
const ANYWHERE: f32 = 0.7;
/// Similar enough between neighbours that are already paired.
const NEARBY: f32 = 0.5;
/// Similar enough when one block and one original are all that remain between two neighbours.
const ALONE: f32 = 0.4;
/// Below this, two clauses share little more than ordinary words.
const UNRELATED: f32 = 0.3;
/// Share of a block's words found in a neighbour's original when a paragraph was split.
const SPLIT: f32 = 0.8;
/// How far the best candidate must be ahead of the next one.
const MARGIN: f32 = 0.1;

/// Drop article numbers and bullets for candidate selection only.
/// The original strings are always the ones shown and compared.
pub(crate) fn key(text: &str) -> &str {
    let mut rest = text.trim_start();
    if let Some(after) = rest
        .strip_prefix("Article ")
        .or_else(|| rest.strip_prefix("ARTICLE "))
    {
        let title = after.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
        if title.len() < after.len()
            && let Some(title) = title.strip_prefix([' ', '\u{a0}']).map(str::trim_start)
            && let Some(title) = title.strip_prefix(['·', '-', '–', '—', ':'])
        {
            return title.trim_start();
        }
        return text;
    }
    rest = rest
        .trim_start_matches(['*', '•', '-', '–', '—'])
        .trim_start();
    let after = rest.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
    let number = &rest[..rest.len() - after.len()];
    if number.contains('.') && number.starts_with(|c: char| c.is_ascii_digit()) {
        rest = after.trim_start();
    }
    if rest.is_empty() { text } else { rest }
}

/// Case, accents and the apostrophe shape often change when a file is saved again.
fn fold(word: &str) -> String {
    word.chars()
        .flat_map(char::to_lowercase)
        .filter_map(|c| {
            Some(match c {
                'à' | 'â' | 'ä' => 'a',
                'é' | 'è' | 'ê' | 'ë' => 'e',
                'î' | 'ï' => 'i',
                'ô' | 'ö' => 'o',
                'ù' | 'û' | 'ü' => 'u',
                'ç' => 'c',
                '’' => '\'',
                '\u{300}'..='\u{36f}' => return None,
                _ => c,
            })
        })
        .collect()
}

/// Count the words two sorted lists have in common, with repetitions.
fn shared(mut a: &[usize], mut b: &[usize]) -> usize {
    let mut count = 0;
    while let ([x, rest_a @ ..], [y, rest_b @ ..]) = (a, b) {
        count += usize::from(x == y);
        (a, b) = (
            if x <= y { rest_a } else { a },
            if y <= x { rest_b } else { b },
        );
    }
    count
}

/// Similarity of every block still in play. Blocks with an identical twin are out of play.
struct Scores {
    rows: Vec<Vec<f32>>,
    /// The words of each block, as numbers.
    old: Vec<Vec<usize>>,
    new: Vec<Vec<usize>>,
}

impl Scores {
    fn new(before: &[&str], after: &[&str], to: &[Option<usize>], used: &[bool]) -> Self {
        let mut known = HashMap::new();
        let mut words = |texts: &[&str]| -> Vec<Vec<usize>> {
            let mut number = |word: &str| {
                let next = known.len();
                *known.entry(fold(word)).or_insert(next)
            };
            let split = |t: &&str| key(t).unicode_words().map(&mut number).collect();
            texts.iter().map(split).collect()
        };
        let (old, new) = (words(before), words(after));
        let sorted = |blocks: &[Vec<usize>]| -> Vec<Vec<usize>> {
            let sort = |b: &Vec<usize>| {
                let mut b = b.clone();
                b.sort_unstable();
                b
            };
            blocks.iter().map(sort).collect()
        };
        let (old_sorted, new_sorted) = (sorted(&old), sorted(&new));
        let score = |i: usize, j: usize| {
            if to[i].is_some() || used[j] {
                return 0.0;
            }
            if key(before[j]) == key(after[i]) {
                return 1.0;
            }
            if old[j].is_empty() || new[i].is_empty() {
                return 0.0;
            }
            // Shared words in any order bound the similarity. Below UNRELATED the exact
            // value changes no decision, and most comparisons stop here.
            let total = old[j].len() + new[i].len();
            let bound = 2.0 * shared(&old_sorted[j], &new_sorted[i]) as f32 / total as f32;
            if bound < UNRELATED {
                return bound;
            }
            let ops = capture_diff_slices(Algorithm::Myers, &old[j], &new[i]);
            // Same words with other punctuation: close, but an exact twin comes first.
            get_diff_ratio(&ops, old[j].len(), new[i].len()).min(0.999)
        };
        let row = |i| (0..before.len()).map(|j| score(i, j)).collect();
        let rows = (0..after.len()).map(row).collect();
        Self { rows, old, new }
    }

    /// Whether block `i` looks like a piece cut from original `j`.
    fn piece(&self, i: usize, j: usize) -> bool {
        let (whole, part) = (&self.old[j], &self.new[i]);
        // Titles and other very short blocks are found inside almost any clause.
        if part.len() < 4 || part.len() >= whole.len() {
            return false;
        }
        let kept: usize = capture_diff_slices(Algorithm::Myers, whole, part)
            .iter()
            .map(|op| match op {
                DiffOp::Equal { len, .. } => *len,
                _ => 0,
            })
            .sum();
        kept as f32 >= SPLIT * part.len() as f32
    }

    /// Whether another candidate is too close to `best` to ignore.
    fn competes(best: f32, other: f32) -> bool {
        other >= best || (best < 1.0 && other > best - MARGIN)
    }

    /// The only convincing original for block `i`, among the given rows and columns.
    fn winner(&self, i: usize, rows: &[usize], columns: &[usize]) -> Option<(usize, f32)> {
        let row = &self.rows[i];
        let &j = columns
            .iter()
            .max_by(|a, b| row[**a].total_cmp(&row[**b]))?;
        let best = row[j];
        let rival = columns
            .iter()
            .any(|&k| k != j && Self::competes(best, row[k]))
            || (rows.iter()).any(|&k| k != i && Self::competes(best, self.rows[k][j]));
        (!rival).then_some((j, best))
    }
}

/// A run of returned blocks without a match, and the originals left between its neighbours.
struct Gap {
    returned: Range<usize>,
    originals: Vec<usize>,
    /// Both neighbours are known, and nothing else stands between them.
    closed: bool,
}

fn gaps(to: &[Option<usize>], used: &[bool]) -> Vec<Gap> {
    let mut found = Vec::new();
    let mut start = 0;
    while start < to.len() {
        if to[start].is_some() {
            start += 1;
            continue;
        }
        let end = (start..to.len())
            .find(|&i| to[i].is_some())
            .unwrap_or(to.len());
        // The start and the end of the text count as neighbours, unless nothing else is known.
        if start > 0 || end < to.len() {
            let first = start.checked_sub(1).map_or(0, |i| to[i].unwrap() + 1);
            let last = to.get(end).map_or(used.len(), |j| j.unwrap());
            let after_left = first..(first..used.len()).find(|&j| used[j]).unwrap_or(used.len());
            let before_right = (0..last).rev().find(|&j| used[j]).map_or(0, |j| j + 1)..last;
            let closed = after_left == before_right;
            let mut originals: Vec<_> = after_left.chain(before_right).collect();
            originals.sort_unstable();
            originals.dedup();
            found.push(Gap {
                returned: start..end,
                originals,
                closed,
            });
        }
        start = end;
    }
    found
}

pub fn pair(before: &[&str], after: &[&str]) -> Vec<Match> {
    let mut to = vec![None; after.len()];
    let mut used = vec![false; before.len()];

    // 1. Identical blocks that occur once on each side.
    let mut seen: HashMap<&str, (Vec<usize>, Vec<usize>)> = HashMap::new();
    for (j, text) in before.iter().enumerate() {
        seen.entry(text).or_default().0.push(j);
    }
    for (i, text) in after.iter().enumerate() {
        seen.entry(text).or_default().1.push(i);
    }
    for (originals, returned) in seen.values() {
        if let ([j], [i]) = (&originals[..], &returned[..]) {
            to[*i] = Some(*j);
            used[*j] = true;
        }
    }
    // Identical twins are told apart by a neighbour that is already paired.
    for i in 1..after.len() {
        let next = to[i - 1].map(|j| j + 1);
        if let Some(j) = next.filter(|&j| j < before.len())
            && to[i].is_none()
            && !used[j]
            && before[j] == after[i]
        {
            to[i] = Some(j);
            used[j] = true;
        }
    }
    for i in (1..after.len()).rev() {
        let previous = to[i].and_then(|j| j.checked_sub(1));
        if let Some(j) = previous
            && to[i - 1].is_none()
            && !used[j]
            && before[j] == after[i - 1]
        {
            to[i - 1] = Some(j);
            used[j] = true;
        }
    }
    let scores = Scores::new(before, after, &to, &used);

    // 2. Blocks that resemble one original clearly better than any other.
    let rows: Vec<_> = (0..after.len()).collect();
    let columns: Vec<_> = (0..before.len()).collect();
    let clear: Vec<_> = rows
        .iter()
        .filter(|&&i| to[i].is_none())
        .filter_map(|&i| Some((i, scores.winner(i, &rows, &columns)?)))
        .filter(|(_, (_, score))| *score >= ANYWHERE)
        .collect();
    for (i, (j, _)) in clear {
        to[i] = Some(j);
        used[j] = true;
    }

    // 3. Between known neighbours, less resemblance is needed and duplicates can be told apart.
    // Position alone never decides. Each new pair is a neighbour for the next round.
    loop {
        let free: Vec<_> = (0..before.len()).filter(|&j| !used[j]).collect();
        let open: Vec<_> = (0..after.len()).filter(|&i| to[i].is_none()).collect();
        let mut near = Vec::new();
        for gap in gaps(&to, &used) {
            let alone = gap.closed && gap.returned.len() == 1 && gap.originals.len() == 1;
            let enough = if alone { ALONE } else { NEARBY };
            let rows: Vec<_> = gap.returned.clone().collect();
            for &i in &rows {
                let Some((j, score)) = scores.winner(i, &rows, &gap.originals) else {
                    continue;
                };
                // Nothing left elsewhere may resemble either block more.
                let best = free.iter().all(|&k| scores.rows[i][k] <= score)
                    && open.iter().all(|&k| scores.rows[k][j] <= score);
                if score >= enough && best {
                    near.push((i, j));
                }
            }
        }
        let known = to.iter().flatten().count();
        for (i, j) in near {
            if to[i].is_none() && !used[j] {
                to[i] = Some(j);
                used[j] = true;
            }
        }
        if to.iter().flatten().count() == known {
            break;
        }
    }

    // 4. What remains is new, or a question.
    let mut result: Vec<_> = (0..after.len())
        .map(|i| match to[i] {
            Some(j) => Match::Pair(j),
            None if scores.rows[i].iter().all(|s| *s == 0.0) => Match::Added,
            None => Match::Review,
        })
        .collect();
    for gap in gaps(&to, &used) {
        // Its neighbours stood side by side, no remaining original resembles it,
        // and it was not cut from one of these neighbours.
        if gap.closed && gap.originals.is_empty() {
            let Range { start, end } = gap.returned;
            let mut around = [start.checked_sub(1), Some(end)]
                .into_iter()
                .flatten()
                .filter_map(|i| *to.get(i)?);
            let sides = [around.next(), around.next()];
            for (i, m) in result.iter_mut().enumerate().take(end).skip(start) {
                let new = (0..before.len()).all(|j| used[j] || scores.rows[i][j] < UNRELATED);
                let cut = sides.iter().flatten().any(|&j| scores.piece(i, j));
                *m = if new && !cut {
                    Match::Added
                } else {
                    Match::Review
                };
            }
        }
    }
    result
}
