//! Discussions about places in the text, versioned with it. Each is a file of its own, which
//! holds the words around its place as they were. Where it belongs now is worked out from them.
//! What cannot be known for certain is left for a person to place.
use crate::{
    document::{Block, Document, Ids, NOTE, Style, leaves},
    formats::{Remark, Spot, docx::Word},
    store::{Edits, Error, Files, Result, Signature},
    words::follow,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub(crate) const FOLDER: &str = "comments/";
/// A message, in bytes.
const LONG: usize = 20_000;
/// Blocks that one selection can hold.
const MANY: usize = 500;

fn no(value: &bool) -> bool {
    !value
}
fn zero(value: &i16) -> bool {
    *value == 0
}

/// A range of characters in a block, with the text that the block had.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Place {
    pub block: String,
    pub from: usize,
    pub to: usize,
    pub text: String,
    /// About the block, whatever it says.
    #[serde(default, skip_serializing_if = "no")]
    pub whole: bool,
    /// About what a change took away, or about the page. It stands beside the text, not in it.
    #[serde(default, skip_serializing_if = "no")]
    pub gone: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Event {
    pub id: String,
    /// `say`, `resolve`, `reopen`, `accept`, `reject`, `place` or `differ`.
    #[serde(rename = "do")]
    pub act: String,
    pub who: String,
    pub time: i64,
    #[serde(default, skip_serializing_if = "zero")]
    pub offset: i16,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Thread {
    pub places: Vec<Place>,
    /// The words it was first about, and the version they were in.
    pub quote: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change: Option<Value>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub commit: String,
    /// The words proposed in place of the quote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instead: Option<String>,
    pub events: Vec<Event>,
}
pub(crate) type Threads = BTreeMap<String, Thread>;

type Range = (usize, usize);

/// What a block says, for a comment. A picture says which one it is.
fn said(block: &Block) -> &str {
    match &block.style {
        Style::Image(picture) => &picture.asset,
        _ => &block.text,
    }
}
/// Whether a quote is the name of a picture, which says nothing to a person.
pub(crate) fn pictured(quote: &str) -> bool {
    quote.len() == 64 && quote.bytes().all(|b| b.is_ascii_hexdigit())
}
fn part(text: &str, (from, to): Range) -> String {
    text.chars().skip(from).take(to - from).collect()
}

impl Place {
    /// Where it is now in its own block.
    fn at(&self, now: &str) -> Option<Range> {
        if self.whole {
            return Some((0, now.chars().count()));
        }
        follow(&self.text, now, self.from, self.to)
    }
}

impl Event {
    fn new(ids: &mut Ids, act: &str, who: &Signature, text: &str) -> Self {
        Self {
            id: ids.fresh(),
            act: act.to_owned(),
            who: who.name.clone(),
            time: who.time,
            offset: who.offset,
            text: text.to_owned(),
        }
    }
}

impl Thread {
    /// `open`, or how it was closed.
    pub fn state(&self) -> &str {
        let last = self.events.iter().rev().find_map(|e| match &*e.act {
            "resolve" => Some("resolved"),
            "accept" => Some("accepted"),
            "reject" => Some("rejected"),
            "reopen" | "differ" => Some("open"),
            _ => None,
        });
        last.unwrap_or("open")
    }

    fn differs(&self) -> bool {
        let last = |e: &&Event| !matches!(&*e.act, "say" | "place");
        self.events
            .iter()
            .rev()
            .find(last)
            .is_some_and(|e| e.act == "differ")
    }

    fn json(&self, id: &str, blocks: &HashMap<&str, &Block>) -> Value {
        let mut places = Vec::new();
        let mut near = None;
        let mut now = String::new();
        for place in &self.places {
            let Some(block) = blocks.get(place.block.as_str()) else {
                continue;
            };
            near.get_or_insert(&place.block);
            let text = said(block);
            if let Some(at) = place.at(text) {
                if !now.is_empty() {
                    now.push('\n');
                }
                now += &part(text, at);
                let mut found = json!({"block": place.block, "from": at.0, "to": at.1});
                if place.whole {
                    found["whole"] = json!(true);
                }
                places.push(found);
            }
        }
        let state = self.state();
        let mut out = json!({
            "id": id,
            "state": state,
            "places": places,
            "quote": self.quote,
            "events": self.events,
        });
        let gone = places.is_empty() && self.places.iter().any(|p| p.gone);
        if gone {
            let after = self.change.as_ref().and_then(|c| c["after"].as_str());
            out["gone"] = json!(true);
            out["near"] = json!(after.filter(|id| blocks.contains_key(id)));
        } else if state == "open" && places.is_empty() {
            out["lost"] = json!(true);
            out["near"] = json!(near);
        }
        if let Some(change) = &self.change {
            out["change"] = change.clone();
        }
        if self.differs() {
            out["differs"] = json!(true);
        }
        if !self.commit.is_empty() {
            out["commit"] = json!(self.commit);
        }
        if let Some(instead) = &self.instead {
            out["instead"] = json!(instead);
        }
        // What it was about has changed since.
        if now != self.quote && !gone {
            out["changed"] = json!(true);
        }
        out
    }
}

pub(crate) fn load(files: &Files) -> Result<Threads> {
    (files.range(FOLDER.to_owned()..))
        .take_while(|(path, _)| path.starts_with(FOLDER))
        .map(|(path, data)| {
            let thread = serde_json::from_slice(data).map_err(|_| Error::Unsupported)?;
            Ok((path[FOLDER.len()..].to_owned(), thread))
        })
        .collect()
}

fn write(thread: &Thread) -> Vec<u8> {
    let mut data = json!(thread).to_string();
    data.push('\n');
    data.into_bytes()
}

/// Replace the comments among these files.
pub(crate) fn put(files: &mut Files, threads: &Threads) {
    files.retain(|path, _| !path.starts_with(FOLDER));
    for (id, thread) in threads {
        files.insert(format!("{FOLDER}{id}"), write(thread));
    }
}

/// The comments of one version, taken along by another.
pub(crate) fn copy(from: &Files, to: &mut Files) {
    let own = from.iter().filter(|(path, _)| path.starts_with(FOLDER));
    to.extend(own.map(|(path, data)| (path.clone(), data.clone())));
}

/// Every discussion, in the order of the text. Those without a place come first.
pub(crate) fn list(files: &Files, doc: &Document) -> Result<Vec<Value>> {
    let threads = load(files)?;
    if threads.is_empty() {
        return Ok(Vec::new());
    }
    let blocks = doc.by_id();
    let order: HashMap<_, _> = (doc.order().into_iter().enumerate())
        .map(|(i, id)| (id, i + 1))
        .collect();
    let mut all: Vec<_> = (threads.iter())
        .map(|(id, thread)| thread.json(id, &blocks))
        .collect();
    all.sort_by_cached_key(|t| {
        let place = &t["places"][0];
        let block = place["block"].as_str().and_then(|b| order.get(b));
        let first = t["events"][0]["time"].as_i64();
        (block.copied(), place["from"].as_u64(), first)
    });
    Ok(all)
}

/// Where a place of `text` stands in another block, with the same words around it.
fn found(text: &[char], at: Range, whole: bool, other: &str) -> Vec<Range> {
    let there: Vec<char> = other.chars().collect();
    if whole {
        let same = !text.is_empty() && there == text;
        return same.then_some((0, there.len())).into_iter().collect();
    }
    const NEAR: usize = 20;
    let size = at.1 - at.0;
    let mut out = Vec::new();
    for i in 0..=there.len().saturating_sub(size) {
        if i + size > there.len() || there[i..i + size] != text[at.0..at.1] {
            continue;
        }
        let before = text[..at.0].iter().rev().zip(there[..i].iter().rev());
        let before = before.take_while(|(a, b)| a == b).count();
        let after = text[at.1..].iter().zip(&there[i + size..]);
        let after = after.take_while(|(a, b)| a == b).count();
        // As far as either text goes, or far enough to be the same passage.
        let left = before == at.0 || before == i || before >= NEAR;
        let rest = there.len() - i - size;
        let right = after == text.len() - at.1 || after == rest || after >= NEAR;
        if left && right && before + size + after >= text.len().clamp(1, 12) {
            out.push((i, i + size));
        }
    }
    out
}

/// Take the comments along with an edit: into a new paragraph that was split off, an earlier one
/// that it was joined to, or the place where it was pasted. Only one such place counts.
pub(crate) fn settle(files: &Files, before: &Document, after: &Document) -> Result<Edits> {
    let threads = load(files)?;
    let mut edits = Edits::new();
    if threads.is_empty() {
        return Ok(edits);
    }
    let (old, new) = (before.by_id(), after.by_id());
    let changed: Vec<_> = (new.iter())
        .filter(|(id, block)| old.get(*id).is_none_or(|b| said(b) != said(block)))
        .map(|(id, block)| (*id, *block, old.get(id).copied()))
        .collect();
    let gone = old.keys().any(|id| !new.contains_key(id));
    if changed.is_empty() && !gone {
        return Ok(edits);
    }
    for (id, mut thread) in threads {
        let first = thread.places.clone();
        for place in &mut thread.places {
            let was = old.get(place.block.as_str()).map(|b| said(b));
            let now = new.get(place.block.as_str()).map(|b| said(b));
            if was.is_some() && was == now {
                continue;
            }
            let from = was.and_then(|text| Some((text, place.at(text)?)));
            if let Some(now) = now {
                let direct = place.at(now);
                let step = from.and_then(|(text, at)| follow(text, now, at.0, at.1));
                // One edit at a time leaves less doubt than all of them together.
                if let Some(step) = step.filter(|s| !place.whole && Some(*s) != direct) {
                    (place.from, place.to) = step;
                    place.text = now.to_owned();
                    continue;
                }
                if direct.is_some() {
                    continue;
                }
            }
            let (text, at) = from.unwrap_or((&place.text, (place.from, place.to)));
            let text: Vec<char> = text.chars().collect();
            let mut places = Vec::new();
            for (other, block, earlier) in &changed {
                let known = match earlier {
                    Some(_) if from.is_none() => true,
                    Some(b) => !found(&text, at, place.whole, said(b)).is_empty(),
                    None => false,
                };
                if *other != place.block && !known {
                    let here = found(&text, at, place.whole, said(block));
                    places.extend(here.into_iter().map(|at| (*other, at, said(block))));
                }
            }
            if let [(block, at, text)] = places[..] {
                (place.from, place.to) = at;
                place.block = block.to_owned();
                place.text = text.to_owned();
                place.gone = false;
            }
        }
        if thread.places != first {
            edits.insert(format!("{FOLDER}{id}"), Some(write(&thread)));
        }
    }
    Ok(edits)
}

/// `before` is the text without the change that the request is about.
fn places(request: &Value, doc: &Document, before: Option<&Document>) -> Result<Vec<Place>> {
    let wrong = || Error::Unknown("place".into());
    let blocks = doc.by_id();
    let known = before.map(Document::by_id).unwrap_or_default();
    let asked = request["places"].as_array().ok_or_else(wrong)?;
    if asked.is_empty() || asked.len() > MANY {
        return Err(wrong());
    }
    (asked.iter())
        .map(|place| {
            let id = place["block"].as_str().ok_or_else(wrong)?;
            let Some(block) = blocks.get(id) else {
                // The change itself was checked, so this block or the page is a part of it.
                let text = match known.get(id) {
                    Some(block) => said(block),
                    None if before.is_some() && id == "page" => "",
                    None => return Err(wrong()),
                };
                return Ok(Place {
                    block: id.to_owned(),
                    from: 0,
                    to: text.chars().count(),
                    text: text.to_owned(),
                    whole: true,
                    gone: true,
                });
            };
            let text = said(block);
            let all = text.chars().count();
            let whole = place["whole"] == true;
            if matches!(block.style, Style::Object(_)) && !whole {
                return Err(wrong());
            }
            let number = |key: &str| place[key].as_u64().and_then(|n| usize::try_from(n).ok());
            let (from, to) = match whole {
                true => (0, all),
                false => number("from").zip(number("to")).ok_or_else(wrong)?,
            };
            if from > to || to > all {
                return Err(wrong());
            }
            Ok(Place {
                block: block.id.clone(),
                from,
                to,
                text: text.to_owned(),
                whole,
                gone: false,
            })
        })
        .collect()
}
fn quoted(places: &[Place]) -> String {
    let parts: Vec<_> = (places.iter())
        .map(|p| part(&p.text, (p.from, p.to)))
        .collect();
    parts.join("\n")
}

/// One thing said or decided. The answer is what to save.
pub(crate) fn discuss(
    files: &Files,
    doc: &Document,
    before: Option<&Document>,
    request: &Value,
    who: &Signature,
    commit: String,
) -> Result<Edits> {
    who.check()?;
    let act = request["act"].as_str().unwrap_or_default();
    let text = request["text"].as_str().unwrap_or_default().trim();
    let mut ids = Ids::new(request["seed"].as_str().unwrap_or_default())?;
    let instead = request["instead"].as_str();
    if text.len().max(instead.map_or(0, str::len)) > LONG {
        return Err(Error::TooLarge);
    }
    if text.contains('\0') || instead.is_some_and(|i| i.contains(['\0', '\n', '\r', '\u{fffc}'])) {
        return Err(Error::InvalidName("text".into()));
    }
    if act == "start" {
        let places = places(request, doc, before)?;
        let quote = quoted(&places);
        match instead {
            None if text.is_empty() => return Err(Error::InvalidName("text".into())),
            // A proposal is about words of one passage, and it changes them.
            Some(words) if places.len() > 1 || places[0].whole || words == quote => {
                return Err(Error::NothingToCommit);
            }
            _ => {}
        }
        let id = ids.fresh();
        let thread = Thread {
            places,
            quote,
            commit,
            change: request.get("change").cloned(),
            instead: instead.map(str::to_owned),
            events: vec![Event::new(&mut ids, "say", who, text)],
        };
        return Ok([(format!("{FOLDER}{id}"), Some(write(&thread)))].into());
    }
    let id = request["thread"].as_str().unwrap_or_default();
    let mut thread = (load(files)?.remove(id)).ok_or_else(|| Error::Unknown("thread".into()))?;
    let open = thread.state() == "open";
    match act {
        "remove" => return Ok([(format!("{FOLDER}{id}"), None)].into()),
        "say" if text.is_empty() => return Err(Error::InvalidName("text".into())),
        "say" => {}
        "resolve" if open => {}
        "reopen" if !open => {}
        "accept" | "reject" if open && thread.instead.is_some() => {}
        "place" => {}
        _ => return Err(Error::Unknown("act".into())),
    }
    if act == "place" || act == "accept" && request["places"].is_array() {
        thread.places = places(request, doc, None)?;
    }
    thread.events.push(Event::new(&mut ids, act, who, text));
    Ok([(format!("{FOLDER}{id}"), Some(write(&thread)))].into())
}

/// What one discussion was before an action and what it became, so that the action can be undone.
pub(crate) fn step(before: &Files, edits: &Edits) -> Option<Value> {
    let (path, after) = edits.iter().find(|(path, _)| path.starts_with(FOLDER))?;
    let text = |data: Option<&[u8]>| data.map(|d| String::from_utf8_lossy(d).into_owned());
    Some(json!({
        "thread": path[FOLDER.len()..],
        "before": text(before.get(path).map(|d| &d[..])),
        "after": text(after.as_deref()),
    }))
}

/// Undo or redo an action: the discussion becomes `to` again. Where someone else has spoken since,
/// nothing changes, because their words would be lost.
pub(crate) fn put_back(files: &Files, request: &Value) -> Result<Edits> {
    let id = request["thread"].as_str().unwrap_or_default();
    if id.len() != 16 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Error::Unknown("thread".into()));
    }
    let read = |key: &str| match request[key].as_str() {
        Some(text) => (serde_json::from_str::<Thread>(text))
            .map(Some)
            .map_err(|_| Error::Unsupported),
        None => Ok(None),
    };
    let said = |thread: Option<&Thread>| {
        thread.map(|t| t.events.iter().map(|e| e.id.clone()).collect::<Vec<_>>())
    };
    let (from, to) = (read("from")?, read("to")?);
    if said(load(files)?.get(id)) != said(from.as_ref()) {
        return Err(Error::Moved("thread".into()));
    }
    if to.as_ref().is_some_and(|t| t.events.is_empty()) {
        return Err(Error::Unsupported);
    }
    Ok([(format!("{FOLDER}{id}"), to.as_ref().map(write))].into())
}

