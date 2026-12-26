//! Discussions about places in the text, versioned with it. Each is a file of its own, which
//! holds the words around its place as they were. Where it belongs now is worked out from them.
//! What cannot be known for certain is left for a person to place.
use crate::{
    document::{Block, Document, Ids, Style},
    store::{Edits, Error, Files, Result, Signature},
    words::follow,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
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
        if state == "open" && places.is_empty() {
            out["lost"] = json!(true);
            out["near"] = json!(near);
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
        if now != self.quote {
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
            }
        }
        if thread.places != first {
            edits.insert(format!("{FOLDER}{id}"), Some(write(&thread)));
        }
    }
    Ok(edits)
}

fn places(request: &Value, doc: &Document) -> Result<Vec<Place>> {
    let wrong = || Error::Unknown("place".into());
    let blocks = doc.by_id();
    let asked = request["places"].as_array().ok_or_else(wrong)?;
    if asked.is_empty() || asked.len() > MANY {
        return Err(wrong());
    }
    (asked.iter())
        .map(|place| {
            let block = place["block"].as_str().and_then(|id| blocks.get(id));
            let block = block.ok_or_else(wrong)?;
            let text = said(block);
            let all = text.chars().count();
            let whole = place["whole"] == true;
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
        let places = places(request, doc)?;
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
        thread.places = places(request, doc)?;
    }
    thread.events.push(Event::new(&mut ids, act, who, text));
    Ok([(format!("{FOLDER}{id}"), Some(write(&thread)))].into())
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
        for event in here.iter().flat_map(|t| &t.events) {
            events.insert((event.time, event.id.clone()), event.clone());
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
