//! The context of a project: documents that people and agents consult, and that are not part of
//! the text. Each one is kept as Markdown. The file that it came from is not kept.
//!
//! The index says in a few words what each document holds. It is written by a model, so each
//! entry names the exact text it was made from: after a change it counts as out of date.
use crate::store::{Edits, Error, Files, Result};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

const DOCUMENTS: &str = "documents/";
const INDEX: &str = "index/";
/// Every document travels with the project and is read in memory, so there is an end to it.
const COUNT: usize = 200;
const TOTAL: usize = 16 << 20;
const SUMMARY: usize = 2000;
const KEYWORDS: usize = 24;
const HEADINGS: usize = 60;
/// A longer paragraph is cut around the first word found.
const EXCERPT: usize = 700;

pub(crate) struct Document {
    pub id: String,
    pub name: String,
    pub markdown: String,
    about: Value,
}

/// A document as the project keeps it.
pub(crate) fn document(about: Value, markdown: String) -> Value {
    let mut whole = about;
    whole["markdown"] = json!(markdown);
    whole
}

pub(crate) fn path(id: &str) -> String {
    format!("{DOCUMENTS}{id}.json")
}

fn entry(id: &str) -> String {
    format!("{INDEX}{id}.json")
}

/// Names the exact text that an entry of the index is about.
pub(crate) fn mark(markdown: &str) -> String {
    let hash = Sha256::digest(markdown);
    hash[..16].iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn read(files: &Files) -> Result<Vec<Document>> {
    let mut all = Vec::new();
    for (path, data) in files {
        let Some(id) = path
            .strip_prefix(DOCUMENTS)
            .and_then(|p| p.strip_suffix(".json"))
        else {
            continue;
        };
        let mut about: Value = serde_json::from_slice(data).map_err(|_| Error::Unsupported)?;
        let Value::String(markdown) = about["markdown"].take() else {
            return Err(Error::Unsupported);
        };
        all.push(Document {
            id: id.to_owned(),
            name: about["name"].as_str().unwrap_or(id).to_owned(),
            markdown,
            about,
        });
    }
    // In the order they came, whatever their IDs.
    all.sort_by(|a, b| {
        let key = |d: &Document| (d.about["time"].as_i64(), d.name.clone(), d.id.clone());
        key(a).cmp(&key(b))
    });
    Ok(all)
}

/// Refuse what would not fit, or a text that is already there.
pub(crate) fn admit(all: &[Document], replaced: Option<&str>, markdown: &str) -> Result<()> {
    if replaced.is_some_and(|id| all.iter().all(|d| d.id != id)) {
        return Err(Error::Unknown("context".into()));
    }
    if let Some(same) = all.iter().find(|d| d.markdown == markdown) {
        return Err(Error::Exists(same.name.clone()));
    }
    let others = || all.iter().filter(|d| Some(d.id.as_str()) != replaced);
    let size: usize = others().map(|d| d.markdown.len()).sum();
    if others().count() >= COUNT || size + markdown.len() > TOTAL {
        return Err(Error::Unknown("contextFull".into()));
    }
    Ok(())
}

/// Lines with their number, and whether they are a heading. A `#` in a block of code is not one.
fn lines(markdown: &str) -> impl Iterator<Item = (usize, &str, Option<usize>)> {
    let mut code = false;
    markdown.lines().enumerate().map(move |(at, line)| {
        if line.trim_start().starts_with("```") {
            code = !code;
        }
        let level = line.bytes().take_while(|b| *b == b'#').count();
        let title = !code && (1..=6).contains(&level) && line[level..].starts_with(' ');
        (at + 1, line, title.then_some(level))
    })
}

/// What a reader sees of a heading: no marks, no escapes.
fn shown(line: &str) -> String {
    let line = line.trim_start_matches('#').trim();
    let mut out = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.extend(chars.next()),
            '*' | '`' => {}
            c => out.push(c),
        }
    }
    out
}

fn describe(document: &Document, files: &Files) -> Value {
    let mut out = document.about.clone();
    if let Some(fields) = out.as_object_mut() {
        fields.remove("markdown");
    }
    let of = mark(&document.markdown);
    let headings: Vec<_> = lines(&document.markdown)
        .filter_map(|(line, text, level)| {
            Some(json!({"line": line, "level": level?, "text": shown(text)}))
        })
        .take(HEADINGS)
        .collect();
    out["id"] = json!(document.id);
    out["name"] = json!(document.name);
    out["characters"] = json!(document.markdown.chars().count());
    out["lines"] = json!(document.markdown.lines().count());
    out["headings"] = json!(headings);
    if let Some(kept) = summary(files, &document.id) {
        let mut kept = kept;
        kept["stale"] = json!(kept["of"] != of);
        out["index"] = kept;
    }
    out["of"] = json!(of);
    out
}

