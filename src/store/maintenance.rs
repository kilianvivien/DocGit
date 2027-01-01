//! SQLite maintenance. Take the write lock before computing the plan, and
//! recompute it on confirmation. Never retain the search term in a log.
use super::*;
use crate::document::{NOTE, Page};
use serde_json::{Value as Json, json};
use std::collections::BTreeSet;

impl<B: Backend> Store<B> {
    pub(crate) fn maintain(&mut self, request: &Json, who: &Signature) -> Result<Json> {
        who.check()?;
        let mut reply = self.change(|b| b.maintenance(request, who))?;
        // VACUUM builds a fresh database and installs its pages using SQLite's
        // rollback journal. A failure here cannot undo an already committed mask.
        if reply["matches"].is_number() && reply["removed"].is_number() {
            reply["compacted"] = json!(self.backend.compact().is_ok());
        }
        Ok(reply)
    }
}

pub(super) fn run<C: Sql>(db: &mut Database<C>, request: &Json, who: &Signature) -> Result<Json> {
    if request["prune"] == true && !db.db.run("SELECT 1 FROM working LIMIT 1", &[])?.is_empty() {
        return Err(Error::Uncommitted(String::new()));
    }
    let references = db.references()?;
    let operations = db.operations()?;
    let mut roots: BTreeSet<_> = references.values().copied().collect();
    let cutoff = who.time.saturating_sub(90 * 86400);
    let mut expired = Vec::new();
    for op in &operations {
        let at = op
            .time
            .split_whitespace()
            .next()
            .and_then(|s| s.parse::<i64>().ok())
            .ok_or(Error::Unsupported)?;
        if at < cutoff && request["prune"] == true {
            expired.push(op.id);
        } else {
            for m in &op.moves {
                roots.extend(m.before);
                roots.extend(m.after);
            }
        }
    }
    if request["prune"] == true {
        let mut live = BTreeSet::new();
        git::visit(db, roots.into_iter(), |id, _| {
            live.insert(id);
            Ok(())
        })?;
        let mut removed = 0;
        // A loose asset has no creation time. Start its recovery period
        // when first observed unused. A reference resets the clock.
        for id in db.object_ids()? {
            let key = format!("unused/{id}");
            if live.contains(&id) {
                db.db
                    .run("DELETE FROM cache WHERE key=?", &[key.as_str().into()])?;
                continue;
            }
            let rows = db.db.run(
                "SELECT value FROM cache WHERE key=?",
                &[key.as_str().into()],
            )?;
            match rows.first().and_then(|r| r.first()) {
                Some(Value::Int(t)) if *t <= cutoff => {
                    db.db.run("DELETE FROM object WHERE id=?", &[id.into()])?;
                    db.db
                        .run("DELETE FROM cache WHERE key=?", &[key.as_str().into()])?;
                    removed += 1;
                }
                None => {
                    db.db.run(
                        "INSERT INTO cache VALUES(?,?)",
                        &[key.as_str().into(), Value::Int(who.time)],
                    )?;
                }
                _ => {}
            }
        }
        // Keep the entire undo log until some unreachable object expires.
        if removed > 0 {
            for id in expired {
                db.db
                    .run("DELETE FROM ref_log WHERE operation=?", &[Value::Int(id)])?;
                db.db
                    .run("DELETE FROM operation WHERE id=?", &[Value::Int(id)])?;
            }
        }
        return Ok(json!({"removed":removed}));
    }
    let mut goal = Goal::asked(request)?;
    let mut commits = Vec::new();
    let mut reachable = BTreeSet::new();
    git::visit(db, roots.into_iter(), |id, p| {
        reachable.insert(id);
        if p.kind == Kind::Commit {
            commits.push(id)
        }
        Ok(())
    })?;
    let mut draft = Draft::new(&*db);
    if !goal.passages.is_empty() {
        for &id in &commits {
            goal.learn(&draft.whole(read_commit(db, id)?.tree)?);
        }
        for branch in drafts(db)? {
            let edits = db.working(&branch)?.into_iter();
            goal.learn(
                &edits
                    .filter_map(|(path, edit)| Some((path, edit?)))
                    .collect(),
            );
        }
        goal.settle();
    }
    if goal.terms.is_empty() && goal.pictures.is_empty() && !goal.brief {
        return Err(Error::NothingToCommit);
    }
    // Refuse ambiguous replacements in names, structural identifiers or
    // opaque material. Do not silently drop a received original.
    if references.keys().any(|name| goal.names(name))
        || operations
            .iter()
            .any(|op| goal.names(&op.who) || op.moves.iter().any(|m| goal.names(&m.name)))
    {
        return Err(fixed());
    }
    // Deleting them ends their recovery period, so the person agrees to it.
    let unused = (db.object_ids()?.iter())
        .filter(|id| !reachable.contains(id))
        .count();
    if unused > 0 && request["dropUnused"] != true {
        return Err(Error::Unknown("unused".into()));
    }
    let mut plan = BTreeMap::<String, String>::new();
    let mut affected = Vec::new();
    let mut matches = 0;
    let mut originals = 0;
    let strip = request["stripOriginals"] == true;
    let mut trees = BTreeMap::new();
    let mut replacements = BTreeSet::new();
    let mut pictures = BTreeSet::new();
    // Parents first, including commits reachable only through the undo log.
    let mut todo = commits;
    let mut known = BTreeSet::new();
    while let Some(id) = todo.pop() {
        if known.contains(&id) {
            continue;
        }
        let mut c = read_commit(db, id)?;
        if c.parents.iter().any(|p| !known.contains(p)) {
            todo.push(id);
            todo.extend(c.parents.iter().copied().filter(|p| !known.contains(p)));
            continue;
        }
        known.insert(id);
        if goal.names(&c.author.name) || goal.names(&c.committer.name) {
            return Err(fixed());
        }
        let files = draft.whole(c.tree)?;
        let mut edits = Edits::new();
        let mut places = BTreeMap::new();
        for (path, data) in &files {
            if path.starts_with("import/original.") {
                if !strip {
                    return Err(Error::Unknown("originals".into()));
                }
                originals += 1;
                edits.insert(path.clone(), None);
                continue;
            }
            if let Some(name) = path.strip_prefix(ASSETS) {
                if goal.pictures.contains(name) {
                    matches += 1;
                    places.insert(path.clone(), 1);
                    edits.insert(path.clone(), None);
                } else if pictures.insert(name.to_owned()) {
                    // The words could be in what a camera or a program wrote beside the points.
                    let id = Id::parse(name).ok_or(Error::Unsupported)?;
                    if goal.within(&draft.get(id, Kind::Blob)?) {
                        return Err(fixed());
                    }
                }
                continue;
            }
            let (mut next, count) = goal.masked(path, data, &plan)?;
            if path == "import/record.json" {
                let mut record: Json =
                    serde_json::from_slice(&next).map_err(|_| Error::Unsupported)?;
                let fields = record.as_object_mut().ok_or(Error::Unsupported)?;
                fields.remove("file");
                fields.remove("sha256");
                fields.insert("originalRemoved".into(), json!(true));
                next = format!("{record}\n").into_bytes();
            } else if path.starts_with("import/") {
                return Err(Error::Unsupported);
            }
            if count > 0 {
                places.insert(path.clone(), count);
                matches += count;
            }
            if &next != data {
                let kept = !usual(path, &next);
                edits.insert(path.clone(), kept.then_some(next));
            }
        }
        if !edits.is_empty() {
            let changes = edits
                .iter()
                .map(|(p, e)| (p.as_str(), e))
                .collect::<Vec<_>>();
            c.tree = draft
                .edit(Some(c.tree), &changes)?
                .ok_or(Error::Unsupported)?;
            let mut checked = Files::new();
            draft.files(c.tree, "", &mut checked)?;
            if files.contains_key("docgit.json") {
                validate(&checked)?;
            }
        }
        trees.insert(id, c.tree);
        let message = goal.cover(&mut c.message);
        matches += message;
        for (old, new) in &plan {
            c.message = c.message.replace(old, new);
        }
        for parent in &mut c.parents {
            if let Some(next) = plan.get(&parent.to_string()) {
                *parent = Id::parse(next).ok_or(Error::Unsupported)?
            }
        }
        let new = draft.put(Kind::Commit, &c.write());
        if new != id {
            if reachable.contains(&new) || !replacements.insert(new) {
                return Err(Error::Unsupported);
            }
            plan.insert(id.to_string(), new.to_string());
            affected.push(json!({"id":id.to_string(),"next":new.to_string(),"files":edits.keys().collect::<Vec<_>>(),"places":places,"message":message}));
        }
    }
    let mut working = vec![];
    let mut pending = vec![];
    let mut versions = vec![];
    for branch in &drafts(db)? {
        let base = head(db, branch)?;
        let mut files = Files::new();
        draft.files(*trees.get(&base).ok_or(Error::Unsupported)?, "", &mut files)?;
        for (path, edit) in db.working(branch)? {
            let hash = edit.as_ref().map(|data| content(&path, data).to_string());
            versions.push(json!([branch, path, hash]));
            let Some(data) = edit else {
                files.remove(&path);
                continue;
            };
            if path.starts_with(ASSETS) {
                let picture = path
                    .strip_prefix(ASSETS)
                    .is_some_and(|n| goal.pictures.contains(n));
                if picture {
                    matches += 1;
                    working.push(json!({"branch":branch,"file":path,"count":1}));
                    pending.push((branch.clone(), path, None));
                } else {
                    files.insert(path, data);
                }
                continue;
            }
            let (next, count) = goal.masked(&path, &data, &plan)?;
            matches += count;
            if next != data {
                working.push(json!({"branch":branch,"file":path,"count":count}));
                let kept = !usual(&path, &next);
                pending.push((branch.clone(), path.clone(), kept.then(|| next.clone())));
                if !kept {
                    continue;
                }
            }
            files.insert(path, next);
        }
        validate(&files)?;
    }
    // What was written in the comparison table and not committed yet.
    let mut note = db.note()?;
    if let Some(data) = &mut note {
        let mut table: Json = serde_json::from_slice(data).map_err(|_| Error::Unsupported)?;
        matches += crate::table::forget(&mut table, &goal.passages);
        let (next, count) = goal.masked("table", table.to_string().as_bytes(), &plan)?;
        matches += count;
        *data = next;
    }
    if matches == 0 {
        return Err(Error::NothingToCommit);
    }
    let refs: Vec<_> = references
        .iter()
        .map(|(name, id)| (name, id.to_string()))
        .collect();
    let token = identify(
        Kind::Blob,
        json!([
            goal.terms,
            strip,
            unused,
            affected,
            refs,
            operations.len(),
            versions,
            note.as_ref()
                .map(|data| identify(Kind::Blob, data).to_string())
        ])
        .to_string()
        .as_bytes(),
    )
    .to_string();
    if request["confirm"].is_null() {
        return Ok(
            json!({"affected":affected,"token":token,"working":working,"originals":originals,"unused":unused,"pictures":goal.pictures.len(),"wordings":goal.wordings.len(),"brief":goal.brief,"matches":matches}),
        );
    }
    if request["confirm"] != token {
        return Err(Error::Moved(String::new()));
    }
    let writes = draft.new;
    db.db.run("PRAGMA secure_delete=ON", &[])?;
    for (branch, path, edit) in pending {
        // A picture that no version has left leaves the working copy too.
        db.set_working(&branch, &path, edit.is_some().then_some(&edit))?;
    }
    for (id, packed) in writes {
        db.add_object(id, &packed)?
    }
    for (old, new) in &plan {
        let pair = [
            Value::from(Id::parse(new).unwrap()),
            Value::from(Id::parse(old).unwrap()),
        ];
        for sql in [
            "UPDATE ref SET target=? WHERE target=?",
            "UPDATE ref_log SET before=? WHERE before=?",
            "UPDATE ref_log SET after=? WHERE after=?",
        ] {
            db.db.run(sql, &pair)?;
        }
    }
    let mut live = BTreeSet::new();
    let mut updated: BTreeSet<_> = db.references()?.into_values().collect();
    for op in db.operations()? {
        for m in op.moves {
            updated.extend(m.before);
            updated.extend(m.after);
        }
    }
    git::visit(db, updated.into_iter(), |id, p| {
        if goal.within(&unpack(id, p.kind, p)?) || goal.pictures.contains(&id.to_string()) {
            return Err(Error::Unsupported);
        }
        live.insert(id);
        Ok(())
    })?;
    for id in db.object_ids()? {
        if !live.contains(&id) {
            db.db.run("DELETE FROM object WHERE id=?", &[id.into()])?;
        }
    }
    db.db.run("DELETE FROM excluded", &[])?;
    db.db
        .run("DELETE FROM cache WHERE key NOT LIKE 'removed/%'", &[])?;
    db.set_note(note.as_deref())?;
    // Keep an independent operation ID. The preview token depends on the
    // search term and must never be written to the project.
    db.db.run(
        "INSERT INTO cache VALUES('removed/' || lower(hex(randomblob(32))), ?)",
        &[Value::Blob(json!(plan).to_string().into_bytes())],
    )?;
    Ok(json!({"removed":plan.len(),"matches":matches}))
}

