//! The history of a project: objects, references, an operation log and working copies.
//! This module knows paths and bytes. It does not know what a paragraph is.
mod git;
mod join;
mod maintenance;
mod memory;
mod object;
mod sql;
#[cfg(not(target_arch = "wasm32"))]
mod sqlite;

pub(crate) use join::{Copy, Plan};
pub use memory::Memory;
pub use object::{Commit, Id, Kind, Packed, Signature, identify};
pub use sql::{APPLICATION, Database, Sql, VERSION, Value};
#[cfg(not(target_arch = "wasm32"))]
pub use sqlite::Sqlite;

use crate::formats;
use object::{Entry, pack, read_tree, unpack, write_tree};
use std::collections::{BTreeMap, BTreeSet, HashMap, hash_map};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The content of this object does not match its hash.
    Damaged(Id),
    Missing(Id),
    /// The object exists but is of another kind.
    NotACommit(Id),
    Unknown(String),
    Exists(String),
    InvalidName(String),
    /// A branch moved since it was read. Nothing was written.
    Moved(String),
    NothingToCommit,
    /// The action would hide text that is not committed yet.
    Uncommitted(String),
    LastBranch,
    CannotUndo(i64),
    ReadOnly,
    NotAProject,
    /// A valid project with content this version cannot edit yet.
    Unsupported,
    TooLarge,
    /// A received file that cannot be read as a document.
    Document(formats::Error),
    /// Another program has the project open.
    Busy,
    Storage(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// The new content of a file, or `None` when the file is deleted.
pub type Edit = Option<Vec<u8>>;
/// Edits by path.
pub type Edits = BTreeMap<String, Edit>;
pub type Files = BTreeMap<String, Vec<u8>>;
/// Folders already read, by their ID. Paths start at the folder.
pub type Folders = HashMap<Id, Files>;

/// One reference moving from one commit to another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    pub name: String,
    pub before: Option<Id>,
    pub after: Option<Id>,
}

/// One action of the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Operation {
    pub id: i64,
    pub time: String,
    pub kind: String,
    pub who: String,
    pub moves: Vec<Move>,
}

/// What a platform provides. All writes happen between `begin` and `commit`.
pub trait Backend {
    fn maintenance(
        &mut self,
        _request: &serde_json::Value,
        _who: &Signature,
    ) -> Result<serde_json::Value> {
        Err(Error::Unsupported)
    }
    /// Rebuild the database after a committed rewrite, outside the write transaction.
    fn compact(&self) -> Result<()> {
        Err(Error::Unsupported)
    }
    fn writable(&self) -> bool;
    /// A later version of DocGit made this project, so part of it could go unnoticed.
    fn newer(&self) -> bool {
        false
    }
    /// Includes masking confined to an uncommitted draft.
    fn removal_tokens(&self) -> Result<BTreeSet<Id>> {
        Ok(BTreeSet::new())
    }
    /// Commits that were rewritten to remove a text, each with the commit in its place.
    fn removed(&self) -> Result<BTreeMap<Id, Id>> {
        Ok(BTreeMap::new())
    }
    fn begin(&mut self) -> Result<()>;
    fn commit(&mut self) -> Result<()>;
    /// Return to the state before `begin`. Does nothing when no transaction is open.
    fn rollback(&mut self);
    fn object(&self, id: Id) -> Result<Option<Packed>>;
    fn object_ids(&self) -> Result<Vec<Id>>;
    fn add_object(&mut self, id: Id, object: &Packed) -> Result<()>;
    fn references(&self) -> Result<BTreeMap<String, Id>>;
    fn set_reference(&mut self, name: &str, target: Option<Id>) -> Result<()>;
    fn operations(&self) -> Result<Vec<Operation>>;
    fn add_operation(&mut self, time: &str, kind: &str, who: &str) -> Result<i64>;
    fn add_move(&mut self, operation: i64, change: &Move) -> Result<()>;
    fn working(&self, branch: &str) -> Result<Edits>;
    /// Write one edit, or forget it when `edit` is `None`.
    fn set_working(&mut self, branch: &str, path: &str, edit: Option<&Edit>) -> Result<()>;
    fn rename_working(&mut self, from: &str, to: &str) -> Result<()>;
    /// The comparison table as it was left. It is not part of any version.
    fn note(&self) -> Result<Option<Vec<u8>>>;
    fn set_note(&mut self, note: Option<&[u8]>) -> Result<()>;
}

/// Pictures are large, and the text names them by their hash. So this folder is read as names
/// only: the content of `assets/<hash>` stands for itself. `asset` gives the picture.
const ASSETS: &str = "assets/";

fn named(path: &str, data: &[u8]) -> Option<Id> {
    let name = path.strip_prefix(ASSETS)?;
    Id::parse(name).filter(|_| data == name.as_bytes())
}

/// The object that holds the content of a file.
fn content(path: &str, data: &[u8]) -> Id {
    named(path, data).unwrap_or_else(|| identify(Kind::Blob, data))
}

/// Objects that are ready but not written yet, in front of those in the project.
struct Draft<'a, B> {
    stored: &'a B,
    new: HashMap<Id, Packed>,
}

impl<'a, B: Backend> Draft<'a, B> {
    fn new(stored: &'a B) -> Self {
        Self {
            stored,
            new: HashMap::new(),
        }
    }

    fn put(&mut self, kind: Kind, body: &[u8]) -> Id {
        let (id, packed) = pack(kind, body);
        self.new.insert(id, packed);
        id
    }

    fn get(&self, id: Id, kind: Kind) -> Result<Vec<u8>> {
        let packed = match self.new.get(&id) {
            Some(packed) => packed.clone(),
            None => self.stored.object(id)?.ok_or(Error::Missing(id))?,
        };
        unpack(id, kind, &packed)
    }

