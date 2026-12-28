//! Two copies of one project that went separate ways, for example in a synced folder. The branches
//! of the other copy arrive beside ours, with their uncommitted text. Nothing of ours moves, and
//! nothing is merged. The bytes between the two never reach a disk, so their form is free to change.
use super::*;

const START: &[u8] = b"DocGit copy 1\n";

/// What another copy of the project holds.
pub(crate) struct Copy {
    references: BTreeMap<String, Id>,
    working: BTreeMap<String, Edits>,
    /// Old identities of commits that were rewritten to remove a text.
    removed: BTreeSet<Id>,
    masks: BTreeSet<Id>,
    objects: HashMap<Id, Packed>,
}

/// A branch or a tag that the other copy adds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Arrival {
    /// Its name there, and the free one it takes here.
    pub from: String,
    pub name: String,
    pub head: Id,
    /// How many commits it leads to that no branch here has.
    pub commits: usize,
    /// It has text that was never committed.
    pub uncommitted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Plan {
    pub branches: Vec<Arrival>,
    pub tags: Vec<Arrival>,
    /// Branches of the other copy that have nothing new.
    pub known: Vec<String>,
    /// Records of exported files, which help to recognize them when they come back.
    pub exports: usize,
    /// Names of the context documents that are not here, and what they add.
    pub context: Vec<String>,
    documents: Edits,
    /// What has to be stored, each object once.
    objects: BTreeSet<Id>,
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        self.branches.is_empty()
            && self.tags.is_empty()
            && self.exports == 0
            && self.context.is_empty()
    }
}

fn field(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend((bytes.len() as u64).to_le_bytes());
    out.extend(bytes);
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(head)
    }
    fn number(&mut self) -> Option<usize> {
        usize::try_from(u64::from_le_bytes(self.take(8)?.try_into().ok()?)).ok()
    }
    fn field(&mut self) -> Option<&'a [u8]> {
        let length = self.number()?;
        self.take(length)
    }
    fn text(&mut self) -> Option<String> {
        String::from_utf8(self.field()?.to_vec()).ok()
    }
    fn id(&mut self) -> Option<Id> {
        Some(Id(self.take(32)?.try_into().ok()?))
    }
}

impl Copy {
    pub fn read(bytes: &[u8]) -> Result<Self> {
        let mut copy = Self {
            references: BTreeMap::new(),
            working: BTreeMap::new(),
            removed: BTreeSet::new(),
            masks: BTreeSet::new(),
            objects: HashMap::new(),
        };
        let mut read = || {
            let mut data = Reader(bytes.strip_prefix(START)?);
            while !data.0.is_empty() {
                match data.take(1)?[0] {
                    b'r' => {
                        copy.references.insert(data.text()?, data.id()?);
                    }
                    b'w' => {
                        let (branch, path) = (data.text()?, data.text()?);
                        let edit = match data.take(1)?[0] {
                            0 => None,
                            _ => Some(data.field()?.to_vec()),
                        };
                        copy.working.entry(branch).or_default().insert(path, edit);
                    }
                    b'm' => {
                        copy.masks.insert(data.id()?);
                    }
                    b'x' => {
                        copy.removed.insert(data.id()?);
                    }
                    b'o' => {
                        let id = data.id()?;
                        let packed = Packed {
                            kind: Kind::parse(&data.text()?)?,
                            size: data.number()?,
                            data: data.field()?.to_vec(),
                        };
                        copy.objects.insert(id, packed);
                    }
                    _ => return None,
                }
            }
            Some(())
        };
        read().ok_or(Error::NotAProject)?;
        Ok(copy)
    }

    fn named(&self, prefix: &str) -> impl Iterator<Item = (&str, Id)> {
        (self.references.iter())
            .filter_map(move |(name, id)| Some((name.strip_prefix(prefix)?, *id)))
    }

    fn edits(&self, branch: &str) -> Option<&Edits> {
        self.working.get(branch).filter(|edits| !edits.is_empty())
    }
}