fn validate(files: &Files) -> Result<()> {
    crate::document::Document::read(files)?;
    crate::comments::load(files)?;
    crate::points::validate_book(files)
}

/// The branches with text that is not committed.
fn drafts<C: Sql>(db: &Database<C>) -> Result<Vec<String>> {
    let rows = (db.db).run("SELECT DISTINCT branch FROM working ORDER BY branch", &[])?;
    rows.into_iter()
        .map(|row| match row.into_iter().next() {
            Some(Value::Text(branch)) => Ok(branch),
            _ => Err(Error::Unsupported),
        })
        .collect()
}

/// The usual setup of the pages has no file.
fn usual(path: &str, data: &[u8]) -> bool {
    path == "page"
        && serde_json::from_slice(data)
            .ok()
            .and_then(|value| Page::parse(&value))
            .is_some_and(|page| page == Page::default())
}

/// The words are somewhere they cannot be replaced.
fn fixed() -> Error {
    Error::Unknown("fixed".into())
}

impl<B: Backend> Draft<'_, B> {
    /// Every file of a tree. A normal checkout deliberately omits what came with one commit. A
    /// history rewrite must account for its opaque originals and the receipt beside them.
    fn whole(&self, tree: Id) -> Result<Files> {
        let mut files = Files::new();
        self.files(tree, "", &mut files)?;
        if let Some(entry) = self.tree(tree)?.into_iter().find(|e| e.name == ONCE) {
            self.files(entry.id, "import/", &mut files)?;
        }
        Ok(files)
    }
}