    /// The content of a file as the text sees it.
    fn text(&self, path: &str, id: Id) -> Result<Vec<u8>> {
        match path.starts_with(ASSETS) {
            true => Ok(id.to_string().into_bytes()),
            false => self.get(id, Kind::Blob),
        }
    }

    fn tree(&self, id: Id) -> Result<Vec<Entry>> {
        read_tree(id, &self.get(id, Kind::Tree)?)
    }

    fn files(&self, tree: Id, prefix: &str, out: &mut Files) -> Result<()> {
        for e in self.tree(tree)? {
            if prefix.is_empty() && e.name == ONCE {
                continue;
            }
            let path = format!("{prefix}{}", e.name);
            if e.folder {
                self.files(e.id, &(path + "/"), out)?;
            } else {
                let data = self.text(&path, e.id)?;
                out.insert(path, data);
            }
        }
        Ok(())
    }

    fn files_among(
        &self,
        tree: Id,
        prefix: &str,
        known: &mut Folders,
        out: &mut Files,
    ) -> Result<()> {
        for e in self.tree(tree)? {
            let path = format!("{prefix}{}", e.name);
            if prefix.is_empty() && e.name == ONCE {
                continue;
            } else if !e.folder {
                let data = self.text(&path, e.id)?;
                out.insert(path, data);
            } else if prefix.is_empty() {
                self.files_among(e.id, &(path + "/"), known, out)?;
            } else {
                let files = match known.entry(e.id) {
                    hash_map::Entry::Occupied(entry) => entry.into_mut(),
                    hash_map::Entry::Vacant(entry) => {
                        let mut files = Files::new();
                        self.files(e.id, "/", &mut files)?;
                        entry.insert(files)
                    }
                };
                out.extend(
                    files
                        .iter()
                        .map(|(end, data)| (path.clone() + end, data.clone())),
                );
            }
        }
        Ok(())
    }

    fn find(&self, mut tree: Id, path: &str) -> Result<Option<Id>> {
        let mut parts = path.split('/').peekable();
        while let Some(part) = parts.next() {
            let last = parts.peek().is_none();
            let entries = self.tree(tree)?;
            match entries.iter().find(|e| e.name == part && e.folder != last) {
                Some(e) => tree = e.id,
                None => return Ok(None),
            }
        }
        Ok(Some(tree))
    }

    /// Apply edits to a tree. Folders without an edit are neither read nor written.
    fn edit(&mut self, tree: Option<Id>, edits: &[(&str, &Edit)]) -> Result<Option<Id>> {
        self.edit_in("", tree, edits)
    }

    fn edit_in(
        &mut self,
        prefix: &str,
        tree: Option<Id>,
        edits: &[(&str, &Edit)],
    ) -> Result<Option<Id>> {
        let mut entries: BTreeMap<String, Entry> = match tree {
            Some(id) => (self.tree(id)?.into_iter())
                .map(|e| (e.name.clone(), e))
                .collect(),
            None => BTreeMap::new(),
        };
        type Below<'a> = Vec<(&'a str, &'a Edit)>;
        let mut names: BTreeMap<&str, (Option<&Edit>, Below)> = BTreeMap::new();
        for (path, edit) in edits {
            match path.split_once('/') {
                Some((name, rest)) => names.entry(name).or_default().1.push((rest, edit)),
                None => names.entry(path).or_default().0 = Some(edit),
            }
        }
        for (name, (own, below)) in names {
            let old = entries.remove(name);
            let (folder, file) = match old {
                Some(e) if e.folder => (Some(e.id), None),
                Some(e) => (None, Some(e.id)),
                None => (None, None),
            };
            let folder = match below.is_empty() {
                true => folder,
                false => self.edit_in(&format!("{prefix}{name}/"), folder, &below)?,
            };
            let file = match own {
                Some(Some(data)) => Some(match named(&format!("{prefix}{name}"), data) {
                    Some(id) => id,
                    None => self.put(Kind::Blob, data),
                }),
                Some(None) => None,
                None => file,
            };
            let (folder, id) = match (folder, file) {
                (Some(_), Some(_)) => return Err(Error::Exists(name.to_owned())),
                (Some(id), None) => (true, id),
                (None, Some(id)) => (false, id),
                (None, None) => continue,
            };
            let name = name.to_owned();
            entries.insert(name.clone(), Entry { name, folder, id });
        }
        if entries.is_empty() {
            return Ok(None);
        }
        let body = write_tree(entries.into_values().collect());
        Ok(Some(self.put(Kind::Tree, &body)))
    }

    /// The same tree without what belongs to one commit only.
    fn lasting(&mut self, tree: Id) -> Result<Id> {
        let mut entries = self.tree(tree)?;
        let all = entries.len();
        entries.retain(|e| e.name != ONCE);
        match entries.len() == all {
            true => Ok(tree),
            false => Ok(self.put(Kind::Tree, &write_tree(entries))),
        }
    }

    /// Paths whose content differs, with the content on each side.
    fn changes(
        &self,
        before: Option<Id>,
        after: Option<Id>,
        prefix: &str,
        out: &mut BTreeMap<String, (Option<Id>, Option<Id>)>,
    ) -> Result<()> {
        if before == after {
            return Ok(());
        }
        let mut names: BTreeMap<String, [Option<Entry>; 2]> = BTreeMap::new();
        for (side, tree) in [before, after].into_iter().enumerate() {
            for e in tree.map_or(Ok(Vec::new()), |id| self.tree(id))? {
                let name = e.name.clone();
                names.entry(name).or_default()[side] = Some(e);
            }
        }
        for (name, sides) in names {
            let path = format!("{prefix}{name}");
            let pick = |folder| {
                sides
                    .each_ref()
                    .map(|e| e.as_ref().filter(|e| e.folder == folder).map(|e| e.id))
            };
            let [a, b] = pick(true);
            self.changes(a, b, &format!("{path}/"), out)?;
            let [a, b] = pick(false);
            if a != b {
                out.insert(path, (a, b));
            }
        }
        Ok(())
    }
}