/// A free name for something that arrives: its own, or one that says where it comes from.
fn free(prefix: &str, name: &str, suffix: &str, taken: &BTreeMap<String, Id>) -> Result<String> {
    let mut end = name.len().min(150);
    while !name.is_char_boundary(end) {
        end -= 1;
    }
    let short = &name[..end];
    // A branch `a` leaves no room for any `a/b`.
    let flat = short.replace('/', "-");
    let mut names = vec![name.to_owned()];
    for n in 1.. {
        for name in names.drain(..) {
            match check_reference(&format!("{prefix}{name}"), taken) {
                Ok(()) => return Ok(name),
                Err(Error::Exists(_)) => {}
                Err(error) => return Err(error),
            }
        }
        let number = if n == 1 {
            String::new()
        } else {
            format!("-{n}")
        };
        names = vec![
            format!("{short}-{suffix}{number}"),
            format!("{flat}-{suffix}{number}"),
        ];
    }
    unreachable!()
}

impl<B: Backend> Store<B> {
    /// Everything another copy of this project could need. Deleted branches and the log of
    /// actions stay behind.
    pub(crate) fn bundle(&self) -> Result<Vec<u8>> {
        let b = &self.backend;
        if b.newer() {
            return Err(Error::Unsupported);
        }
        let mut out = START.to_vec();
        let mut references = b.references()?;
        references.retain(|name, _| {
            name.starts_with(HEADS)
                || name.starts_with(TAGS)
                || [EXPORTS, CONTEXT].contains(&name.as_str())
        });
        for (name, id) in &references {
            out.push(b'r');
            field(&mut out, name.as_bytes());
            out.extend(id.0);
        }
        for token in b.removal_tokens()? {
            out.push(b'm');
            out.extend(token.0);
        }
        for id in b.removed()?.keys() {
            out.push(b'x');
            out.extend(id.0);
        }
        let put = |id: Id, packed: &Packed, out: &mut Vec<u8>| {
            out.push(b'o');
            out.extend(id.0);
            field(out, packed.kind.name().as_bytes());
            out.extend((packed.size as u64).to_le_bytes());
            field(out, &packed.data);
        };
        let mut seen = BTreeSet::new();
        git::visit(b, references.values().copied(), |id, packed| {
            seen.insert(id);
            put(id, packed, &mut out);
            Ok(())
        })?;
        for branch in self.branches()?.keys() {
            for (path, edit) in b.working(branch)? {
                // A picture that is not committed yet is known by its name only.
                if let Some(id) = edit.as_ref().and_then(|data| named(&path, data))
                    && seen.insert(id)
                {
                    let packed = b.object(id)?.ok_or(Error::Missing(id))?;
                    unpack(id, Kind::Blob, &packed)?;
                    put(id, &packed, &mut out);
                }
                out.push(b'w');
                field(&mut out, branch.as_bytes());
                field(&mut out, path.as_bytes());
                out.push(edit.is_some().into());
                if let Some(data) = edit {
                    field(&mut out, &data);
                }
            }
        }
        Ok(out)
    }

    /// Check what arrives, down to the first objects that are already here. Every commit here
    /// has all it needs, so nothing below those has to be read.
    fn admit(
        &self,
        copy: &Copy,
        roots: Vec<(Id, Kind)>,
        new: &mut BTreeMap<Id, Kind>,
        met: &mut BTreeMap<Id, Kind>,
    ) -> Result<()> {
        let mut todo = roots;
        while let Some((id, kind)) = todo.pop() {
            if let Some(known) = new.get(&id) {
                match *known == kind {
                    true => continue,
                    false => return Err(Error::Damaged(id)),
                }
            }
            if met.contains_key(&id) {
                continue;
            }
            if let Some(ours) = self.backend.object(id)? {
                if ours.kind != kind {
                    return Err(Error::Damaged(id));
                }
                met.insert(id, kind);
                continue;
            }
            let packed = copy.objects.get(&id).ok_or(Error::Missing(id))?;
            let body = unpack(id, kind, packed)?;
            if packed.kind != kind {
                return Err(Error::Damaged(id));
            }
            match kind {
                Kind::Commit => {
                    let commit = Commit::read(id, &body)?;
                    todo.push((commit.tree, Kind::Tree));
                    todo.extend(commit.parents.into_iter().map(|id| (id, Kind::Commit)));
                }
                Kind::Tree => {
                    let kind = |folder| if folder { Kind::Tree } else { Kind::Blob };
                    let entries = read_tree(id, &body)?.into_iter();
                    todo.extend(entries.map(|e| (e.id, kind(e.folder))));
                }
                Kind::Blob => {}
            }
            new.insert(id, kind);
        }
        Ok(())
    }