const BLACK: &str = "█";
/// A wording this short is also ordinary words elsewhere, so it is covered in its passage only.
const BRIEF: usize = 12;

/// Every character becomes a black square, so marks and comments keep their places.
fn black(text: &str) -> String {
    let cover = |c| if c == NOTE { NOTE } else { '█' };
    text.chars().map(cover).collect()
}

/// What has to go: an exact text, or a passage with every wording it ever had.
#[derive(Default)]
struct Goal {
    /// The longest first, so that no part of one is left behind.
    terms: Vec<String>,
    passages: BTreeSet<String>,
    pictures: BTreeSet<String>,
    wordings: BTreeSet<String>,
    /// Whether a wording is too short to look for elsewhere.
    brief: bool,
}

impl Goal {
    fn asked(request: &Json) -> Result<Self> {
        let mut goal = Self::default();
        if let Some(id) = request["passage"].as_str() {
            goal.passages.insert(id.to_owned());
            return Ok(goal);
        }
        let term = request["literal"]
            .as_str()
            .filter(|s| {
                s.trim().chars().count() >= 4 && s.len() <= 4096 && !s.contains(char::is_control)
            })
            .ok_or_else(|| Error::InvalidName("literal".into()))?;
        goal.terms.push(term.to_owned());
        Ok(goal)
    }

