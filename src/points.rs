//! Versioned negotiation data. A choice owns the complete blocks it refers to.
//! It is never resolved by looking up the current head of a source branch.
use crate::{
    document::{Block, Document, Page, Style, leaves, steady},
    store::{Backend, Error, Files, Id, Result, Signature, Store},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap as Map, BTreeSet as Set};

pub(crate) fn metadata(path: &str) -> bool {
    matches!(
        path.split_once('/'),
        Some(("points" | "decisions" | "positions" | "comments", _))
    )
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
struct Choice {
    blocks: Vec<Value>,
    after: String,
}
impl Choice {
    fn one(block: &Block) -> Self {
        Self {
            blocks: vec![block.json()],
            after: String::new(),
        }
    }
    fn group(blocks: &[Block], after: &str) -> Self {
        Self {
            blocks: blocks.iter().map(Block::json).collect(),
            after: after.into(),
        }
    }
    fn read(&self) -> Result<Vec<Block>> {
        self.blocks
            .iter()
            .map(|b| {
                Block::parse(
                    b,
                    if b["kind"] == "cell" {
                        Some(&Style::Table)
                    } else {
                        None
                    },
                )
                .ok_or(Error::Unsupported)
            })
            .collect()
    }
    fn words(&self) -> Result<String> {
        Ok(leaves(&self.read()?)
            .map(Block::bare)
            .collect::<Vec<_>>()
            .join("\n"))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct Position {
    base: Choice,
    value: Choice,
}
type Positions = Map<String, Position>;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct Offer {
    value: Choice,
    version: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct Decision {
    state: String,
    value: Choice,
    selected: Vec<String>,
    by: String,
    time: i64,
    reason: String,
    condition: String,
    snapshot: Map<String, Choice>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct Point {
    base: Choice,
    alternatives: Map<String, Offer>,
    conflicts: Vec<Decision>,
}
impl Point {
    fn new(base: Choice) -> Self {
        Self {
            base,
            alternatives: Map::new(),
            conflicts: vec![],
        }
    }
    fn snapshot(&self) -> Map<String, Choice> {
        self.alternatives
            .iter()
            .map(|(k, v)| (k.clone(), v.value.clone()))
            .collect()
    }
}

#[derive(Default)]
struct Book {
    // Keep the latest version even after a source withdraws its last alternative.
    sources: Map<String, String>,
    points: Map<String, Point>,
    decisions: Map<String, Decision>,
    positions: Positions,
}
fn put(files: &mut Files, path: String, value: &impl Serialize) -> Result<()> {
    let bytes = serde_json::to_vec(value).map_err(|_| Error::Unsupported)?;
    files.insert(path, bytes);
    Ok(())
}
fn decode<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    serde_json::from_slice(bytes).map_err(|_| Error::Unsupported)
}
pub(crate) fn validate_book(files: &Files) -> Result<()> {
    Book::load(files).map(drop)
}

impl Book {
    fn load(files: &Files) -> Result<Self> {
        let mut book = Self::default();
        for (path, data) in files {
            match path.split_once('/') {
                Some(("points", "sources")) => book.sources = decode(data)?,
                Some(("points", key)) => {
                    book.points.insert(key.into(), decode(data)?);
                }
                Some(("positions", "table")) => {}
                Some(("positions", key)) => {
                    book.positions.insert(key.into(), decode(data)?);
                }
                Some(("decisions", key)) => {
                    book.decisions.insert(key.into(), decode(data)?);
                }
                _ => {}
            }
        }
        if book.decisions.keys().any(|k| !book.points.contains_key(k)) {
            return Err(Error::Unsupported);
        }
        Ok(book)
    }
    fn write(&self, doc: &Document) -> Result<Files> {
        let mut files = doc.files();
        if !self.sources.is_empty() {
            put(&mut files, "points/sources".into(), &self.sources)?;
        }
        for (key, point) in &self.points {
            put(&mut files, format!("points/{key}"), point)?;
        }
        for (key, d) in &self.decisions {
            put(&mut files, format!("decisions/{key}"), d)?;
        }
        for (key, pos) in &self.positions {
            put(&mut files, format!("positions/{key}"), pos)?;
        }
        Ok(files)
    }
    fn unresolved(&self, key: &str) -> bool {
        self.decisions
            .get(key)
            .is_none_or(|d| !matches!(d.state.as_str(), "agreed" | "approved"))
    }
}

fn indexed(doc: &Document) -> Map<&str, &Block> {
    doc.blocks
        .iter()
        .flat_map(|b| std::iter::once(b).chain(b.rows.iter().flatten()))
        .map(|b| (b.id.as_str(), b))
        .collect()
}

fn facets(old: &Block, new: &Block, out: &mut Positions) {
    let whole = || Position {
        base: Choice::one(old),
        value: Choice::one(new),
    };
    let mut add = |facet: &str| {
        out.insert(format!("{}.{facet}", old.id), whole());
    };
    if old.style == Style::Table || new.style == Style::Table {
        let layout = |b: &Block| {
            b.rows
                .iter()
                .map(|r| {
                    // Joined cells belong together, so they are chosen with the table.
                    let cell = |c: &Block| (c.id.clone(), c.layout.join);
                    r.iter().map(cell).collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        };
        if layout(old) != layout(new) {
            add("presence");
        } else {
            for (a, b) in old.rows.iter().flatten().zip(new.rows.iter().flatten()) {
                facets(a, b, out);
            }
            if old.layout != new.layout {
                out.insert(format!("{}.style", old.id), whole());
            }
        }
        return;
    }
    if old.text != new.text || old.notes != new.notes {
        add("text");
    }
    let carried = if old.text == new.text {
        old.clone()
    } else {
        old.carry(&new.bare())
    };
    if old.style != new.style || old.layout != new.layout || carried.marks() != new.marks() {
        add("style");
    }
}

fn diff(base: &Document, next: &Document) -> Positions {
    let mut out = Positions::new();
    let before: Map<_, _> = base
        .blocks
        .iter()
        .enumerate()
        .map(|(i, b)| (&b.id, i))
        .collect();
    let after: Set<_> = next.blocks.iter().map(|b| &b.id).collect();
    let order: Vec<_> = next
        .blocks
        .iter()
        .filter_map(|b| before.get(&b.id).copied())
        .collect();
    let stays = steady(&order);
    let mut common = 0;
    let mut anchor = "";
    let mut prior = "";
    for block in &base.blocks {
        if !after.contains(&block.id) {
            out.insert(
                format!("{}.presence", block.id),
                Position {
                    base: Choice::group(std::slice::from_ref(block), prior),
                    value: Choice::default(),
                },
            );
        } else {
            prior = &block.id;
        }
    }
    let mut i = 0;
    while i < next.blocks.len() {
        let block = &next.blocks[i];
        if let Some(&j) = before.get(&block.id) {
            facets(&base.blocks[j], block, &mut out);
            if !stays[common] {
                let previous = base.blocks[..j]
                    .iter()
                    .rev()
                    .find(|b| after.contains(&b.id))
                    .map_or("", |b| b.id.as_str());
                out.insert(
                    format!("{}.place", block.id),
                    Position {
                        base: Choice::group(&base.blocks[j..=j], previous),
                        value: Choice::group(&next.blocks[i..=i], anchor),
                    },
                );
            }
            anchor = &block.id;
            i += 1;
            common += 1;
        } else {
            let start = i;
            while i < next.blocks.len() && !before.contains_key(&next.blocks[i].id) {
                i += 1;
            }
            out.insert(
                format!("add-{anchor}.presence"),
                Position {
                    base: Choice {
                        after: anchor.into(),
                        ..Choice::default()
                    },
                    value: Choice::group(&next.blocks[start..i], anchor),
                },
            );
        }
    }
    out
}

fn equivalent(key: &str, a: &Choice, b: &Choice) -> Result<bool> {
    Ok(if key.ends_with(".place") {
        a.after == b.after
    } else if key.ends_with(".text") {
        let (x, y) = (a.read()?, b.read()?);
        x.iter()
            .map(|v| (&v.text, &v.notes))
            .eq(y.iter().map(|v| (&v.text, &v.notes)))
    } else if key.ends_with(".style") {
        let (x, y) = (a.read()?, b.read()?);
        x.iter()
            .map(|v| (&v.style, v.layout, v.marks()))
            .eq(y.iter().map(|v| (&v.style, v.layout, v.marks())))
    } else if key.starts_with("add-") {
        let mut x = a.read()?;
        let mut y = b.read()?;
        for block in x.iter_mut().chain(y.iter_mut()) {
            block.id.clear()
        }
        x == y
    } else {
        a == b
    })
}

/// Carry forward earlier demands only for untouched facets. A changed passage
/// containing unresolved brackets is not evidence of a new source position.
pub(crate) fn positions(
    sent: &Document,
    returned: &Document,
    previous: Option<&Files>,
    files: &mut Files,
) -> Result<()> {
    let mut positions = match previous {
        Some(f) => Book::load(f)?.positions,
        None => Map::new(),
    };
    for (key, mut change) in diff(sent, returned) {
        if change.value.words()?.contains(['[', ']']) {
            continue;
        }
        if let Some(old) = positions.get(&key) {
            change.base = old.base.clone();
        }
        positions.insert(key, change);
    }
    for (key, position) in positions {
        put(files, format!("positions/{key}"), &position)?;
    }
    Ok(())
}

fn anchor_index(doc: &Document, anchor: &str) -> Result<usize> {
    if anchor.is_empty() {
        return Ok(0);
    }
    doc.blocks
        .iter()
        .position(|b| b.id == anchor)
        .map(|i| i + 1)
        .ok_or(Error::Unknown("anchor".into()))
}

fn apply(doc: &mut Document, key: &str, choice: &Choice, prior: &Choice) -> Result<()> {
    let (id, facet) = key.split_once('.').ok_or(Error::Unsupported)?;
    let blocks = choice.read()?;
    if facet == "presence" {
        let remove: Set<_> = prior
            .blocks
            .iter()
            .filter_map(|v| v["id"].as_str())
            .collect();
        let at = doc.blocks.iter().position(|b| b.id == id);
        doc.blocks
            .retain(|b| b.id != id && !remove.contains(b.id.as_str()));
        if !blocks.is_empty() {
            let index = match at {
                Some(index) => index.min(doc.blocks.len()),
                None => anchor_index(doc, &choice.after)?,
            };
            doc.blocks.splice(index..index, blocks);
        }
        return Ok(());
    }
    if facet == "place" {
        let index = doc
            .blocks
            .iter()
            .position(|b| b.id == id)
            .ok_or(Error::Unsupported)?;
        let own = doc.blocks.remove(index);
        let at = anchor_index(doc, &choice.after)?;
        doc.blocks.insert(at, own);
        return Ok(());
    }
    let picked = blocks.first().ok_or(Error::Unsupported)?;
    for parent in &mut doc.blocks {
        let target = if parent.id == id {
            Some(parent)
        } else {
            parent.rows.iter_mut().flatten().find(|b| b.id == id)
        };
        if let Some(current) = target {
            let mut next = match facet {
                "text" => {
                    let mut b = if current.notes.is_empty() && picked.notes.is_empty() {
                        current.carry(&picked.bare())
                    } else {
                        picked.clone()
                    };
                    b.style = current.style.clone();
                    b.layout = current.layout;
                    b
                }
                // The cells of a table have choices of their own.
                "style" if current.style == Style::Table => {
                    let mut b = current.clone();
                    b.layout = picked.layout;
                    b
                }
                "style" => {
                    if picked.text == current.text {
                        picked.clone()
                    } else {
                        picked.carry(&current.bare())
                    }
                }
                _ => return Err(Error::Unsupported),
            };
            next.id = id.into();
            *current = next;
            return Ok(());
        }
    }
    Err(Error::Unknown("block".into()))
}

fn required<'a>(request: &'a Value, key: &str) -> Result<&'a str> {
    request[key]
        .as_str()
        .ok_or_else(|| Error::InvalidName(key.into()))
}
fn label(doc: &Document, key: &str, value: &Choice) -> Result<Value> {
    let blocks = value.read()?;
    let words = value.words()?;
    let after = doc
        .blocks
        .iter()
        .find(|b| b.id == value.after)
        .map(Block::bare);
    let style = if key.ends_with(".style") {
        blocks.first().map(Block::json)
    } else {
        None
    };
    Ok(
        json!({"text":words,"empty":blocks.is_empty(),"after":after,"anchor":value.after,"style":style}),
    )
}
impl Book {
    fn list(&self, doc: &Document) -> Result<Vec<Value>> {
        let mut list = vec![];
        for key in ordered(self, doc) {
            let p = &self.points[key];
            let d = self.decisions.get(key);
            let mut options = vec![];
            for (name, offer) in &p.alternatives {
                options.push(json!({"source":name,"commit":offer.version,"value":label(doc,key,&offer.value)?}));
            }
            let decision = |d: &Decision| -> Result<Value> {
                let snapshot = p.snapshot();
                let moved: Set<_> = snapshot
                    .keys()
                    .chain(d.snapshot.keys())
                    .filter(|source| d.snapshot.get(*source) != snapshot.get(*source))
                    .collect();
                Ok(
                    json!({"state":d.state,"value":label(doc,key,&d.value)?,"selected":d.selected,"by":d.by,"time":d.time,"reason":d.reason,"condition":d.condition,"moved":moved}),
                )
            };
            let conflicts = p
                .conflicts
                .iter()
                .map(decision)
                .collect::<Result<Vec<_>>>()?;
            let base = p.base.words()?;
            let variants = p
                .alternatives
                .values()
                .map(|a| a.value.words())
                .collect::<Result<Vec<_>>>()?;
            let groups = crate::words::groups(&base, &variants);
            list.push(json!({"key":key,"number":number(key),"groups":groups,"base":label(doc,key,&p.base)?,"options":options,"decision":d.map(decision).transpose()?,"conflicts":conflicts}));
        }
        Ok(list)
    }
    fn take(&mut self, doc: &Document, source: &str, head: Id, positions: Positions) -> Result<()> {
        // Different mandates can have been written against different sessions.
        // Anchor new points to the receiving branch, independent of intake order.
        let current = indexed(doc);
        let anchors: Map<_, _> = doc
            .blocks
            .iter()
            .scan("", |previous, b| {
                let item = (b.id.as_str(), *previous);
                *previous = &b.id;
                Some(item)
            })
            .collect();
        self.sources.insert(source.into(), head.to_string());
        for (key, p) in &mut self.points {
            if !positions.contains_key(key) {
                p.alternatives.remove(source);
            }
        }
        for (key, pos) in positions {
            let point = self.points.entry(key.clone()).or_insert_with(|| {
                let mut base = pos.base;
                if let Some((id, facet)) = key.split_once('.')
                    && let Some(b) = current.get(id)
                {
                    base = Choice::one(b);
                    if matches!(facet, "place" | "presence") {
                        base.after = anchors.get(id).copied().unwrap_or("").into();
                    }
                }
                Point::new(base)
            });
            if equivalent(&key, &point.base, &pos.value)? {
                point.alternatives.remove(source);
            } else {
                point.alternatives.insert(
                    source.into(),
                    Offer {
                        value: pos.value,
                        version: head.to_string(),
                    },
                );
            }
        }
        self.points.retain(|key, p| {
            !p.alternatives.is_empty()
                || !p.conflicts.is_empty()
                || self.decisions.contains_key(key)
        });
        Ok(())
    }
    fn decide(&mut self, doc: &mut Document, request: &Value, who: &Signature) -> Result<()> {
        let key = required(request, "key")?;
        let point = self
            .points
            .get(key)
            .ok_or_else(|| Error::Unknown(key.into()))?;
        let old = self.decisions.get(key);
        let prior = old.map_or(&point.base, |d| &d.value);
        let state = required(request, "mode")?;
        let mut selected = vec![];
        let mut value = point.base.clone();
        let mut snapshot = point.snapshot();
        let mut reason = request["reason"].as_str().unwrap_or("").trim().to_owned();
        let mut condition = request["condition"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_owned();
        match state {
            "proposed" => {
                if old.is_some_and(|d| matches!(d.state.as_str(), "approved" | "agreed")) {
                    return Err(Error::Unsupported);
                }
                if let Some(words) = request["wording"].as_str() {
                    if !key.ends_with(".text")
                        || words.trim().is_empty()
                        || words.contains(['\n', '\r', '\0'])
                    {
                        return Err(Error::Unsupported);
                    }
                    let base = point.base.read()?;
                    value = Choice::one(&base.first().ok_or(Error::Unsupported)?.carry(words));
                } else {
                    let selections = request["selected"].as_array().ok_or(Error::Unsupported)?;
                    let mut picked = vec![];
                    for item in selections {
                        let name = item.as_str().ok_or(Error::Unsupported)?.to_string();
                        if selected.contains(&name) {
                            return Err(Error::Unsupported);
                        }
                        let choice = if name.is_empty() {
                            &point.base
                        } else {
                            &point
                                .alternatives
                                .get(&name)
                                .ok_or(Error::Unsupported)?
                                .value
                        };
                        picked.push(choice);
                        selected.push(name);
                    }
                    value = match picked.as_slice() {
                        [] => return Err(Error::Unsupported),
                        [one] => (*one).clone(),
                        _ if key.starts_with("add-") => {
                            let mut blocks = vec![];
                            for choice in picked {
                                blocks.extend(choice.blocks.clone())
                            }
                            Choice {
                                blocks,
                                after: point.base.after.clone(),
                            }
                        }
                        _ if key.ends_with(".text") => {
                            let words = picked
                                .iter()
                                .map(|c| c.words())
                                .collect::<Result<Vec<_>>>()?
                                .join(" ");
                            let base = point.base.read()?;
                            Choice::one(&base.first().ok_or(Error::Unsupported)?.carry(&words))
                        }
                        _ => return Err(Error::Unsupported),
                    };
                }
            }
            "agreed" | "approved" => {
                let proposal = old
                    .filter(|d| d.state == "proposed")
                    .ok_or(Error::Unsupported)?;
                value = proposal.value.clone();
                selected = proposal.selected.clone();
                snapshot = proposal.snapshot.clone();
                if reason.is_empty() {
                    reason = proposal.reason.clone()
                }
                if condition.is_empty() {
                    condition = proposal.condition.clone()
                }
            }
            "parked" if old.is_none_or(|d| !matches!(d.state.as_str(), "agreed" | "approved")) => {}
            "open" => {}
            _ => return Err(Error::Unsupported),
        }
        if value != *prior {
            apply(doc, key, &value, prior)?;
        }
        if state == "open" {
            self.decisions.remove(key);
        } else {
            self.decisions.insert(
                key.into(),
                Decision {
                    state: state.into(),
                    value,
                    selected,
                    by: who.name.clone(),
                    time: who.time,
                    reason,
                    condition,
                    snapshot,
                },
            );
        }
        Ok(())
    }
}

fn history<B: Backend>(store: &Store<B>, id: Id) -> Result<Set<Id>> {
    Ok(store.history(&[id])?.into_iter().map(|(i, _)| i).collect())
}
fn bases<B: Backend>(store: &Store<B>, heads: &[Id]) -> Result<Vec<Id>> {
    let mut shared = history(store, heads[0])?;
    for head in &heads[1..] {
        let reachable = history(store, *head)?;
        shared.retain(|id| reachable.contains(id));
    }
    let mut best = shared.clone();
    for id in shared {
        for parent in store.commit_at(id)?.parents {
            best.remove(&parent);
        }
    }
    if best.is_empty() {
        return Err(Error::Unsupported);
    }
    Ok(best.into_iter().collect())
}

/// Collapse deletion against any edit of the same block into a presence choice.
/// Table shape conflicts preserve both whole tables, including the removed cells.
fn presence_conflicts(base: &Document, sides: &mut [Side]) -> Result<()> {
    for (index, block) in base.blocks.iter().enumerate() {
        let key = format!("{}.presence", block.id);
        if !sides.iter().any(|s| s.delta.contains_key(&key)) {
            continue;
        }
        let ids: Set<_> = std::iter::once(block)
            .chain(block.rows.iter().flatten())
            .map(|b| &b.id)
            .collect();
        let after = if index == 0 {
            ""
        } else {
            &base.blocks[index - 1].id
        };
        for side in sides.iter_mut() {
            let mut touched = false;
            side.delta.retain(|name, _| {
                let hit = name
                    .split_once('.')
                    .is_some_and(|(id, _)| ids.iter().any(|v| v.as_str() == id));
                touched |= hit;
                !hit
            });
            if touched {
                let value = side
                    .doc
                    .blocks
                    .iter()
                    .position(|b| b.id == block.id)
                    .map(|i| {
                        let anchor = if i == 0 {
                            ""
                        } else {
                            &side.doc.blocks[i - 1].id
                        };
                        Choice::group(&side.doc.blocks[i..=i], anchor)
                    })
                    .unwrap_or_default();
                side.delta.insert(
                    key.clone(),
                    Position {
                        base: Choice::group(std::slice::from_ref(block), after),
                        value,
                    },
                );
            }
        }
    }
    Ok(())
}

struct Side {
    name: String,
    head: Id,
    doc: Document,
    book: Book,
    delta: Positions,
    comments: crate::comments::Threads,
}

/// The answer also says whether the sides want different page setups. The first one stays.
fn merge<B: Backend>(
    store: &Store<B>,
    sides: &mut [Side],
) -> Result<(Document, Book, bool, crate::comments::Threads)> {
    let ids: Vec<_> = sides.iter().map(|s| s.head).collect();
    let ancestors = bases(store, &ids)?;
    let files = store.files(ancestors[0])?;
    let base = Document::read(&files)?;
    let mut book = Book::load(&files)?;
    for side in sides.iter() {
        for (name, version) in &side.book.sources {
            let new = Id::parse(version).ok_or(Error::Unsupported)?;
            if let Some(old) = book.sources.get(name)
                && (old == version
                    || !history(store, new)?.contains(&Id::parse(old).ok_or(Error::Unsupported)?))
            {
                continue;
            }
            book.sources.insert(name.clone(), version.clone());
        }
    }
    let mut uncertain = Map::new();
    for id in &ancestors[1..] {
        uncertain.extend(diff(&base, &Document::read(&store.files(*id)?)?));
    }
    for side in sides.iter_mut() {
        side.delta = diff(&base, &side.doc);
    }
    presence_conflicts(&base, sides)?;
    let mut doc = base.with(base.blocks.clone());
    let wanted: Vec<_> = sides.iter().map(|s| &s.doc.page).collect();
    let (page, clash) = Page::merge(&base.page, &wanted);
    doc.page = page;
    let mut keys: Set<_> = uncertain
        .keys()
        .chain(book.points.keys())
        .cloned()
        .collect();
    for side in sides.iter() {
        keys.extend(side.delta.keys().cloned());
        keys.extend(side.book.points.keys().cloned());
    }
    let mut pending = vec![];
    for key in keys {
        let variants: Vec<_> = sides
            .iter()
            .filter_map(|s| s.delta.get(&key).map(|p| (s, p)))
            .collect();
        let Some(initial) = book
            .points
            .get(&key)
            .map(|p| &p.base)
            .or_else(|| variants.first().map(|(_, p)| &p.base))
            .or_else(|| uncertain.get(&key).map(|p| &p.base))
            .or_else(|| {
                sides
                    .iter()
                    .find_map(|s| s.book.points.get(&key).map(|p| &p.base))
            })
        else {
            continue;
        };
        let mut point = book
            .points
            .get(&key)
            .cloned()
            .unwrap_or_else(|| Point::new(initial.clone()));
        let mut has_point = false;
        for side in sides.iter() {
            if let Some(incoming) = side.book.points.get(&key) {
                has_point = true;
                for (name, offer) in &incoming.alternatives {
                    if let Some(known) = point.alternatives.get(name) {
                        if known == offer {
                            continue;
                        }
                        let old = Id::parse(&known.version).ok_or(Error::Unsupported)?;
                        let later = Id::parse(&offer.version).ok_or(Error::Unsupported)?;
                        if history(store, old)?.contains(&later) {
                            continue;
                        }
                        if !history(store, later)?.contains(&old) {
                            point
                                .alternatives
                                .insert(format!("{name}@{later}"), offer.clone());
                            continue;
                        }
                    }
                    point.alternatives.insert(name.clone(), offer.clone());
                }
                for d in &incoming.conflicts {
                    if !point.conflicts.contains(d) {
                        point.conflicts.push(d.clone())
                    }
                }
            }
        }
        // An older session must not resurrect a withdrawn position.
        for (name, version) in &book.sources {
            if let Some(offer) = point.alternatives.get(name)
                && offer.version != *version
                && history(store, Id::parse(version).ok_or(Error::Unsupported)?)?
                    .contains(&Id::parse(&offer.version).ok_or(Error::Unsupported)?)
            {
                point.alternatives.remove(name);
            }
        }
        let old = book.decisions.get(&key);
        let mut decisions = vec![];
        for side in sides.iter() {
            let d = side.book.decisions.get(&key);
            if d != old && !decisions.contains(&d) {
                decisions.push(d)
            }
        }
        let mut conflict = uncertain.contains_key(&key);
        if let Some((_, first)) = variants.first() {
            for (_, other) in &variants[1..] {
                conflict |= !equivalent(&key, &first.value, &other.value)?;
            }
        }
        if decisions.len() > 1 {
            let first = decisions[0];
            conflict |= decisions.iter().any(|d| {
                d.map(|v| (&v.state, &v.value, &v.reason, &v.condition))
                    != first.map(|v| (&v.state, &v.value, &v.reason, &v.condition))
            });
        }
        let prior = variants
            .first()
            .map(|(_, p)| p.base.clone())
            .unwrap_or_else(|| point.base.clone());
        if conflict {
            for side in sides.iter() {
                let decision = side.book.decisions.get(&key);
                if let Some(d) = decision
                    && !point.conflicts.contains(d)
                {
                    point.conflicts.push(d.clone());
                }
                let choice = side
                    .delta
                    .get(&key)
                    .map(|p| &p.value)
                    .or_else(|| decision.map(|d| &d.value))
                    .unwrap_or(&prior);
                let name = if point.alternatives.contains_key(&side.name) {
                    format!("{}@{}", side.name, side.head)
                } else {
                    side.name.clone()
                };
                point.alternatives.insert(
                    name,
                    Offer {
                        value: choice.clone(),
                        version: side.head.to_string(),
                    },
                );
            }
            book.decisions.remove(&key);
            if point.base != prior {
                pending.push((key.clone(), point.base.clone(), prior));
            }
            has_point = true;
        } else {
            if let Some(d) = decisions.first() {
                if let Some(d) = d {
                    book.decisions.insert(key.clone(), (*d).clone());
                } else {
                    book.decisions.remove(&key);
                }
            }
            if let Some((_, pos)) = variants.first() {
                pending.push((key.clone(), pos.value.clone(), prior));
            }
        }
        if has_point
            && (!point.alternatives.is_empty()
                || !point.conflicts.is_empty()
                || book.decisions.contains_key(&key))
        {
            book.points.insert(key, point);
        } else {
            book.points.remove(&key);
        }
    }
    // Moves and insertions may depend on another block moving first.
    let mut order = Map::new();
    for side in sides.iter() {
        for (i, b) in side.doc.blocks.iter().enumerate() {
            order.insert((side.head, b.id.clone()), i);
        }
    }
    pending.sort_by_key(|(key, value, _)| {
        let block = value
            .blocks
            .first()
            .and_then(|b| b["id"].as_str())
            .unwrap_or("");
        let at = sides
            .iter()
            .find(|s| s.delta.contains_key(key))
            .and_then(|s| order.get(&(s.head, block.into())))
            .copied()
            .unwrap_or_default();
        (
            if key.ends_with(".style") {
                1
            } else if key.ends_with(".place") {
                2
            } else if key.starts_with("add-") {
                3
            } else if key.ends_with(".presence") {
                4
            } else {
                0
            },
            at,
        )
    });
    for (key, value, prior) in pending {
        apply(&mut doc, &key, &value, &prior)?;
    }
    let sides: Vec<_> = sides.iter().map(|s| s.comments.clone()).collect();
    let comments = crate::comments::merge(&crate::comments::load(&files)?, &sides);
    Ok((doc, book, clash, comments))
}

fn side<B: Backend>(store: &Store<B>, name: &str, head: Id) -> Result<Side> {
    let files = store.files(head)?;
    Ok(Side {
        name: name.to_string(),
        head,
        doc: Document::read(&files)?,
        book: Book::load(&files)?,
        delta: Map::new(),
        comments: crate::comments::load(&files)?,
    })
}

pub(crate) struct Preview {
    branch: String,
    head: Id,
    inputs: Map<String, Id>,
    files: Files,
    mode: String,
    token: String,
}
impl Preview {
    pub fn finish<B: Backend>(
        self,
        store: &mut Store<B>,
        branch: &str,
        request: &Value,
        who: &Signature,
    ) -> Result<()> {
        let versions = store.branches()?;
        if self.branch != branch
            || versions.get(branch) != Some(&self.head)
            || self
                .inputs
                .iter()
                .any(|(name, id)| versions.get(name) != Some(id))
            || request["token"] != self.token
        {
            return Err(Error::Moved(branch.into()));
        }
        let message = required(request, "message")?.trim();
        if message.is_empty() {
            return Err(Error::InvalidName("message".into()));
        }
        let mut parents: Set<_> = self
            .inputs
            .values()
            .copied()
            .filter(|id| *id != self.head)
            .collect();
        let mut message = format!("{message}\n\nDocGit-Kind: {}\n", self.mode);
        if self.mode == "pick" {
            for id in &parents {
                message += &format!("DocGit-Source: {id}\n");
            }
            parents.clear();
        }
        for id in &parents {
            message += &format!("DocGit-Taken: {id}\n");
        }
        store.session(
            branch,
            self.head,
            &self.files,
            &parents.into_iter().collect::<Vec<_>>(),
            who,
            &message,
        )?;
        Ok(())
    }
}

/// Only the public state of each point, without alternatives or discussion drafts.
pub(crate) fn minutes(files: &Files, doc: &Document) -> Result<Value> {
    let book = Book::load(files)?;
    let mut topics = Map::new();
    let mut heading = "";
    for block in &doc.blocks {
        if matches!(block.style, crate::document::Style::Heading { .. }) {
            heading = &block.text;
        }
        for item in std::iter::once(block).chain(block.rows.iter().flatten()) {
            topics.insert(item.id.as_str(), heading);
        }
    }
    let mut rows = vec![];
    for key in ordered(&book, doc) {
        let point = &book.points[key];
        let decision = book.decisions.get(key);
        let mut row = json!({
            "key": key, "number": number(key),
            "topic": topics.get(key.trim_start_matches("add-").split('.').next().unwrap_or_default()),
            "state": if point.conflicts.is_empty() { "open" } else { "conflict" },
            "text": point.base.words()?,
        });
        if let Some(d) = decision {
            row["state"] = json!(d.state);
            row["text"] = json!(d.value.words()?);
            row["reason"] = json!(d.reason);
            row["condition"] = json!(d.condition);
            row["by"] = json!(d.by);
            row["time"] = json!(d.time);
            row["changed"] = json!(point.snapshot() != d.snapshot);
        }
        rows.push(row);
    }
    Ok(json!({"points": rows}))
}

pub(crate) fn list<B: Backend>(store: &Store<B>, head: Id) -> Result<Value> {
    let side = side(store, "", head)?;
    let clauses = leaves(&side.doc.blocks)
        .map(|b| json!({"id":b.id,"text":b.bare()}))
        .collect::<Vec<_>>();
    let mut sources = side.book.sources.clone();
    for p in side.book.points.values() {
        for (name, a) in &p.alternatives {
            sources
                .entry(name.clone())
                .or_insert_with(|| a.version.clone());
        }
    }
    let mut previous = Map::new();
    for (name, version) in &sources {
        let id = Id::parse(version).ok_or(Error::Unsupported)?;
        if let Some(parent) = store.commit_at(id)?.parents.first() {
            previous.insert(name.clone(), parent.to_string());
        }
    }
    let mut cursor = store.commit_at(head)?.parents.first().copied();
    let mut last = None;
    while let Some(id) = cursor {
        let commit = store.commit_at(id)?;
        last = Some(id);
        if commit.message.ends_with("DocGit-Kind: close-session\n") {
            break;
        }
        cursor = commit.parents.first().copied();
    }
    let earlier = last
        .map(|id| store.files(id))
        .transpose()?
        .unwrap_or_default();
    let old = Book::load(&earlier)?;
    let points = side.book.list(&side.doc)?;
    let changed: Vec<_> = side
        .book
        .points
        .keys()
        .filter(|key| {
            old.points.get(*key).map(Point::snapshot)
                != side.book.points.get(*key).map(Point::snapshot)
        })
        .collect();
    Ok(
        json!({"head":head.to_string(),"points":points,"changed":changed,"clauses":clauses,"doc":side.doc.json(),"sources":sources,"previous":previous,"last":last.map(|id|id.to_string())}),
    )
}

/// What each branch changes in the version they all start from. Nothing is kept: this only shows
/// the differences, before anyone makes points of them.
pub(crate) fn compare<B: Backend>(store: &Store<B>) -> Result<Value> {
    let refs = store.branches()?;
    let heads: Vec<_> = refs.values().copied().collect();
    let base = bases(store, &heads)?[0];
    let start = Document::read(&store.files(base)?)?;
    let mut book = Book::default();
    let mut same = vec![];
    for (name, head) in &refs {
        let positions = diff(&start, &Document::read(&store.files(*head)?)?);
        if positions.is_empty() {
            same.push(name);
        } else {
            book.take(&start, name, *head, positions)?;
        }
    }
    let sources: Vec<_> = book.sources.keys().collect();
    let (points, doc) = (book.list(&start)?, start.json());
    Ok(json!({"base":base.to_string(),"points":points,"doc":doc,"sources":sources,"same":same}))
}

pub(crate) fn preview<B: Backend>(
    store: &Store<B>,
    branch: &str,
    request: &Value,
    who: &Signature,
    limit: usize,
) -> Result<(Preview, Value)> {
    let refs = store.branches()?;
    let head = *refs
        .get(branch)
        .ok_or_else(|| Error::Unknown(branch.into()))?;
    if request["head"] != head.to_string() {
        return Err(Error::Moved(branch.into()));
    }
    if !store.working(branch)?.is_empty() {
        return Err(Error::Uncommitted(branch.into()));
    }
    let mode = required(request, "mode")?;
    let mut inputs = Map::new();
    let mut clash = false;
    let before = store.files(head)?;
    let original = Document::read(&before)?;
    let (mut doc, mut book) = (Document::read(&before)?, Book::load(&before)?);
    let mut comments = crate::comments::load(&before)?;
    if mode == "pick" {
        let source = required(request, "source")?;
        let key = required(request, "key")?;
        let id = *refs
            .get(source)
            .ok_or_else(|| Error::Unknown(source.into()))?;
        if source == branch || request["version"] != id.to_string() {
            return Err(Error::Moved(source.into()));
        }
        let base = bases(store, &refs.values().copied().collect::<Vec<_>>())?[0];
        let start = Document::read(&store.files(base)?)?;
        let from = Document::read(&store.files(id)?)?;
        let position = diff(&start, &from)
            .remove(key)
            .ok_or(Error::NothingToCommit)?;
        if book.points.contains_key(key) {
            return Err(Error::Unsupported);
        }
        apply(&mut doc, key, &position.value, &position.base)?;
        inputs.insert(source.into(), id);
    } else if matches!(mode, "merge" | "take") {
        for source in request["sources"].as_array().ok_or(Error::Unsupported)? {
            let name = source.as_str().ok_or(Error::Unsupported)?;
            if name == branch {
                return Err(Error::Unsupported);
            }
            let id = *refs.get(name).ok_or_else(|| Error::Unknown(name.into()))?;
            inputs.insert(name.to_owned(), id);
        }
        if inputs.is_empty() {
            return Err(Error::NothingToCommit);
        }
        let mut sources = inputs
            .iter()
            .map(|(name, id)| side(store, name, *id))
            .collect::<Result<Vec<_>>>()?;
        if mode == "merge" {
            let known = history(store, head)?;
            if sources.iter().all(|s| known.contains(&s.head)) {
                return Err(Error::NothingToCommit);
            }
            sources.insert(0, side(store, branch, head)?);
            (doc, book, clash, comments) = merge(store, &mut sources)?;
        } else {
            for source in sources {
                let mut positions = source.book.positions;
                if positions.is_empty() && store.file(source.head, "positions/table")?.is_none() {
                    // Existing projects may predate stored positions.
                    let record = store
                        .file(source.head, "import/record.json")?
                        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
                    let start = record
                        .as_ref()
                        .and_then(|r| r["from"].as_str())
                        .and_then(Id::parse);
                    let base = if let Some(id) = start {
                        id
                    } else {
                        let mut line = Set::new();
                        let mut cursor = Some(head);
                        while let Some(id) = cursor {
                            line.insert(id);
                            cursor = store.commit_at(id)?.parents.first().copied();
                        }
                        let mut id = source.head;
                        while !line.contains(&id) {
                            id = *store
                                .commit_at(id)?
                                .parents
                                .first()
                                .ok_or(Error::Unsupported)?;
                        }
                        id
                    };
                    positions = diff(&Document::read(&store.files(base)?)?, &source.doc);
                    if record.is_some() {
                        positions.retain(|_, pos| {
                            pos.value
                                .words()
                                .is_ok_and(|words| !words.contains(['[', ']']))
                        });
                    }
                }
                book.take(&doc, &source.name, source.head, positions)?;
            }
        }
    } else if mode != "close-session" {
        // Several wordings written in the table of positions are reviewed as one change.
        if let ("proposed", Some(wordings)) = (mode, request["wordings"].as_object()) {
            for (key, words) in wordings {
                let kept = book.decisions.get(key);
                let kept = |read: fn(&Decision) -> &String| kept.map(read);
                let one = json!({
                    "mode": mode,
                    "key": key,
                    "wording": words.as_str().ok_or(Error::Unsupported)?,
                    "reason": kept(|d| &d.reason),
                    "condition": kept(|d| &d.condition),
                });
                book.decide(&mut doc, &one, who)?;
            }
        } else {
            book.decide(&mut doc, request, who)?;
        }
    }
    let doc = doc.edited(&doc.json(), limit)?;
    let mut files = book.write(&doc)?;
    crate::comments::put(&mut files, &comments);
    if mode == "pick" {
        for (path, edit) in crate::comments::settle(&before, &original, &doc)? {
            if let Some(data) = edit {
                files.insert(path, data);
            } else {
                files.remove(&path);
            }
        }
    }
    if files == before && !matches!(mode, "merge" | "close-session") {
        return Err(Error::NothingToCommit);
    }
    let changes = crate::document::differences(Some(&original), &doc);
    let token = required(request, "seed")?.to_owned();
    let mut response = json!({"points":book.list(&doc)?,"changes":changes,"token":token,"doc":doc.json(),"inputs":inputs.keys().collect::<Vec<_>>()});
    if clash {
        response["pageClash"] = json!(true);
    }
    Ok((
        Preview {
            branch: branch.into(),
            head,
            inputs,
            mode: mode.into(),
            files,
            token,
        },
        response,
    ))
}

pub(crate) fn origin<B: Backend>(store: &Store<B>, head: Id, block: &str) -> Result<Value> {
    let direct = history(store, head)?;
    let branches = store.branches()?;
    let roots = branches.values().copied().collect::<Vec<_>>();
    let mut entries = vec![];
    let mut other = vec![];
    let mut seen = Map::new();
    let prefix = format!("decisions/{block}.");
    for (id, commit) in store.history(&roots)? {
        for at in std::iter::once(&id).chain(commit.parents.iter()) {
            if !seen.contains_key(at) {
                let files = store.files(*at)?;
                let doc = Document::read(&files)?;
                let decisions = files
                    .iter()
                    .filter(|(k, _)| k.starts_with(&prefix))
                    .map(|(_, data)| decode::<Decision>(data))
                    .collect::<Result<Vec<_>>>()?;
                seen.insert(
                    *at,
                    (indexed(&doc).get(block).map(|b| (*b).clone()), decisions),
                );
            }
        }
        let (Some(current), decisions) = &seen[&id] else {
            continue;
        };
        if commit.parents.first().is_some_and(|p| seen[p] == seen[&id]) {
            continue;
        }
        let records=decisions.iter().map(|d|json!({"state":d.state,"reason":d.reason,"condition":d.condition,"by":d.by,"sources":d.snapshot.keys().collect::<Vec<_>>()})).collect::<Vec<_>>();
        let item = json!({"decisions":records,"id":id.to_string(),"text":current.bare(),"by":commit.author.name,"time":commit.author.time,"message":commit.message.lines().next()});
        if direct.contains(&id) {
            entries.push(item)
        } else {
            other.push(item)
        }
    }
    Ok(json!({"direct":entries,"other":other}))
}

/// Only public wording goes into a bracketed copy. No authors, reasons or commit IDs.
pub(crate) fn export(files: &Files, doc: &mut Document, bracketed: bool) -> Result<bool> {
    let book = Book::load(files)?;
    let mut any = false;
    let mut ids = crate::document::Ids::new("DocGit bracketed copy extra paragraphs")?;
    let mut used: Set<_> = leaves(&doc.blocks).map(|b| b.id.clone()).collect();
    for (key, point) in &book.points {
        if !book.unresolved(key) {
            continue;
        }
        if !bracketed {
            return Err(Error::Unknown("unresolved".into()));
        }
        any = true;
        let mut options = vec![];
        for choice in
            std::iter::once(&point.base).chain(point.alternatives.values().map(|a| &a.value))
        {
            let text = choice.words()?.replace('\n', " · ");
            let text = if text.is_empty() {
                "—".to_string()
            } else {
                text
            };
            if !options.contains(&text) {
                options.push(text)
            }
        }
        let line = options
            .into_iter()
            .map(|t| format!("[{t}]"))
            .collect::<Vec<_>>()
            .join(" ");
        let id = key.split_once('.').ok_or(Error::Unsupported)?.0;
        let mut found = false;
        for block in &mut doc.blocks {
            let target = if block.id == id && block.style != Style::Table {
                Some(block)
            } else {
                block.rows.iter_mut().flatten().find(|c| c.id == id)
            };
            if let Some(b) = target {
                *b = Block::new(b.id.clone(), b.style.clone(), &line);
                found = true;
                break;
            }
        }
        if !found {
            let index = anchor_index(doc, &point.base.after)?;
            let mut id = ids.fresh();
            while !used.insert(id.clone()) {
                id = ids.fresh();
            }
            doc.blocks
                .insert(index, Block::new(id, Style::Paragraph, &line));
        }
    }
    Ok(any)
}

/// Only public text enters a circulation copy. IDs are local to the receipt.
pub(crate) fn columns(files: &Files, doc: &Document, config: &Value) -> Result<Document> {
    let book = Book::load(files)?;
    let names = config["sources"].as_array().ok_or(Error::Unsupported)?;
    if names.len() > 60 {
        return Err(Error::TooLarge);
    }
    let fr = config["fr"] == true;
    let mut ids = crate::document::Ids::new("DocGit landscape table receipt v1")?;
    let mut table = Block::new(ids.fresh(), Style::Table, "");
    let mut row = |header: bool, values: Vec<String>| {
        table.rows.push(
            values
                .into_iter()
                .map(|text| {
                    Block::new(ids.fresh(), Style::cell(header), &text.replace('\n', " · "))
                })
                .collect(),
        );
    };
    let mut titles = vec![
        "N°".into(),
        if fr { "Proposition" } else { "Proposal" }.into(),
    ];
    for name in names {
        let name = name.as_str().ok_or(Error::Unsupported)?;
        if !book.sources.contains_key(name)
            && !book
                .points
                .values()
                .any(|p| p.alternatives.contains_key(name))
        {
            return Err(Error::Unsupported);
        }
        titles.push(name.into());
    }
    titles.push(if fr { "Compromis" } else { "Compromise" }.into());
    row(true, titles);
    let public = |key: &str, v: &Choice| -> Result<String> {
        let words = v.words()?;
        if key.ends_with(".place") {
            let where_to = if v.after.is_empty() {
                if fr { "Début" } else { "Beginning" }.to_owned()
            } else if let Some(b) = doc.blocks.iter().find(|b| b.id == v.after) {
                format!("{} {}", if fr { "Après" } else { "After" }, b.bare())
            } else {
                if fr {
                    "Repère absent"
                } else {
                    "Anchor missing"
                }
                .to_owned()
            };
            return Ok(format!("{words} · {where_to}"));
        }
        Ok(if words.is_empty() {
            "—".into()
        } else {
            words
        })
    };
    let mut count = 0;
    for key in ordered(&book, doc) {
        if let Some(keys) = config["keys"].as_array()
            && !keys.iter().any(|k| k == key)
        {
            continue;
        }
        let point = &book.points[key];
        let mut cells = vec![number(key), public(key, &point.base)?];
        for name in names {
            cells.push(
                match point
                    .alternatives
                    .get(name.as_str().ok_or(Error::Unsupported)?)
                {
                    Some(a) => public(key, &a.value)?,
                    None => if fr {
                        "Aucune modification proposée"
                    } else {
                        "No change proposed"
                    }
                    .into(),
                },
            );
        }
        let value = book.decisions.get(key).map_or(&point.base, |d| &d.value);
        let text = public(key, value)?;
        cells.push(if book.unresolved(key) {
            format!("[{text}]")
        } else {
            text
        });
        row(false, cells);
        count += 1;
    }
    if count == 0 {
        return Err(Error::NothingToCommit);
    }
    Ok(doc.with(vec![table]))
}

fn number(key: &str) -> String {
    use sha2::{Digest, Sha256};
    let hash = Sha256::digest(key.as_bytes());
    format!("{:08X}", u32::from_be_bytes(hash[..4].try_into().unwrap()))
}

fn ordered<'a>(book: &'a Book, doc: &Document) -> Vec<&'a String> {
    let mut keys: Vec<_> = book.points.keys().collect();
    let places: Map<_, _> = doc
        .blocks
        .iter()
        .flat_map(|b| std::iter::once(b).chain(b.rows.iter().flatten()))
        .enumerate()
        .map(|(i, b)| (b.id.as_str(), i + 1))
        .collect();
    keys.sort_by_key(|key| {
        let id = key.split('.').next().unwrap_or("");
        let anchor = id.strip_prefix("add-").unwrap_or(id);
        (places.get(anchor).copied().unwrap_or(0), id != anchor)
    });
    keys
}

/// Rebuild a partial commit from the reviewed snapshot. Structural changes are
/// one unit so a cell cannot outlive its table or a move lose its anchor.
pub(crate) fn partial<B: Backend>(
    store: &Store<B>,
    branch: &str,
    preview: &crate::store::Candidate,
    skip: &[Value],
) -> Result<crate::store::Candidate> {
    let id = *store
        .branches()?
        .get(branch)
        .ok_or_else(|| Error::Moved(branch.into()))?;
    let files = store.files(id)?;
    let output = chosen(&files, &store.preview(preview)?, skip)?;
    store.arrival(Some(branch), id, &output)
}

/// The files of an earlier version with what a later one changes, apart from what is left out.
pub(crate) fn chosen(files: &Files, whole: &Files, skip: &[Value]) -> Result<Files> {
    let base = Document::read(files)?;
    let edited = Document::read(whole)?;
    let old = indexed(&base);
    let new = indexed(&edited);
    let structure = skip.iter().any(|k| k == "structure");
    let linked: Set<_> = crate::document::changes(Some(&base), &edited)
        .into_iter()
        .filter(|c| c.moved || c.json()["inside"] == true)
        .map(|c| c.id)
        .collect();
    let mut next = if structure {
        base.with(base.blocks.clone())
    } else {
        edited.with(edited.blocks.clone())
    };
    for parent in &mut next.blocks {
        for block in if parent.style == Style::Table {
            parent.rows.iter_mut().flatten().collect::<Vec<_>>()
        } else {
            vec![parent]
        } {
            if let (Some(a), Some(b)) = (old.get(block.id.as_str()), new.get(block.id.as_str()))
                && a.style != Style::Table
                && b.style != Style::Table
            {
                let omitted = (structure && linked.contains(&block.id))
                    || skip.iter().any(|k| k == &block.id);
                *block = if omitted { (*a).clone() } else { (*b).clone() };
            }
        }
    }
    let skipped = skip.iter().any(|k| k == "page");
    next.page = if skipped { &base } else { &edited }.page.clone();
    let mut output = Book::load(files)?.write(&next)?;
    if files.keys().any(|k| k.starts_with("positions/")) {
        positions(&base, &next, Some(files), &mut output)?;
    }
    crate::comments::copy(whole, &mut output);
    Ok(output)
}

/// A returned landscape table must retain its headings and stable row labels.
pub(crate) fn table_matches(doc: &Document, blocks: &[Block]) -> bool {
    let ([a], [b]) = (doc.blocks.as_slice(), blocks) else {
        return false;
    };
    a.style == Style::Table
        && b.style == Style::Table
        && a.rows.len() == b.rows.len()
        && a.rows
            .iter()
            .zip(&b.rows)
            .enumerate()
            .all(|(i, (old, new))| {
                old.len() == new.len()
                    && old
                        .iter()
                        .zip(new)
                        .enumerate()
                        .all(|(j, (x, y))| i != 0 && j != 0 || x.bare() == y.bare())
            })
}

pub(crate) fn table_positions(
    original: &Files,
    doc: &Document,
    sent: &Document,
    returned: &Document,
    previous: Option<&Files>,
    files: &mut Files,
) -> Result<()> {
    let book = Book::load(original)?;
    let keys: Map<_, _> = book.points.keys().map(|k| (number(k), k)).collect();
    let mut changes = doc.with(doc.blocks.clone());
    for (before, after) in sent.blocks[0]
        .rows
        .iter()
        .zip(&returned.blocks[0].rows)
        .skip(1)
    {
        let key = keys.get(&before[0].bare()).ok_or(Error::Unsupported)?;
        let mut edits = before
            .iter()
            .zip(after)
            .filter(|(x, y)| x.bare() != y.bare());
        if let Some((_, cell)) = edits.next() {
            if edits.next().is_some() || !key.ends_with(".text") {
                return Err(Error::Unknown("tableEdit".into()));
            }
            let point = &book.points[*key];
            let base = point.base.read()?;
            let value = Choice::one(&base.first().ok_or(Error::Unsupported)?.carry(&cell.bare()));
            apply(&mut changes, key, &value, &point.base)?;
        }
    }
    positions(doc, &changes, previous, files)?;
    // Even an unchanged table is a review copy, never a replacement document.
    put(files, "positions/table".into(), &true)
}