/// The exact content of the next commit. The preview and the commit both come from it.
#[derive(Clone, Debug)]
pub struct Candidate {
    branch: String,
    /// Where the branch was. A new branch has none.
    head: Option<Id>,
    tree: Id,
    /// Commits taken in, as extra parents.
    taken: Vec<Id>,
    objects: HashMap<Id, Packed>,
}

impl Candidate {
    pub(crate) fn matches(&self, branch: &str, head: Id) -> bool {
        self.branch == branch && self.head == Some(head)
    }

    /// Stage an intermediate commit inside this import. Its objects become durable
    /// only when the final branch move succeeds, with one operation for undo.
    pub(crate) fn precede(
        &mut self,
        first: Candidate,
        author: &Signature,
        committer: &Signature,
        message: &str,
    ) -> Result<()> {
        if self.head.is_some()
            || first.head.is_some()
            || first.taken != self.taken
            || message.contains('\0')
        {
            return Err(Error::InvalidName("contribution".into()));
        }
        let commit = Commit {
            tree: first.tree,
            parents: first.taken,
            author: author.clone(),
            committer: committer.clone(),
            message: message.to_owned(),
        };
        let (id, packed) = pack(Kind::Commit, &commit.write());
        self.objects.extend(first.objects);
        self.objects.insert(id, packed);
        self.taken = vec![id];
        Ok(())
    }

    pub fn tree(&self) -> Id {
        self.tree
    }
}

/// A damaged or missing object, and the commits that need it.
pub type Damage = BTreeMap<Id, BTreeSet<Id>>;

pub struct Store<B> {
    backend: B,
}

const HEADS: &str = "refs/heads/";
/// Files in this folder belong to the commit that brought them, such as a received document.
/// They are not part of the text: no working copy has them and no later commit repeats them.
pub const ONCE: &str = "import";
const TAGS: &str = "refs/tags/";

fn head_name(branch: &str) -> String {
    format!("{HEADS}{branch}")
}

/// Uncommitted text of a deleted branch. A branch cannot have a colon in its name.
fn parked(operation: i64, branch: &str) -> String {
    format!("deleted:{operation}:{branch}")
}

/// The rules of `git check-ref-format`, and no name that hides another as a folder.
fn check_reference(name: &str, all: &BTreeMap<String, Id>) -> Result<()> {
    let short = name.splitn(3, '/').nth(2).unwrap_or_default();
    let bad = |c: char| c.is_control() || " ~^:?*[\\".contains(c);
    let part = |p: &str| {
        !p.is_empty() && p.len() <= 200 && !p.starts_with(['.', '-']) && !p.ends_with(".lock")
    };
    if !short.split('/').all(part)
        || short.contains(bad)
        || short.contains("..")
        || short.contains("@{")
        || short.ends_with('.')
        || matches!(short, "@" | "HEAD")
    {
        return Err(Error::InvalidName(short.to_owned()));
    }
    let nested = |a: &str, b: &str| a.strip_prefix(b).is_some_and(|rest| rest.starts_with('/'));
    if (all.keys()).any(|other| other == name || nested(other, name) || nested(name, other)) {
        return Err(Error::Exists(short.to_owned()));
    }
    Ok(())
}

/// Paths are made of IDs and fixed names, so a narrow set is enough and safe on every system.
fn check_path(path: &str) -> Result<()> {
    let part = |p: &str| {
        !p.is_empty()
            && p.len() <= 200
            && !p.starts_with('.')
            && (p.bytes()).all(|b| b.is_ascii_alphanumeric() || b"._-+".contains(&b))
    };
    match path.split('/').all(part) {
        true => Ok(()),
        false => Err(Error::InvalidName(path.to_owned())),
    }
}

fn read_commit(b: &impl Backend, id: Id) -> Result<Commit> {
    let packed = b.object(id)?.ok_or(Error::Missing(id))?;
    if packed.kind != Kind::Commit {
        return Err(Error::NotACommit(id));
    }
    Commit::read(id, &unpack(id, Kind::Commit, &packed)?)
}

fn head(b: &impl Backend, branch: &str) -> Result<Id> {
    (b.references()?.get(&head_name(branch)).copied())
        .ok_or_else(|| Error::Unknown(branch.to_owned()))
}

/// Log one action and move its references, if each one is still where the action expects it.
fn record(b: &mut impl Backend, kind: &str, who: &Signature, moves: &[Move]) -> Result<i64> {
    let mut now = b.references()?;
    for m in moves {
        if now.get(&m.name).copied() != m.before {
            return Err(Error::Moved(m.name.clone()));
        }
    }
    let operation = b.add_operation(&who.when(), kind, &who.name)?;
    // Deletions first, so that a branch can be renamed from `a` to `a/b`.
    let (gone, kept): (Vec<_>, Vec<_>) = moves.iter().partition(|m| m.after.is_none());
    for m in gone.into_iter().chain(kept) {
        if m.before.is_none() {
            check_reference(&m.name, &now)?;
        }
        match m.after {
            Some(id) => now.insert(m.name.clone(), id),
            None => now.remove(&m.name),
        };
        b.set_reference(&m.name, m.after)?;
        b.add_move(operation, m)?;
    }
    if !now.keys().any(|name| name.starts_with(HEADS)) {
        return Err(Error::LastBranch);
    }
    Ok(operation)
}