    fn names(&self, text: &str) -> bool {
        self.terms.iter().any(|t| text.contains(t.as_str()))
    }

    fn within(&self, bytes: &[u8]) -> bool {
        (self.terms.iter()).any(|t| bytes.windows(t.len()).any(|s| s == t.as_bytes()))
    }

    fn owns(&self, id: &Json) -> bool {
        id.as_str().is_some_and(|id| self.passages.contains(id))
    }

    /// The wordings in these files, with those of the notes and cells of the passage.
    fn learn(&mut self, files: &Files) {
        loop {
            let known = self.passages.len();
            for (path, data) in files {
                let Ok(raw) = std::str::from_utf8(data) else {
                    continue;
                };
                if path.starts_with("blocks/") {
                    let id = path.rsplit('/').next().unwrap_or_default();
                    if let Some((header, body)) = raw.split_once('\n')
                        && self.passages.contains(id)
                    {
                        let header = serde_json::from_str(header).unwrap_or(Json::Null);
                        self.picture(&header);
                        let rows = header["rows"].as_array().into_iter().flatten();
                        for ids in rows.chain([&header["notes"]]) {
                            let ids = ids.as_array().into_iter().flatten();
                            self.passages
                                .extend(ids.filter_map(|id| Some(id.as_str()?.to_owned())));
                        }
                        self.word(body.strip_suffix('\n').unwrap_or(body));
                    }
                } else if let Ok(value) = serde_json::from_str(raw) {
                    self.read(&value);
                }
            }
            if self.passages.len() == known {
                return;
            }
        }
    }

