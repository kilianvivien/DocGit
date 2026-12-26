//! Lossless word comparisons for the English and French review views.
use similar::{Algorithm, DiffTag, TextDiff};
use unicode_segmentation::UnicodeSegmentation;

fn space(token: &str) -> bool {
    matches!(token, " " | "\u{a0}" | "\u{202f}")
}

// Unicode word boundaries already keep comma and point decimals together.
fn number(token: &str) -> bool {
    token.starts_with(|c: char| c.is_ascii_digit())
        && token
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, ',' | '.' | '\u{202f}'))
}

fn number_end(parts: &[(usize, &str)], start: usize) -> Option<usize> {
    let at = |i: usize| parts.get(i).map(|p| p.1).unwrap_or("");
    let mut i = start;
    match at(i) {
        "n" | "N" if at(i + 1) == "°" => {
            i += 2;
            if space(at(i)) {
                i += 1;
            }
        }
        "+" | "-" | "−"
            if i == 0 || space(at(i - 1)) || matches!(at(i - 1), "(" | "[" | "=" | "€" | "$") =>
        {
            i += 1
        }
        _ => {}
    }
    if !number(at(i)) {
        return None;
    }
    // Stop at a decimal fraction, or a space followed by a non-triad.
    while at(i).len() <= 3 && at(i).bytes().all(|b| b.is_ascii_digit()) && space(at(i + 1)) {
        let group = at(i + 2);
        if !number(group) || group.bytes().take_while(u8::is_ascii_digit).count() != 3 {
            break;
        }
        i += 2;
    }
    Some(i + 1)
}

fn tokens(text: &str) -> Vec<&str> {
    let parts: Vec<_> = text.split_word_bound_indices().collect();
    let mut out = Vec::with_capacity(parts.len());
    let mut i = 0;
    while i < parts.len() {
        let (start, word) = parts[i];
        if let Some(end) = number_end(&parts, i) {
            let limit = parts.get(end).map_or(text.len(), |part| part.0);
            out.push(&text[start..limit]);
            i = end;
            continue;
        }
        // Keep a shared elided article with its apostrophe. Other contractions
        // and names such as O’Neill remain single Unicode words.
        if let Some((prefix, rest)) = word.split_once(['’', '\''])
            && matches!(
                prefix.to_ascii_lowercase().as_str(),
                "l" | "d" | "j" | "m" | "t" | "s" | "n" | "c" | "qu"
            )
            && !rest.is_empty()
        {
            out.push(&word[..word.len() - rest.len()]);
            out.push(rest);
        } else {
            out.push(word);
        }
        i += 1;
    }
    out
}

fn connector(words: &[&str]) -> bool {
    match words {
        [gap] => space(gap),
        [left, word, right] => {
            space(left)
                && space(right)
                && matches!(
                    *word,
                    "a" | "an"
                        | "the"
                        | "of"
                        | "to"
                        | "and"
                        | "le"
                        | "la"
                        | "les"
                        | "de"
                        | "du"
                        | "des"
                        | "à"
                        | "et"
                )
        }
        _ => false,
    }
}

fn prose(words: &[&str]) -> bool {
    words.iter().any(|w| w.contains(char::is_alphabetic))
        && !words.iter().any(|w| w.contains(char::is_numeric))
}

pub fn compare(old: &str, new: &str) -> Vec<(&'static str, String)> {
    let (a, b) = (tokens(old), tokens(new));
    let diff = TextDiff::configure()
        .algorithm(Algorithm::Myers)
        .diff_slices(&a, &b);
    let ops = diff.ops();
    let mut runs = Vec::new();
    let mut i = 0;
    while i < ops.len() {
        let op = ops[i];
        i += 1;
        let mut left = op.old_range();
        let mut right = op.new_range();
        if op.tag() == DiffTag::Equal {
            runs.push(("same", a[left].concat()));
            continue;
        }
        // Only bridge prose replacements. Separate changes to numbers,
        // punctuation, whitespace and pure additions remain inspectable.
        if op.tag() == DiffTag::Replace && prose(&a[left.clone()]) && prose(&b[right.clone()]) {
            while let [gap, next, ..] = &ops[i..] {
                if gap.tag() != DiffTag::Equal
                    || !connector(&a[gap.old_range()])
                    || next.tag() != DiffTag::Replace
                    || !prose(&a[next.old_range()])
                    || !prose(&b[next.new_range()])
                {
                    break;
                }
                left.end = next.old_range().end;
                right.end = next.new_range().end;
                i += 2;
            }
        }
        if !left.is_empty() {
            runs.push(("del", a[left].concat()));
        }
        if !right.is_empty() {
            runs.push(("ins", b[right].concat()));
        }
    }
    runs
}

