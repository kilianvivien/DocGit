//! The comparison table: any versions side by side, one row for each passage, and the text that is
//! made from them. The first column is the source. Nothing here is a merge: a person chooses.
use crate::{
    document::{Block, Document, Ids, Mark, Marks, NOTE, Page, Style, leaves, steady},
    matching::{Match, pair},
    numbers::Numbers,
    store::{Error, Result},
    words::compare,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap};

/// More columns than this cannot be read side by side.
const MOST: usize = 12;
/// A line break inside a paragraph.
const BREAK: &str = "\u{2028}";

pub(crate) struct Row<'a> {
    /// The ID of its first passage. It names the row for the choices of a person.
    pub key: String,
    /// The level of a title, or 0.
    pub title: u64,
    /// One for each column.
    pub cells: Vec<Option<&'a Block>>,
}

impl<'a> Row<'a> {
    fn first(&self) -> &'a Block {
        self.cells.iter().flatten().next().expect("a row has text")
    }
}

/// Passages that a person put on another row, or on one of their own.
type Links = HashMap<String, Option<String>>;

fn links(column: &Value) -> Links {
    let all = column["links"].as_object().into_iter().flatten();
    all.map(|(id, to)| (id.clone(), to.as_str().map(str::to_owned)))
        .collect()
}

/// What a cell says, with its footnotes. A table is read row by row.
fn words(block: &Block) -> String {
    let mut text = match &block.style {
        Style::Table => (block.rows.iter())
            .map(|row| row.iter().map(words).collect::<Vec<_>>().join(" | "))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => block.bare(),
    };
    for picture in block.style.pictures() {
        text = format!("[{}] {text}", picture.alt).trim_end().to_owned();
    }
    text + &notes(block)
}

fn notes(block: &Block) -> String {
    let notes = block.notes.iter().enumerate();
    notes
        .map(|(i, note)| format!("\n({}) {}", i + 1, note.bare()))
        .collect()
}

/// Whether its text can be written by hand in the table.
fn plain(block: &Block) -> bool {
    !matches!(
        block.style,
        Style::Table | Style::Image(_) | Style::Object(_)
    )
}

/// The level of a title. Many files have titles that no style marks as such.
fn title(block: &Block) -> u64 {
    if let Style::Heading { level, .. } = block.style {
        return level;
    }
    if block.style != Style::Paragraph {
        return 0;
    }
    let text = block.bare();
    let text = text.trim();
    if text.chars().count() > 140 {
        return 0;
    }
    let bare = |word: &str| {
        word.trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase()
    };
    let whole = text
        .trim_end_matches([' ', '\u{a0}', ':', ','])
        .to_lowercase();
    if ["whereas", "considérant ce qui suit"].contains(&whole.as_str()) {
        return 1;
    }
    let mut parts = text.split_whitespace();
    let first = parts.next().map(bare).unwrap_or_default();
    let (large, small) = (
        [
            "title", "titre", "chapter", "chapitre", "part", "partie", "annex", "annexe",
        ],
        ["article", "art", "section"],
    );
    let level = match first.as_str() {
        w if large.contains(&w) => 1,
        w if small.contains(&w) => 2,
        _ => return 0,
    };
    let Some(raw) = parts.next() else {
        return if first.starts_with("annex") { 1 } else { 0 };
    };
    let number = bare(raw);
    let counted = number.starts_with(|c: char| c.is_ascii_digit())
        || ["premier", "première", "first", "unique"].contains(&number.as_str())
        || number.chars().all(|c| "ivxlc".contains(c)) && !number.is_empty()
        || number.chars().count() == 1 && raw.starts_with(char::is_uppercase);
    // "Article 5 applies to" is a sentence, "Article 5 Payment" is not.
    let sentence = parts
        .next()
        .is_some_and(|w| w.starts_with(char::is_lowercase))
        && raw.ends_with(char::is_alphanumeric)
        && !["bis", "ter", "quater"].iter().any(|w| text.contains(w));
    if counted && !sentence && !text.ends_with([';', ',']) {
        level
    } else {
        0
    }
}