    fn picture(&mut self, block: &Json) {
        // A Word object can repeat the passage in its XML, split across multiple runs.
        if block["kind"] == "object" {
            self.pictures
                .extend(block["xml"].as_str().map(str::to_owned));
        }
        let own = block["pictures"].as_array().into_iter().flatten();
        for picture in own.chain([block]) {
            self.pictures
                .extend(picture["asset"].as_str().map(str::to_owned));
            self.word(picture["alt"].as_str().unwrap_or_default());
        }
    }

    /// The pictures of a cell, and those of a header or a footer, leave no trace.
    fn cleared(&self, value: &mut Json, whole: bool) -> usize {
        let mut count = 0;
        if let Some(all) = value.get_mut("pictures").and_then(Json::as_array_mut) {
            let before = all.len();
            all.retain(|p| !self.gone(p, whole));
            count += before - all.len();
            if all.is_empty() {
                value.as_object_mut().map(|v| v.remove("pictures"));
            }
        }
        for name in ["headerPictures", "footerPictures"] {
            let Some(all) = value.get_mut(name).and_then(Json::as_array_mut) else {
                continue;
            };
            for picture in all.iter_mut().filter(|p| self.gone(p, false)) {
                *picture = Json::Null;
                count += 1;
            }
            if all.iter().all(Json::is_null) {
                value.as_object_mut().map(|v| v.remove(name));
            }
        }
        count
    }

    /// With and without the places of its notes, which files and exports leave out.
    fn word(&mut self, text: &str) {
        self.wordings.insert(text.replace(NOTE, ""));
        self.wordings.extend(text.split(NOTE).map(str::to_owned));
    }

    fn read(&mut self, value: &Json) {
        match value {
            Json::Array(values) => {
                values.iter().for_each(|v| self.read(v));
            }
            Json::Object(values) => {
                // The text of an exported copy, as pairs.
                for line in value["lines"].as_array().into_iter().flatten() {
                    if self.owns(&line[0]) {
                        self.word(line[1].as_str().unwrap_or_default());
                    }
                }
                if self.owns(&value["id"]) {
                    self.picture(value);
                    let runs = value["runs"].as_array().into_iter().flatten();
                    let note = NOTE.to_string();
                    self.word(
                        &runs
                            .map(|r| r[0].as_str().unwrap_or(&note))
                            .collect::<String>(),
                    );
                    let runs = value["runs"].as_array().into_iter().flatten();
                    for note in runs.filter_map(|r| r["note"]["id"].as_str()) {
                        self.passages.insert(note.to_owned());
                    }
                    let rows = value["rows"].as_array().into_iter().flatten();
                    for cell in rows.filter_map(Json::as_array).flatten() {
                        (self.passages).extend(cell["id"].as_str().map(str::to_owned));
                    }
                }
                if self.discusses(value) {
                    for place in value["places"].as_array().into_iter().flatten() {
                        if self.owns(&place["block"]) {
                            self.word(place["text"].as_str().unwrap_or_default());
                        }
                    }
                    self.word(value["instead"].as_str().unwrap_or_default());
                }
                values.values().for_each(|v| self.read(v));
            }
            _ => {}
        }
    }

