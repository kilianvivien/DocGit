//! What the screens can ask of a project. Requests and answers are JSON, the same everywhere.
use crate::{
    document::{Block, Document, Ids, Page, Style, changes, differences, leaves},
    formats::{self, docx, docx::Word, export::Stamp},
    map,
    pages::layout,
    picture::{Bytes, Picture},
    received::{self, Answers, Share},
    store::{
        Backend, Candidate, Commit, Edits, Error, Files, Folders, Id, ONCE, Operation, Result,
    },
    store::{Copy, Plan, Signature, Store},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::Arc,
};

/// 2 MB of text is far above the largest document in the PRD.
const LIMIT: usize = 2 << 20;

/// Marks the commits that brought a document.
const IMPORT: &str = "DocGit-Kind: import";

pub struct Project<B> {
    negotiation: Option<crate::points::Preview>,
    store: Store<B>,
    /// The preview on screen. Only this can be committed.
    candidate: Option<Candidate>,
    /// The document under review. Nothing of it is written before its commit.
    received: Option<Received>,
    /// Another copy of this project, and what the screen says it would add.
    joining: Option<(Copy, String, Plan)>,
}

struct Received {
    name: String,
    file: Vec<u8>,
    word: Word,
    /// Exactly what the review shows.
    candidate: Option<Candidate>,
    /// The text it started from, as such a file gives it back. Each answer compares with it again.
    given: Option<(Id, bool, GivenBack)>,
}
/// Nothing for the kinds that DocGit only reads.
type GivenBack = Option<(Vec<Block>, Page)>;

fn odt(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".odt")
}

fn markdown(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, ext)| {
        ext.eq_ignore_ascii_case("md") || ext.eq_ignore_ascii_case("markdown")
    })
}

fn plain(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".txt")
}

fn writer_copy(
    doc: &Document,
    talk: &[formats::Remark],
) -> std::result::Result<Vec<u8>, formats::Error> {
    let copy = formats::odt::write(&doc.blocks, &doc.page, talk, None)?;
    copy.ok_or(formats::Error::Unreadable)
}

/// The document, and the files its commit keeps beside the text.
fn received(request: &Value, file: &[u8]) -> Result<Received> {
    let name = text(request, "file")?;
    if name.is_empty() || name.len() > 400 || name.contains(char::is_control) {
        return Err(Error::InvalidName(name.to_owned()));
    }
    let word = if formats::other::ending(name).is_some() {
        // Its reader has seen the file first.
        formats::other::read(&request["read"])
    } else if markdown(name) {
        formats::markdown::read(file)
    } else if plain(name) {
        formats::text::read(file)
    } else if odt(name) {
        formats::odt::read(file)
    } else {
        docx::read(file)
    }
    .map_err(Error::Document)?;
    let long = |lines: &[String]| lines.iter().map(|l| l.len() + 1).sum::<usize>() > LIMIT;
    if long(&word.lines) || word.rejected.as_deref().is_some_and(long) {
        return Err(Error::TooLarge);
    }
    Ok(Received {
        name: name.to_owned(),
        file: file.to_vec(),
        word,
        candidate: None,
        given: None,
    })
}

fn hash(file: &[u8]) -> String {
    let hash = Sha256::digest(file);
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

impl Received {
    /// The original, byte for byte, and what is known about it.
    fn keep(&self, files: &mut Files, mut record: Value) {
        record["file"] = json!(self.name);
        record["sha256"] = json!(hash(&self.file));
        record["found"] = json!(self.word.found);
        record["tracked"] = json!(self.word.rejected.is_some());
        record["reader"] = json!(2);
        let ext = if let Some(ext) = formats::other::ending(&self.name) {
            ext
        } else if markdown(&self.name) {
            "md"
        } else if plain(&self.name) {
            "txt"
        } else if odt(&self.name) {
            "odt"
        } else {
            "docx"
        };
        files.insert(format!("{ONCE}/original.{ext}"), self.file.clone());
        files.insert(
            format!("{ONCE}/record.json"),
            format!("{record}\n").into_bytes(),
        );
    }
}

/// What is under review, without a project. The first document starts one.
pub fn inspect(request: &Value, file: &[u8]) -> Value {
    match received(request, file) {
        Ok(new) => {
            let mut answer = received::describe(&new.word);
            answer["doc"] = new.word.blocks.iter().map(Block::json).collect();
            answer
        }
        Err(error) => json!({"error": code(&error)}),
    }
}

/// A short name for each error, translated by the interface.
pub fn code(error: &Error) -> &'static str {
    match error {
        Error::Damaged(_) | Error::Missing(_) | Error::NotACommit(_) => "damaged",
        Error::Unknown(key) if key == "unresolved" => "unresolved",
        Error::Unknown(key) if key == "tableEdit" => "tableEdit",
        Error::Unknown(key) if key == "originals" => "originals",
        Error::Unknown(key) if key == "unused" => "unused",
        Error::Unknown(key) if key == "template" => "template",
        Error::Unknown(key) if key == "fixed" => "fixed",
        Error::Unknown(key) if key == "overlap" => "overlap",
        Error::Unknown(key) if key == "anchor" => "anchor",
        Error::Unknown(key) if key == "unrelated" => "unrelated",
        Error::Unknown(key) if key == "removed" => "removed",
        Error::Unknown(key) if key == "context" => "context",
        Error::Unknown(key) if key == "contextFull" => "contextFull",
        Error::Unknown(key) if key == "contextEmpty" => "contextEmpty",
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
        Error::Document(formats::Error::NotADocument) => "document",
        Error::Document(formats::Error::Protected) => "protected",
        Error::Document(formats::Error::Unreadable) => "broken",
        Error::Document(formats::Error::TooLarge) => "file",
        Error::Busy => "locked",
        Error::Storage(_) => "storage",
    }
}

/// The edits that make this the text, with the discussions and positions that follow it.
fn follow(
    before: &Files,
    next: &Document,
    committed: impl FnOnce() -> Result<Files>,
) -> Result<Edits> {
    let mut edits = next.edits(before);
    if (before.keys()).any(|k| k.starts_with(crate::comments::FOLDER)) {
        let old = Document::read(before)?;
        edits.extend(crate::comments::settle(before, &old, next)?);
    }
    if before.keys().any(|k| k.starts_with("positions/")) {
        // Recompute from the committed version so typing and then undoing
        // a change also clears any temporary position.
        let committed = committed()?;
        let mut updated = Files::new();
        crate::points::positions(
            &Document::read(&committed)?,
            next,
            Some(&committed),
            &mut updated,
        )?;
        for key in before.keys().filter(|k| k.starts_with("positions/")) {
            if !updated.contains_key(key) {
                edits.insert(key.clone(), None);
            }
        }
        edits.extend(updated.into_iter().map(|(k, v)| (k, Some(v))));
    }
    Ok(edits)
}

fn text<'a>(request: &'a Value, key: &str) -> Result<&'a str> {
    (request[key].as_str()).ok_or_else(|| Error::InvalidName(key.to_owned()))
}