fn seen(doc: &Document) -> impl Iterator<Item = &Block> {
    let empty = |b: &Block| b.style == Style::Contents || words(b).trim().is_empty();
    doc.blocks.iter().filter(move |b| !empty(b))
}

/// Whether two texts share enough words to be the same passage. A text that was replaced as a whole
/// can hand its ID to another passage.
fn akin(a: &str, b: &str) -> bool {
    let bag = |text: &str| -> Vec<String> {
        let mut all: Vec<_> = (text.split(|c: char| !c.is_alphanumeric()))
            .filter(|w| !w.is_empty())
            .map(str::to_lowercase)
            .collect();
        all.sort();
        all
    };
    let (a, mut b) = (bag(a), bag(b));
    let total = a.len() + b.len();
    let shared = (a.iter())
        .filter(|w| b.binary_search(w).map(|i| b.remove(i)).is_ok())
        .count();
    5 * shared >= total
}

/// Put the versions side by side. A passage is known by its exact words, then by its ID, then by
/// words that resemble. What cannot be placed has a row of its own, after the passage that stands
/// before it.
pub(crate) fn rows<'a>(docs: &'a [Document], columns: &[Value]) -> Vec<Row<'a>> {
    let mut rows: Vec<Row> = Vec::new();
    for (c, doc) in docs.iter().enumerate() {
        let blocks: Vec<&Block> = seen(doc).collect();
        let mut to: Vec<Option<usize>> = vec![None; blocks.len()];
        let mut used = vec![false; rows.len()];
        let own = links(&columns[c]);
        let names: HashMap<&str, usize> = (rows.iter().enumerate())
            .map(|(i, r)| (r.key.as_str(), i))
            .collect();
        for (i, block) in blocks.iter().enumerate() {
            let at = own.get(&block.id).and_then(Option::as_deref);
            if let Some(&row) = at.and_then(|key| names.get(key))
                && !used[row]
            {
                (to[i], used[row]) = (Some(row), true);
            }
        }
        // The same words, once on each side.
        let texts: Vec<String> = blocks.iter().map(|b| words(b)).collect();
        let mut places: HashMap<String, BTreeSet<usize>> = HashMap::new();
        for (i, row) in rows.iter().enumerate() {
            for cell in row.cells.iter().flatten() {
                places.entry(words(cell)).or_default().insert(i);
            }
        }
        let mut times: HashMap<&str, usize> = HashMap::new();
        for text in &texts {
            *times.entry(text).or_default() += 1;
        }
        for (i, text) in texts.iter().enumerate() {
            let Some(at) = places.get(text).filter(|at| at.len() == 1) else {
                continue;
            };
            let row = *at.first().expect("there is one");
            if times[text.as_str()] == 1 && !own.contains_key(&blocks[i].id) && !used[row] {
                (to[i], used[row]) = (Some(row), true);
            }
        }
        let mut ids: HashMap<&str, usize> = HashMap::new();
        for (i, row) in rows.iter().enumerate() {
            for cell in row.cells.iter().flatten() {
                ids.entry(&cell.id).or_insert(i);
            }
        }
        let same = |i: usize, to: &[Option<usize>], used: &[bool]| {
            let row = *ids.get(blocks[i].id.as_str())?;
            let free = to[i].is_none() && !used[row] && !own.contains_key(&blocks[i].id);
            free.then_some(row)
        };
        for (i, text) in texts.iter().enumerate() {
            if let Some(row) = same(i, &to, &used)
                && (rows[row].cells.iter().flatten()).any(|b| akin(&words(b), text))
            {
                (to[i], used[row]) = (Some(row), true);
            }
        }
        // A title only answers a title, and a table a table.
        for kind in 0..3 {
            let fits = |b: &Block| match kind {
                0 => title(b) > 0,
                1 => b.style == Style::Table,
                _ => title(b) == 0 && b.style != Style::Table,
            };
            let left: Vec<usize> = (0..rows.len())
                .filter(|&r| !used[r] && fits(rows[r].first()))
                .collect();
            let open: Vec<usize> = (0..blocks.len())
                .filter(|&i| to[i].is_none() && !own.contains_key(&blocks[i].id) && fits(blocks[i]))
                .collect();
            if left.is_empty() || open.is_empty() {
                continue;
            }
            let before: Vec<String> = left.iter().map(|&r| words(rows[r].first())).collect();
            let after: Vec<String> = open.iter().map(|&i| words(blocks[i])).collect();
            let before: Vec<&str> = before.iter().map(String::as_str).collect();
            let after: Vec<&str> = after.iter().map(String::as_str).collect();
            for (at, found) in pair(&before, &after).into_iter().enumerate() {
                if let Match::Pair(j) = found {
                    to[open[at]] = Some(left[j]);
                    used[left[j]] = true;
                }
            }
        }
        // A passage that was written anew still has its ID.
        for i in 0..blocks.len() {
            if let Some(row) = same(i, &to, &used)
                && (title(rows[row].first()) > 0) == (title(blocks[i]) > 0)
            {
                (to[i], used[row]) = (Some(row), true);
            }
        }
        // New rows wait behind the one that they follow.
        let mut new: Vec<Vec<Row>> = (0..=rows.len()).map(|_| Vec::new()).collect();
        let mut behind = 0;
        let mut names: BTreeSet<String> = rows.iter().map(|r| r.key.clone()).collect();
        for row in &mut rows {
            row.cells.push(None);
        }
        for (block, to) in blocks.iter().zip(to) {
            if let Some(row) = to {
                rows[row].cells[c] = Some(block);
                behind = row + 1;
                continue;
            }
            let mut key = block.id.clone();
            while !names.insert(key.clone()) {
                key.push('+');
            }
            let mut cells = vec![None; c];
            cells.push(Some(*block));
            new[behind].push(Row {
                key,
                title: title(block),
                cells,
            });
        }
        let mut all = Vec::with_capacity(rows.len());
        let mut waiting = new.into_iter();
        all.extend(waiting.next().unwrap_or_default());
        for (row, after) in rows.into_iter().zip(waiting) {
            all.push(row);
            all.extend(after);
        }
        rows = all;
    }
    rows
}

