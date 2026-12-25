//! What the screens can ask of a project. Requests and answers are JSON, the same everywhere.
use crate::{
    compare, map,
    plain::{Ids, Text},
    store::{Backend, Candidate, Error, Id, Operation, Result, Signature, Store},
};
use serde_json::{Value, json};
use similar::{Algorithm, DiffOp, capture_diff_slices};
use std::collections::{BTreeMap, BTreeSet};

/// 2 MB of text is far above the largest document in the PRD.
const LIMIT: usize = 2 << 20;

pub struct Project<B> {
    store: Store<B>,
    /// The preview on screen. Only this can be committed.
    candidate: Option<Candidate>,
}

/// A short name for each error, translated by the interface.
pub fn code(error: &Error) -> &'static str {
    match error {
        Error::Damaged(_) | Error::Missing(_) | Error::NotACommit(_) => "damaged",
        Error::Unknown(_) => "unknown",
        Error::Exists(_) => "exists",
        Error::InvalidName(_) => "name",
        Error::Moved(_) => "moved",
        Error::NothingToCommit => "nothing",
        Error::Uncommitted(_) => "uncommitted",
        Error::LastBranch => "last",
        Error::CannotUndo(_) => "undo",
        Error::ReadOnly => "readonly",
        Error::NotAProject => "project",
        Error::Unsupported => "unsupported",
        Error::TooLarge => "limit",
        Error::Storage(_) => "storage",
    }
}

fn text<'a>(request: &'a Value, key: &str) -> Result<&'a str> {
    (request[key].as_str()).ok_or_else(|| Error::InvalidName(key.to_owned()))
}

fn commit(id: &Value) -> Result<Id> {
    (id.as_str().and_then(Id::parse)).ok_or_else(|| Error::Unknown("commit".into()))
}

/// The branch or tag that an action was about. For a new name, the old one.
fn short(operation: &Operation) -> &str {
    let moves = &operation.moves;
    let about = (moves.iter().find(|m| m.after.is_none())).or(moves.first());
    let name = about.map_or("", |m| m.name.as_str());
    name.splitn(3, '/').last().unwrap_or_default()
}

fn body(request: &Value) -> Result<&str> {
    let text = text(request, "text")?;
    match text.len() <= LIMIT {
        true if text.contains(['\r', '\0']) => Err(Error::InvalidName("text".into())),
        true => Ok(text),
        false => Err(Error::TooLarge),
    }
}

fn who(request: &Value) -> Result<Signature> {
    let offset = request["offset"].as_i64().unwrap_or_default();
    Ok(Signature {
        name: text(request, "who")?.to_owned(),
        time: (request["time"].as_i64()).ok_or_else(|| Error::InvalidName("time".into()))?,
        offset: offset
            .try_into()
            .map_err(|_| Error::InvalidName("offset".into()))?,
    })
}

impl<B: Backend> Project<B> {
    pub fn create(backend: B, request: &Value) -> Result<Self> {
        let title = text(request, "title")?.trim();
        if title.is_empty() || title.len() > 400 || title.contains(char::is_control) {
            return Err(Error::InvalidName(title.to_owned()));
        }
        let mut ids = Ids::new(text(request, "seed")?)?;
        let first = Text::new(title, body(request)?, &mut ids);
        let message = text(request, "message")?;
        let store = Store::create(backend, &first.files(), &who(request)?, message)?;
        Ok(Self {
            store,
            candidate: None,
        })
    }

    pub fn open(backend: B) -> Result<Self> {
        Ok(Self {
            store: Store::open(backend)?,
            candidate: None,
        })
    }

    pub fn store(&self) -> &Store<B> {
        &self.store
    }

    pub fn into_store(self) -> Store<B> {
        self.store
    }

    /// Answer one request. A refused request changes nothing.
    pub fn run(&mut self, request: &Value) -> Value {
        self.answer(request)
            .unwrap_or_else(|error| json!({"error": code(&error)}))
    }