fn summary(files: &Files, id: &str) -> Option<Value> {
    let kept: Value = serde_json::from_slice(files.get(&entry(id))?).ok()?;
    kept["summary"].is_string().then_some(kept)
}

pub(crate) fn list(files: &Files) -> Result<Value> {
    let all = read(files)?;
    let size: usize = all.iter().map(|d| d.markdown.len()).sum();
    let rows: Vec<_> = all.iter().map(|d| describe(d, files)).collect();
    Ok(json!({
        "documents": rows,
        // Not `bytes`, which is how a file is handed to the page.
        "size": size,
        "most": {"documents": COUNT, "size": TOTAL},
    }))
}

pub(crate) fn whole(files: &Files, id: &str) -> Result<Value> {
    let all = read(files)?;
    let found = all.iter().find(|d| d.id == id);
    let found = found.ok_or_else(|| Error::Unknown("context".into()))?;
    let mut out = describe(found, files);
    out["markdown"] = json!(found.markdown);
    Ok(out)
}

/// Take documents out, with what the index says of them.
pub(crate) fn without(files: &Files, ids: &Value) -> Result<Edits> {
    let ids = ids.as_array().filter(|ids| !ids.is_empty());
    let mut edits = Edits::new();
    for id in ids.ok_or(Error::NothingToCommit)? {
        let id = id.as_str().unwrap_or_default();
        if !files.contains_key(&path(id)) {
            return Err(Error::Unknown("context".into()));
        }
        edits.insert(path(id), None);
        if files.contains_key(&entry(id)) {
            edits.insert(entry(id), None);
        }
    }
    Ok(edits)
}

/// Entries of the index. Each one names the text that was read, so a document that changed
/// in the meantime keeps its old entry.
pub(crate) fn index(files: &Files, request: &Value, by: &str, time: i64) -> Result<Edits> {
    let all: BTreeMap<_, _> = (read(files)?.into_iter())
        .map(|d| (d.id.clone(), d))
        .collect();
    let mut edits = Edits::new();
    for new in (request["entries"].as_array()).ok_or(Error::NothingToCommit)? {
        let document = new["id"].as_str().and_then(|id| all.get(id));
        let document = document.ok_or_else(|| Error::Unknown("context".into()))?;
        let of = mark(&document.markdown);
        if new["of"] != of {
            return Err(Error::Moved(document.name.clone()));
        }
        let line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let summary = line(new["summary"].as_str().unwrap_or_default());
        if summary.is_empty() || summary.chars().count() > SUMMARY {
            return Err(Error::InvalidName("summary".into()));
        }
        let mut keywords: Vec<String> = Vec::new();
        for word in new["keywords"].as_array().into_iter().flatten() {
            let word = line(word.as_str().unwrap_or_default());
            if word.chars().count() > 80 {
                return Err(Error::InvalidName("keywords".into()));
            }
            if !word.is_empty() && !keywords.iter().any(|k| fold(k) == fold(&word)) {
                keywords.push(word);
            }
        }
        keywords.truncate(KEYWORDS);
        let kept =
            json!({"of": of, "summary": summary, "keywords": keywords, "by": by, "time": time});
        edits.insert(entry(&document.id), Some(format!("{kept}\n").into_bytes()));
    }
    match edits.is_empty() {
        true => Err(Error::NothingToCommit),
        false => Ok(edits),
    }
}

/// What another copy of the project has and this one does not. A text that is here under any
/// name does not arrive twice, and nothing here is replaced.
pub(crate) fn arriving(ours: &Files, theirs: &Files) -> Result<(Vec<String>, Edits)> {
    let mut texts: BTreeSet<_> = read(ours)?.into_iter().map(|d| mark(&d.markdown)).collect();
    let (mut names, mut edits) = (Vec::new(), Edits::new());
    for document in read(theirs)? {
        let of = mark(&document.markdown);
        if !texts.insert(of.clone()) {
            continue;
        }
        // Replaced on one side only: both stay.
        let id = match ours.contains_key(&path(&document.id)) {
            true => of[..16].to_owned(),
            false => document.id.clone(),
        };
        edits.insert(path(&id), theirs.get(&path(&document.id)).cloned());
        if let Some(kept) = theirs.get(&entry(&document.id)) {
            edits.insert(entry(&id), Some(kept.clone()));
        }
        names.push(document.name);
    }
    Ok((names, edits))
}