/// The passages of each column that stand elsewhere than in the source.
fn moved(docs: &[Document], rows: &[Row]) -> Vec<BTreeSet<String>> {
    (docs.iter().enumerate())
        .map(|(c, doc)| {
            let places: HashMap<&str, usize> = (rows.iter().enumerate())
                .filter_map(|(i, row)| Some((row.cells[c]?.id.as_str(), i)))
                .collect();
            let order: Vec<(&str, usize)> = seen(doc)
                .filter_map(|b| Some((b.id.as_str(), *places.get(b.id.as_str())?)))
                .collect();
            let stays = steady(&order.iter().map(|(_, at)| *at).collect::<Vec<_>>());
            (order.iter().zip(stays))
                .filter(|(_, stays)| !stays)
                .map(|((id, _), _)| (*id).to_owned())
                .collect()
        })
        .collect()
}

/// The number that stands before each passage, such as `Article 2` or `a)`.
fn labels(doc: &Document) -> HashMap<&str, String> {
    let mut numbers = Numbers::default();
    (doc.blocks.iter())
        .filter_map(|b| Some((b.id.as_str(), numbers.next(b)?.label)))
        .collect()
}

/// The column that this one is compared with, if any.
fn against(columns: &[Value], c: usize) -> Option<usize> {
    match columns[c]["against"].as_str() {
        _ if c == 0 => None,
        Some("none") => None,
        Some("previous") => Some(c - 1),
        _ => Some(0),
    }
}