    fn answer(&mut self, request: &Value) -> Result<Value> {
        // A preview is valid for one step only.
        let candidate = self.candidate.take();
        let mut branch = request["branch"].as_str().unwrap_or("main").to_owned();
        match text(request, "do")? {
            "state" => {}
            "save" => {
                let mut ids = Ids::new(text(request, "seed")?)?;
                let before = self.store.current(&branch)?;
                let mut now = Text::read(&before)?;
                let committed = Text::read(&self.store.files(self.head(&branch)?)?)?;
                now.update(body(request)?, &committed, &mut ids);
                self.store.save(&branch, &now.edits(&before))?;
                let uncommitted = !self.store.working(&branch)?.is_empty();
                return Ok(json!({"uncommitted": uncommitted}));
            }
            "prepare" => {
                let next = self.store.candidate(&branch, &[])?;
                let changes = self.changes(&branch, &next)?;
                self.candidate = Some(next);
                return Ok(json!({"changes": changes}));
            }
            "commit" => {
                let next = candidate.ok_or_else(|| Error::Moved(branch.clone()))?;
                let who = who(request)?;
                let message = text(request, "message")?.trim();
                if message.is_empty() {
                    return Err(Error::InvalidName("message".into()));
                }
                (self.store).commit(&next, &who, &who, &format!("{message}\n"))?;
            }
            "branch" => {
                let name = text(request, "name")?;
                let head = match request["at"].is_null() {
                    true => self.head(&branch)?,
                    false => commit(&request["at"])?,
                };
                self.store.branch(name, head, &who(request)?)?;
                branch = name.to_owned();
            }
            "delete" => drop(self.store.delete_branch(&branch, &who(request)?)?),
            "rename" => {
                let name = text(request, "name")?;
                self.store.rename_branch(&branch, name, &who(request)?)?;
                branch = name.to_owned();
            }
            "tag" => {
                let at = commit(&request["commit"])?;
                self.store.tag(text(request, "name")?, at, &who(request)?)?;
            }
            "untag" => drop(
                self.store
                    .delete_tag(text(request, "name")?, &who(request)?)?,
            ),
            "restore" => {
                let from = commit(&request["commit"])?;
                self.store.restore(&branch, from, &who(request)?)?;
            }
            "undo" => {
                let last = self.last()?.ok_or(Error::CannotUndo(0))?;
                self.store.undo(last.id, &who(request)?)?;
                // The branch on screen gets its old name back.
                let head = format!("refs/heads/{branch}");
                if last.kind == "rename" && last.moves.iter().any(|m| m.name == head) {
                    branch = short(&last).to_owned();
                }
            }
            "read" => {
                let old = Text::read(&self.store.files(commit(&request["commit"])?)?)?;
                return Ok(json!({"text": old.text()}));
            }
            "map" => return self.map(),
            "compare" => {
                let from = self.side(&request["from"])?;
                let to = self.side(&request["to"])?.ok_or(Error::Unsupported)?;
                return Ok(json!({"changes": differences(from.as_ref(), &to)}));
            }
            "verify" => return Ok(json!({"damaged": self.store.verify()?.len()})),
            other => return Err(Error::Unknown(other.to_owned())),
        }
        self.state(&branch)
    }

    fn head(&self, branch: &str) -> Result<Id> {
        (self.store.branches()?.get(branch).copied())
            .ok_or_else(|| Error::Unknown(branch.to_owned()))
    }

    /// The last action that has not been undone yet.
    fn last(&self) -> Result<Option<Operation>> {
        let mut done = Vec::new();
        for operation in self.store.operations()? {
            // A rename has two moves, and undoing it stores them in the other order.
            let reversed: BTreeSet<_> = (operation.moves.iter())
                .map(|m| (&m.name, m.after, m.before))
                .collect();
            let undoes = matches!(operation.kind.as_str(), "undo" | "uncommit")
                && done.last().is_some_and(|last: &Operation| {
                    let moves = last.moves.iter().map(|m| (&m.name, m.before, m.after));
                    moves.collect::<BTreeSet<_>>() == reversed
                });
            if undoes {
                done.pop();
            } else {
                done.push(operation);
            }
        }
        Ok(done.pop().filter(|o| o.kind != "start"))
    }

    fn state(&self, wanted: &str) -> Result<Value> {
        let branches = self.store.branches()?;
        let first = branches.keys().next().ok_or(Error::NotAProject)?.clone();
        let branch = [wanted, "main"]
            .into_iter()
            .find(|b| branches.contains_key(*b));
        let branch = branch.unwrap_or(&first);
        let now = Text::read(&self.store.current(branch)?)?;
        let history: Vec<_> = (self.store.history(&[branches[branch]])?.iter())
            .map(|(id, commit)| {
                json!({
                    "id": id.to_string(),
                    "message": commit.message.trim_end(),
                    "who": commit.committer.name,
                    "time": commit.committer.time,
                })
            })
            .collect();
        let undo = self.last()?.map(|last| {
            let tag = last.moves.iter().any(|m| m.name.starts_with("refs/tags/"));
            let kind = match last.kind.as_str() {
                "delete" if tag => "untag",
                kind => kind,
            };
            json!({"kind": kind, "name": short(&last)})
        });
        Ok(json!({
            "title": now.title,
            "branch": branch,
            "branches": branches.keys().collect::<Vec<_>>(),
            "text": now.text(),
            "uncommitted": !self.store.working(branch)?.is_empty(),
            "history": history,
            "undo": undo,
            "readonly": !self.store.backend().writable(),
        }))
    }