// ---- search ----

/// Small letters without accents, so `décret` is found with `Decret`.
fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.nfd().filter(|c| !is_combining_mark(*c)) {
        match c {
            'œ' | 'Œ' => out.push_str("oe"),
            'æ' | 'Æ' => out.push_str("ae"),
            '’' => out.push('\''),
            c => out.extend(c.to_lowercase()),
        }
    }
    out
}

/// The words of a folded text, without the plural mark that English and French share.
fn words(folded: &str) -> impl Iterator<Item = &str> {
    folded
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| match w.len() > 3 {
            true => w.strip_suffix(['s', 'x']).unwrap_or(w),
            false => w,
        })
}

/// Words that say nothing about a passage, in English and in French.
fn common(word: &str) -> bool {
    const ALL: &[&str] = &[
        "a", "an", "and", "are", "as", "at", "au", "aux", "avec", "be", "by", "ce", "ces", "cet",
        "d", "dan", "dans", "de", "des", "do", "does", "du", "elle", "en", "est", "et", "for",
        "from", "how", "il", "in", "is", "it", "l", "la", "le", "les", "leur", "of", "on", "or",
        "ou", "par", "pas", "pour", "qu", "que", "quel", "quelle", "qui", "s", "se", "son", "sont",
        "sur", "that", "the", "thi", "to", "un", "une", "was", "what", "when", "which", "with",
        "y",
    ];
    ALL.binary_search(&word).is_ok()
}

struct Passage<'a> {
    document: usize,
    line: usize,
    heading: String,
    text: &'a str,
}

/// Paragraphs, each under its headings.
fn passages<'a>(document: usize, markdown: &'a str, out: &mut Vec<Passage<'a>>) {
    let mut path: Vec<(usize, String)> = Vec::new();
    let mut open: Option<(usize, usize, usize)> = None;
    let start = markdown.as_ptr() as usize;
    let mut close = |open: &mut Option<(usize, usize, usize)>, path: &[(usize, String)]| {
        if let Some((line, from, to)) = open.take() {
            let titles: Vec<_> = path.iter().map(|p| p.1.as_str()).collect();
            out.push(Passage {
                document,
                line,
                heading: titles.join(" › "),
                text: &markdown[from..to],
            });
        }
    };
    for (number, line, level) in lines(markdown) {
        let from = line.as_ptr() as usize - start;
        if let Some(level) = level {
            close(&mut open, &path);
            path.retain(|p| p.0 < level);
            path.push((level, shown(line)));
            // The heading itself can be what is looked for.
            open = Some((number, from, from + line.len()));
            close(&mut open, &path);
        } else if line.trim().is_empty() {
            close(&mut open, &path);
        } else {
            let first = open.map_or((number, from), |o| (o.0, o.1));
            open = Some((first.0, first.1, from + line.len()));
        }
    }
    close(&mut open, &path);
}

/// A long passage, cut around the first word that was found.
fn excerpt(text: &str, terms: &[String]) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= EXCERPT {
        return text.to_owned();
    }
    let mut at = 0;
    let mut first = 0;
    for piece in text.split_inclusive(|c: char| !c.is_alphanumeric()) {
        let folded = fold(piece);
        if words(&folded).any(|w| terms.iter().any(|t| hit(t, w) > 0.0)) {
            first = at;
            break;
        }
        at += piece.chars().count();
    }
    let from = first.saturating_sub(EXCERPT / 3).min(chars.len() - EXCERPT);
    let to = from + EXCERPT;
    let mut out: String = chars[from..to].iter().collect();
    if from > 0 {
        out.insert(0, '…');
    }
    if to < chars.len() {
        out.push('…');
    }
    out
}

/// How well a word answers a term: the same, or a longer word that starts with it.
fn hit(term: &str, word: &str) -> f64 {
    if term == word {
        1.0
    } else if term.len() >= 4 && word.starts_with(term) {
        0.5
    } else {
        0.0
    }
}