pub(crate) fn check(columns: &[Value]) -> Result<()> {
    match columns.len() {
        1..=MOST => Ok(()),
        _ => Err(Error::Unsupported),
    }
}

/// What the interface draws. With `last`, the last column is what the final text starts from.
pub(crate) fn describe(docs: &[Document], columns: &[Value]) -> Result<Value> {
    check(columns)?;
    let rows = rows(docs, columns);
    let moved = moved(docs, &rows);
    let labels: Vec<_> = docs.iter().map(labels).collect();
    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        let mut cells = Vec::new();
        for (c, cell) in row.cells.iter().enumerate() {
            let Some(block) = cell else {
                cells.push(Value::Null);
                continue;
            };
            let text = words(block);
            let mut entry = json!({"id": block.id, "text": text});
            if let Some(label) = labels[c].get(block.id.as_str()) {
                entry["label"] = json!(label);
            }
            if !plain(block) {
                entry["fixed"] = json!(true);
            }
            if moved[c].contains(&block.id) {
                entry["moved"] = json!(true);
            }
            if let Some(base) = against(columns, c) {
                let old = row.cells[base];
                if old.is_some_and(|old| words(old) == text) {
                    entry["same"] = json!(true);
                    // A file always comes with styles of its own, so only a shared history says it.
                    let old = old.unwrap();
                    if old.id == block.id && old.clone().unnamed() != (*block).clone().unnamed() {
                        entry["styled"] = json!(true);
                    }
                } else {
                    let old = old.map(words).unwrap_or_default();
                    entry["runs"] = json!(compare(&old, &text));
                }
            }
            cells.push(entry);
        }
        // Even a change that has no visible text (for example a mark)
        // invalidates a proposed choice for this row only.
        let revision = token(std::slice::from_ref(row));
        out.push(json!({"key": row.key, "title": row.title, "cells": cells,"revision":revision}));
    }
    let token = token(&rows);
    Ok(json!({"rows": out, "token": token}))
}