    /// What `join` would add. Writes nothing. `suffix` marks a name that is taken here.
    pub(crate) fn joining(&self, copy: &Copy, suffix: &str) -> Result<Plan> {
        if !self.backend.writable() {
            return Err(Error::ReadOnly);
        }
        // An older copy still has the text that was removed here, or the other way round.
        // A mask can change only a working copy, with no rewritten commit IDs.
        if self.backend.removal_tokens()? != copy.masks {
            return Err(Error::Unknown("removed".into()));
        }
        let gone = self.backend.removed()?;
        if gone.keys().any(|id| copy.objects.contains_key(id)) {
            return Err(Error::Unknown("removed".into()));
        }
        for id in &copy.removed {
            if self.has(*id)? {
                return Err(Error::Unknown("removed".into()));
            }
        }
        let ours = self.branches()?;
        let own_tags = self.tags()?;
        let mut taken = self.backend.references()?;
        let known: BTreeSet<_> = (self.history(&ours.values().copied().collect::<Vec<_>>())?)
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        let (mut new, mut met) = (BTreeMap::new(), BTreeMap::new());
        let points = copy.named(HEADS).chain(copy.named(TAGS));
        let roots = points.map(|(_, id)| (id, Kind::Commit)).collect();
        self.admit(copy, roots, &mut new, &mut met)?;
        // Copies of one project share at least its first commit. Here it may be on a deleted branch.
        if !met.values().any(|kind| *kind == Kind::Commit) {
            return Err(Error::Unknown("unrelated".into()));
        }
        for (path, edit) in copy.working.values().flatten() {
            check_path(path)?;
            if let Some(id) = edit.as_ref().and_then(|data| named(path, data)) {
                self.admit(copy, vec![(id, Kind::Blob)], &mut new, &mut met)?;
            }
        }
        let mut plan = Plan {
            branches: Vec::new(),
            tags: Vec::new(),
            known: Vec::new(),
            exports: 0,
            context: Vec::new(),
            documents: Edits::new(),
            objects: BTreeSet::new(),
        };
        let draft = Draft {
            stored: &self.backend,
            new: (new.keys())
                .map(|id| (*id, copy.objects[id].clone()))
                .collect(),
        };
        for (name, head) in copy.named(HEADS) {
            let edits = copy.edits(name);
            let here = match edits {
                None => known.contains(&head),
                Some(edits) => {
                    let mut same = false;
                    for (branch, at) in &ours {
                        same |= *at == head && self.backend.working(branch)? == *edits;
                    }
                    same
                }
            };
            if here {
                plan.known.push(name.to_owned());
                continue;
            }
            let mut commits = BTreeSet::new();
            let mut todo = vec![head];
            while let Some(id) = todo.pop() {
                if !known.contains(&id) && commits.insert(id) {
                    todo.extend(Commit::read(id, &draft.get(id, Kind::Commit)?)?.parents);
                }
            }
            let free = free(HEADS, name, suffix, &taken)?;
            taken.insert(head_name(&free), head);
            plan.branches.push(Arrival {
                from: name.to_owned(),
                name: free,
                head,
                commits: commits.len(),
                uncommitted: edits.is_some(),
            });
        }
        for (name, head) in copy.named(TAGS) {
            let again = format!("{name}-{suffix}");
            let same =
                |(tag, at): (&String, &Id)| *at == head && (tag == name || tag.starts_with(&again));
            if own_tags.iter().any(same) {
                continue;
            }
            let free = free(TAGS, name, suffix, &taken)?;
            taken.insert(format!("{TAGS}{free}"), head);
            plan.tags.push(Arrival {
                from: name.to_owned(),
                name: free,
                head,
                commits: 0,
                uncommitted: false,
            });
        }
        if let Some(tip) = copy.references.get(EXPORTS) {
            let before = new.len();
            let mut commits: Vec<_> = new.keys().copied().collect();
            self.admit(copy, vec![(*tip, Kind::Commit)], &mut new, &mut met)?;
            if new.len() > before {
                commits.sort();
                plan.exports = (new.iter())
                    .filter(|(id, kind)| {
                        **kind == Kind::Commit && commits.binary_search(id).is_err()
                    })
                    .count();
            }
        }
        if let Some(tip) = copy.references.get(CONTEXT) {
            // Read through the bytes that arrived: every object is checked on the way.
            let draft = Draft {
                stored: &self.backend,
                new: copy.objects.clone(),
            };
            let tree = Commit::read(*tip, &draft.get(*tip, Kind::Commit)?)?.tree;
            let mut theirs = Files::new();
            draft.files(tree, "", &mut theirs)?;
            (plan.context, plan.documents) = crate::context::arriving(&self.context()?, &theirs)?;
        }
        plan.objects = new.into_keys().collect();
        Ok(plan)
    }