    /// One side of a comparison: a commit, the working copy of a branch, or nothing at all.
    fn side(&self, side: &Value) -> Result<Option<Text>> {
        let files = match (&side["branch"], side) {
            (_, Value::Null) => return Ok(None),
            (Value::String(branch), _) => {
                self.head(branch)?;
                self.store.current(branch)?
            }
            _ => self.store.files(commit(&side["commit"])?)?,
        };
        Text::read(&files).map(Some)
    }

    fn map(&self) -> Result<Value> {
        let map = map::map(&self.store)?;
        let mut tags: BTreeMap<Id, Vec<String>> = BTreeMap::new();
        for (name, id) in self.store.tags()? {
            tags.entry(id).or_default().push(name);
        }
        let heads = self.store.branches()?;
        let mut lines = Vec::new();
        for line in &map.lines {
            let mut head = None;
            let mut uncommitted = false;
            if line.live {
                head = map.stations.iter().position(|s| s.id == heads[&line.name]);
                uncommitted = !self.store.working(&line.name)?.is_empty();
            }
            lines.push(json!({
                "name": line.name,
                "live": line.live,
                "head": head,
                "uncommitted": uncommitted,
            }));
        }
        let stations: Vec<_> = (map.stations.iter())
            .map(|s| {
                json!({
                    "id": s.id.to_string(),
                    "line": s.line,
                    "message": s.commit.message.trim_end(),
                    "author": s.commit.author.name,
                    "who": s.commit.committer.name,
                    "time": s.commit.committer.time,
                    "tags": tags.get(&s.id).cloned().unwrap_or_default(),
                    "parents": s.commit.parents.iter().map(Id::to_string).collect::<Vec<_>>(),
                })
            })
            .collect();
        let links: Vec<_> = (map.links.iter())
            .map(|l| json!({"from": l.from, "to": l.to, "start": l.start, "track": l.track}))
            .collect();
        Ok(json!({"lines": lines, "stations": stations, "links": links}))
    }

    /// What the commit would change. Read from the candidate itself.
    fn changes(&self, branch: &str, next: &Candidate) -> Result<Vec<Value>> {
        let old = Text::read(&self.store.files(self.head(branch)?)?)?;
        let new = Text::read(&self.store.preview(next)?)?;
        let changes = differences(Some(&old), &new);
        match changes.is_empty() {
            true => Err(Error::NothingToCommit),
            false => Ok(changes),
        }
    }
}

/// Each changed line, as words kept, removed and added.
fn differences(old: Option<&Text>, new: &Text) -> Vec<Value> {
    let old = old.map_or(&[][..], |old| &old.blocks);
    let (from, to): (Vec<_>, Vec<_>) = (
        old.iter().map(|b| &b.0).collect(),
        new.blocks.iter().map(|b| &b.0).collect(),
    );
    let mut placed: BTreeSet<&String> = BTreeSet::new();
    for op in capture_diff_slices(Algorithm::Myers, &from, &to) {
        if matches!(op, DiffOp::Equal { .. }) {
            placed.extend(to[op.new_range()].iter().copied());
        }
    }
    let mut before: BTreeMap<_, _> = old.iter().map(|b| (&b.0, &b.1)).collect();
    let mut changes = Vec::new();
    for (id, line) in &new.blocks {
        let was = before.remove(id);
        let moved = was.is_some() && !placed.contains(id);
        let runs = match was {
            Some(was) if was == line => match moved {
                true => json!([["same", line]]),
                false => continue,
            },
            Some(was) => json!(compare(was, line)),
            None => json!([["ins", line]]),
        };
        changes.push(json!({"moved": moved, "runs": runs}));
    }
    for (id, line) in old {
        if before.contains_key(id) {
            changes.push(json!({"moved": false, "runs": [["del", line]]}));
        }
    }
    changes
}