/// A branch moved. Uncommitted edits that the new commit already says are forgotten.
/// With `keep`, the text in front of the user does not change: whatever the new commit says
/// differently becomes an uncommitted edit.
fn follow(b: &mut impl Backend, branch: &str, from: Id, to: Id, keep: bool) -> Result<()> {
    let working = b.working(branch)?;
    let (old, new) = (read_commit(b, from)?.tree, read_commit(b, to)?.tree);
    let mut write = Vec::new();
    {
        let draft = Draft::new(&*b);
        let mut changes = BTreeMap::new();
        draft.changes(Some(old), Some(new), "", &mut changes)?;
        for (path, (before, after)) in changes {
            // Only document edits belong in the working copy after undo.
            if path.split('/').next() == Some(ONCE) {
                continue;
            }
            match working.get(&path) {
                Some(edit) => {
                    let id = edit.as_ref().map(|data| content(&path, data));
                    if id == after {
                        write.push((path, None));
                    }
                }
                None if keep
                    && (path.starts_with(crate::comments::FOLDER)
                        || !crate::points::metadata(&path)) =>
                {
                    let data = before.map(|id| draft.text(&path, id)).transpose()?;
                    write.push((path, Some(data)));
                }
                None => {}
            }
        }
    }
    for (path, edit) in write {
        b.set_working(branch, &path, edit.as_ref())?;
    }
    Ok(())
}

const EXPORTS: &str = "refs/docgit/exports";
/// The documents beside the text. Older versions of the app leave this reference alone.
const CONTEXT: &str = "refs/docgit/context";

/// The commit that holds the context after some edits, or nothing if no document is left.
/// It has no parents: the log of actions remembers the one before, for as long as it can undo.
fn context(b: &mut impl Backend, edits: &Edits, who: &Signature) -> Result<Option<Move>> {
    who.check()?;
    for path in edits.keys() {
        check_path(path)?;
    }
    let before = b.references()?.get(CONTEXT).copied();
    let tree = before.map(|id| read_commit(b, id)).transpose()?;
    let tree = tree.map(|commit| commit.tree);
    let mut draft = Draft::new(&*b);
    let list: Vec<_> = edits.iter().map(|(p, e)| (p.as_str(), e)).collect();
    let next = draft.edit(tree, &list)?;
    if next == tree {
        return Ok(None);
    }
    let after = next.map(|tree| {
        let commit = Commit {
            tree,
            parents: Vec::new(),
            author: who.clone(),
            committer: who.clone(),
            message: "Context".into(),
        };
        draft.put(Kind::Commit, &commit.write())
    });
    for (id, object) in draft.new {
        b.add_object(id, &object)?;
    }
    Ok(Some(Move {
        name: CONTEXT.into(),
        before,
        after,
    }))
}

impl<B: Backend> Store<B> {
    /// Start a project with a first commit on `main`.
    pub fn create(backend: B, files: &Files, who: &Signature, message: &str) -> Result<Self> {
        let mut store = Self { backend };
        if !store.backend.writable() {
            return Err(Error::ReadOnly);
        }
        for path in files.keys() {
            check_path(path)?;
        }
        who.check()?;
        let edits: Edits = (files.iter())
            .map(|(path, data)| (path.clone(), Some(data.clone())))
            .collect();
        store.change(|b| {
            if !b.references()?.is_empty() {
                return Err(Error::Exists("main".into()));
            }
            let mut draft = Draft::new(&*b);
            let edits: Vec<_> = edits.iter().map(|(p, e)| (p.as_str(), e)).collect();
            let tree = draft.edit(None, &edits)?.ok_or(Error::NothingToCommit)?;
            let commit = Commit {
                tree,
                parents: Vec::new(),
                author: who.clone(),
                committer: who.clone(),
                message: message.to_owned(),
            };
            let id = draft.put(Kind::Commit, &commit.write());
            for (id, object) in draft.new {
                b.add_object(id, &object)?;
            }
            let start = Move {
                name: head_name("main"),
                before: None,
                after: Some(id),
            };
            record(b, "start", who, &[start])
        })?;
        Ok(store)
    }

    pub fn open(backend: B) -> Result<Self> {
        if backend.references()?.is_empty() {
            return Err(Error::NotAProject);
        }
        Ok(Self { backend })
    }

    pub fn backend(&self) -> &B {
        &self.backend
    }

    pub fn into_backend(self) -> B {
        self.backend
    }

    /// Everything that `act` writes is kept, or none of it.
    fn change<T>(&mut self, act: impl FnOnce(&mut B) -> Result<T>) -> Result<T> {
        if !self.backend.writable() {
            return Err(Error::ReadOnly);
        }
        let result = (self.backend.begin())
            .and_then(|()| act(&mut self.backend))
            .and_then(|value| self.backend.commit().map(|()| value));
        if result.is_err() {
            self.backend.rollback();
        }
        result
    }

    /// Receipts have their own history, outside the user's branches and undo log.
    pub(crate) fn receipt(&mut self, data: Vec<u8>, who: &Signature) -> Result<()> {
        who.check()?;
        self.change(|backend| {
            let previous = backend.references()?.get(EXPORTS).copied();
            let mut draft = Draft::new(&*backend);
            let tree = draft
                .edit(None, &[("receipt.json", &Some(data))])?
                .ok_or(Error::NothingToCommit)?;
            let commit = Commit {
                tree,
                parents: previous.into_iter().collect(),
                author: who.clone(),
                committer: who.clone(),
                message: "Export DOCX".into(),
            };
            let tip = draft.put(Kind::Commit, &commit.write());
            for (id, object) in draft.new {
                backend.add_object(id, &object)?;
            }
            backend.set_reference(EXPORTS, Some(tip))
        })
    }