/// Bring the discussions of several versions together. Nothing that was said is lost.
pub(crate) fn merge(base: &Threads, sides: &[Threads]) -> Threads {
    let ids: BTreeSet<_> = sides.iter().flat_map(|s| s.keys()).collect();
    let mut out = Threads::new();
    for id in ids {
        let start = base.get(id);
        let here: Vec<_> = sides.iter().filter_map(|s| s.get(id)).collect();
        let changed: Vec<_> = (here.iter().copied())
            .filter(|t| Some(*t) != start)
            .collect();
        // Taken away on one side, and nobody added to it on another.
        if start.is_some() && here.len() < sides.len() && changed.is_empty() {
            continue;
        }
        let mut thread = (changed.first().copied().or(start).unwrap_or(here[0])).clone();
        if let Some(start) = start
            && let Some(moved) = changed.iter().find(|t| t.places != start.places)
        {
            thread.places = moved.places.clone();
        }
        let mut events: BTreeMap<_, Event> = BTreeMap::new();
        let mut said = BTreeSet::new();
        for event in here.iter().flat_map(|t| &t.events) {
            // The same Word comment, received on two branches, is one.
            if said.insert(&event.id) {
                events.insert((event.time, event.id.clone()), event.clone());
            }
        }
        thread.events = events.into_values().collect();
        // Closed on one side, while another went on talking or decided otherwise.
        let known: BTreeSet<_> = start
            .iter()
            .flat_map(|t| &t.events)
            .map(|e| &e.id)
            .collect();
        let more = |t: &Thread| {
            t.events
                .iter()
                .any(|e| !known.contains(&e.id) && e.act != "place")
        };
        let states: BTreeSet<_> = (changed.iter())
            .filter(|t| more(t))
            .map(|t| t.state())
            .collect();
        if states.len() > 1 {
            let last = thread.events.last().cloned();
            if let Some(last) = last.filter(|e| e.act != "differ") {
                let mut ids =
                    Ids::new(&format!("{:0>32}", format!("{id}{}", last.id))).expect("long enough");
                thread.events.push(Event {
                    id: ids.fresh(),
                    act: "differ".into(),
                    who: String::new(),
                    text: String::new(),
                    ..last
                });
            }
        }
        out.insert(id.clone(), thread);
    }
    out
}