    /// The last commit of each arriving branch, and the text that it will show.
    pub(crate) fn arriving(&self, copy: &Copy, plan: &Plan) -> Result<Vec<(Commit, Files)>> {
        let draft = Draft {
            stored: &self.backend,
            new: copy.objects.clone(),
        };
        let read = |arrival: &Arrival| {
            let commit = Commit::read(arrival.head, &draft.get(arrival.head, Kind::Commit)?)?;
            let mut files = Files::new();
            draft.files(commit.tree, "", &mut files)?;
            for (path, edit) in copy.edits(&arrival.from).into_iter().flatten() {
                match edit {
                    Some(data) => files.insert(path.clone(), data.clone()),
                    None => files.remove(path),
                };
            }
            Ok((commit, files))
        };
        plan.branches.iter().map(read).collect()
    }

    /// Add exactly what was previewed, as one action. Undoing it takes the new names away again.
    pub(crate) fn join(
        &mut self,
        copy: &Copy,
        suffix: &str,
        seen: &Plan,
        who: &Signature,
    ) -> Result<()> {
        who.check()?;
        if self.joining(copy, suffix)? != *seen {
            return Err(Error::Moved(String::new()));
        }
        if seen.is_empty() {
            return Err(Error::NothingToCommit);
        }
        let exports = match copy.references.get(EXPORTS) {
            Some(theirs) if seen.exports > 0 => Some(*theirs),
            _ => None,
        };
        self.change(|b| {
            for id in &seen.objects {
                b.add_object(*id, &copy.objects[id])?;
            }
            let step = |prefix: &str, new: &Arrival| Move {
                name: format!("{prefix}{}", new.name),
                before: None,
                after: Some(new.head),
            };
            let branches = seen.branches.iter().map(|new| step(HEADS, new));
            let mut moves: Vec<_> = (branches)
                .chain(seen.tags.iter().map(|new| step(TAGS, new)))
                .collect();
            if !seen.documents.is_empty() {
                moves.extend(super::context(b, &seen.documents, who)?);
            }
            if !moves.is_empty() {
                record(b, "join", who, &moves)?;
            }
            for new in &seen.branches {
                for (path, edit) in copy.edits(&new.from).into_iter().flatten() {
                    b.set_working(&new.name, path, Some(edit))?;
                }
            }
            let Some(theirs) = exports else { return Ok(()) };
            let tip = match b.references()?.get(EXPORTS).copied() {
                None => theirs,
                Some(ours) => {
                    // Both kept their own records. One entry without a receipt leads to both.
                    let mut draft = Draft::new(&*b);
                    let note = Some(b"Two copies of the project\n".to_vec());
                    let tree = draft.edit(None, &[("joined", &note)])?;
                    let commit = Commit {
                        tree: tree.ok_or(Error::NothingToCommit)?,
                        parents: vec![ours, theirs],
                        author: who.clone(),
                        committer: who.clone(),
                        message: "Join exports".into(),
                    };
                    let tip = draft.put(Kind::Commit, &commit.write());
                    for (id, object) in draft.new {
                        b.add_object(id, &object)?;
                    }
                    tip
                }
            };
            b.set_reference(EXPORTS, Some(tip))
        })
    }
}