fn title(request: &Value) -> Result<&str> {
    let title = text(request, "title")?.trim();
    match title.is_empty() || title.len() > 400 || title.contains(char::is_control) {
        true => Err(Error::InvalidName(title.to_owned())),
        false => Ok(title),
    }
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

/// A copy, if there is anything to write. When the project began with a Word file: how much of the
/// text kept its original form, and that file.
type WordCopy =
    std::result::Result<(Option<Vec<u8>>, Option<(formats::Tally, Vec<u8>)>), formats::Error>;

impl<B: Backend> Project<B> {
    pub fn create(backend: B, request: &Value) -> Result<Self> {
        let title = title(request)?;
        let mut ids = Ids::new(text(request, "seed")?)?;
        let mut first = Document::new(title, body(request)?, &mut ids);
        if request["page"].is_object() {
            first.page = Page::parse(&request["page"]).ok_or(Error::Unsupported)?;
        }
        Self::start(backend, &first.files(), request, text(request, "message")?)
    }

    /// Start a project with a document, which is kept in the first commit.
    pub fn from_document(backend: B, request: &Value, file: &[u8]) -> Result<Self> {
        let new = received(request, file)?;
        let mut ids = Ids::new(text(request, "seed")?)?;
        let mut first = Document::found(title(request)?, &new.word.blocks, &mut ids);
        first.page = new.word.page.clone();
        let mut files = first.files();
        let lines: Vec<_> = first.lines().iter().map(|l| l.0.to_owned()).collect();
        let none = Files::new();
        crate::comments::arrive(&mut files, &none, &new.word, &lines, "", &who(request)?)?;
        new.keep(&mut files, json!({}));
        let message = format!("{}\n\n{IMPORT}\n", text(request, "message")?.trim());
        Self::start(backend, &files, request, &message)
    }

    fn start(backend: B, files: &Files, request: &Value, message: &str) -> Result<Self> {
        let store = Store::create(backend, files, &who(request)?, message)?;
        Self::open(store.into_backend())
    }

    pub fn open(backend: B) -> Result<Self> {
        Ok(Self {
            negotiation: None,
            store: Store::open(backend)?,
            candidate: None,
            received: None,
            joining: None,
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
        self.run_with(request, &[])
    }

    /// Some requests come with a file.
    pub fn run_with(&mut self, request: &Value, file: &[u8]) -> Value {
        self.answer(request, file)
            .unwrap_or_else(|error| json!({"error": code(&error)}))
    }

    /// The document that a commit brought, exactly as it was received. Or a font of the pages,
    /// which the screen draws with.
    pub fn original(&self, request: &Value) -> Result<Vec<u8>> {
        if let Some(font) = request["font"].as_u64() {
            let font = crate::fonts::file(font as usize);
            return font.ok_or_else(|| Error::Unknown("font".into()));
        }
        if request["asset"].is_string() {
            return self.store.asset(commit(&request["asset"])?);
        }
        if request["do"] == "bundle" {
            return self.store.bundle();
        }
        let id = commit(&request["commit"])?;
        let usual = ["docx", "md", "odt", "txt"].into_iter();
        for ext in usual.chain(formats::other::ENDINGS) {
            if let Some(bytes) = self.store.file(id, &format!("{ONCE}/original.{ext}"))? {
                return Ok(bytes);
            }
        }
        Err(Error::Unknown("original".into()))
    }

    /// Only a stable, committed version can be identified later by a receipt.
    pub fn export(&mut self, request: &Value) -> Result<Vec<u8>> {
        self.export_with(request, &[])
    }

    /// The same for a Word copy that takes the look of another file. That file is not kept.
    pub fn export_with(&mut self, request: &Value, template: &[u8]) -> Result<Vec<u8>> {
        let word = matches!(request["format"].as_str(), None | Some("docx"));
        if !template.is_empty() && (!word || request["columns"].is_object()) {
            return Err(Error::Unsupported);
        }
        if request["format"] == "git" {
            return self.store.git_archive(text(request, "branch")?);
        }
        if request["table"].is_object() {
            let (docs, columns, _) = self.columns(&request["table"])?;
            let mut doc = crate::table::sheet(&docs, &columns, &request["table"])?;
            return match request["format"].as_str() {
                Some("pdf") => formats::pdf::write_language(
                    &mut layout(&doc),
                    &doc.title,
                    request["language"].as_str().unwrap_or_default(),
                )
                .ok_or(formats::Error::Unreadable),
                Some("docx") => {
                    self.fill(&mut doc)?;
                    formats::export::table(&doc.blocks, &doc.page)
                }
                _ => return Err(Error::Unsupported),
            }
            .map_err(Error::Document);
        }
        if request["draft"] == true && request["format"] == "pdf" {
            // An ordinary file has no commits.
            let mut doc = Document::read(&self.store.current(text(request, "branch")?)?)?;
            self.fill(&mut doc)?;
            return formats::pdf::write_language(
                &mut layout(&doc),
                &doc.title,
                request["language"].as_str().unwrap_or_default(),
            )
            .ok_or(Error::Document(formats::Error::Unreadable));
        }
        let id = if request["commit"].is_string() {
            commit(&request["commit"])?
        } else {
            let branch = text(request, "branch")?;
            if !self.store.working(branch)?.is_empty() {
                return Err(Error::Uncommitted(branch.into()));
            }
            self.head(branch)?
        };
        if request["format"] == "html" {
            return crate::report::report(
                &self.store,
                id,
                text(request, "report")?,
                request["since"].as_str().and_then(Id::parse),
                request["comments"] == true,
                request["french"] == true,
            );
        }
        let files = self.store.files(id)?;
        let mut doc = Document::read(&files)?;
        self.fill(&mut doc)?;
        let talk = match request["comments"] == true {
            true => crate::comments::remarks(&files, &doc, false, request["french"] == true)?.0,
            false => Vec::new(),
        };
        let columns = &request["columns"];
        if matches!(request["format"].as_str(), Some("md" | "txt")) {
            if ["since", "suggestion"]
                .iter()
                .any(|key| request[key].is_string())
                || request["comments"] == true
                || columns.is_object()
            {
                return Err(Error::Unsupported);
            }
            let bracketed = request["bracketed"] == true;
            let marked = crate::points::export(&files, &mut doc, bracketed)?;
            let markdown = request["format"] == "md";
            let (file, _) =
                formats::text::copy(&doc.blocks, &doc.page, markdown).map_err(Error::Document)?;
            let receipt = json!({"commit": id.to_string(), "sha256": hash(&file),
                "format": request["format"], "clean": !marked, "lines": doc.lines()});
            self.store
                .receipt(receipt.to_string().into_bytes(), &who(request)?)?;
            return Ok(file);
        }
        let pdf = request["format"] == "pdf";
        let writer = request["format"] == "odt";
        if writer && columns.is_object() {
            return Err(Error::Unsupported);
        }
        let mut since = Value::Null;
        let (bytes, marked) = if request.get("suggestion").is_some_and(|s| !s.is_null()) {
            if pdf
                || columns.is_object()
                || request["since"].is_string()
                || request["comments"] == true
            {
                return Err(Error::Unsupported);
            }
            crate::points::export(&files, &mut doc, false)?;
            let ids = match &request["suggestion"] {
                Value::String(id) => vec![id.as_str()],
                Value::Array(ids) => ids
                    .iter()
                    .map(|id| id.as_str().ok_or(Error::Unsupported))
                    .collect::<Result<Vec<_>>>()?,
                _ => return Err(Error::Unsupported),
            };
            let (proposed, edits) = crate::comments::proposed(&files, &doc, &ids)?;
            let mut stamps: Vec<_> = (edits.values().flatten())
                .filter_map(|r| r.2.as_deref().cloned())
                .collect();
            stamps.dedup();
            if stamps.is_empty() {
                return Err(Error::NothingToCommit);
            }
            let stamps: Vec<_> = stamps.iter().map(|s| (&s.who, &s.date)).collect();
            since = json!({"suggestion": request["suggestion"], "stamps": stamps});
            let copy = if writer {
                formats::odt::write_with(
                    &proposed,
                    &doc.page,
                    &[],
                    Some((&doc.blocks, None)),
                    edits,
                )
            } else {
                let before = std::mem::replace(&mut doc.blocks, proposed);
                let copy = self.word(id, Some((&before, None, edits)), &doc, &[], template)?;
                doc.blocks = before;
                copy.map(|(copy, _)| copy)
            };
            (
                Ok(copy
                    .map_err(Error::Document)?
                    .ok_or(Error::NothingToCommit)?),
                false,
            )
        } else if request["since"].is_string() && !pdf {
            let from = commit(&request["since"])?;
            let marked = crate::points::export(&files, &mut doc, request["bracketed"] == true)?;
            let stamp = self.stamp(id)?;
            since = json!({"from": from.to_string(), "who": stamp.who, "date": stamp.date});
            let old = self.sent(from)?.blocks;
            let copy = if writer {
                formats::odt::write(&doc.blocks, &doc.page, &talk, Some((&old, &stamp)))
            } else {
                self.word(
                    id,
                    Some((&old, Some(stamp), BTreeMap::new())),
                    &doc,
                    &talk,
                    template,
                )?
                .map(|(copy, _)| copy)
            };
            let copy = copy.map_err(Error::Document)?;
            (Ok(copy.ok_or(Error::NothingToCommit)?), marked)
        } else if columns.is_object() {
            doc = crate::points::columns(&files, &doc, columns)?;
            let fr = columns["fr"] == true;
            doc.page = Page {
                landscape: true,
                margins: [1080, 720, 1080, 720],
                text: 20,
                ..Page::default()
            };
            doc.page.header[0] = if fr {
                "Tableau des positions"
            } else {
                "Positions for review"
            }
            .into();
            doc.page.footer[0] = if fr {
                "Entre crochets : points ouverts"
            } else {
                "Brackets mark open points"
            }
            .into();
            doc.page.footer[2] = "{page} / {pages}".into();
            // The first column holds only an eight-character reference.
            let available = doc.page.size().0 - doc.page.margins[1] - doc.page.margins[3];
            for row in &mut doc.blocks[0].rows {
                let count = row.len() as u16;
                let reference = 1280.min(available / (count + 1));
                let body = (available - reference) / (count - 1);
                for (i, cell) in row.iter_mut().enumerate() {
                    cell.layout.column = Some(if i == 0 { reference } else { body });
                }
            }
            let copy = match pdf {
                true => formats::pdf::write_language(
                    &mut layout(&doc),
                    &doc.title,
                    request["language"].as_str().unwrap_or_default(),
                )
                .ok_or(formats::Error::Unreadable),
                false => formats::export::table(&doc.blocks, &doc.page),
            };
            (copy, true)
        } else {
            let marked = crate::points::export(&files, &mut doc, request["bracketed"] == true)?;
            let copy = match pdf {
                true => formats::pdf::write_language(
                    &mut layout(&doc),
                    &doc.title,
                    request["language"].as_str().unwrap_or_default(),
                )
                .ok_or(formats::Error::Unreadable),
                false if writer => writer_copy(&doc, &talk),
                false => (self.word(id, None, &doc, &talk, template)?)
                    .and_then(|(copy, _)| copy.ok_or(formats::Error::Unreadable)),
            };
            (copy, marked)
        };
        let file = bytes.map_err(Error::Document)?;
        let mut receipt = json!({"commit":id.to_string(),"sha256":hash(&file),"format":if pdf { "pdf" } else if writer {"odt"} else { "docx" },"clean":!marked,"lines":doc.lines()});
        if columns.is_object() {
            receipt["columns"] = columns.clone();
        }
        if since.is_object() {
            receipt["tracked"] = since;
        }
        if !template.is_empty() {
            // When the copy comes back, its look is not that of the project.
            receipt["template"] = json!(true);
        }
        self.store
            .receipt(receipt.to_string().into_bytes(), &who(request)?)?;
        Ok(file)
    }

    /// The first commit before this one, and the Word file that it began with.
    fn begun(&self, id: Id) -> Result<(Id, Option<Vec<u8>>)> {
        let mut root = id;
        while let Some(parent) = self.store.commit_at(root)?.parents.first() {
            root = *parent;
        }
        let file = self.store.file(root, &format!("{ONCE}/original.docx"))?;
        Ok((root, file))
    }

    /// A Word copy that keeps what it can of the document that the project began with.
    fn word(
        &self,
        id: Id,
        earlier: formats::export::Earlier,
        doc: &Document,
        talk: &[formats::Remark],
        template: &[u8],
    ) -> Result<WordCopy> {
        if !template.is_empty() {
            let copy =
                formats::export::from_template(earlier, &doc.blocks, &doc.page, talk, template);
            return match copy {
                Ok(copy) => Ok(Ok((copy, None))),
                Err(_) => Err(Error::Unknown("template".into())),
            };
        }
        let (root, file) = self.begun(id)?;
        let Some(file) = file else {
            let copy = match earlier {
                Some((old, stamp, edits)) => {
                    formats::export::tracked_with(old, &doc.blocks, &doc.page, stamp, talk, edits)
                }
                None => formats::export::commented(&doc.blocks, &doc.page, talk).map(Some),
            };
            return Ok(copy.map(|copy| (copy, None)));
        };
        let original = Document::read(&self.store.files(root)?)?;
        let source = formats::export::Source {
            file,
            blocks: original.blocks,
            page: original.page,
        };
        let copy = formats::export::from_original(earlier, &doc.blocks, &doc.page, talk, &source);
        Ok(copy.map(|(copy, tally)| (copy, Some((tally, source.file)))))
    }

    /// What a Word copy would keep of the original file, and what the import had to leave out
    /// that the copy does not have either. Nothing is written.
    fn rehearse(&self, request: &Value, template: &[u8]) -> Result<Value> {
        let id = match &request["commit"] {
            Value::Null => self.head(text(request, "branch")?)?,
            id => commit(id)?,
        };
        let files = self.store.files(id)?;
        let mut doc = Document::read(&files)?;
        self.fill(&mut doc)?;
        let talk = match request["comments"] == true {
            true => crate::comments::remarks(&files, &doc, false, false)?.0,
            false => Vec::new(),
        };
        crate::points::export(&files, &mut doc, true)?;
        let old = match &request["since"] {
            Value::Null => None,
            from => Some(self.sent(commit(from)?)?.blocks),
        };
        let earlier = match &old {
            Some(old) => Some((&old[..], Some(self.stamp(id)?), BTreeMap::new())),
            None => None,
        };
        let (copy, kept) =
            (self.word(id, earlier, &doc, &talk, template)?).map_err(Error::Document)?;
        let read = |file: &[u8]| docx::read(file).map(|word| word.found);
        if !template.is_empty() {
            // The look of the original goes with the choice of a template. The rest is named.
            let look = "effects frames tabs flow styles columns cells spacing shades paper headers";
            let before = self.begun(id)?.1;
            let before = before.map_or(Ok(BTreeSet::new()), |file| read(&file));
            let after = copy.map_or(Ok(BTreeSet::new()), |file| read(&file));
            let after = after.map_err(Error::Document)?;
            let lost: Vec<_> = (before.map_err(Error::Document)?.into_iter())
                .filter(|kind| !after.contains(kind) && !look.split(' ').any(|l| l == *kind))
                .collect();
            return Ok(json!({"template": true, "lost": lost}));
        }
        let (Some(copy), Some((tally, original))) = (copy, kept) else {
            return Ok(json!({"original": false}));
        };
        let after = read(&copy).map_err(Error::Document)?;
        let before = read(&original).map_err(Error::Document)?;
        let mut lost: BTreeSet<_> = before.difference(&after).copied().collect();
        if tally.simplified_picture {
            lost.insert("inline");
        }
        // Some of them can work in the copy, and others not.
        for (kind, count) in ["fields", "bookmarks"].into_iter().zip(tally.settled) {
            if count > 0 {
                lost.insert(kind);
            }
        }
        Ok(
            json!({"original": true, "kept": tally.kept, "shaped": tally.shaped,
            "made": tally.made, "lost": lost}),
        )
    }

    /// The text of a commit as a reader received it, with its open points in brackets.
    fn sent(&self, id: Id) -> Result<Document> {
        let files = self.store.files(id)?;
        let mut doc = Document::read(&files)?;
        crate::points::export(&files, &mut doc, true)?;
        self.fill(&mut doc)?;
        Ok(doc)
    }

    /// A text as a file of this kind gives it back, before anybody has changed it. Nothing for the
    /// kinds that DocGit only reads: their formatting is not that of the text.
    fn given_back(&self, id: Id, doc: &Document, name: &str) -> Result<GivenBack> {
        if formats::other::ending(name).is_some() || plain(name) {
            return Ok(None);
        }
        let mut doc = doc.with(doc.blocks.clone());
        self.fill(&mut doc)?;
        let read = if markdown(name) {
            formats::markdown::write(&doc.blocks).and_then(|file| formats::markdown::read(&file))
        } else if odt(name) {
            writer_copy(&doc, &[]).and_then(|file| formats::odt::read(&file))
        } else {
            (self.word(id, None, &doc, &[], &[])?)
                .and_then(|(copy, _)| copy.ok_or(formats::Error::Unreadable))
                .and_then(|file| docx::read(&file))
        };
        // A text that cannot be written was not sent like this. It is compared as it is.
        let same = |word: &Word| {
            let lines = doc.lines();
            word.lines.iter().eq(lines.iter().map(|(_, line)| line))
        };
        Ok(Some(match read {
            Ok(word) if same(&word) => (word.blocks, word.page),
            _ => (doc.blocks, doc.page),
        }))
    }

    /// Bring the pictures of a document that is about to be written as a file.
    fn fill(&self, doc: &mut Document) -> Result<()> {
        for block in &mut doc.blocks {
            if let Style::Object(object) = &mut block.style
                && let Some(name) = &object.xml
            {
                let id = Id::parse(name).ok_or(Error::Unsupported)?;
                object.bytes = Bytes(Some(Arc::new(self.store.asset(id)?)));
            }
        }
        for picture in doc.pictures_mut() {
            let id = Id::parse(&picture.asset).ok_or(Error::Unsupported)?;
            picture.bytes = Bytes(Some(Arc::new(self.store.asset(id)?)));
        }
        Ok(())
    }

    /// Copied from another project, a picture has to come first.
    fn owns<'a>(&self, all: impl Iterator<Item = &'a Picture>, before: &Files) -> Result<()> {
        for picture in all {
            if !before.contains_key(&format!("assets/{}", picture.asset))
                && !self.store.has(commit(&json!(picture.asset))?)?
            {
                return Err(Error::Unknown("picture".into()));
            }
        }
        Ok(())
    }

    /// Who is named beside the tracked changes of a copy, and when. Word keeps no seconds.
    fn stamp(&self, id: Id) -> Result<Stamp> {
        let author = self.store.commit_at(id)?.author;
        Ok(Stamp {
            date: author.local(),
            who: author.name,
        })
    }

    /// What a copy with tracked changes would show, and what it cannot track.
    fn tracking(&self, request: &Value) -> Result<Value> {
        let to = commit(&request["commit"])?;
        let from = commit(&request["since"])?;
        let old = self.sent(from)?;
        let new = self.sent(to)?;
        let changes = changes(Some(&old), &new);
        let words: HashMap<&str, String> = (new.blocks.iter())
            .flat_map(|b| std::iter::once(b).chain(b.rows.iter().flatten()))
            .map(|b| {
                let text = leaves([b]).map(Block::bare).collect::<Vec<_>>();
                (b.id.as_str(), text.join(" · "))
            })
            .collect();
        let mut untracked = Vec::new();
        if old.page != new.page {
            untracked.push(json!({"what": "page", "text": "", "count": 1}));
        }
        let mut tracked = 0;
        for change in &changes {
            let json = change.json();
            let text = words.get(change.id.as_str());
            let text = text.map(|t| t.chars().take(80).collect::<String>());
            tracked +=
                usize::from(change.moved || change.runs.iter().any(|(kind, _)| *kind != "same"));
            for (what, there) in [
                ("moved", change.moved),
                ("style", json["was"].is_object()),
                ("marks", json["marks"].is_array()),
            ] {
                if there {
                    untracked.push(json!({"what": what, "text": text, "count": change.count}));
                }
            }
        }
        Ok(json!({"tracked": tracked, "untracked": untracked, "who": self.stamp(to)?.who}))
    }

    /// Our own tracked changes come back in a returned file. They are not its author's.
    fn own(&self, new: &mut Received) -> Result<Option<Id>> {
        if new.word.rejected.is_none() {
            return Ok(None);
        }
        let stamp = |who: &Value, date: &Value| {
            Some(Stamp {
                who: who.as_str()?.to_owned(),
                date: date.as_str()?.to_owned(),
            })
        };
        let mut signed = None;
        let mut versions = BTreeSet::new();
        for entry in self.store.receipts()? {
            let Some(bytes) = entry? else { continue };
            let Ok(record) = serde_json::from_slice::<Value>(&bytes) else {
                continue;
            };
            let mark = &record["tracked"];
            // The changes since a version are part of what was sent. A suggestion is not: one
            // that is still pending in the file was neither accepted nor made by its author.
            let taken = mark["suggestion"].is_null();
            let stamps: Vec<_> = match mark["stamps"].as_array() {
                Some(all) => all.iter().filter_map(|s| stamp(&s[0], &s[1])).collect(),
                None => stamp(&mark["who"], &mark["date"]).into_iter().collect(),
            };
            if stamps.is_empty() {
                continue;
            }
            let ours = Some(docx::Ours {
                stamps: &stamps,
                taken,
            });
            let word = match odt(&new.name) {
                true => formats::odt::read_after(&new.file, ours),
                // Such a file is not one that DocGit wrote.
                false if formats::other::ending(&new.name).is_some() => return Ok(None),
                false => docx::read_after(&new.file, ours),
            }
            .map_err(Error::Document)?;
            let start = word.rejected.as_ref().unwrap_or(&word.lines);
            let lines = record["lines"].as_array().into_iter().flatten();
            if lines
                .map(|pair| pair[1].as_str())
                .eq(start.iter().map(|l| Some(l.as_str())))
            {
                new.word = word;
                return Ok(None);
            }
            // Its author also changed words without tracking them, so the texts differ. The
            // signature and the second of a change still say that it is ours.
            if (&word.lines, &word.rejected) != (&new.word.lines, &new.word.rejected) {
                versions.extend(commit(&record["commit"]));
                signed.get_or_insert(word);
            }
        }
        if let Some(word) = signed {
            new.word = word;
        }
        // The same signature in copies of two versions does not say which one it was.
        Ok(versions.first().copied().filter(|_| versions.len() == 1))
    }

    pub fn ordinary_odt(&self, branch: &str) -> Result<Vec<u8>> {
        let files = self.store.current(branch)?;
        let mut doc = Document::read(&files)?;
        self.fill(&mut doc)?;
        let talk = crate::comments::remarks(&files, &doc, true, false)?.0;
        writer_copy(&doc, &talk).map_err(Error::Document)
    }

    /// The text on screen as an ordinary file, for a document edited without a project.
    /// The writers read their file again, and refuse what it cannot hold.
    pub fn ordinary(&self, branch: &str, format: &str) -> Result<Vec<u8>> {
        let files = self.store.current(branch)?;
        let mut doc = Document::read(&files)?;
        self.fill(&mut doc)?;
        let talk = crate::comments::remarks(&files, &doc, true, false)?.0;
        let written = match format {
            // These have no pages and no comments.
            "md" | "txt" if doc.page != Page::default() || !talk.is_empty() => {
                Err(formats::Error::Unreadable)
            }
            "md" => formats::markdown::write(&doc.blocks),
            "txt" => formats::text::write(&doc.blocks),
            // Saved over the file it came from, it keeps what nobody changed there.
            _ => (self.word(self.head(branch)?, None, &doc, &talk, &[])?)
                .and_then(|(copy, _)| copy.ok_or(formats::Error::Unreadable)),
        };
        written.map_err(Error::Document)
    }

    fn answer(&mut self, request: &Value, file: &[u8]) -> Result<Value> {
        // A preview is valid for one step only. These read, and the pane beside the text can ask
        // for them while the person looks at the preview.
        let reads = [
            "points", "differ", "origin", "table", "words", "arrange", "context",
        ]
        .contains(&text(request, "do")?);
        let candidate = if reads { None } else { self.candidate.take() };
        let mut branch = request["branch"].as_str().unwrap_or("main").to_owned();
        match text(request, "do")? {
            "points" => return crate::points::list(&self.store, self.head(&branch)?),
            "differ" => return crate::points::compare(&self.store),
            "origin" => {
                return crate::points::origin(
                    &self.store,
                    self.head(&branch)?,
                    text(request, "block")?,
                );
            }
            "table" => {
                let (docs, columns, at) = self.columns(request)?;
                let mut answer = crate::table::describe(&docs, &columns)?;
                answer["at"] = json!(at);
                return Ok(answer);
            }
            "words" => return crate::table::runs(request),
            "context" => return self.context(request),
            // A document becomes Markdown as it arrives. The file itself is not kept.
            "attach" => {
                let answer = self.attach(request, file)?;
                let mut state = self.state(&branch)?;
                state["attached"] = answer;
                return Ok(state);
            }
            "detach" => {
                let edits = crate::context::without(&self.store.context()?, &request["ids"])?;
                self.store.set_context(&edits, &who(request)?)?;
            }
            "index" => {
                let who = who(request)?;
                let by = text(request, "by")?.trim();
                if by.is_empty() || by.len() > 200 || by.contains(char::is_control) {
                    return Err(Error::InvalidName("by".into()));
                }
                let files = self.store.context()?;
                let edits = crate::context::index(&files, request, by, who.time)?;
                self.store.set_context(&edits, &who)?;
            }
            // How the table is arranged and what is chosen in it, until it is committed.
            "arrange" => {
                if let Some(table) = request.get("table") {
                    let data = (!table.is_null()).then(|| table.to_string().into_bytes());
                    if data.as_ref().is_some_and(|d| d.len() > LIMIT) {
                        return Err(Error::TooLarge);
                    }
                    self.store.set_note(data.as_deref())?;
                }
                let kept = self.store.note()?;
                let kept = kept.and_then(|data| serde_json::from_slice::<Value>(&data).ok());
                return Ok(json!({"table": kept}));
            }
            "settle" => {
                branch = self.settle(request)?;
            }
            "negotiate" => {
                self.negotiation = None;
                let (preview, result) =
                    crate::points::preview(&self.store, &branch, request, &who(request)?, LIMIT)?;
                self.negotiation = Some(preview);
                return Ok(result);
            }
            "finish" => {
                let preview = self
                    .negotiation
                    .take()
                    .ok_or_else(|| Error::Moved(branch.clone()))?;
                preview.finish(&mut self.store, &branch, request, &who(request)?)?;
            }
            "cleanup" => {
                let result = self.store.maintain(request, &who(request)?)?;
                if result["removed"].is_number() {
                    self.candidate = None;
                    self.joining = None;
                    self.received = None;
                    self.negotiation = None;
                }
                return Ok(result);
            }
            "state" => {}
            "save" => {
                let before = self.store.current(&branch)?;
                let next = Document::read(&before)?.edited(&request["doc"], LIMIT)?;
                self.owns(next.pictures(), &before)?;
                for block in &next.blocks {
                    if let Style::Object(object) = &block.style
                        && let Some(name) = &object.xml
                        && !before.contains_key(&format!("assets/{name}"))
                    {
                        let data = self
                            .store
                            .asset(Id::parse(name).ok_or(Error::Unsupported)?)?;
                        formats::objects::checked(&data, object.kind, &block.text)
                            .ok_or(Error::Unsupported)?;
                    }
                }
                let discussed = before
                    .keys()
                    .any(|k| k.starts_with(crate::comments::FOLDER));
                let committed = || self.store.files(self.head(&branch)?);
                let edits = follow(&before, &next, committed)?;
                self.store.save(&branch, &edits)?;
                let uncommitted = !self.store.working(&branch)?.is_empty();
                let changes = self.typed(&branch, &next)?;
                let mut answer = json!({"uncommitted": uncommitted, "changes": changes});
                if discussed {
                    let files = self.store.current(&branch)?;
                    answer["comments"] = json!(crate::comments::list(&files, &next)?);
                }
                return Ok(answer);
            }
            "discuss" => {
                let before = self.store.current(&branch)?;
                let doc = Document::read(&before)?;
                let head = self.head(&branch)?.to_string();
                if let Some(change) = request.get("change")
                    && (!self.typed(&branch, &doc)?.contains(change)
                        || request["places"][0]["block"] != change["id"])
                {
                    return Err(Error::Moved(branch));
                }
                let old = match request.get("change") {
                    Some(_) => Some(Document::read(&self.store.files(self.head(&branch)?)?)?),
                    None => None,
                };
                let edits = if request["act"] == "back" {
                    crate::comments::put_back(&before, request)?
                } else {
                    let who = who(request)?;
                    crate::comments::discuss(&before, &doc, old.as_ref(), request, &who, head)?
                };
                self.store.save(&branch, &edits)?;
                let files = self.store.current(&branch)?;
                return Ok(json!({
                    "uncommitted": !self.store.working(&branch)?.is_empty(),
                    "changes": self.typed(&branch, &doc)?,
                    "comments": crate::comments::list(&files, &doc)?,
                    "step": crate::comments::step(&before, &edits),
                }));
            }
            "page" => {
                let before = self.store.current(&branch)?;
                let mut next = Document::read(&before)?;
                next.page = Page::parse(&request["page"]).ok_or(Error::Unsupported)?;
                self.owns(next.page.pictures(), &before)?;
                self.store.save(&branch, &next.edits(&before))?;
            }
            "picture" => {
                let picture = Picture::new(file.to_vec(), None, "");
                let picture = picture.ok_or(Error::Document(formats::Error::Unreadable))?;
                self.store.keep(file)?;
                return Ok(Value::Object(picture.json()));
            }
            "fonts" => return Ok(json!({"fonts": crate::fonts::names()})),
            "pages" => {
                let mut doc = match request["commit"].is_string() {
                    true => Document::read(&self.store.files(commit(&request["commit"])?)?)?,
                    false => Document::read(&self.store.current(&branch)?)?,
                };
                // What the page is about to save can be looked at first.
                if request["page"].is_object() {
                    doc.page = Page::parse(&request["page"]).ok_or(Error::Unsupported)?;
                }
                let mut answer = layout(&doc).json();
                answer["page"] = doc.page.json();
                return Ok(answer);
            }
            "prepare" => {
                let next = self.store.candidate(&branch, &[])?;
                let (changes, discussed) = self.changes(&branch, &next)?;
                self.candidate = Some(next);
                let mut answer = json!({"changes": changes});
                if discussed > 0 {
                    answer["discussed"] = json!(discussed);
                }
                if request["select"] == true {
                    let head = self.head(&branch)?;
                    let before = Document::read(&self.store.files(head)?)?;
                    let after = Document::read(&self.store.current(&branch)?)?;
                    answer["head"] = json!(head.to_string());
                    answer["common"] = json!(common(&before, &after));
                }
                return Ok(answer);
            }
            "commit" => {
                let mut next = candidate.ok_or_else(|| Error::Moved(branch.clone()))?;
                if !next.matches(&branch, self.head(&branch)?) {
                    return Err(Error::Moved(branch));
                }
                if let Some(skip) = request["exclude"].as_array().filter(|a| !a.is_empty()) {
                    if request["head"] != self.head(&branch)?.to_string() {
                        return Err(Error::Moved(branch));
                    }
                    next = crate::points::partial(&self.store, &branch, &next, skip)?;
                }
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
            action @ ("undo" | "redo") => {
                let (undo, redo) = self.actions()?;
                let last = if action == "undo" {
                    let last = undo.ok_or(Error::CannotUndo(0))?;
                    self.store.undo(last.id, &who(request)?)?;
                    last
                } else {
                    let last = redo.ok_or(Error::CannotUndo(0))?;
                    self.store.redo(last.id, &who(request)?, &last.kind)?;
                    last
                };
                let head = format!("refs/heads/{branch}");
                if last.kind == "rename" && last.moves.iter().any(|m| m.name == head) {
                    branch = short(&last).to_owned();
                }
            }
            "read" => {
                // A version, or what is not committed yet on another branch.
                let side = match request["at"].is_object() {
                    true => &request["at"],
                    false => request,
                };
                let old = match side["commit"].is_null() {
                    true => self.side(side)?.ok_or(Error::Unsupported)?,
                    false => Document::read(&self.store.files(commit(&side["commit"])?)?)?,
                };
                return Ok(json!({"doc": old.json()}));
            }
            "map" => return self.map(),
            "snapshot" => {
                let files = self.store.files(commit(&request["commit"])?)?;
                let doc = Document::read(&files)?;
                match text(request, "kind")? {
                    "minutes" => return crate::points::minutes(&files, &doc),
                    "preflight" => {
                        let threads = crate::comments::list(&files, &doc)?;
                        let open = threads.iter().filter(|t| t["state"] == "open");
                        let suggestions = open.clone().filter(|t| t["instead"].is_string()).count();
                        let lost = crate::comments::remarks(&files, &doc, false, false)?.1;
                        let objects: BTreeSet<_> = doc
                            .blocks
                            .iter()
                            .filter_map(|b| {
                                let Style::Object(o) = &b.style else {
                                    return None;
                                };
                                Some(match (o.kind, o.xml.is_some()) {
                                    ("equation", true) => "math",
                                    ("box", true) => "textbox",
                                    ("drawing", true) => "shape",
                                    _ => o.kind,
                                })
                            })
                            .collect();
                        let missing: Vec<_> = doc
                            .pictures()
                            .enumerate()
                            .filter_map(|(i, p)| p.alt.trim().is_empty().then_some(i + 1))
                            .collect();
                        return Ok(json!({"open":open.count(),"suggestions":suggestions,
                            "objects":objects,"lost":lost,"missingAlt":missing}));
                    }
                    "passages" => {
                        let query = request["query"].as_str().unwrap_or("").to_lowercase();
                        let mut rows = Vec::new();
                        for (index, block) in leaves(&doc.blocks).enumerate() {
                            for item in std::iter::once(block).chain(&block.notes) {
                                let words = item.bare();
                                if !query.is_empty() && !words.to_lowercase().contains(&query) {
                                    continue;
                                }
                                rows.push(json!({"id":item.id, "text":words,"position":index+1,"note":item.id!=block.id}));
                            }
                        }
                        return Ok(json!({"rows":rows}));
                    }
                    _ => return Err(Error::Unsupported),
                }
            }
            "tracking" => return self.tracking(request),
            "rehearse" => return self.rehearse(request, file),
            "losses" => {
                let files = self.store.files(commit(&request["commit"])?)?;
                let mut doc = Document::read(&files)?;
                crate::points::export(&files, &mut doc, true)?;
                let markdown = request["format"] == "md";
                let (_, found) = formats::text::copy(&doc.blocks, &doc.page, markdown)
                    .map_err(Error::Document)?;
                return Ok(json!({"found": found}));
            }
            "compare" => {
                let from = self.side(&request["from"])?;
                let to = self.side(&request["to"])?.ok_or(Error::Unsupported)?;
                let mut answer = json!({"changes": differences(from.as_ref(), &to)});
                if let Some(from) = from.filter(|_| request["select"] == true) {
                    answer["common"] = json!(common(&from, &to));
                }
                return Ok(answer);
            }
            "about" => return self.about(&request["from"], &request["to"]),
            // A new branch at the first side, with a commit of what was chosen from the second.
            "choose" => {
                let from = match request["from"]["branch"].as_str() {
                    Some(branch) => self.head(branch)?,
                    None => commit(&request["from"]["commit"])?,
                };
                let whole = match request["to"]["branch"].as_str() {
                    Some(branch) => self.store.current(branch)?,
                    None => self.store.files(commit(&request["to"]["commit"])?)?,
                };
                let who = who(request)?;
                let name = text(request, "name")?;
                let message = text(request, "message")?.trim();
                if message.is_empty() {
                    return Err(Error::InvalidName("message".into()));
                }
                let skip = request["exclude"].as_array().map_or(&[][..], Vec::as_slice);
                let base = self.store.files(from)?;
                let files = crate::points::chosen(&base, &whole, skip)?;
                if files == base {
                    return Err(Error::NothingToCommit);
                }
                let versions = vec![(files, format!("{message}\n"))];
                self.store
                    .series("branch", name, from, versions, &who, &who)?;
                branch = name.to_owned();
            }
            action @ ("series" | "add") => {
                // One file for the table starts at any version. The others follow a branch.
                let one = action == "add";
                let from = match one {
                    true => commit(&request["from"])?,
                    false => self.head(&branch)?,
                };
                if !one && request["head"] != from.to_string() {
                    return Err(Error::Moved(branch));
                }
                // A file that the project already has needs no second branch.
                if one && let Some(id) = self.known(&hash(file))? {
                    return Ok(json!({"already": id.to_string()}));
                }
                let who = who(request)?;
                let mut author = who.clone();
                author.name = text(request, "source")?.trim().into();
                let mut ids = Ids::new(text(request, "seed")?)?;
                let mut previous = Document::read(&self.store.files(from)?)?;
                let mut versions = Vec::new();
                let mut told = Value::Null;
                let mut data = file;
                let mut seen = BTreeSet::new();
                let entries = match one {
                    true => {
                        let mut entry = request.clone();
                        entry["size"] = json!(file.len());
                        vec![entry]
                    }
                    false => (request["versions"].as_array().cloned()).ok_or(Error::Unsupported)?,
                };
                if file.len() > 40 << 20 || entries.len() > 100 {
                    return Err(Error::TooLarge);
                }
                for entry in &entries {
                    let n = entry["size"]
                        .as_u64()
                        .and_then(|n| usize::try_from(n).ok())
                        .ok_or(Error::Unsupported)?;
                    let (part, rest) = data.split_at_checked(n).ok_or(Error::Unsupported)?;
                    data = rest;
                    if !seen.insert(hash(part)) {
                        return Err(Error::NothingToCommit);
                    }
                    let new = received(entry, part)?;
                    told = received::describe(&new.word);
                    let matched =
                        received::review(&new.word, &previous, None, &Answers::default(), &mut ids)
                            .ok_or(Error::Unsupported)?;
                    // Each file supplies its own formatting and pictures. Only reuse
                    // line identities that the comparison could establish.
                    let mut doc = Document::found(&previous.title, &new.word.blocks, &mut ids);
                    doc.page = new.word.page.clone();
                    let mut names = matched.lines.iter();
                    for block in &mut doc.blocks {
                        if block.style == Style::Table {
                            for cell in block.rows.iter_mut().flatten() {
                                cell.id = names.next().ok_or(Error::Unsupported)?.clone();
                            }
                        } else {
                            block.id = names.next().ok_or(Error::Unsupported)?.clone();
                        }
                    }
                    let mut files = doc.files();
                    crate::comments::arrive(
                        &mut files,
                        &Files::new(),
                        &new.word,
                        &matched.lines,
                        "",
                        &who,
                    )?;
                    new.keep(&mut files, json!({"series":true,"unanswered":matched.open}));
                    versions.push((files, format!("{}\n\n{IMPORT}\n", new.name)));
                    previous = doc;
                }
                if !data.is_empty() {
                    return Err(Error::Unsupported);
                }
                self.store.series(
                    "import",
                    text(request, "onto")?,
                    from,
                    versions,
                    &author,
                    &who,
                )?;
                if one {
                    // What the reading left out must not go unnoticed.
                    let mut state = self.state(&branch)?;
                    state["read"] = told;
                    return Ok(state);
                }
            }
            "receive" => {
                self.received = None;
                let mut new = received(request, file)?;
                let digest = hash(file);
                for record in self.store.receipts()? {
                    if let Some(data) = record?
                        && let Ok(entry) = serde_json::from_slice::<Value>(&data)
                        && entry["sha256"] == digest
                        && !entry["tracked"]["suggestion"].is_null()
                    {
                        return Ok(json!({"already":entry["commit"]}));
                    }
                }
                let signed = self.own(&mut new)?;
                let mut answer = received::describe(&new.word);
                if let Some(id) = self.known(&digest)? {
                    return Ok(json!({"already": id.to_string()}));
                }
                let (mut from, mut reason) = self.origin(&branch, &new.word, &digest)?;
                if from.is_none()
                    && let Some(id) = signed.filter(|id| self.store.commit_at(*id).is_ok())
                {
                    (from, reason) = (Some(id), "signed");
                }
                answer["from"] = json!(from.map(|id| id.to_string()));
                answer["reason"] = json!(reason);
                answer["sha256"] = json!(digest);
                answer["sources"] = json!(self.sources()?);
                self.received = Some(new);
                return Ok(answer);
            }
            "outline" => {
                let base = Document::read(&self.store.files(commit(&request["from"])?)?)?;
                let new = self
                    .received
                    .as_mut()
                    .ok_or_else(|| Error::Unknown("file".into()))?;
                new.candidate = None;
                return Ok(crate::contribution::outline(&base, &new.word.blocks));
            }
            "review" => return self.review(request),
            "join" if request["confirm"] == true => {
                let (copy, suffix, plan) =
                    (self.joining.take()).ok_or_else(|| Error::Moved(branch.clone()))?;
                self.store.join(&copy, &suffix, &plan, &who(request)?)?;
            }
            "join" => {
                self.joining = None;
                let copy = Copy::read(file)?;
                let suffix = text(request, "suffix")?.to_owned();
                let plan = self.store.joining(&copy, &suffix)?;
                let mut branches = Vec::new();
                let texts = self.store.arriving(&copy, &plan)?;
                for (new, (last, files)) in plan.branches.iter().zip(texts) {
                    // A text that this version cannot read must not arrive.
                    Document::read(&files)?;
                    branches.push(json!({
                        "from": new.from,
                        "name": new.name,
                        "commits": new.commits,
                        "uncommitted": new.uncommitted,
                        "who": last.committer.name,
                        "time": last.committer.time,
                    }));
                }
                let tags = plan.tags.iter();
                let answer = json!({
                    "branches": branches,
                    "tags": tags.map(|t| json!({"from": t.from, "name": t.name})).collect::<Vec<_>>(),
                    "known": plan.known,
                    "exports": plan.exports,
                    "context": plan.context,
                });
                self.joining = (!plan.is_empty()).then_some((copy, suffix, plan));
                return Ok(answer);
            }
            "forget" => {
                self.joining = None;
                self.received = None;
                return Ok(json!({}));
            }
            action @ ("import" | "contribute") => {
                let missing = || Error::Moved(branch.clone());
                let new = self.received.as_ref().ok_or_else(missing)?;

                let who = who(request)?;
                let mut author = who.clone();
                author.name = text(request, "source")?.trim().to_owned();
                let message = text(request, "message")?.trim();
                if message.is_empty() {
                    return Err(Error::InvalidName("message".into()));
                }
                let name = text(request, "onto")?;
                let id = if action == "contribute" {
                    let from = commit(&request["from"])?;
                    let base = Document::read(&self.store.files(from)?)?;
                    let mut ids = Ids::new(text(request, "seed")?)?;
                    let raw = Document::found(&base.title, &new.word.blocks, &mut ids);
                    let placed =
                        crate::contribution::placed(base, &raw, &request["placements"], LIMIT)?;
                    let mut files = raw.files();
                    new.keep(&mut files,json!({"from":from.to_string(),"reason":"contribution","placements":request["placements"]}));
                    let first = self.store.arrival(None, from, &files)?;
                    let mut assembled = placed.files();
                    let base = self.store.files(from)?;
                    crate::comments::copy(&base, &mut assembled);
                    let lines: Vec<_> = raw.lines().iter().map(|l| l.0.to_owned()).collect();
                    crate::comments::arrive(
                        &mut assembled,
                        &base,
                        &new.word,
                        &lines,
                        &from.to_string(),
                        &author,
                    )?;
                    let sent = Document::read(&self.store.files(from)?)?;
                    crate::points::positions(&sent, &placed, None, &mut assembled)?;
                    let mut next = self.store.arrival(None, from, &assembled)?;
                    let received = text(request, "receivedMessage")?.trim();
                    if received.is_empty() {
                        return Err(Error::InvalidName("message".into()));
                    }
                    next.precede(first, &author, &who, &format!("{received}\n\n{IMPORT}\n"))?;
                    self.store.import(
                        &next,
                        name,
                        &author,
                        &who,
                        &format!("{message}\n\nDocGit-Kind: placement\n"),
                    )?
                } else {
                    let next = new.candidate.as_ref().ok_or_else(missing)?;
                    let message = format!("{message}\n\n{IMPORT}\n");
                    self.store.import(next, name, &author, &who, &message)?
                };
                self.received = None;
                let mut state = self.state(&branch)?;
                state["imported"] = json!(id.to_string());
                return Ok(state);
            }
            "verify" => return Ok(json!({"damaged": self.store.verify()?.len()})),
            other => return Err(Error::Unknown(other.to_owned())),
        }
        self.state(&branch)
    }

    /// The documents beside the text: all of them, one, or the passages that answer a question.
    fn context(&self, request: &Value) -> Result<Value> {
        let files = self.store.context()?;
        match request["act"].as_str().unwrap_or("list") {
            "list" => crate::context::list(&files),
            "read" => crate::context::whole(&files, text(request, "id")?),
            "find" => {
                let most = request["most"].as_u64().unwrap_or(12) as usize;
                crate::context::find(&files, text(request, "query")?, &request["ids"], most)
            }
            _ => Err(Error::Unsupported),
        }
    }

    fn attach(&mut self, request: &Value, file: &[u8]) -> Result<Value> {
        let who = who(request)?;
        let new = received(request, file)?;
        let mut found = new.word.found.clone();
        // Markdown and plain text stay as they are, so nothing of them can be lost.
        let markdown = if markdown(&new.name) || plain(&new.name) {
            found.clear();
            let text = String::from_utf8(file.to_vec())
                .map_err(|_| Error::Document(formats::Error::Unreadable))?;
            let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
            text.replace("\r\n", "\n").replace('\r', "\n")
        } else {
            let copy = formats::text::copy(&new.word.blocks, &new.word.page, true);
            let (data, lost) = copy.map_err(Error::Document)?;
            found.extend(lost);
            String::from_utf8(data).map_err(|_| Error::Unsupported)?
        };
        if markdown.trim().is_empty() {
            return Err(Error::Unknown("contextEmpty".into()));
        }
        if markdown.len() > LIMIT {
            return Err(Error::TooLarge);
        }
        let files = self.store.context()?;
        let replaced = request["replace"].as_str();
        crate::context::admit(&crate::context::read(&files)?, replaced, &markdown)?;
        let id = match replaced {
            Some(id) => id.to_owned(),
            None => {
                let mut ids = Ids::new(text(request, "seed")?)?;
                let mut id = ids.fresh();
                while files.contains_key(&crate::context::path(&id)) {
                    id = ids.fresh();
                }
                id
            }
        };
        let about = json!({
            "name": new.name,
            "who": who.name,
            "time": who.time,
            "found": found,
            "tracked": new.word.rejected.is_some(),
            "comments": new.word.remarks.len(),
        });
        let whole = crate::context::document(about, markdown);
        let edits = Edits::from([(
            crate::context::path(&id),
            Some(format!("{whole}\n").into_bytes()),
        )]);
        self.store.set_context(&edits, &who)?;
        // Only the new one is described. The others did not change.
        let files = edits
            .into_iter()
            .filter_map(|(path, data)| Some((path, data?)));
        let mut answer = crate::context::whole(&files.collect(), &id)?;
        answer["markdown"].take();
        Ok(answer)
    }

    /// The versions of a table, as they are asked for, and the commit of each one.
    #[allow(clippy::type_complexity)]
    fn columns(&self, request: &Value) -> Result<(Vec<Document>, Vec<Value>, Vec<Value>)> {
        let columns = request["columns"].as_array().ok_or(Error::Unsupported)?;
        crate::table::check(columns)?;
        let mut docs = Vec::new();
        let mut at = Vec::new();
        for column in columns {
            let side = &column["at"];
            docs.push(self.side(side)?.ok_or(Error::Unsupported)?);
            at.push(match side["branch"].as_str() {
                Some(branch) => json!({
                    "commit": self.head(branch)?.to_string(),
                    "uncommitted": !self.store.working(branch)?.is_empty(),
                }),
                None => json!({"commit": side["commit"]}),
            });
        }
        Ok((docs, columns.clone(), at))
    }

    /// Commit the final text of a table on the branch that it started from, or on a new one.
    fn settle(&mut self, request: &Value) -> Result<String> {
        let (docs, columns, _) = self.columns(request)?;
        let side = &columns.last().ok_or(Error::Unsupported)?["at"];
        let from = match side["branch"].as_str() {
            Some(branch) if !self.store.working(branch)?.is_empty() => {
                return Err(Error::Uncommitted(branch.into()));
            }
            Some(branch) => self.head(branch)?,
            None => commit(&side["commit"])?,
        };
        let mut ids = Ids::new(text(request, "seed")?)?;
        let next = crate::table::settle(&docs, &columns, request, &mut ids)?;
        if next.blocks.iter().map(|b| b.text.len() + 1).sum::<usize>() > LIMIT {
            return Err(Error::TooLarge);
        }
        let before = self.store.files(from)?;
        let mut files = before.clone();
        for (path, edit) in follow(&before, &next, || Ok(before.clone()))? {
            match edit {
                Some(data) => files.insert(path, data),
                None => files.remove(&path),
            };
        }
        Document::read(&files)?;
        if files == before {
            return Err(Error::NothingToCommit);
        }
        let who = who(request)?;
        let message = text(request, "message")?.trim();
        if message.is_empty() {
            return Err(Error::InvalidName("message".into()));
        }
        let message = format!("{message}\n");
        if let Some(name) = request["name"].as_str() {
            if self.store.branches()?.contains_key(name) {
                return Err(Error::Exists(name.into()));
            }
            let versions = vec![(files, message)];
            (self.store).series("branch", name, from, versions, &who, &who)?;
            return Ok(name.to_owned());
        }
        let branch = side["branch"].as_str().ok_or(Error::Unsupported)?;
        // A reviewed text, so nothing of the working copy stays behind.
        (self.store).session(branch, from, &files, &[], &who, &message)?;
        Ok(branch.to_owned())
    }

    /// What was written on a branch since its last commit.
    fn typed(&self, branch: &str, now: &Document) -> Result<Vec<Value>> {
        if self.store.working(branch)?.is_empty() {
            return Ok(Vec::new());
        }
        let old = Document::read(&self.store.files(self.head(branch)?)?)?;
        Ok(differences(Some(&old), now))
    }

    fn head(&self, branch: &str) -> Result<Id> {
        (self.store.branches()?.get(branch).copied())
            .ok_or_else(|| Error::Unknown(branch.to_owned()))
    }

    /// The record of the document that a commit brought.
    fn record(&self, id: Id, commit: &Commit) -> Result<Option<Value>> {
        if !commit.message.trim_end().ends_with(IMPORT) {
            return Ok(None);
        }
        let record = self.store.file(id, &format!("{ONCE}/record.json"))?;
        Ok(record.and_then(|bytes| serde_json::from_slice(&bytes).ok()))
    }

    /// Every commit that a branch or a tag leads to, the latest first.
    fn all(&self) -> Result<Vec<(Id, Commit)>> {
        let (heads, tags) = (self.store.branches()?, self.store.tags()?);
        let roots: Vec<_> = heads.values().chain(tags.values()).copied().collect();
        self.store.history(&roots)
    }

    /// The commit that already brought this very file.
    fn known(&self, hash: &str) -> Result<Option<Id>> {
        for (id, commit) in self.all()? {
            let record = self.record(id, &commit)?;
            if record.is_some_and(|r| r["sha256"] == *hash) {
                return Ok(Some(id));
            }
        }
        Ok(None)
    }

    /// Branches that already received a document, with the name of its author.
    fn sources(&self) -> Result<Vec<Value>> {
        let mut found = Vec::new();
        for (name, head) in self.store.branches()? {
            let mut next = Some(head);
            while let Some(id) = next {
                let commit = self.store.commit_at(id)?;
                next = commit.parents.first().copied();
                // The first commit starts the project. It is not a returned document.
                if next.is_some() && self.record(id, &commit)?.is_some() {
                    found.push(json!({"branch": name, "source": commit.author.name}));
                    break;
                }
            }
        }
        Ok(found)
    }

    /// The version a document started from, when the evidence points to one only.
    fn origin(
        &self,
        branch: &str,
        word: &Word,
        digest: &str,
    ) -> Result<(Option<Id>, &'static str)> {
        let sent: Vec<_> = (word.rejected.as_ref().unwrap_or(&word.lines).iter())
            .map(String::as_str)
            .collect();
        // Among commits with the same text, the branch on screen comes first.
        let mut order = self.store.history(&[self.head(branch)?])?;
        let near: BTreeSet<_> = order.iter().map(|c| c.0).collect();
        order.extend(self.all()?.into_iter().filter(|c| !near.contains(&c.0)));
        // A receipt is evidence only for a reachable commit with the same verified text.
        let reachable: BTreeSet<_> = order.iter().map(|(id, _)| *id).collect();
        let mut exact = BTreeSet::new();
        let mut exported = BTreeSet::new();
        for entry in self.store.receipts()? {
            let Some(bytes) = entry? else { continue };
            let Ok(record) = serde_json::from_slice::<Value>(&bytes) else {
                continue;
            };
            let Ok(id) = commit(&record["commit"]) else {
                continue;
            };
            if !reachable.contains(&id) || (record["format"] != "docx" && record["format"] != "odt")
            {
                continue;
            }
            let Some(lines) = record["lines"].as_array() else {
                continue;
            };
            if !record["columns"].is_object()
                && !lines
                    .iter()
                    .map(|pair| pair[1].as_str())
                    .eq(sent.iter().copied().map(Some))
            {
                continue;
            }
            let files = self.store.files(id)?;
            let Ok(mut doc) = Document::read(&files) else {
                continue;
            };
            if record["columns"].is_object() {
                let Ok(table) = crate::points::columns(&files, &doc, &record["columns"]) else {
                    continue;
                };
                if !crate::points::table_matches(&table, &word.blocks) {
                    continue;
                }
                doc = table;
            } else if record["clean"] == false {
                crate::points::export(&files, &mut doc, true)?;
            }
            if json!(doc.lines()) != record["lines"] {
                continue;
            }
            exported.insert(id);
            if record["sha256"] == digest {
                exact.insert(id);
            }
        }
        for (ids, reason) in [(exact, "receipt"), (exported, "sent")] {
            if ids.len() > 1 {
                return Ok((None, "tie"));
            }
            if let Some(id) = ids.first() {
                return Ok((Some(*id), reason));
            }
        }
        let mut seen = BTreeSet::new();
        let mut folders = Folders::new();
        let mut best: Option<(Share, Id, String)> = None;
        let mut tie = false;
        for (id, commit) in order {
            if !seen.insert(commit.tree) {
                continue;
            }
            // A damaged version cannot be compared. The others still can.
            let files = self.store.files_among(id, &mut folders);
            let text = match files.and_then(|files| Document::read(&files)) {
                Ok(text) => text,
                Err(Error::Storage(error)) => return Err(Error::Storage(error)),
                Err(_) => continue,
            };
            let lines = text.lines();
            let lines: Vec<_> = lines.iter().map(|l| l.1.as_str()).collect();
            if lines == sent {
                return Ok((Some(id), "same"));
            }
            let share = Share::new(&lines, &sent);
            let whole = lines.join("\n");
            match &best {
                Some((most, ..)) if share < *most => {}
                Some((most, _, other)) if share == *most => tie |= *other != whole,
                _ => (best, tie) = (Some((share, id, whole)), false),
            }
        }
        Ok(match best {
            Some((share, ..)) if !share.enough() => (None, "far"),
            Some(_) if tie => (None, "tie"),
            Some((_, id, _)) => (Some(id), "close"),
            None => (None, "far"),
        })
    }

    /// Whether a Word copy of this version was made in the look of a template.
    fn templated(&self, from: Id) -> Result<bool> {
        for receipt in self.store.receipts()? {
            let Some(data) = receipt? else { continue };
            let record: Value = serde_json::from_slice(&data).unwrap_or_default();
            if record["template"] == true && record["commit"] == from.to_string() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Compare the received document with the version it started from, and prepare its commit.
    fn review(&mut self, request: &Value) -> Result<Value> {
        let from = commit(&request["from"])?;
        let onto = request["onto"].as_str();
        let mut answers = Answers::new();
        for answer in request["answers"].as_array().into_iter().flatten() {
            let number = |v: &Value| v.as_u64().and_then(|n| usize::try_from(n).ok());
            let line = number(&answer[0]).ok_or_else(|| Error::Unknown("line".into()))?;
            answers.insert(line, number(&answer[1]));
        }
        let mut ids = Ids::new(text(request, "seed")?)?;
        let original = self.store.files(from)?;
        let start = Document::read(&original)?;
        let last = onto.map(|b| Document::read(&self.store.files(self.head(b)?)?));
        let last = last.transpose()?;
        let mut new = (self.received.take()).ok_or_else(|| Error::Unknown("file".into()))?;
        new.candidate = None;
        // Compare with the bracketed copy when its sent text is available.
        // Positions below still use the underlying version as their baseline.
        let mut sent = start.with(start.blocks.clone());
        let marked = crate::points::export(&original, &mut sent, true)?
            && sent.lines().iter().map(|(_, line)| line).eq(new
                .word
                .rejected
                .as_ref()
                .unwrap_or(&new.word.lines));
        let mut landscape = false;
        if new.word.blocks.len() == 1 && !new.word.blocks[0].rows.is_empty() {
            for receipt in self.store.receipts()? {
                let Some(data) = receipt? else { continue };
                let Ok(record) = serde_json::from_slice::<Value>(&data) else {
                    continue;
                };
                if record["commit"] != from.to_string() || !record["columns"].is_object() {
                    continue;
                }
                let Ok(table) = crate::points::columns(&original, &start, &record["columns"])
                else {
                    continue;
                };
                if json!(table.lines()) == record["lines"]
                    && crate::points::table_matches(&table, &new.word.blocks)
                {
                    sent = table;
                    landscape = true;
                    break;
                }
            }
        }
        let found = received::review(
            &new.word,
            if marked || landscape { &sent } else { &start },
            last.as_ref(),
            &answers,
            &mut ids,
        )
        .ok_or_else(|| Error::Unknown("line".into()));
        let templated = new.name.to_lowercase().ends_with(".docx") && self.templated(from)?;
        // What it changed beyond the words is not taken in, so it is named.
        let compared = if marked { &sent } else { &start };
        let beyond = match &found {
            // The look of a template is not that of the project. Its words are compared.
            Ok(found) if templated && !landscape => {
                let plain = formats::export::plain;
                let page = &new.word.page;
                let copy = (plain(&compared.blocks), page.clone());
                let read = (&plain(&new.word.blocks)[..], page);
                Ok(received::beyond(compared, &copy, read, &found.lines))
            }
            Ok(found) if !landscape => {
                let known = new.given.take().filter(|g| (g.0, g.1) == (from, marked));
                let copy = match known {
                    Some((.., copy)) => Ok(copy),
                    None => self.given_back(from, compared, &new.name),
                };
                copy.map(|copy| {
                    let rows = copy.as_ref().map_or_else(Vec::new, |copy| {
                        let read = (&new.word.blocks[..], &new.word.page);
                        received::beyond(compared, copy, read, &found.lines)
                    });
                    new.given = Some((from, marked, copy));
                    rows
                })
            }
            _ => Ok(Vec::new()),
        };
        let ready = found.and_then(|found| {
            let beyond = beyond?;
            let answered: Vec<_> = answers.iter().map(|(i, j)| json!([i, j])).collect();
            let mut text = found.text;
            // The setup of the pages is not compared. The branch keeps its own.
            if let Some(last) = &last {
                text.page = last.page.clone();
            }
            // A picture that nobody asked to compare must not go unnoticed.
            let assets = |blocks: &[Block]| -> BTreeSet<String> {
                let all = leaves(blocks).flat_map(|b| b.style.pictures());
                all.map(|picture| picture.asset.clone()).collect()
            };
            let kept = assets(&text.blocks);
            let pictures = !assets(&new.word.blocks).is_subset(&kept);
            let mut files = text.files();
            new.keep(
                &mut files,
                json!({
                    "from": from.to_string(),
                    "reason": request["reason"].as_str().unwrap_or("chosen"),
                    "answers": answered,
                    "unanswered": found.open,
                    "unmarked": found.unmarked,
                }),
            );
            let prior = onto
                .map(|name| self.store.files(self.head(name)?))
                .transpose()?;
            if let Some(previous) = &prior {
                // A returned file cannot remove or replace an existing decision.
                for (path, data) in previous {
                    if path.starts_with("points/")
                        || path.starts_with("decisions/")
                        || path.starts_with(crate::comments::FOLDER)
                    {
                        files.insert(path.clone(), data.clone());
                    }
                }
            } else {
                crate::comments::copy(&original, &mut files);
            }
            // The cells of a table made for the room are not those of the text.
            // For a comment without a date, and the time zone of the others.
            let now = who(request).unwrap_or(Signature {
                name: String::new(),
                time: 0,
                offset: 0,
            });
            let comments = match landscape {
                true => 0,
                false => crate::comments::arrive(
                    &mut files,
                    &original,
                    &new.word,
                    &found.lines,
                    &from.to_string(),
                    &now,
                )?,
            };
            if landscape {
                crate::points::table_positions(
                    &original,
                    &start,
                    &sent,
                    &text,
                    prior.as_ref(),
                    &mut files,
                )?;
            } else {
                crate::points::positions(&start, &text, prior.as_ref(), &mut files)?;
            }
            let next = self.store.arrival(onto, from, &files)?;
            Ok((
                (found.changes, found.left, found.open, pictures, comments),
                (next, beyond),
            ))
        });
        let ready = ready.map(
            |((changes, left, open, pictures, comments), (next, beyond))| {
                new.candidate = Some(next);
                let mut result = json!({"changes": changes, "left": left, "open": open});
                if !changes.is_empty()
                    && new.word.lines.iter().any(|line| line.contains(['[', ']']))
                {
                    result["brackets"] = json!(true);
                }
                if pictures {
                    result["pictures"] = json!(true);
                }
                if comments > 0 {
                    result["comments"] = json!(comments);
                }
                if templated {
                    result["template"] = json!(true);
                }
                if !beyond.is_empty() {
                    result["beyond"] = json!(beyond);
                }
                result
            },
        );
        self.received = Some(new);
        ready
    }

    /// Replay the durable operation log. The inverse operation has its own ID:
    /// it is the one that holds a parked working copy after undoing branch creation.
    fn actions(&self) -> Result<(Option<Operation>, Option<Operation>)> {
        let mut done: Vec<Operation> = Vec::new();
        let mut undone: Vec<Operation> = Vec::new();
        for mut operation in self.store.operations()? {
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
                operation.kind = done.pop().unwrap().kind;
                undone.push(operation);
            } else {
                if let Some(kind) = operation.kind.strip_prefix("redo:") {
                    operation.kind = kind.to_owned();
                    undone.pop();
                } else {
                    undone.clear();
                }
                done.push(operation);
            }
        }
        Ok((done.pop().filter(|o| o.kind != "start"), undone.pop()))
    }

    fn state(&self, wanted: &str) -> Result<Value> {
        let branches = self.store.branches()?;
        let first = branches.keys().next().ok_or(Error::NotAProject)?.clone();
        let branch = [wanted, "main"]
            .into_iter()
            .find(|b| branches.contains_key(*b));
        let branch = branch.unwrap_or(&first);
        let current = self.store.current(branch)?;
        let now = Document::read(&current)?;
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
        let (undo, redo) = self.actions()?;
        let describe = |last: Operation| {
            let tag = last.moves.iter().any(|m| m.name.starts_with("refs/tags/"));
            let kind = match last.kind.as_str() {
                "delete" if tag => "untag",
                kind => kind,
            };
            json!({"kind": kind, "name": short(&last)})
        };
        let mut state = json!({
            "title": now.title,
            "branch": branch,
            "branches": branches.keys().collect::<Vec<_>>(),
            "doc": now.json(),
            "changes": self.typed(branch, &now)?,
            "uncommitted": !self.store.working(branch)?.is_empty(),
            "history": history,
            "undo": undo.map(describe),
            "readonly": !self.store.backend().writable(),
        });
        if !self.store.backend().removal_tokens()?.is_empty() {
            state["masked"] = json!(true);
        }
        if now.page != Page::default() {
            state["page"] = now.page.json();
        }
        let comments = crate::comments::list(&current, &now)?;
        if !comments.is_empty() {
            state["comments"] = json!(comments);
        }
        let context = self.store.context_size()?;
        if context > 0 {
            state["context"] = json!(context);
        }
        if let Some(redo) = redo {
            state["redo"] = describe(redo);
        }
        if current
            .keys()
            .any(|p| p.starts_with("points/") && p != "points/sources")
        {
            state["hasPoints"] = json!(true);
        }
        Ok(state)
    }

    /// One side of a comparison: a commit, the working copy of a branch, or nothing at all.
    fn side(&self, side: &Value) -> Result<Option<Document>> {
        let files = match (&side["branch"], side) {
            (_, Value::Null) => return Ok(None),
            (Value::String(branch), _) => {
                self.head(branch)?;
                self.store.current(branch)?
            }
            _ => self.store.files(commit(&side["commit"])?)?,
        };
        Document::read(&files).map(Some)
    }

    /// Who edited each passage between two sides, and which ones are discussed. A person without
    /// a name has edits that are not committed.
    fn about(&self, from: &Value, to: &Value) -> Result<Value> {
        let end = |side: &Value| match side["branch"].as_str() {
            Some(branch) => self.head(branch),
            None => commit(&side["commit"]),
        };
        let mut people: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut discussed = BTreeSet::new();
        let sides: Vec<_> = [from, to].into_iter().filter(|s| !s.is_null()).collect();
        let mut ends = Vec::new();
        for side in &sides {
            let head = end(side)?;
            ends.push(head);
            let mut files = self.store.files(head)?;
            if let Some(branch) = side["branch"].as_str() {
                let now = self.store.current(branch)?;
                let paths = files.keys().chain(now.keys());
                let paths = paths.filter(|p| files.get(*p) != now.get(*p)).cloned();
                let read =
                    |after, path: &str| Ok((if after { &now } else { &files }).get(path).cloned());
                for id in touched(&paths.collect(), read)? {
                    people.entry(id).or_default().insert(String::new());
                }
                files = now;
            }
            for thread in crate::comments::list(&files, &Document::read(&files)?)? {
                let places = thread["places"].as_array().into_iter().flatten();
                discussed.extend(places.filter_map(|p| Some(p["block"].as_str()?.to_owned())));
            }
        }
        // What only one of the two sides has.
        let of = |ends: &[Id]| self.store.history(ends);
        let mut shared = BTreeSet::new();
        if let [one, other] = ends[..] {
            let one: BTreeSet<_> = of(&[one])?.into_iter().map(|(id, _)| id).collect();
            let other = of(&[other])?.into_iter().map(|(id, _)| id);
            shared = other.filter(|id| one.contains(id)).collect();
        }
        for (id, commit) in of(&ends)? {
            if shared.contains(&id) {
                continue;
            }
            let mut ids: Option<BTreeSet<String>> = None;
            for parent in &commit.parents {
                let read =
                    |after, path: &str| self.store.file(if after { id } else { *parent }, path);
                let own = touched(&self.store.changed(*parent, id)?, read)?;
                // A merge only says what is in none of the versions that it joins.
                ids = Some(match ids {
                    Some(ids) => ids.intersection(&own).cloned().collect(),
                    None => own,
                });
            }
            let ids = match ids {
                Some(ids) => ids,
                None => {
                    let all = self.store.files(id)?.into_keys().collect();
                    touched(&all, |_, _| Ok(None))?
                }
            };
            for id in ids {
                let own = people.entry(id).or_default();
                own.insert(commit.author.name.clone());
            }
        }
        Ok(json!({"people": people, "discussed": discussed}))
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
                // A damaged record hides the name of the file, not the history.
                let record = self.record(s.id, &s.commit).ok().flatten();
                let mut station = json!({
                    "id": s.id.to_string(),
                    "line": s.line,
                    "message": s.commit.message.trim_end(),
                    "author": s.commit.author.name,
                    "who": s.commit.committer.name,
                    "time": s.commit.committer.time,
                    "tags": tags.get(&s.id).cloned().unwrap_or_default(),
                    "parents": s.commit.parents.iter().map(Id::to_string).collect::<Vec<_>>(),
                });
                // Compare the assembled chapter with the outline, not the standalone file.
                if s.commit
                    .message
                    .trim_end()
                    .ends_with("DocGit-Kind: placement")
                    && let Some(parent) = s.commit.parents.first()
                    && let Ok(previous) = self.store.commit_at(*parent)
                    && let Ok(Some(raw)) = self.record(*parent, &previous)
                    && raw["reason"] == "contribution"
                {
                    station["from"] = raw["from"].clone();
                }
                if let Some(record) = record {
                    station["file"] = record["file"].clone();
                    station["from"] = record["from"].clone();
                }
                station
            })
            .collect();
        let links: Vec<_> = (map.links.iter())
            .map(|l| json!({"from": l.from, "to": l.to, "start": l.start, "track": l.track}))
            .collect();
        Ok(json!({"lines": lines, "stations": stations, "links": links}))
    }

    /// What the commit would change, and in how many discussions. Read from the candidate itself.
    fn changes(&self, branch: &str, next: &Candidate) -> Result<(Vec<Value>, usize)> {
        let (before, after) = (
            self.store.files(self.head(branch)?)?,
            self.store.preview(next)?,
        );
        let changes = differences(Some(&Document::read(&before)?), &Document::read(&after)?);
        let (old, new) = (
            crate::comments::load(&before)?,
            crate::comments::load(&after)?,
        );
        let ids: BTreeSet<_> = old.keys().chain(new.keys()).collect();
        let discussed = ids.into_iter().filter(|id| old.get(*id) != new.get(*id));
        let discussed = discussed.count();
        match changes.is_empty() && discussed == 0 {
            true => Err(Error::NothingToCommit),
            false => Ok((changes, discussed)),
        }
    }
}

/// The passages that a version changed or moved. Only the files that differ are read, because
/// a history can be long.
fn touched(
    paths: &BTreeSet<String>,
    read: impl Fn(bool, &str) -> Result<Option<Vec<u8>>>,
) -> Result<BTreeSet<String>> {
    let mut out = BTreeSet::new();
    // For the outline and each section, what it holds before and after.
    let mut lists: Vec<[Vec<String>; 2]> = Vec::new();
    for path in paths {
        let last = path.rsplit('/').next().unwrap_or_default();
        if path == "page" || path.starts_with("blocks/") {
            out.insert(last.to_owned());
        } else if path == "outline" || path.starts_with("sections/") {
            let list = |after| -> Result<Option<Vec<String>>> {
                let Some(data) = read(after, path)? else {
                    return Ok(None);
                };
                let text = String::from_utf8(data).map_err(|_| Error::Unsupported)?;
                if path == "outline" {
                    return Ok(Some(text.lines().map(str::to_owned).collect()));
                }
                let content: Value = serde_json::from_str(&text).map_err(|_| Error::Unsupported)?;
                let all = content["blocks"].as_array().into_iter().flatten();
                Ok(Some(
                    all.filter_map(|id| id.as_str().map(str::to_owned))
                        .collect(),
                ))
            };
            // A section that comes or goes moves no passage of those around it.
            if let Some(both) = list(false)?.zip(list(true)?) {
                lists.push([both.0, both.1]);
            }
        }
    }
    let mut left = BTreeSet::new();
    for [before, after] in &lists {
        let places: HashMap<_, _> = before.iter().enumerate().map(|(i, id)| (id, i)).collect();
        let kept: Vec<_> = after.iter().filter(|id| places.contains_key(id)).collect();
        let order: Vec<_> = kept.iter().map(|id| places[id]).collect();
        let stays = crate::document::steady(&order);
        out.extend(
            kept.iter()
                .zip(stays)
                .filter(|(_, stays)| !stays)
                .map(|(id, _)| (*id).clone()),
        );
        let now: BTreeSet<_> = after.iter().collect();
        left.extend(before.iter().filter(|id| !now.contains(id)));
    }
    // What left one section for another.
    for [before, after] in &lists {
        let new = after
            .iter()
            .filter(|id| left.contains(id) && !before.contains(id));
        out.extend(new.cloned());
    }
    Ok(out)
}

/// The passages both versions have. A change of one of these can be left out alone.
fn common(before: &Document, after: &Document) -> Vec<String> {
    let ids = |doc: &Document| {
        crate::document::leaves(&doc.blocks)
            .map(|b| b.id.clone())
            .collect::<BTreeSet<_>>()
    };
    ids(before).intersection(&ids(after)).cloned().collect()
}