/// The passages that answer best, by how rare the words found in them are (BM25). The index
/// helps to choose between documents: it knows words that the text itself may not use.
pub(crate) fn find(files: &Files, query: &str, only: &Value, most: usize) -> Result<Value> {
    let folded = fold(query);
    let mut terms: Vec<String> = Vec::new();
    let every: Vec<_> = words(&folded).map(str::to_owned).collect();
    let plain = every.iter().filter(|w| !common(w)).count();
    for word in every {
        if (plain == 0 || !common(&word)) && !terms.contains(&word) {
            terms.push(word);
        }
    }
    if terms.is_empty() || query.len() > 1000 {
        return Err(Error::InvalidName("query".into()));
    }
    let mut all = read(files)?;
    if let Some(ids) = only.as_array() {
        all.retain(|d| ids.iter().any(|id| *id == json!(d.id)));
    }
    let mut parts = Vec::new();
    for (i, document) in all.iter().enumerate() {
        passages(i, &document.markdown, &mut parts);
    }
    let count = |text: &str| {
        let folded = fold(text);
        let mut found = vec![0.0; terms.len()];
        let mut length = 0;
        for word in words(&folded) {
            length += 1;
            for (term, n) in terms.iter().zip(&mut found) {
                *n += hit(term, word);
            }
        }
        (found, length as f64)
    };
    let counted: Vec<_> = parts.iter().map(|p| count(p.text)).collect();
    let average = counted.iter().map(|c| c.1).sum::<f64>() / (counted.len().max(1) as f64);
    let rare: Vec<f64> = (0..terms.len())
        .map(|t| {
            let with = counted.iter().filter(|c| c.0[t] > 0.0).count() as f64;
            let all = counted.len() as f64;
            (1.0 + (all - with + 0.5) / (with + 0.5)).ln()
        })
        .collect();
    let mut rows = Vec::new();
    // Names and entries of the index, for words that no passage has.
    let mut about = Vec::new();
    for document in &all {
        let kept = summary(files, &document.id);
        let mut text = document.name.clone();
        if let Some(kept) = &kept {
            for words in [&kept["summary"], &kept["keywords"]] {
                text = format!("{text} {words}");
            }
        }
        let (found, _) = count(&text);
        let share = found.iter().filter(|n| **n > 0.0).count() as f64 / terms.len() as f64;
        about.push(share);
        if share > 0.0 {
            let said = kept.map_or(Value::Null, |kept| kept["summary"].clone());
            rows.push((
                share,
                json!({"id": document.id, "name": document.name, "summary": said}),
            ));
        }
    }
    let phrase = folded.trim();
    let mut best: Vec<(f64, usize)> = Vec::new();
    for (i, (found, length)) in counted.iter().enumerate() {
        let mut score = 0.0;
        for (n, rare) in found.iter().zip(&rare) {
            score += rare * n * 2.2 / (n + 1.2 * (0.25 + 0.75 * length / average.max(1.0)));
        }
        if score <= 0.0 {
            continue;
        }
        // All the words together count more than one of them many times.
        let share = found.iter().filter(|n| **n > 0.0).count() as f64 / terms.len() as f64;
        score *= share * (1.0 + about[parts[i].document] / 4.0);
        if terms.len() > 1 && fold(parts[i].text).contains(phrase) {
            score *= 1.5;
        }
        best.push((score, i));
    }
    best.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    let total = best.len();
    let passages: Vec<_> = (best.iter().take(most.clamp(1, 50)))
        .map(|(_, i)| {
            let p = &parts[*i];
            let d = &all[p.document];
            json!({
                "id": d.id, "name": d.name, "line": p.line,
                "heading": p.heading, "text": excerpt(p.text, &terms),
            })
        })
        .collect();
    let documents: Vec<_> = rows.into_iter().take(10).map(|r| r.1).collect();
    Ok(json!({"passages": passages, "total": total, "documents": documents}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_common_words_are_in_order() {
        // They are looked up by halves. Plural marks are gone before that.
        let mut before = "";
        for word in "a an and are as at au aux avec be by ce ces cet d dan dans de des do does du elle en est et for from how il in is it l la le les leur of on or ou par pas pour qu que quel quelle qui s se son sont sur that the thi to un une was what when which with y".split(' ') {
            assert!(before < word, "{before} {word}");
            assert!(common(word));
            before = word;
        }
    }

    #[test]
    fn a_heading_in_code_is_not_a_heading() {
        let found: Vec<_> = lines("# A\n```\n# b\n```\n####### c\n#d\n## *E* 1\\. f")
            .filter_map(|l| l.2.map(|_| shown(l.1)))
            .collect();
        assert_eq!(found, ["A", "E 1. f"]);
    }
}