/// How a proposal reads in Word, in English and in French.
fn proposal(instead: &str, why: &str) -> [String; 2] {
    let words = instead.replace(crate::document::BREAK, "\n");
    let line = match why.is_empty() {
        true => String::new(),
        false => format!("\n{why}"),
    };
    match words.is_empty() {
        true => [
            format!("Proposal: delete these words.{line}"),
            format!("Proposition : supprimer ces mots.{line}"),
        ],
        false => [
            format!("Proposed wording: “{words}”{line}"),
            format!("Rédaction proposée : « {words} »{line}"),
        ],
    }
}

/// The discussions as comments of a Word copy, and how many of them have no place there. `all`
/// takes the closed ones too, and puts those without a place at the start.
pub(crate) fn remarks(
    files: &Files,
    doc: &Document,
    all: bool,
    french: bool,
) -> Result<(Vec<Remark>, usize)> {
    let blocks = doc.by_id();
    let mut lines: HashMap<&str, (usize, Option<usize>)> = HashMap::new();
    for (line, block) in leaves(&doc.blocks).enumerate() {
        lines.insert(&block.id, (line, None));
        // A comment about a footnote stands at its number.
        let signs = block.text.chars().enumerate().filter(|(_, c)| *c == NOTE);
        for (note, (at, _)) in block.notes.iter().zip(signs) {
            lines.insert(&note.id, (line, Some(at)));
        }
    }
    let mut threads = Vec::new();
    let mut lost = 0;
    for (id, thread) in load(files)? {
        if !all && thread.state() != "open" {
            continue;
        }
        let mut places: Vec<Spot> = (thread.places.iter())
            .filter_map(|place| {
                let block = blocks.get(place.block.as_str())?;
                let (line, note) = *lines.get(place.block.as_str())?;
                let (from, to) = place.at(said(block))?;
                Some(match (note, &block.style) {
                    (Some(at), _) => Spot {
                        line,
                        from: at,
                        to: at + 1,
                    },
                    (None, Style::Image(_)) => Spot {
                        line,
                        from: 0,
                        to: 0,
                    },
                    _ => Spot { line, from, to },
                })
            })
            .collect();
        places.sort_by_key(|spot| (spot.line, spot.from));
        if places.is_empty() {
            if !all {
                lost += 1;
                continue;
            }
            places.push(Spot {
                line: 0,
                from: 0,
                to: 0,
            });
        }
        threads.push(((places[0].line, places[0].from, id), places, thread));
    }
    threads.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out: Vec<Remark> = Vec::new();
    for (_, places, thread) in threads {
        let first = out.len();
        let done = thread.state() != "open";
        for event in thread.events.iter().filter(|e| e.act == "say") {
            let parent = (out.len() > first).then_some(first);
            let text = match &thread.instead {
                Some(instead) if parent.is_none() => {
                    let [en, fr] = proposal(instead, &event.text);
                    if french { fr } else { en }
                }
                _ => event.text.clone(),
            };
            out.push(Remark {
                who: event.who.chars().take(200).collect(),
                date: event.date(),
                text: text.trim().to_owned(),
                parent,
                done: done && parent.is_none(),
                places: match parent {
                    Some(_) => Vec::new(),
                    None => places.clone(),
                },
                quote: thread.quote.clone(),
            });
        }
    }
    Ok((out, lost))
}