    /// A discussion about the passage. Its messages are the words of other people, not the clause.
    fn discusses(&self, value: &Json) -> bool {
        let places = value["places"].as_array().into_iter().flatten();
        value["events"].is_array() && places.into_iter().any(|p| self.owns(&p["block"]))
    }

    fn settle(&mut self) {
        for picture in &self.pictures {
            self.wordings.remove(picture);
        }
        self.wordings
            .retain(|w| !w.trim().is_empty() && !w.chars().all(|c| c == '█'));
        let long = |w: &&String| w.trim().chars().count() >= BRIEF;
        self.terms = self.wordings.iter().filter(long).cloned().collect();
        self.terms.sort_by_key(|w| std::cmp::Reverse(w.len()));
        self.brief = self.terms.len() < self.wordings.len();
    }

    /// Cover each wording in a text, and say how many there were.
    fn cover(&self, text: &mut String) -> usize {
        let mut count = 0;
        for term in &self.terms {
            let here = text.matches(term.as_str()).count();
            if here > 0 {
                count += here;
                *text = text.replace(term, &BLACK.repeat(term.chars().count()));
            }
        }
        count
    }

    fn masked(
        &self,
        path: &str,
        data: &[u8],
        plan: &BTreeMap<String, String>,
    ) -> Result<(Vec<u8>, usize)> {
        if self.names(path) {
            return Err(fixed());
        }
        let raw = std::str::from_utf8(data).map_err(|_| Error::Unsupported)?;
        let mut count = 0;
        let mut next = raw.to_owned();
        if path.starts_with("blocks/") {
            // Marks are character offsets in the header. The body spans all styles.
            let (header, body) = raw.split_once('\n').ok_or(Error::Unsupported)?;
            let mut header: Json = serde_json::from_str(header).map_err(|_| Error::Unsupported)?;
            let id = path.rsplit('/').next().unwrap_or_default();
            let whole = self.passages.contains(id);
            let mut body = body.strip_suffix('\n').unwrap_or(body).to_owned();
            if header["xml"].is_string() && self.names(&body) && !self.gone(&header, whole) {
                // A literal mask cannot safely change part of an opaque asset.
                return Err(fixed());
            }
            if self.gone(&header, whole) {
                header = json!({"kind":"paragraph"});
                body = black("gone");
                count = 1;
            } else {
                count += self.header(&mut header, whole)?;
                if !whole {
                    count += self.cover(&mut body);
                } else if black(&body) != body {
                    count += 1;
                    body = black(&body);
                }
            }
            if count > 0 {
                next = format!("{header}\n{body}\n");
            }
        } else if path != "outline" && !path.starts_with("sections/") {
            // Match decoded strings too, including quotes and escaped backslashes.
            if let Ok(mut value) = serde_json::from_str::<Json>(raw) {
                self.redact(&mut value, &mut count)?;
                if count > 0 {
                    // Points and positions are written without a last line break.
                    let end = if raw.ends_with('\n') { "\n" } else { "" };
                    next = format!("{value}{end}");
                }
            }
            for (old, new) in plan {
                if next.contains(old) {
                    next = next.replace(old, new)
                }
            }
        }
        if self.names(&next) {
            return Err(fixed());
        }
        Ok((next.into_bytes(), count))
    }

    /// A picture that has to go. A line of black squares takes its place.
    fn gone(&self, block: &Json, whole: bool) -> bool {
        let asset = if block["kind"] == "object" {
            block["xml"].as_str()
        } else {
            block["asset"].as_str()
        };
        asset.is_some_and(|asset| whole || self.pictures.contains(asset))
    }