/// Where characters `from..to` of a text are in a later one, as far as they are still there. What
/// was added at their edges stays outside. Two ways of reading the edit have to agree: when one of
/// two equal words is gone, nobody can say which.
pub(crate) fn follow(old: &str, new: &str, from: usize, to: usize) -> Option<(usize, usize)> {
    if old == new {
        return Some((from, to));
    }
    let (a, b) = (tokens(old), tokens(new));
    let size = |words: &[&str]| words.iter().map(|w| w.chars().count()).sum::<usize>();
    let (all, there) = (size(&a), size(&b));
    let read = |a: &[&str], b: &[&str], from: usize, to: usize| {
        let diff = TextDiff::configure()
            .algorithm(Algorithm::Myers)
            .diff_slices(a, b);
        let (mut i, mut j) = (0, 0);
        let mut found: Option<(usize, usize)> = None;
        for op in diff.ops() {
            let (left, right) = (size(&a[op.old_range()]), size(&b[op.new_range()]));
            if op.tag() == DiffTag::Equal {
                let (start, end) = (from.max(i), to.min(i + left));
                // A caret stays with the words on either side of it.
                if start < end || from == to && start == end {
                    let (start, end) = (start - i + j, end - i + j);
                    found = Some((found.map_or(start, |f| f.0), end));
                    if from == to {
                        break;
                    }
                }
            }
            i += left;
            j += right;
        }
        found
    };
    let forward = read(&a, &b, from, to)?;
    let words: (Vec<_>, Vec<_>) = (
        a.iter().rev().copied().collect(),
        b.iter().rev().copied().collect(),
    );
    // Tokens are turned around, not their letters, so the places are counted from the end.
    let (end, start) = read(&words.0, &words.1, all - to, all - from)?;
    let backward = (there - start, there - end);
    (forward == backward || from == to).then_some(forward)
}

/// Align replacements on byte boundaries in the proposal. Each group carries
/// the complete corresponding wording for every source, including unchanged ones.
pub(crate) fn groups(base: &str, versions: &[String]) -> Vec<serde_json::Value> {
    let mut edits = Vec::new();
    for (source, text) in versions.iter().enumerate() {
        let mut at = 0;
        for (kind, word) in compare(base, text) {
            let end = at + if kind == "ins" { 0 } else { word.len() };
            if kind != "same" {
                edits.push((
                    at,
                    end,
                    source,
                    if kind == "ins" { word } else { String::new() },
                ));
            }
            at = end;
        }
    }
    edits.sort_by_key(|e| e.0);
    let mut result = vec![];
    let mut at = 0;
    let mut rest = edits.as_slice();
    while let Some(first) = rest.first() {
        let start = first.0;
        let mut end = start;
        let mut i = 0;
        while i < rest.len() && rest[i].0 <= end {
            end = end.max(rest[i].1);
            i += 1;
        }
        let mut words = vec![String::new(); versions.len()];
        let mut cursor = vec![start; versions.len()];
        for (a, b, source, insert) in &rest[..i] {
            words[*source].push_str(&base[cursor[*source]..*a]);
            words[*source].push_str(insert);
            cursor[*source] = *b;
        }
        for (text, pos) in words.iter_mut().zip(cursor) {
            text.push_str(&base[pos..end]);
        }
        result.push(
            serde_json::json!({"prefix":&base[at..start],"base":&base[start..end],"words":words}),
        );
        at = end;
        rest = &rest[i..];
    }
    if at < base.len() {
        result.push(
            serde_json::json!({"prefix":&base[at..],"base":"","words":vec!["";versions.len()]}),
        );
    }
    result
}
