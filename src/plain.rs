//! Plain text as blocks: one line, one block. A first model until the structured editor exists.
use crate::{
    matching::{Match, pair},
    store::{Edits, Error, Files, Result},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use similar::{Algorithm, DiffOp, capture_diff_slices};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub struct Text {
    pub title: String,
    section: String,
    /// Each block's ID and its text, in order.
    pub blocks: Vec<(String, String)>,
}

/// New IDs from the host's random bytes. They never depend on the content.
pub struct Ids {
    seed: String,
    count: u32,
}

impl Ids {
    pub fn new(seed: &str) -> Result<Self> {
        if seed.len() < 32 {
            return Err(Error::InvalidName("seed".into()));
        }
        Ok(Self {
            seed: seed.to_owned(),
            count: 0,
        })
    }

    pub fn next(&mut self) -> String {
        self.count += 1;
        let hash = Sha256::digest(format!("{} {}", self.seed, self.count));
        hash[..8].iter().map(|b| format!("{b:02x}")).collect()
    }
}

/// A project this version cannot show as plain text must not be edited as if it were.
fn unsupported<T>() -> Result<T> {
    Err(Error::Unsupported)
}

fn path(id: &str) -> String {
    format!("blocks/{}/{id}", &id[..2])
}

const KIND: &str = "{\"kind\":\"paragraph\"}";

impl Text {
    pub fn new(title: &str, text: &str, ids: &mut Ids) -> Self {
        Self {
            title: title.to_owned(),
            section: ids.next(),
            blocks: (text.split('\n'))
                .map(|line| (ids.next(), line.to_owned()))
                .collect(),
        }
    }

    /// The same document with other content.
    pub fn with(&self, blocks: Vec<(String, String)>) -> Self {
        Self {
            title: self.title.clone(),
            section: self.section.clone(),
            blocks,
        }
    }

    pub fn text(&self) -> String {
        let lines: Vec<_> = self.blocks.iter().map(|b| b.1.as_str()).collect();
        lines.join("\n")
    }

    pub fn files(&self) -> Files {
        let ids: Vec<_> = self.blocks.iter().map(|b| &b.0).collect();
        let settings = json!({"format": 1, "title": self.title});
        let section = json!({"blocks": ids, "heading": "", "level": 0});
        let mut files = Files::from([
            ("docgit.json".into(), format!("{settings}\n").into_bytes()),
            ("outline".into(), format!("{}\n", self.section).into_bytes()),
            (
                format!("sections/{}", self.section),
                format!("{section}\n").into_bytes(),
            ),
        ]);
        for (id, line) in &self.blocks {
            files.insert(path(id), format!("{KIND}\n{line}\n").into_bytes());
        }
        files
    }

    pub fn read(files: &Files) -> Result<Self> {
        let get = |path: &str| {
            let bytes = files.get(path).ok_or(Error::Unsupported)?;
            std::str::from_utf8(bytes).or_else(|_| unsupported())
        };
        let parse = |text: &str| serde_json::from_str::<Value>(text).or_else(|_| unsupported());
        let settings = parse(get("docgit.json")?)?;
        let title = settings["title"].as_str().ok_or(Error::Unsupported)?;
        let section = get("outline")?.strip_suffix('\n').unwrap_or_default();
        if settings["format"] != 1 || section.is_empty() || section.contains('\n') {
            return unsupported();
        }
        let content = parse(get(&format!("sections/{section}"))?)?;
        let mut blocks = Vec::new();
        let mut seen = BTreeSet::new();
        for id in content["blocks"].as_array().ok_or(Error::Unsupported)? {
            let id = id.as_str().unwrap_or_default();
            if id.len() < 2 || !id.is_ascii() || !seen.insert(id) {
                return unsupported();
            }
            let line = (get(&path(id))?.strip_prefix(KIND))
                .and_then(|t| t.strip_prefix('\n')?.strip_suffix('\n'))
                .filter(|line| !line.contains('\n'));
            blocks.push((id.to_owned(), line.ok_or(Error::Unsupported)?.to_owned()));
        }
        let text = Self {
            title: title.to_owned(),
            section: section.to_owned(),
            blocks,
        };
        // Anything else in the tree, or written another way, would be lost by editing here.
        match text.files() == *files {
            true => Ok(text),
            false => unsupported(),
        }
    }

    /// Change the text. Lines that stay, or are clearly the same line edited, keep their ID.
    /// A line that comes back as it was committed gets its committed ID again.
    pub fn update(&mut self, text: &str, committed: &Text, ids: &mut Ids) {
        if text == committed.text() {
            self.blocks = committed.blocks.clone();
            return;
        }
        let old: Vec<_> = self.blocks.iter().map(|b| b.1.as_str()).collect();
        let new: Vec<_> = text.split('\n').collect();
        let mut from = vec![None; new.len()];
        for op in capture_diff_slices(Algorithm::Myers, &old, &new) {
            let (_, a, b) = op.as_tag_tuple();
            if a.is_empty() || b.is_empty() {
                continue;
            }
            // Equal lines, or too many edited lines at once to compare each pair.
            if matches!(op, DiffOp::Equal { .. })
                || (a.len() == b.len() && (a.len() == 1 || a.len() > 200))
            {
                b.zip(a).for_each(|(i, j)| from[i] = Some(j));
            } else if a.len() * b.len() <= 40_000 {
                for (i, found) in pair(&old[a.clone()], &new[b.clone()]).iter().enumerate() {
                    if let Match::Pair(j) = found {
                        from[b.start + i] = Some(a.start + j);
                    }
                }
                // The first part of a split line, or a line joined with the next, keeps the ID.
                for i in b {
                    let same = |j: &usize| {
                        let (was, now) = (old[*j], new[i]);
                        !was.is_empty()
                            && !now.is_empty()
                            && (was.starts_with(now) || now.starts_with(was))
                            && !from.contains(&Some(*j))
                    };
                    if from[i].is_none() {
                        from[i] = a.clone().find(same);
                    }
                }
            }
        }
        let used: BTreeSet<_> = from.iter().flatten().map(|j| &self.blocks[*j].0).collect();
        let mut back: BTreeMap<&str, VecDeque<&String>> = BTreeMap::new();
        for (id, line) in committed.blocks.iter().filter(|b| !used.contains(&b.0)) {
            back.entry(line).or_default().push_back(id);
        }
        let next = (from.iter().zip(&new))
            .map(|(from, line)| {
                let id = match from {
                    Some(j) => self.blocks[*j].0.clone(),
                    None => (back.get_mut(line).and_then(VecDeque::pop_front).cloned())
                        .unwrap_or_else(|| ids.next()),
                };
                (id, line.to_string())
            })
            .collect();
        self.blocks = next;
    }

    /// The edits that turn `before` into this text.
    pub fn edits(&self, before: &Files) -> Edits {
        let after = self.files();
        let gone = before.keys().filter(|path| !after.contains_key(*path));
        let mut edits: Edits = gone.map(|path| (path.clone(), None)).collect();
        for (path, data) in after {
            if before.get(&path) != Some(&data) {
                edits.insert(path, Some(data));
            }
        }
        edits
    }
}