impl Event {
    /// The local date, as Word has it.
    fn date(&self) -> String {
        let who = Signature {
            name: String::new(),
            time: self.time,
            offset: self.offset,
        };
        who.local()
    }
    /// Whether this is the same message as one of a file.
    fn is(&self, remark: &Remark, instead: Option<&String>) -> bool {
        let same = |text: &str| text.trim() == remark.text;
        self.act == "say"
            && self.who.chars().take(200).eq(remark.who.chars())
            && self.date().get(..16) == remark.date.get(..16)
            && (same(&self.text)
                || instead.is_some_and(|i| proposal(i, &self.text).iter().any(|t| same(t))))
    }
}

/// The time of a local date such as `2026-12-26T12:10:00`.
fn time(date: &str, offset: i16) -> Option<i64> {
    let number = |range: std::ops::Range<usize>| date.get(range)?.parse::<i64>().ok();
    let (year, month, day) = (number(0..4)?, number(5..7)?, number(8..10)?);
    let (hours, minutes) = (number(11..13)?, number(14..16)?);
    let seconds = number(17..19).unwrap_or(0);
    let fits = (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && (0..24).contains(&hours)
        && (0..60).contains(&minutes)
        && (0..61).contains(&seconds);
    if !fits || year < 1970 {
        return None;
    }
    // Years start in March here, so that a leap day ends one.
    let (year, month) = match month > 2 {
        true => (year, month - 3),
        false => (year - 1, month + 9),
    };
    let days = 365 * year + year / 4 - year / 100 + year / 400 + (153 * month + 2) / 5 + day - 1;
    let days = days - 719_468;
    let time = days * 86_400 + hours * 3600 + minutes * 60 + seconds - i64::from(offset) * 60;
    (time >= 0).then_some(time)
}

/// Bring the comments of a received file. `lines` has the ID of each of its lines. One that is
/// known already, here or in the version that was sent, is not added again. Gives how many new
/// messages came.
pub(crate) fn arrive(
    files: &mut Files,
    sent: &Files,
    word: &Word,
    lines: &[String],
    commit: &str,
    now: &Signature,
) -> Result<usize> {
    if word.remarks.is_empty() {
        return Ok(0);
    }
    let mut threads = load(files)?;
    let earlier = load(sent)?;
    let texts: Vec<_> = leaves(&word.blocks).map(said).collect();
    // The same comment has the same name everywhere, so that branches can be merged.
    let name = |parts: &[&str]| -> String {
        let hash = Sha256::digest(json!(parts).to_string());
        hash[..8].iter().map(|b| format!("{b:02x}")).collect()
    };
    let mut count = 0;
    let mut own: Vec<String> = Vec::new();
    for (i, remark) in word.remarks.iter().enumerate() {
        let mut root = i;
        while let Some(parent) = word.remarks[root].parent {
            root = parent;
        }
        let event = |act: &str, text: &str, id: String| Event {
            id,
            act: act.to_owned(),
            who: remark.who.clone(),
            time: time(&remark.date, now.offset).unwrap_or(now.time),
            offset: now.offset,
            text: text.to_owned(),
        };
        let own_name = name(&[&remark.who, &remark.date, &remark.text, &remark.quote]);
        let known = |t: &Thread| {
            let first = t.events.iter().find(|e| e.act == "say");
            first.is_some_and(|e| e.is(remark, t.instead.as_ref()))
        };
        if root == i {
            let find = |all: &Threads| {
                // Two people can say the same in the same minute, but not one about two places.
                let same: Vec<_> = all.iter().filter(|(_, t)| known(t)).collect();
                let exact = same.iter().find(|(_, t)| t.quote == remark.quote);
                exact.or(same.first()).map(|(id, _)| (*id).clone())
            };
            let id = find(&threads).or_else(|| {
                let id = find(&earlier)?;
                threads.insert(id.clone(), earlier[&id].clone());
                Some(id)
            });
            let id = id.unwrap_or_else(|| {
                count += 1;
                let places = (remark.places.iter())
                    .map(|spot| {
                        let text = texts[spot.line];
                        let picture = word_picture(&word.blocks, spot.line);
                        Place {
                            block: lines[spot.line].clone(),
                            from: spot.from,
                            to: if picture {
                                text.chars().count()
                            } else {
                                spot.to
                            },
                            text: text.to_owned(),
                            whole: picture,
                            gone: false,
                        }
                    })
                    .collect();
                let thread = Thread {
                    places,
                    quote: remark.quote.clone(),
                    commit: commit.to_owned(),
                    change: None,
                    instead: None,
                    events: vec![event("say", &remark.text, own_name.clone())],
                };
                threads.insert(own_name.clone(), thread);
                own_name.clone()
            });
            own.push(id);
        } else {
            let id = own[root].clone();
            own.push(id.clone());
            let thread = threads.get_mut(&id).expect("its question came first");
            if !thread.events.iter().any(|e| e.is(remark, None)) {
                count += 1;
                thread.events.push(event("say", &remark.text, own_name));
            }
        }
    }
    for (remark, id) in word.remarks.iter().zip(&own) {
        let thread = threads.get_mut(id).expect("every one has its own");
        // Word does not say who settled it, or when.
        if remark.done && remark.parent.is_none() && thread.state() == "open" {
            count += 1;
            let last = thread.events.last().cloned().expect("one message at least");
            thread.events.push(Event {
                id: name(&[&last.id, "resolve"]),
                act: "resolve".into(),
                who: String::new(),
                text: String::new(),
                ..last
            });
        }
    }
    put(files, &threads);
    Ok(count)
}

fn word_picture(blocks: &[Block], line: usize) -> bool {
    matches!(leaves(blocks).nth(line), Some(b) if matches!(b.style, Style::Image(_)))
}

/// Resolve every anchor against the same immutable text. A diff of the final wording
/// could move a change between repeated words or give it the wrong author.
pub(crate) fn proposed(
    files: &Files,
    doc: &Document,
    ids: &[&str],
) -> Result<(Vec<Block>, crate::formats::export::Revisions)> {
    use crate::formats::export::{Revisions, Stamp};
    let invalid = || Error::Unknown("anchor".into());
    let mut threads = load(files)?;
    let mut pending = BTreeMap::<String, Vec<_>>::new();
    for id in ids {
        let thread = threads.remove(*id).ok_or_else(invalid)?;
        let [place] = thread.places.as_slice() else {
            return Err(invalid());
        };
        if thread.state() != "open" || thread.differs() || place.whole {
            return Err(invalid());
        }
        let author = thread.events.first().ok_or_else(invalid)?;
        let stamp = Stamp {
            who: author.who.clone(),
            date: author.date(),
        };
        let instead = thread.instead.ok_or_else(invalid)?;
        pending.entry(place.block.clone()).or_default().push((
            place.clone(),
            thread.quote,
            instead,
            stamp,
        ));
    }
    if pending.is_empty() {
        return Err(Error::NothingToCommit);
    }
    let mut blocks = doc.blocks.clone();
    let mut revisions = Revisions::new();
    for parent in &mut blocks {
        let targets = if parent.style == Style::Table {
            parent.rows.iter_mut().flatten().collect::<Vec<_>>()
        } else {
            vec![parent]
        };
        for block in targets {
            let Some(changes) = pending.remove(&block.id) else {
                continue;
            };
            if !block.notes.is_empty() {
                return Err(invalid());
            }
            let mut ranges = vec![];
            for (place, quote, instead, stamp) in changes {
                let range = place.at(&block.text).ok_or_else(invalid)?;
                if part(&block.text, range) != quote {
                    return Err(invalid());
                }
                ranges.push((range, quote, instead, std::sync::Arc::new(stamp)));
            }
            ranges.sort_by_key(|r| r.0);
            let mut at = 0;
            let mut runs = vec![];
            let mut words = String::new();
            for ((from, to), quote, instead, stamp) in ranges {
                if from < at {
                    return Err(Error::Unknown("overlap".into()));
                }
                let same = part(&block.text, (at, from));
                words += &same;
                words += &instead;
                runs.push(("same", same, None));
                runs.push(("del", quote, Some(stamp.clone())));
                if !instead.is_empty() {
                    runs.push(("ins", instead, Some(stamp)))
                }
                at = to;
            }
            let tail = block.text.chars().skip(at).collect::<String>();
            words += &tail;
            runs.push(("same", tail, None));
            revisions.insert(block.id.clone(), runs);
            *block = block.carry(&words);
        }
    }
    if !pending.is_empty() {
        return Err(invalid());
    }
    Ok((blocks, revisions))
}