    /// Stream one receipt at a time even for a long series of large exports.
    pub(crate) fn receipts(&self) -> Result<impl Iterator<Item = Result<Option<Vec<u8>>>> + '_> {
        let tip = self.backend.references()?.get(EXPORTS).copied();
        Ok(self
            .history(tip.as_slice())?
            .into_iter()
            .map(|(id, _)| self.file(id, "receipt.json")))
    }

    /// The files of the context. They are not part of any branch, version or export.
    pub(crate) fn context(&self) -> Result<Files> {
        match self.backend.references()?.get(CONTEXT) {
            Some(tip) => self.files(*tip),
            None => Ok(Files::new()),
        }
    }

    /// How many documents the context has, without reading them.
    pub(crate) fn context_size(&self) -> Result<usize> {
        let Some(tip) = self.backend.references()?.get(CONTEXT).copied() else {
            return Ok(0);
        };
        let draft = Draft::new(&self.backend);
        let entries = draft.tree(self.commit_at(tip)?.tree)?;
        match entries.iter().find(|e| e.folder && e.name == "documents") {
            Some(folder) => Ok(draft.tree(folder.id)?.len()),
            None => Ok(0),
        }
    }

    /// Change the context, as one action that can be undone.
    pub(crate) fn set_context(&mut self, edits: &Edits, who: &Signature) -> Result<()> {
        self.change(|b| match context(b, edits, who)? {
            Some(step) => record(b, "context", who, &[step]).map(drop),
            None => Err(Error::NothingToCommit),
        })
    }

    // ---- reading ----

    fn named(&self, prefix: &str) -> Result<BTreeMap<String, Id>> {
        let all = self.backend.references()?.into_iter();
        Ok(all
            .filter_map(|(name, id)| Some((name.strip_prefix(prefix)?.to_owned(), id)))
            .collect())
    }

    pub fn branches(&self) -> Result<BTreeMap<String, Id>> {
        self.named(HEADS)
    }

    pub fn tags(&self) -> Result<BTreeMap<String, Id>> {
        self.named(TAGS)
    }

    pub fn operations(&self) -> Result<Vec<Operation>> {
        self.backend.operations()
    }

    pub fn commit_at(&self, id: Id) -> Result<Commit> {
        read_commit(&self.backend, id)
    }

    /// One file of a commit, checked against its hash.
    pub fn file(&self, commit: Id, path: &str) -> Result<Option<Vec<u8>>> {
        let draft = Draft::new(&self.backend);
        let found = draft.find(self.commit_at(commit)?.tree, path)?;
        found.map(|id| draft.get(id, Kind::Blob)).transpose()
    }

    /// A picture by its hash.
    pub fn asset(&self, id: Id) -> Result<Vec<u8>> {
        Draft::new(&self.backend).get(id, Kind::Blob)
    }

    pub fn has(&self, id: Id) -> Result<bool> {
        Ok(self.backend.object(id)?.is_some())
    }

    /// Keep a picture before the text names it. One that no text names in the end does no harm.
    pub fn keep(&mut self, data: &[u8]) -> Result<Id> {
        let (id, packed) = pack(Kind::Blob, data);
        self.change(|b| b.add_object(id, &packed))?;
        Ok(id)
    }

    /// Every file of the text of a commit, checked against its hash.
    pub fn files(&self, commit: Id) -> Result<Files> {
        let mut files = Files::new();
        let tree = self.commit_at(commit)?.tree;
        Draft::new(&self.backend).files(tree, "", &mut files)?;
        Ok(files)
    }

    /// The same as `files`, for many commits in a row. They share most of their folders, so
    /// `known` keeps those already read.
    pub fn files_among(&self, commit: Id, known: &mut Folders) -> Result<Files> {
        let mut files = Files::new();
        let draft = Draft::new(&self.backend);
        let tree = self.commit_at(commit)?.tree;
        draft.files_among(tree, "", known, &mut files)?;
        Ok(files)
    }

    /// The paths that differ between two commits.
    pub fn changed(&self, from: Id, to: Id) -> Result<BTreeSet<String>> {
        let (a, b) = (self.commit_at(from)?.tree, self.commit_at(to)?.tree);
        let mut changes = BTreeMap::new();
        Draft::new(&self.backend).changes(Some(a), Some(b), "", &mut changes)?;
        Ok(changes.into_keys().collect())
    }

    /// The comparison table as it was left, outside the branches and the undo log.
    pub fn note(&self) -> Result<Option<Vec<u8>>> {
        self.backend.note()
    }

    pub fn set_note(&mut self, note: Option<&[u8]>) -> Result<()> {
        self.change(|b| b.set_note(note))
    }

    /// The given commits and all their ancestors. A commit comes before its parents.
    pub fn history(&self, from: &[Id]) -> Result<Vec<(Id, Commit)>> {
        let mut found = HashMap::new();
        let mut children: HashMap<Id, usize> = HashMap::new();
        let mut todo = from.to_vec();
        while let Some(id) = todo.pop() {
            if found.contains_key(&id) {
                continue;
            }
            let commit = self.commit_at(id)?;
            for parent in &commit.parents {
                *children.entry(*parent).or_default() += 1;
                todo.push(*parent);
            }
            found.insert(id, commit);
        }
        // The latest first, among those whose children are all listed.
        let key = |id: Id| (found[&id].committer.time, id);
        let free = |id: &&Id| !children.contains_key(id);
        let mut ready: BTreeSet<_> = found.keys().filter(free).map(|id| key(*id)).collect();
        let mut order = Vec::new();
        while let Some((_, id)) = ready.pop_last() {
            for parent in &found[&id].parents {
                let left = children.get_mut(parent).unwrap();
                *left -= 1;
                if *left == 0 {
                    ready.insert(key(*parent));
                }
            }
            order.push(id);
        }
        Ok((order.into_iter())
            .map(|id| (id, found.remove(&id).unwrap()))
            .collect())
    }

    // ---- the working copy ----

    /// Edits not committed yet.
    pub fn working(&self, branch: &str) -> Result<Edits> {
        head(&self.backend, branch)?;
        self.backend.working(branch)
    }

    /// The text as it stands now on a branch.
    pub fn current(&self, branch: &str) -> Result<Files> {
        let mut files = self.files(head(&self.backend, branch)?)?;
        for (path, edit) in self.backend.working(branch)? {
            match edit {
                Some(data) => files.insert(path, data),
                None => files.remove(&path),
            };
        }
        Ok(files)
    }

    /// Save edits without committing. An edit that returns to the committed text is forgotten.
    pub fn save(&mut self, branch: &str, edits: &Edits) -> Result<()> {
        for path in edits.keys() {
            check_path(path)?;
        }
        self.change(|b| {
            let tree = read_commit(b, head(b, branch)?)?.tree;
            for (path, edit) in edits {
                let committed = Draft::new(&*b).find(tree, path)?;
                let id = edit.as_ref().map(|data| content(path, data));
                b.set_working(branch, path, (id != committed).then_some(edit))?;
            }
            Ok(())
        })
    }

    // ---- committing ----

    /// Build the next commit of a branch from its working copy. Writes nothing.
    pub fn candidate(&self, branch: &str, taken: &[Id]) -> Result<Candidate> {
        let from = head(&self.backend, branch)?;
        for id in taken {
            self.commit_at(*id)?;
        }
        let working = self.backend.working(branch)?;
        let edits: Vec<_> = working.iter().map(|(p, e)| (p.as_str(), e)).collect();
        let mut draft = Draft::new(&self.backend);
        let mut tree = read_commit(&self.backend, from)?.tree;
        // Without an edit there is nothing to commit, even after a received document.
        if !edits.is_empty() || !taken.is_empty() {
            tree = draft.lasting(tree)?;
        }
        let tree = (draft.edit(Some(tree), &edits)?).ok_or(Error::NothingToCommit)?;
        Ok(Candidate {
            branch: branch.to_owned(),
            head: Some(from),
            tree,
            taken: taken.to_vec(),
            objects: draft.new,
        })
    }

    /// Build a commit that holds exactly these files, for a branch or, without one, for a new
    /// branch. `from` is the version they started from. Writes nothing.
    pub fn arrival(&self, branch: Option<&str>, from: Id, files: &Files) -> Result<Candidate> {
        for path in files.keys() {
            check_path(path)?;
        }
        let head = branch.map(|b| head(&self.backend, b)).transpose()?;
        let known = match head {
            Some(head) => self.history(&[head])?.iter().any(|(id, _)| *id == from),
            None => false,
        };
        self.commit_at(from)?;
        let edits: Edits = (files.iter())
            .map(|(path, data)| (path.clone(), Some(data.clone())))
            .collect();
        let edits: Vec<_> = edits.iter().map(|(p, e)| (p.as_str(), e)).collect();
        let mut draft = Draft::new(&self.backend);
        let tree = draft.edit(None, &edits)?.ok_or(Error::NothingToCommit)?;
        Ok(Candidate {
            branch: branch.unwrap_or_default().to_owned(),
            head,
            tree,
            taken: if known { Vec::new() } else { vec![from] },
            objects: draft.new,
        })
    }

    /// The files the commit will hold.
    pub fn preview(&self, candidate: &Candidate) -> Result<Files> {
        let mut files = Files::new();
        let draft = Draft {
            stored: &self.backend,
            new: candidate.objects.clone(),
        };
        draft.files(candidate.tree, "", &mut files)?;
        Ok(files)
    }

    /// Commit exactly what was previewed. Text saved since the preview stays uncommitted.
    pub fn commit(
        &mut self,
        candidate: &Candidate,
        author: &Signature,
        committer: &Signature,
        message: &str,
    ) -> Result<Id> {
        let before = candidate.head.ok_or(Error::NothingToCommit)?;
        if self.commit_at(before)?.tree == candidate.tree && candidate.taken.is_empty() {
            return Err(Error::NothingToCommit);
        }
        self.add("commit", candidate, author, committer, message)
    }

    /// Publish an already reviewed tree. No working files were written during review.
    pub(crate) fn session(
        &mut self,
        branch: &str,
        expected: Id,
        files: &Files,
        parents: &[Id],
        who: &Signature,
        message: &str,
    ) -> Result<Id> {
        if !self.working(branch)?.is_empty() {
            return Err(Error::Uncommitted(branch.into()));
        }
        let mut next = self.arrival(None, expected, files)?;
        next.head = Some(expected);
        next.branch = branch.into();
        next.taken = parents.to_vec();
        let kind = if parents.is_empty() {
            "session"
        } else {
            "merge"
        };
        self.add(kind, &next, who, who, message)
    }

    /// Publish an entire chronological import with one reversible branch creation.
    pub(crate) fn series(
        &mut self,
        action: &str,
        branch: &str,
        from: Id,
        versions: Vec<(Files, String)>,
        author: &Signature,
        who: &Signature,
    ) -> Result<()> {
        author.check()?;
        who.check()?;
        if versions.is_empty() {
            return Err(Error::NothingToCommit);
        }
        self.change(|b| {
            read_commit(b, from)?;
            let mut parent = from;
            for (files, message) in versions {
                let mut draft = Draft::new(&*b);
                let mut edits = Edits::new();
                for (path, data) in files {
                    check_path(&path)?;
                    edits.insert(path, Some(data));
                }
                let changes = edits
                    .iter()
                    .map(|(p, e)| (p.as_str(), e))
                    .collect::<Vec<_>>();
                let tree = draft.edit(None, &changes)?.ok_or(Error::NothingToCommit)?;
                let commit = Commit {
                    tree,
                    parents: vec![parent],
                    author: author.clone(),
                    committer: who.clone(),
                    message,
                };
                parent = draft.put(Kind::Commit, &commit.write());
                for (id, object) in draft.new {
                    b.add_object(id, &object)?;
                }
            }
            record(
                b,
                action,
                who,
                &[Move {
                    name: head_name(branch),
                    before: None,
                    after: Some(parent),
                }],
            )?;
            Ok(())
        })
    }

    /// Commit a received document. Only its branch changes, and `undo` takes all of it back.
    pub fn import(
        &mut self,
        candidate: &Candidate,
        branch: &str,
        author: &Signature,
        committer: &Signature,
        message: &str,
    ) -> Result<Id> {
        if candidate.head.is_some() && !self.backend.working(&candidate.branch)?.is_empty() {
            return Err(Error::Uncommitted(candidate.branch.clone()));
        }
        let mut candidate = candidate.clone();
        if candidate.head.is_none() {
            candidate.branch = branch.to_owned();
            if self.branches()?.contains_key(branch) {
                return Err(Error::Exists(branch.to_owned()));
            }
        }
        self.add("import", &candidate, author, committer, message)
    }

    fn add(
        &mut self,
        kind: &str,
        candidate: &Candidate,
        author: &Signature,
        committer: &Signature,
        message: &str,
    ) -> Result<Id> {
        author.check()?;
        committer.check()?;
        if message.contains('\0') {
            return Err(Error::InvalidName(message.to_owned()));
        }
        let before = candidate.head;
        let mut parents = Vec::from_iter(before);
        for id in &candidate.taken {
            if !parents.contains(id) {
                parents.push(*id);
            }
        }
        let commit = Commit {
            tree: candidate.tree,
            parents,
            author: author.clone(),
            committer: committer.clone(),
            message: message.to_owned(),
        };
        let (id, packed) = pack(Kind::Commit, &commit.write());
        self.change(|b| {
            for (id, object) in &candidate.objects {
                b.add_object(*id, object)?;
            }
            b.add_object(id, &packed)?;
            let step = Move {
                name: head_name(&candidate.branch),
                before,
                after: Some(id),
            };
            record(b, kind, committer, &[step])?;
            // A received text replaces the one before. A commit leaves the page as it is.
            if let Some(before) = before.filter(|_| kind == "commit") {
                follow(b, &candidate.branch, before, id, true)?;
            }
            Ok(id)
        })
    }

    /// Bring back the text of an earlier commit, as a new commit.
    pub fn restore(&mut self, branch: &str, from: Id, who: &Signature) -> Result<Id> {
        who.check()?;
        self.change(|b| {
            let before = head(b, branch)?;
            if !b.working(branch)?.is_empty() {
                return Err(Error::Uncommitted(branch.to_owned()));
            }
            let mut draft = Draft::new(&*b);
            let tree = draft.lasting(read_commit(b, from)?.tree)?;
            let last = draft.lasting(read_commit(b, before)?.tree)?;
            // The text goes back. What was said since then stays.
            let mut changes = BTreeMap::new();
            draft.changes(Some(tree), Some(last), "", &mut changes)?;
            changes.retain(|path, _| path.starts_with(crate::comments::FOLDER));
            let mut edits = Edits::new();
            for (path, (_, kept)) in changes {
                let data = kept.map(|id| draft.text(&path, id)).transpose()?;
                edits.insert(path, data);
            }
            let edits: Vec<_> = edits.iter().map(|(p, e)| (p.as_str(), e)).collect();
            let tree = (draft.edit(Some(tree), &edits)?).ok_or(Error::NothingToCommit)?;
            if tree == last {
                return Err(Error::NothingToCommit);
            }
            let objects = draft.new;
            let commit = Commit {
                tree,
                parents: vec![before],
                author: who.clone(),
                committer: who.clone(),
                message: format!("Restore {from}\n\nDocGit-Kind: restore\n"),
            };
            for (id, object) in &objects {
                b.add_object(*id, object)?;
            }
            let (id, packed) = pack(Kind::Commit, &commit.write());
            b.add_object(id, &packed)?;
            let step = Move {
                name: head_name(branch),
                before: Some(before),
                after: Some(id),
            };
            record(b, "restore", who, &[step])?;
            Ok(id)
        })
    }

    // ---- branches and tags ----

    fn point(&mut self, kind: &str, name: String, at: Id, who: &Signature) -> Result<i64> {
        who.check()?;
        self.change(|b| {
            read_commit(b, at)?;
            check_reference(&name, &b.references()?)?;
            let step = Move {
                name,
                before: None,
                after: Some(at),
            };
            record(b, kind, who, &[step])
        })
    }

    pub fn branch(&mut self, name: &str, at: Id, who: &Signature) -> Result<i64> {
        self.point("branch", head_name(name), at, who)
    }

    pub fn tag(&mut self, name: &str, at: Id, who: &Signature) -> Result<i64> {
        self.point("tag", format!("{TAGS}{name}"), at, who)
    }

    /// Delete a branch. Its commits and its uncommitted text come back with `undo`.
    pub fn delete_branch(&mut self, name: &str, who: &Signature) -> Result<i64> {
        who.check()?;
        self.change(|b| {
            let step = Move {
                name: head_name(name),
                before: Some(head(b, name)?),
                after: None,
            };
            let operation = record(b, "delete", who, &[step])?;
            b.rename_working(name, &parked(operation, name))?;
            Ok(operation)
        })
    }

    pub fn delete_tag(&mut self, name: &str, who: &Signature) -> Result<i64> {
        who.check()?;
        self.change(|b| {
            let full = format!("{TAGS}{name}");
            let before = b.references()?.get(&full).copied();
            let step = Move {
                name: full,
                before: Some(before.ok_or_else(|| Error::Unknown(name.to_owned()))?),
                after: None,
            };
            record(b, "delete", who, &[step])
        })
    }

    /// The uncommitted text follows the branch to its new name.
    pub fn rename_branch(&mut self, from: &str, to: &str, who: &Signature) -> Result<i64> {
        who.check()?;
        self.change(|b| {
            let at = head(b, from)?;
            let step = |name, before, after| Move {
                name: head_name(name),
                before,
                after,
            };
            let moves = [step(from, Some(at), None), step(to, None, Some(at))];
            if b.references()?.contains_key(&head_name(to)) {
                return Err(Error::Exists(to.to_owned()));
            }
            let operation = record(b, "rename", who, &moves)?;
            b.rename_working(from, to)?;
            Ok(operation)
        })
    }

    // ---- undo ----

    /// Reverse one action, as a new action that can itself be undone.
    /// Refused when a reference has moved again since. No text is lost: undoing a commit
    /// returns its changes to the working copy, and text typed since a restore stays as it is.
    pub fn undo(&mut self, operation: i64, who: &Signature) -> Result<i64> {
        self.reverse(operation, who, None)
    }

    pub(crate) fn redo(&mut self, operation: i64, who: &Signature, original: &str) -> Result<i64> {
        self.reverse(operation, who, Some(original))
    }

    fn reverse(&mut self, operation: i64, who: &Signature, redo: Option<&str>) -> Result<i64> {
        who.check()?;
        self.change(|b| {
            let done = (b.operations()?.into_iter())
                .find(|o| o.id == operation)
                .ok_or(Error::CannotUndo(operation))?;
            let kind = match done.kind.strip_prefix("redo:").unwrap_or(&done.kind) {
                "start" => return Err(Error::CannotUndo(operation)),
                "commit" | "merge" => "uncommit",
                "uncommit" => "commit",
                _ => "undo",
            };
            let moves: Vec<_> = (done.moves.iter())
                .map(|m| Move {
                    name: m.name.clone(),
                    before: m.after,
                    after: m.before,
                })
                .collect();
            let label = redo.map(|original| format!("redo:{original}"));
            let new = record(b, label.as_deref().unwrap_or(kind), who, &moves)?;
            let heads: Vec<_> = (moves.iter())
                .filter_map(|m| Some((m.name.strip_prefix(HEADS)?, m.before, m.after)))
                .collect();
            // One name gone and another in its place is a renamed branch. Its text follows it.
            let from = heads.iter().find(|h| h.2.is_none());
            let to = heads.iter().find(|h| h.1.is_none());
            if let (Some(from), Some(to)) = (from, to) {
                b.rename_working(from.0, to.0)?;
                return Ok(new);
            }
            for (branch, before, after) in heads {
                match (before, after) {
                    (Some(_), None) => b.rename_working(branch, &parked(new, branch))?,
                    (None, Some(_)) => b.rename_working(&parked(operation, branch), branch)?,
                    (Some(from), Some(to)) => {
                        // Text typed since a restore stays whole. Part of it could need lines
                        // that only the restored commit has.
                        let keep = kind != "undo" || !b.working(branch)?.is_empty();
                        follow(b, branch, from, to, keep)?
                    }
                    _ => {}
                }
            }
            Ok(new)
        })
    }

    // ---- integrity ----

    /// Read every object again, and name the commits that need a damaged one.
    pub fn verify(&self) -> Result<Damage> {
        let b = &self.backend;
        let mut damage = Damage::new();
        let mut commits = BTreeMap::new();
        for id in b.object_ids()? {
            let checked = b.object(id).and_then(|o| {
                let o = o.ok_or(Error::Missing(id))?;
                Ok((o.kind, unpack(id, o.kind, &o)?))
            });
            match checked {
                Ok((Kind::Commit, body)) => {
                    commits.insert(id, Commit::read(id, &body)?);
                }
                Ok(_) => {}
                Err(Error::Damaged(_)) => {
                    damage.insert(id, BTreeSet::new());
                }
                Err(error) => return Err(error),
            }
        }
        let mut known = HashMap::new();
        for (id, commit) in &commits {
            let mut needs = self.broken(commit.tree, true, &damage, &mut known)?;
            for parent in &commit.parents {
                if !commits.contains_key(parent) {
                    needs.insert(*parent);
                }
            }
            for object in needs {
                damage.entry(object).or_default().insert(*id);
            }
        }
        let named = b.references()?.into_values();
        for id in named.filter(|id| !commits.contains_key(id)) {
            damage.entry(id).or_default();
        }
        Ok(damage)
    }

    fn broken(
        &self,
        id: Id,
        folder: bool,
        damage: &Damage,
        known: &mut HashMap<Id, BTreeSet<Id>>,
    ) -> Result<BTreeSet<Id>> {
        if let Some(found) = known.get(&id) {
            return Ok(found.clone());
        }
        let mut found = BTreeSet::new();
        if damage.contains_key(&id) || self.backend.object(id)?.is_none() {
            found.insert(id);
        } else if folder {
            for e in Draft::new(&self.backend).tree(id)? {
                found.extend(self.broken(e.id, e.folder, damage, known)?);
            }
        }
        known.insert(id, found.clone());
        Ok(found)
    }
}