    /// The address of a link and the description of a picture say things too.
    fn header(&self, header: &mut Json, whole: bool) -> Result<usize> {
        let mut count = self.cleared(header, whole);
        if let Some(Json::String(alt)) = header.get_mut("alt") {
            count += self.cover(alt);
        }
        let own = header.get_mut("pictures").and_then(Json::as_array_mut);
        for picture in own.into_iter().flatten() {
            if let Some(Json::String(alt)) = picture.get_mut("alt") {
                count += self.cover(alt);
            }
        }
        if let Some(marks) = header.get_mut("marks").and_then(Json::as_array_mut) {
            let before = marks.len();
            marks.retain(|m| !self.link(&m[2], whole));
            count += before - marks.len();
            if marks.is_empty() {
                header
                    .as_object_mut()
                    .ok_or(Error::Unsupported)?
                    .remove("marks");
            }
        }
        Ok(count)
    }

    fn link(&self, mark: &Json, whole: bool) -> bool {
        let link = mark.as_str().filter(|m| m.starts_with("link:"));
        link.is_some_and(|m| whole || self.names(m))
    }

    fn redact(&self, value: &mut Json, count: &mut usize) -> Result<()> {
        let blacken = |text: &mut Json, count: &mut usize| {
            if let Json::String(s) = text
                && black(s) != *s
            {
                *count += 1;
                *s = black(s);
            }
        };
        match value {
            Json::String(s) => *count += self.cover(s),
            Json::Array(values) => {
                for v in values {
                    self.redact(v, count)?
                }
            }
            Json::Object(_) => {
                let whole = self.owns(&value["id"]);
                if self.gone(value, whole) {
                    *value = json!({"id":value["id"],"kind":"paragraph","runs":[[black("gone")]]});
                    *count += 1;
                    return Ok(());
                }
                *count += self.cleared(value, whole);
                let lines = value.get_mut("lines").and_then(Json::as_array_mut);
                for line in lines.into_iter().flatten() {
                    if self.owns(&line[0])
                        && let Some(text) = line.get_mut(1)
                    {
                        blacken(text, count);
                    }
                }
                if self.discusses(value) {
                    for place in value["places"].as_array_mut().into_iter().flatten() {
                        if self.owns(&place["block"]) {
                            blacken(&mut place["text"], count);
                        }
                    }
                    for key in ["quote", "instead"] {
                        if let Some(text) = value.get_mut(key) {
                            blacken(text, count);
                        }
                    }
                    let runs = value.get_mut("change").and_then(|c| c.get_mut("runs"));
                    for run in runs.and_then(Json::as_array_mut).into_iter().flatten() {
                        if let Some(text) = run.get_mut(1) {
                            blacken(text, count);
                        }
                    }
                }
                let values = value.as_object_mut().ok_or(Error::Unsupported)?;
                if let Some(runs) = values.get_mut("runs").and_then(Json::as_array_mut) {
                    self.runs(runs, whole, count);
                }
                for (k, v) in values {
                    if self.names(k) {
                        return Err(fixed());
                    }
                    self.redact(v, count)?
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The words of a block, which can go on from one style to the next.
    fn runs(&self, runs: &mut [Json], whole: bool, count: &mut usize) {
        let text = |r: &Json| r[0].as_str().map(str::to_owned);
        let note = NOTE.to_string();
        let mut joined: String = runs
            .iter()
            .map(|r| text(r).unwrap_or_else(|| note.clone()))
            .collect();
        let hits = match whole {
            true => {
                let next = black(&joined);
                usize::from(std::mem::replace(&mut joined, next.clone()) != next)
            }
            false => self.cover(&mut joined),
        };
        *count += hits;
        let mut chars = joined.chars();
        for run in runs.iter_mut() {
            match text(run) {
                Some(old) if hits > 0 => {
                    let len = old.chars().count();
                    run[0] = json!(chars.by_ref().take(len).collect::<String>());
                }
                None => drop(chars.next()),
                _ => {}
            }
            if let Some(run) = run.as_array_mut()
                && run.iter().skip(1).any(|m| self.link(m, whole))
            {
                run.retain(|m| !self.link(m, whole));
                *count += 1;
            }
        }
    }
}
