//! SQLite maintenance. Take the write lock before computing the plan, and
//! recompute it on confirmation. Never retain the search term in a log.
use super::*;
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
    let term = request["literal"]
        .as_str()
        .filter(|s| {
            s.trim().chars().count() >= 4 && s.len() <= 4096 && !s.contains(char::is_control)
        })
        .ok_or_else(|| Error::InvalidName("literal".into()))?;
    // Refuse ambiguous replacements in names, structural identifiers or
    // opaque material. Do not silently drop a received original.
    if references.keys().any(|name| name.contains(term))
        || operations
            .iter()
            .any(|op| op.who.contains(term) || op.moves.iter().any(|m| m.name.contains(term)))
    {
        return Err(Error::Unsupported);
    }
    let mut plan = BTreeMap::<String, String>::new();
    let mut affected = Vec::new();
    let mut matches = 0;
    let mut originals = 0;
    let strip = request["stripOriginals"] == true;
    let mut trees = BTreeMap::new();
    let mut replacements = BTreeSet::new();
    let mut draft = Draft::new(&*db);
    let mask = "█".repeat(term.chars().count());
    let mut commits = Vec::new();
    let mut reachable = BTreeSet::new();
    git::visit(db, roots.into_iter(), |id, p| {
        reachable.insert(id);
        if p.kind == Kind::Commit {
            commits.push(id)
        }
        Ok(())
    })?;
    // A rewrite must not bypass the recovery period for unrelated objects.
    if db.object_ids()?.iter().any(|id| !reachable.contains(id)) {
        return Err(Error::Unsupported);
    }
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
        if c.author.name.contains(term) || c.committer.name.contains(term) {
            return Err(Error::Unsupported);
        }
        let mut files = Files::new();
        draft.files(c.tree, "", &mut files)?;
        // A normal checkout deliberately omits this folder. A history rewrite
        // must account for its opaque originals and the receipt beside them.
        if let Some(entry) = draft.tree(c.tree)?.into_iter().find(|e| e.name == ONCE) {
            draft.files(entry.id, "import/", &mut files)?;
        }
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
            let (mut next, count) = masked(path, data, term, &mask, &plan)?;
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
                edits.insert(path.clone(), Some(next));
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
        let message = c.message.matches(term).count();
        matches += message;
        c.message = c.message.replace(term, &mask);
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
    for row in db
        .db
        .run("SELECT DISTINCT branch FROM working ORDER BY branch", &[])?
    {
        let [Value::Text(branch)] = row.as_slice() else {
            return Err(Error::Unsupported);
        };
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
            let (next, count) = masked(&path, &data, term, &mask, &plan)?;
            matches += count;
            if next != data {
                working.push(json!({"branch":branch,"file":path,"count":count}));
                pending.push((branch.clone(), path.clone(), Some(next.clone())));
            }
            files.insert(path, next);
        }
        validate(&files)?;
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
        json!([term, strip, affected, refs, operations.len(), versions])
            .to_string()
            .as_bytes(),
    )
    .to_string();
    if request["confirm"].is_null() {
        return Ok(
            json!({"affected":affected,"token":token,"working":working,"originals":originals,"matches":matches}),
        );
    }
    if request["confirm"] != token {
        return Err(Error::Moved(String::new()));
    }
    let writes = draft.new;
    db.db.run("PRAGMA secure_delete=ON", &[])?;
    for (branch, path, edit) in pending {
        db.set_working(&branch, &path, Some(&edit))?;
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
        if unpack(id, p.kind, p)?
            .windows(term.len())
            .any(|s| s == term.as_bytes())
        {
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

fn masked(
    path: &str,
    data: &[u8],
    term: &str,
    mask: &str,
    plan: &BTreeMap<String, String>,
) -> Result<(Vec<u8>, usize)> {
    if path.starts_with(ASSETS) || path.contains(term) {
        return Err(Error::Unsupported);
    }
    let raw = std::str::from_utf8(data).map_err(|_| Error::Unsupported)?;
    let mut count = 0;
    let mut next = raw.to_owned();
    if path.starts_with("blocks/") {
        // Marks are character offsets in the header. The body spans all styles.
        let (header, body) = raw.split_once('\n').ok_or(Error::Unsupported)?;
        if header.contains(term) {
            return Err(Error::Unsupported);
        }
        count = body.matches(term).count();
        if count > 0 {
            next = format!("{header}\n{}", body.replace(term, mask));
        }
    } else if path != "outline" && !path.starts_with("sections/") {
        // Match decoded strings too, including quotes and escaped backslashes.
        if let Ok(mut value) = serde_json::from_str::<Json>(raw) {
            redact(&mut value, term, mask, &mut count)?;
            if count > 0 {
                next = format!("{value}\n");
            }
        }
        for (old, new) in plan {
            if next.contains(old) {
                next = next.replace(old, new)
            }
        }
    }
    if next.contains(term) {
        return Err(Error::Unsupported);
    }
    Ok((next.into_bytes(), count))
}

fn redact(value: &mut Json, term: &str, mask: &str, count: &mut usize) -> Result<()> {
    match value {
        Json::String(s) => {
            *count += s.matches(term).count();
            *s = s.replace(term, mask)
        }
        Json::Array(values) => {
            for v in values {
                redact(v, term, mask, count)?
            }
        }
        Json::Object(values) => {
            if let Some(runs) = values.get_mut("runs").and_then(Json::as_array_mut) {
                let lengths: Vec<_> = runs
                    .iter()
                    .map(|r| r[0].as_str().map(|s| s.chars().count()))
                    .collect();
                let joined = runs
                    .iter()
                    .map(|r| r[0].as_str().unwrap_or("\u{fffc}"))
                    .collect::<String>();
                let hits = joined.matches(term).count();
                if hits > 0 {
                    *count += hits;
                    let replaced = joined.replace(term, mask);
                    let mut chars = replaced.chars();
                    for (run, len) in runs.iter_mut().zip(lengths) {
                        if let Some(len) = len {
                            run[0] = json!(chars.by_ref().take(len).collect::<String>());
                        } else {
                            chars.next();
                        }
                    }
                }
            }
            for (k, v) in values {
                if k.contains(term) {
                    return Err(Error::Unsupported);
                }
                redact(v, term, mask, count)?
            }
        }
        _ => {}
    }
    Ok(())
}