/// Says whether the table is still the one that a person looked at.
fn token(rows: &[Row]) -> String {
    let mut hash = Sha256::new();
    for row in rows {
        hash.update(&row.key);
        for cell in &row.cells {
            hash.update([0]);
            if let Some(block) = cell {
                hash.update(block.json().to_string());
            }
        }
        hash.update([1]);
    }
    hash.finalize()[..16]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// What a person put in the last column of one row.
enum Pick<'a> {
    Taken(&'a Block),
    Written(&'a str),
    Gone,
}

fn pick<'a>(row: &Row<'a>, picks: &'a Value) -> Result<Option<Pick<'a>>> {
    let pick = &picks[&row.key];
    if pick.is_null() {
        return Ok(None);
    }
    if let Some(text) = pick["text"].as_str() {
        return Ok(Some(match text.trim().is_empty() {
            true => Pick::Gone,
            false => Pick::Written(text.trim()),
        }));
    }
    if pick["gone"] == true {
        return Ok(Some(Pick::Gone));
    }
    let from = pick["from"].as_u64().ok_or(Error::Unsupported)? as usize;
    let cell = row.cells.get(from).ok_or(Error::Unsupported)?;
    Ok(Some(cell.map_or(Pick::Gone, Pick::Taken)))
}

/// Every ID in a block is new to the text, or was already in the block that it replaces.
fn distinct(block: &mut Block, others: &BTreeSet<String>, ids: &mut Ids) {
    let inner = block
        .notes
        .iter_mut()
        .chain(block.rows.iter_mut().flatten());
    for part in inner {
        if others.contains(&part.id) {
            part.id = ids.fresh();
        }
        distinct(part, others, ids);
    }
}

fn names(blocks: &[Block]) -> BTreeSet<String> {
    fn add(block: &Block, out: &mut BTreeSet<String>) {
        out.insert(block.id.clone());
        let inner = block.notes.iter().chain(block.rows.iter().flatten());
        inner.for_each(|b| add(b, out));
    }
    let mut out = BTreeSet::new();
    blocks.iter().for_each(|b| add(b, &mut out));
    out
}

/// The final text: the version of the last column with every choice in its place.
pub(crate) fn settle(
    docs: &[Document],
    columns: &[Value],
    request: &Value,
    ids: &mut Ids,
) -> Result<Document> {
    check(columns)?;
    let rows = rows(docs, columns);
    if request["token"] != token(&rows) {
        return Err(Error::Moved("table".into()));
    }
    let base = docs.last().ok_or(Error::Unsupported)?;
    let mut blocks = base.blocks.clone();
    // The passage of the row above, after which an addition comes.
    let mut behind: Option<String> = None;
    for row in &rows {
        let own = row.cells[docs.len() - 1];
        let Some(pick) = pick(row, &request["picks"])? else {
            behind = own.map(|b| b.id.clone()).or(behind);
            continue;
        };
        let at = own.and_then(|own| blocks.iter().position(|b| b.id == own.id));
        let mut next = Vec::new();
        match pick {
            Pick::Gone => {}
            Pick::Taken(block) => next.push(block.clone()),
            Pick::Written(text) => {
                // It looks like the passage that it replaces, or like the first one of the row.
                let like = own
                    .filter(|b| plain(b))
                    .or_else(|| row.cells.iter().flatten().find(|b| plain(b)).copied());
                let model = like.cloned();
                let model =
                    model.unwrap_or_else(|| Block::new(String::new(), Style::Paragraph, ""));
                for (i, part) in text
                    .split('\n')
                    .filter(|t| !t.trim().is_empty())
                    .enumerate()
                {
                    let block = match i {
                        0 => model.carry(part.trim()),
                        _ => {
                            let style = model.style.clone();
                            let mut block = Block::new(ids.fresh(), style, part.trim());
                            block.layout = model.layout;
                            block
                        }
                    };
                    next.push(block);
                }
            }
        }
        if let Some(at) = at {
            blocks.remove(at);
        }
        let taken = names(&blocks);
        for (i, block) in next.iter_mut().enumerate() {
            if let Some(own) = own.filter(|_| i == 0) {
                block.id.clone_from(&own.id);
            }
            if block.id.is_empty() || taken.contains(&block.id) {
                block.id = ids.fresh();
            }
            distinct(block, &taken, ids);
        }
        let at = at.unwrap_or_else(|| {
            (behind.as_ref())
                .and_then(|id| blocks.iter().position(|b| b.id == *id))
                .map_or(0, |at| at + 1)
        });
        behind = next.last().map(|b| b.id.clone()).or(behind);
        blocks.splice(at..at, next);
    }
    if blocks.is_empty() {
        blocks.push(Block::new(ids.fresh(), Style::Paragraph, ""));
    }
    Ok(base.with(blocks))
}

// ---- The copy to send ----

const COLORS: [&str; 6] = [
    "#0a5fd0", "#a3470a", "#6b3fa0", "#146c2e", "#a02c5a", "#0d6470",
];

/// Words with their marks, for one cell.
#[derive(Default)]
struct Cell {
    text: String,
    marks: Marks,
}

impl Cell {
    fn say(&mut self, text: &str, marks: &[Mark]) {
        let text = text.replace(NOTE, "").replace('\n', BREAK);
        let set: BTreeSet<Mark> = marks.iter().cloned().collect();
        (self.marks).extend(text.chars().map(|_| set.clone()));
        self.text += &text;
    }

    fn runs(&mut self, old: &str, new: &str, marking: &Marking, title: bool) {
        for (kind, run) in compare(old, new) {
            let mut marks = match kind {
                "ins" => marking.added.clone(),
                "del" => vec![Mark::Strike],
                _ => Vec::new(),
            };
            if title && !marks.contains(&Mark::Strong) {
                marks.push(Mark::Strong);
            }
            self.say(&run, &marks);
        }
    }

    fn fill(&mut self, mark: Mark) {
        for own in &mut self.marks {
            own.insert(mark.clone());
        }
    }

    fn block(self, header: bool, ids: &mut Ids) -> Block {
        let mut block = Block::found(Style::cell(header), self.text, &self.marks, Vec::new());
        block.id = ids.fresh();
        block
    }
}

struct Marking {
    added: Vec<Mark>,
}

fn marking(request: &Value, column: usize) -> Marking {
    let added = match request["marking"] == "eu" {
        true => vec![Mark::Strong, Mark::Em],
        false => vec![
            Mark::Underline,
            Mark::Color(COLORS[column % COLORS.len()].to_owned()),
        ],
    };
    Marking { added }
}

fn light(status: &Value) -> Option<Mark> {
    let name = match status.as_str()? {
        "green" => "green",
        "amber" => "yellow",
        "red" => "red",
        _ => return None,
    };
    Some(Mark::Highlight(name.into()))
}

/// The table as a landscape document, in the form that the institutions use.
pub(crate) fn sheet(docs: &[Document], columns: &[Value], request: &Value) -> Result<Document> {
    check(columns)?;
    let fr = request["fr"] == true;
    let tr = |en: &'static str, french: &'static str| if fr { french } else { en };
    let has_final = request["final"] == true;
    let rows = rows(docs, columns);
    let labels: Vec<_> = docs.iter().map(labels).collect();
    let base = docs.last().ok_or(Error::Unsupported)?;
    let mut ids = Ids::new("DocGit comparison table for circulation")?;
    let with_status = request["status"] == true;
    let whole = request["whole"] == true;
    let repeat = request["repeat"] == true;
    let keys: Option<BTreeSet<&str>> = request["keys"]
        .as_array()
        .map(|all| all.iter().filter_map(Value::as_str).collect());

    let mut table = Block::new(ids.fresh(), Style::Table, "");
    let mut head = vec![{
        let mut cell = Cell::default();
        cell.say(tr("No", "N°"), &[Mark::Strong]);
        cell.block(true, &mut ids)
    }];
    let last = columns.len() - 1;
    for column in columns {
        let mut cell = Cell::default();
        let name = column["name"].as_str().ok_or(Error::Unsupported)?;
        cell.say(name, &[Mark::Strong]);
        head.push(cell.block(true, &mut ids));
    }
    if with_status {
        let mut cell = Cell::default();
        cell.say(tr("Status", "Statut"), &[Mark::Strong]);
        head.push(cell.block(true, &mut ids));
    }
    table.rows.push(head);

    // With whole articles, the passages up to the next title share their cells.
    let mut number = 0;
    let mut place = String::new();
    let mut open: Option<(Vec<Cell>, Option<Mark>)> = None;
    let mut lights = BTreeSet::new();
    let mut end = |open: &mut Option<(Vec<Cell>, Option<Mark>)>, ids: &mut Ids| {
        if let Some((cells, _)) = open.take() {
            let cells = cells.into_iter().map(|cell| cell.block(false, ids));
            table.rows.push(cells.collect());
        }
    };
    for row in &rows {
        number += 1;
        if row.title > 0 {
            let source = row
                .cells
                .iter()
                .enumerate()
                .find_map(|(c, b)| Some((c, (*b)?)));
            let (c, block) = source.ok_or(Error::Unsupported)?;
            place = (labels[c].get(block.id.as_str()).cloned()).unwrap_or_else(|| {
                let text = block.bare();
                let mut parts = text.split_whitespace();
                match (parts.next(), parts.next()) {
                    (Some(a), Some(b)) => {
                        format!("{a} {}", b.trim_end_matches(['.', ':', '-', '–', '—']))
                    }
                    (Some(a), None) => a.trim_end_matches(':').to_owned(),
                    _ => String::new(),
                }
            });
            if place.chars().count() > 24 {
                place = place.chars().take(23).collect::<String>() + "…";
            }
        }
        if keys
            .as_ref()
            .is_some_and(|keys| !keys.contains(row.key.as_str()))
        {
            continue;
        }
        let about = &request["rows"][&row.key];
        let light = light(&about["status"]);
        if !whole || row.title > 0 || open.is_none() {
            end(&mut open, &mut ids);
            let mut cells: Vec<Cell> = (0..columns.len() + 1 + usize::from(with_status))
                .map(|_| Cell::default())
                .collect();
            cells[0].say(&number.to_string(), &[]);
            if !place.is_empty() {
                cells[0].say(&format!("{BREAK}{place}"), &[]);
            }
            open = Some((cells, None));
        }
        let (cells, _) = open.as_mut().expect("a row is open");
        let bold: &[Mark] = if row.title > 0 { &[Mark::Strong] } else { &[] };
        for c in 0..columns.len() {
            let mut part = Cell::default();
            let own = row.cells[c].map(words);
            let label = row.cells[c].and_then(|b| labels[c].get(b.id.as_str()));
            let marking = marking(request, c.saturating_sub(1));
            let is_final = has_final && c == last;
            let chosen = match is_final {
                true => pick(row, &request["picks"])?,
                false => None,
            };
            let text = match &chosen {
                Some(Pick::Gone) => None,
                Some(Pick::Written(text)) => Some((*text).to_owned()),
                Some(Pick::Taken(block)) => Some(words(block)),
                None => own,
            };
            let old = against(columns, c).map(|base| row.cells[base].map(words));
            match (text, old) {
                (Some(text), Some(old)) if old.as_ref() == Some(&text) => {
                    // The last column is a text to read. The others only say what they change.
                    if is_final || repeat || row.title > 0 {
                        part.say(&text, bold);
                    }
                }
                (Some(text), Some(old)) => {
                    part.runs(&old.unwrap_or_default(), &text, &marking, row.title > 0)
                }
                (Some(text), None) => part.say(&text, bold),
                (None, Some(Some(old))) => {
                    part.say(&old, &[Mark::Strike]);
                }
                (None, _) => {}
            }
            if let Some(label) = label.filter(|_| !part.text.is_empty()) {
                let mut with = Cell::default();
                with.say(&format!("{label} "), bold);
                with.text += &part.text;
                with.marks.append(&mut part.marks);
                part = with;
            }
            if is_final
                && !with_status
                && let Some(mark) = &light
            {
                part.fill(mark.clone());
            }
            let cell = &mut cells[c + 1];
            if !part.text.is_empty() {
                if !cell.text.is_empty() {
                    cell.say(&BREAK.repeat(2), &[]);
                }
                cell.text += &part.text;
                cell.marks.append(&mut part.marks);
            }
        }
        if with_status {
            let note = about["note"].as_str().unwrap_or("").trim();
            let name = match about["status"].as_str() {
                Some("green") => tr("Agreed", "Accord"),
                Some("amber") => tr("To discuss", "À discuter"),
                Some("red") => tr("To negotiate", "À négocier"),
                _ => "",
            };
            let text = [name, note].map(str::to_owned);
            let text: Vec<_> = text.into_iter().filter(|t| !t.is_empty()).collect();
            if !text.is_empty() {
                let cell = &mut cells[columns.len() + 1];
                if !cell.text.is_empty() {
                    cell.say(BREAK, &[]);
                }
                cell.say(&text.join(BREAK), light.as_slice());
            }
        }
        if let Some(Mark::Highlight(name)) = light {
            lights.insert(name);
        }
    }
    end(&mut open, &mut ids);
    if table.rows.len() < 2 {
        return Err(Error::NothingToCommit);
    }

    let mut blocks = Vec::new();
    let mut line = |cell: Cell, center: bool, ids: &mut Ids| {
        let mut block = Block::found(Style::Paragraph, cell.text, &cell.marks, Vec::new());
        block.id = ids.fresh();
        if center {
            block.layout.align = crate::document::Align::Center;
        }
        blocks.push(block);
    };
    let mut cell = Cell::default();
    cell.say(&base.title, &[Mark::Strong, Mark::Size(28)]);
    line(cell, true, &mut ids);
    let mut cell = Cell::default();
    let count = columns.len();
    let name = match fr {
        true => format!("DOCUMENT À {count} COLONNES"),
        false => format!("{count}-COLUMN DOCUMENT"),
    };
    cell.say(&name, &[Mark::Size(24)]);
    line(cell, true, &mut ids);
    for (name, en, french) in [
        (
            "green",
            "Green: the text can be deemed as already adopted",
            "Vert : texte pouvant être considéré comme adopté",
        ),
        (
            "yellow",
            "Amber: the issue needs further discussion",
            "Orange : question à discuter",
        ),
        (
            "red",
            "Red: the issue still needs to be negotiated in depth",
            "Rouge : question à négocier en profondeur",
        ),
    ] {
        if lights.contains(name) {
            let mut cell = Cell::default();
            cell.say(
                tr(en, french),
                &[Mark::Strong, Mark::Highlight(name.into())],
            );
            line(cell, true, &mut ids);
        }
    }
    if columns.len() > 1 {
        let mut cell = Cell::default();
        cell.say(
            tr("Note: in each column, ", "Note : dans chaque colonne, "),
            &[],
        );
        cell.say(
            tr("new text", "le texte nouveau"),
            &marking(request, 0).added,
        );
        cell.say(tr(" and ", " et "), &[]);
        cell.say(tr("deleted text", "le texte supprimé"), &[Mark::Strike]);
        cell.say(
            tr(
                " are compared with the first column, unless the heading says otherwise.",
                " sont comparés à la première colonne, sauf mention contraire en tête.",
            ),
            &[],
        );
        if !repeat {
            cell.say(
                tr(
                    " An empty cell proposes no change.",
                    " Une cellule vide ne propose aucune modification.",
                ),
                &[],
            );
        }
        line(cell, false, &mut ids);
    }

    let mut doc = base.with(Vec::new());
    doc.page = Page {
        landscape: true,
        margins: [900, 720, 900, 720],
        text: 18,
        ..Page::default()
    };
    doc.page.footer[2] = "{page} / {pages}".into();
    let available = doc.page.size().0 - doc.page.margins[1] - doc.page.margins[3];
    let (first, status) = (1100, if with_status { 1700 } else { 0 });
    let body = (available - first - status) / columns.len() as u16;
    for row in &mut table.rows {
        for (i, cell) in row.iter_mut().enumerate() {
            cell.layout.column = Some(match i {
                0 => first,
                i if i <= columns.len() => body,
                _ => status,
            });
        }
    }
    blocks.push(table);
    doc.blocks = blocks;
    debug_assert!(leaves(&doc.blocks).all(|b| !b.id.is_empty()));
    Ok(doc)
}

/// Compare pairs of wordings, for what is written in the table.
pub(crate) fn runs(request: &Value) -> Result<Value> {
    let pairs = request["pairs"].as_array().ok_or(Error::Unsupported)?;
    let all: Option<Vec<_>> = (pairs.iter())
        .map(|p| Some(json!(compare(p[0].as_str()?, p[1].as_str()?))))
        .collect();
    Ok(json!({"runs": all.ok_or(Error::Unsupported)?}))
}

/// Take what a person wrote about these passages out of the kept table.
pub(crate) fn forget(note: &mut Value, passages: &BTreeSet<String>) -> usize {
    let mut count = 0;
    for part in ["picks", "rows"] {
        if let Some(all) = note[part].as_object_mut() {
            let before = all.len();
            all.retain(|key, _| !passages.contains(key.trim_end_matches('+')));
            count += before - all.len();
        }
    }
    count
}
