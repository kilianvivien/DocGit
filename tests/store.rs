//! The history store, on both backends. Invariants I1 to I4 of the implementation plan.
use docgit_core::store::*;
use std::{
    cell::Cell,
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
    rc::Rc,
};

// ---- helpers ----

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("docgit-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn who(name: &str, time: i64) -> Signature {
    Signature {
        name: name.into(),
        time: 1_700_000_000 + time,
        offset: 120,
    }
}

fn chair() -> Signature {
    who("Présidence", 0)
}

fn files(list: &[(&str, &str)]) -> Files {
    (list.iter())
        .map(|(path, text)| (path.to_string(), text.as_bytes().to_vec()))
        .collect()
}

fn edit(path: &str, text: &str) -> Edits {
    [(path.to_string(), Some(text.as_bytes().to_vec()))].into()
}

fn draft() -> Files {
    files(&[
        ("docgit.json", "{\"version\":1}"),
        ("outline", "s1\n"),
        // Git sorts these before the folder `blocks`.
        ("blocks-old", ""),
        ("blocks.json", "{}"),
        (
            "blocks/a1/a1b2",
            "Paiement sous 30 jours.\u{a0}«\u{202f}é e\u{301}\u{202f}»",
        ),
        ("blocks/a1/a1c3", "Signatures"),
        ("blocks/b7/b7d4", ""),
    ])
}

fn commit<B: Backend>(s: &mut Store<B>, branch: &str, message: &str) -> Id {
    let next = s.candidate(branch, &[]).unwrap();
    s.commit(&next, &chair(), &chair(), message).unwrap()
}

/// Everything a person could notice.
#[derive(Debug, PartialEq)]
struct Seen {
    branches: BTreeMap<String, Id>,
    tags: BTreeMap<String, Id>,
    operations: Vec<Operation>,
    working: BTreeMap<String, Edits>,
    text: BTreeMap<String, Files>,
}

fn seen<B: Backend>(s: &Store<B>) -> Seen {
    let branches = s.branches().unwrap();
    let each = |b: &String| (b.clone(), s.working(b).unwrap());
    Seen {
        tags: s.tags().unwrap(),
        operations: s.operations().unwrap(),
        working: branches.keys().map(each).collect(),
        text: (branches.keys())
            .map(|b| (b.clone(), s.current(b).unwrap()))
            .collect(),
        branches,
    }
}

struct Random(u32);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as usize % n
    }
    fn pick<T: Clone>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())].clone()
    }
}

/// One random action. Refusals are part of the test: they must change nothing.
fn act<B: Backend>(s: &mut Store<B>, dice: &mut Random, step: i64) -> Result<()> {
    let me = who("Chair", step);
    let branches: Vec<_> = s.branches()?.into_iter().collect();
    let (branch, at) = dice.pick(&branches);
    let name = format!("idea-{}", dice.below(5));
    match dice.below(14) {
        0..=4 => {
            let id = format!("{:02x}", dice.below(12));
            let text = (dice.below(5) > 0).then(|| format!("é {}", dice.below(4)).into_bytes());
            s.save(&branch, &[(format!("blocks/{id}/{id}"), text)].into())?;
        }
        5..=7 => {
            let taken = match dice.below(3) {
                0 => vec![dice.pick(&branches).1],
                _ => vec![],
            };
            let next = s.candidate(&branch, &taken)?;
            let preview = s.preview(&next)?;
            assert_eq!(preview, s.current(&branch)?, "the preview is the text");
            let id = s.commit(&next, &who("Council", step), &me, "Session\n\nTexte.\n")?;
            assert_eq!(s.commit_at(id)?.tree, next.tree(), "I4");
            assert_eq!(s.files(id)?, preview, "I4");
            assert_eq!(s.files_among(id, &mut Default::default())?, preview);
            assert_eq!(s.current(&branch)?, preview, "the text does not move");
            assert!(s.working(&branch)?.is_empty());
        }
        8 => drop(s.branch(&name, at, &me)?),
        9 => drop(s.delete_branch(&branch, &me)?),
        10 => drop(s.rename_branch(&branch, &name, &me)?),
        11 => drop(s.tag(&name, at, &me)?),
        12 => {
            let old = dice.pick(&s.history(&[at])?).0;
            let id = s.restore(&branch, old, &me)?;
            assert_eq!(s.files(id)?, s.files(old)?);
        }
        _ => {
            let last = s.operations()?.len();
            s.undo((last - dice.below(last.min(4))) as i64, &me)?;
        }
    }
    Ok(())
}

// ---- failing on purpose ----

/// Fails at the chosen write, counting the final commit as one.
struct Failing<B> {
    inner: B,
    left: Rc<Cell<usize>>,
    /// Called instead of the failing write, while the transaction is open.
    cut: Rc<dyn Fn()>,
}

impl<B> Failing<B> {
    fn step(&self) -> Result<()> {
        let left = self.left.get();
        if left == 0 {
            (self.cut)();
            return Err(Error::Storage("interrupted".into()));
        }
        self.left.set(left - 1);
        Ok(())
    }
}

impl<B: Backend> Backend for Failing<B> {
    fn writable(&self) -> bool {
        self.inner.writable()
    }
    fn begin(&mut self) -> Result<()> {
        self.step()?;
        self.inner.begin()
    }
    fn commit(&mut self) -> Result<()> {
        self.step()?;
        self.inner.commit()
    }
    fn rollback(&mut self) {
        self.inner.rollback()
    }
    fn object(&self, id: Id) -> Result<Option<Packed>> {
        self.inner.object(id)
    }
    fn object_ids(&self) -> Result<Vec<Id>> {
        self.inner.object_ids()
    }
    fn add_object(&mut self, id: Id, object: &Packed) -> Result<()> {
        self.step()?;
        self.inner.add_object(id, object)
    }
    fn references(&self) -> Result<BTreeMap<String, Id>> {
        self.inner.references()
    }
    fn set_reference(&mut self, name: &str, target: Option<Id>) -> Result<()> {
        self.step()?;
        self.inner.set_reference(name, target)
    }
    fn operations(&self) -> Result<Vec<Operation>> {
        self.inner.operations()
    }
    fn add_operation(&mut self, time: &str, kind: &str, who: &str) -> Result<i64> {
        self.step()?;
        self.inner.add_operation(time, kind, who)
    }
    fn add_move(&mut self, operation: i64, change: &Move) -> Result<()> {
        self.step()?;
        self.inner.add_move(operation, change)
    }
    fn working(&self, branch: &str) -> Result<Edits> {
        self.inner.working(branch)
    }
    fn set_working(&mut self, branch: &str, path: &str, edit: Option<&Edit>) -> Result<()> {
        self.step()?;
        self.inner.set_working(branch, path, edit)
    }
    fn rename_working(&mut self, from: &str, to: &str) -> Result<()> {
        self.step()?;
        self.inner.rename_working(from, to)
    }
    fn note(&self) -> Result<Option<Vec<u8>>> {
        self.inner.note()
    }
    fn set_note(&mut self, note: Option<&[u8]>) -> Result<()> {
        self.step()?;
        self.inner.set_note(note)
    }
}

// ---- tests ----

#[test]
fn both_backends_agree_on_random_histories() {
    let folder = Folder::new("random");
    for seed in 1..=12 {
        let path = folder.file(&format!("{seed}.docgit"));
        let mut memory = Store::create(Memory::default(), &draft(), &chair(), "Start\n").unwrap();
        let sqlite = Sqlite::create(&path).unwrap();
        let mut sqlite = Store::create(sqlite, &draft(), &chair(), "Start\n").unwrap();
        let mut dice = [Random(seed * 7919), Random(seed * 7919)];
        let mut kept: BTreeMap<Id, Files> = BTreeMap::new();
        let mut done = 0;
        for step in 1..=60 {
            let before = seen(&memory);
            let result = act(&mut memory, &mut dice[0], step);
            assert_eq!(
                result,
                act(&mut sqlite, &mut dice[1], step),
                "{seed}.{step}"
            );
            let after = seen(&memory);
            assert_eq!(after, seen(&sqlite), "{seed}.{step}");
            match result {
                Ok(()) => done += 1,
                Err(_) => assert_eq!(before, after, "a refusal changed something"),
            }
            for id in after.branches.values() {
                kept.entry(*id)
                    .or_insert_with(|| memory.files(*id).unwrap());
            }
        }
        assert!(done > 25, "too many refusals: {done}");
        // I1: every commit ever made still reads the same, after closing the file too.
        let before = seen(&sqlite);
        drop(sqlite);
        let sqlite = Store::open(Sqlite::open(&path).unwrap()).unwrap();
        assert_eq!(seen(&sqlite), before);
        for (id, files) in &kept {
            assert_eq!(&sqlite.files(*id).unwrap(), files);
        }
        assert_eq!(sqlite.verify().unwrap(), Damage::new());
    }
}

#[test]
fn an_interruption_at_any_write_changes_nothing() {
    let folder = Folder::new("cut");
    let mut cuts = 0;
    for seed in 1..=3 {
        let path = folder.file(&format!("{seed}.docgit"));
        let copy = folder.file("copy.docgit");
        let left = Rc::new(Cell::new(usize::MAX));
        let journal = |p: &Path| PathBuf::from(format!("{}-journal", p.display()));
        // What a power cut leaves on disk: the file and its journal, in mid-transaction.
        let cut = {
            let (path, copy) = (path.clone(), copy.clone());
            move || {
                std::fs::copy(&path, &copy).unwrap();
                let _ = std::fs::remove_file(journal(&copy));
                let _ = std::fs::copy(journal(&path), journal(&copy));
            }
        };
        let backend = Failing {
            inner: Sqlite::create(&path).unwrap(),
            left: left.clone(),
            cut: Rc::new(cut),
        };
        let mut store = Store::create(backend, &draft(), &chair(), "Start\n").unwrap();
        let mut dice = Random(seed * 104_729);
        for step in 1..=40 {
            let before = seen(&store);
            let start = dice.0;
            for writes in 0.. {
                dice.0 = start;
                left.set(writes);
                let result = act(&mut store, &mut dice, step);
                left.set(usize::MAX);
                if result != Err(Error::Storage("interrupted".into())) {
                    break;
                }
                cuts += 1;
                assert_eq!(seen(&store), before, "{seed}.{step}, write {writes}");
                let copy = Store::open(Sqlite::open(&copy).unwrap()).unwrap();
                assert_eq!(seen(&copy), before, "{seed}.{step}, power cut at {writes}");
            }
        }
        assert_eq!(store.verify().unwrap(), Damage::new());
    }
    assert!(cuts > 200, "{cuts}");
}

#[test]
fn an_interrupted_creation_leaves_no_project() {
    let folder = Folder::new("create");
    let path = folder.file("new.docgit");
    for writes in 0..100 {
        let backend = Failing {
            inner: Sqlite::create(&path).unwrap(),
            left: Rc::new(Cell::new(writes)),
            cut: Rc::new(|| {}),
        };
        if let Ok(store) = Store::create(backend, &draft(), &chair(), "Start\n") {
            assert!(writes > 5);
            assert_eq!(store.current("main").unwrap(), draft());
            return;
        }
        assert!(Sqlite::open(&path).is_err());
    }
    panic!("never created");
}

/// Runs in its own process and is killed by the test below.
#[test]
#[ignore = "started by a_killed_process_loses_nothing_it_committed"]
fn write_until_killed() {
    let path = std::env::var("DOCGIT_KILL").unwrap();
    let mut s = Store::open(Sqlite::open(Path::new(&path)).unwrap()).unwrap();
    for n in s.operations().unwrap().len().. {
        s.save("main", &edit("blocks/a1/a1b2", &n.to_string()))
            .unwrap();
        commit(&mut s, "main", &n.to_string());
    }
}

#[test]
fn a_killed_process_loses_nothing_it_committed() {
    let folder = Folder::new("kill");
    let path = folder.file("p.docgit");
    drop(Store::create(Sqlite::create(&path).unwrap(), &draft(), &chair(), "0").unwrap());
    let mut last = 1;
    for round in 0..12 {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "write_until_killed"])
            .env("DOCGIT_KILL", &path)
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(60 + 7 * round));
        child.kill().unwrap();
        child.wait().unwrap();
        let s = Store::open(Sqlite::open(&path).unwrap()).unwrap();
        let operations = s.operations().unwrap();
        assert!(operations.len() >= last);
        last = operations.len();
        let head = s.branches().unwrap()["main"];
        assert_eq!(operations[last - 1].moves[0].after, Some(head));
        assert_eq!(s.history(&[head]).unwrap().len(), last);
        // The text is the committed one, or the next one saved but not committed yet.
        let text = String::from_utf8(s.current("main").unwrap()["blocks/a1/a1b2"].clone());
        let number = match s.working("main").unwrap().is_empty() {
            true => last - 1,
            false => last,
        };
        if last > 1 {
            assert_eq!(text.unwrap(), number.to_string());
        }
        assert_eq!(s.verify().unwrap(), Damage::new());
    }
    assert!(last > 12, "the process never got to work: {last}");
}

#[test]
fn git_accepts_the_same_history() {
    let folder = Folder::new("git");
    let mut s = Store::create(Memory::default(), &draft(), &chair(), "Début\n").unwrap();
    let mut dice = Random(2026);
    for step in 1..=300 {
        let _ = act(&mut s, &mut dice, step);
    }
    // Objects are already in Git's encoding, so an export copies them.
    let repo = folder.file("project.git");
    let git = |args: &[&str]| {
        let mut command = Command::new("git");
        let out = command.arg("-C").arg(&repo).args(args).output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };
    let branches = s.branches().unwrap();
    let bytes = s.git_archive(branches.keys().next().unwrap()).unwrap();
    zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .unwrap()
        .extract(&folder.0)
        .unwrap();
    git(&["fsck", "--strict", "--no-progress"]);
    let heads: Vec<_> = s.backend().references().unwrap().into_values().collect();
    let ours: BTreeMap<_, _> = (s.history(&heads).unwrap().into_iter())
        .map(|(id, c)| {
            let parents: Vec<_> = c.parents.iter().map(Id::to_string).collect();
            let line = format!(
                "{}|{}|{}",
                parents.join(" "),
                c.author.name,
                c.author.when()
            );
            (id.to_string(), line)
        })
        .collect();
    let log = git(&["log", "--all", "--date=raw", "--format=%H=%P|%an|%ad"]);
    let theirs: BTreeMap<_, _> = (log.lines())
        .map(|l| l.split_once('=').unwrap())
        .map(|(id, line)| (id.to_owned(), line.to_owned()))
        .collect();
    assert_eq!(ours, theirs);
    let merges = (ours.values()).filter(|l| l.split('|').next().unwrap().contains(' '));
    assert!(
        ours.len() > 20 && merges.count() > 2,
        "{} commits",
        ours.len()
    );
    for (name, id) in s.branches().unwrap() {
        let paths = git(&[
            "ls-tree",
            "-r",
            "--name-only",
            &format!("refs/heads/{name}"),
        ]);
        let ours = s.files(id).unwrap();
        assert!(paths.lines().eq(ours.keys()));
        for (path, data) in ours {
            assert_eq!(git(&["show", &format!("{id}:{path}")]).as_bytes(), data);
        }
    }
}

#[test]
fn close_and_carry_on_the_next_day() {
    let folder = Folder::new("gate");
    let path = folder.file("marel.docgit");
    let open = || Store::open(Sqlite::open(&path).unwrap()).unwrap();
    let start = Store::create(
        Sqlite::create(&path).unwrap(),
        &draft(),
        &chair(),
        "Start\n",
    );
    let mut s = start.unwrap();
    let first = s.branches().unwrap()["main"];
    s.branch("council", first, &chair()).unwrap();
    s.save(
        "council",
        &edit("blocks/a1/a1b2", "Paiement sous 45 jours."),
    )
    .unwrap();
    let asked = commit(&mut s, "council", "45 jours\n");
    s.save("council", &edit("blocks/a1/a1c3", "Signature du Conseil"))
        .unwrap();
    s.save("main", &edit("blocks/b7/b7d4", "Annexe")).unwrap();
    drop(s);

    let mut s = open();
    assert_eq!(
        s.current("council").unwrap()["blocks/a1/a1b2"],
        b"Paiement sous 45 jours."
    );
    assert_eq!(
        s.current("council").unwrap()["blocks/a1/a1c3"],
        "Signature du Conseil".as_bytes()
    );
    assert_eq!(
        s.current("main").unwrap()["blocks/a1/a1b2"],
        draft()["blocks/a1/a1b2"]
    );
    assert_eq!(s.current("main").unwrap()["blocks/b7/b7d4"], b"Annexe");
    assert!(
        s.changed(first, asked)
            .unwrap()
            .iter()
            .eq(["blocks/a1/a1b2"])
    );

    // Delete the branch, use its name for another, then get the first one back.
    let deleted = s.delete_branch("council", &chair()).unwrap();
    s.branch("council", first, &chair()).unwrap();
    assert!(s.working("council").unwrap().is_empty());
    assert_eq!(
        s.undo(deleted, &chair()),
        Err(Error::Moved("refs/heads/council".into()))
    );
    s.rename_branch("council", "council-2", &chair()).unwrap();
    drop(s);
    let mut s = open();
    s.undo(deleted, &chair()).unwrap();
    assert_eq!(s.branches().unwrap()["council"], asked);
    assert_eq!(
        s.current("council").unwrap()["blocks/a1/a1c3"],
        "Signature du Conseil".as_bytes()
    );
}

#[test]
fn undoing_a_commit_keeps_the_text() {
    let mut s = Store::create(Memory::default(), &draft(), &chair(), "Start\n").unwrap();
    let first = s.branches().unwrap()["main"];
    s.save("main", &edit("blocks/a1/a1b2", "A")).unwrap();
    s.save("main", &[("blocks/a1/a1c3".into(), None)].into())
        .unwrap();
    let second = commit(&mut s, "main", "Session 1\n");
    s.save("main", &edit("blocks/b7/b7d4", "later")).unwrap();
    let text = s.current("main").unwrap();
    let last = s.operations().unwrap().len() as i64;
    let undone = s.undo(last, &chair()).unwrap();
    assert_eq!(s.branches().unwrap()["main"], first);
    assert_eq!(s.current("main").unwrap(), text);
    assert_eq!(s.working("main").unwrap().len(), 3);
    s.undo(undone, &chair()).unwrap();
    assert_eq!(s.branches().unwrap()["main"], second);
    assert_eq!(s.current("main").unwrap(), text);
    assert_eq!(s.working("main").unwrap().len(), 1);
    assert_eq!(s.undo(last, &chair()), Ok(last + 3));
    assert_eq!(s.undo(1, &chair()), Err(Error::CannotUndo(1)));
}

#[test]
fn text_typed_after_the_preview_stays_uncommitted() {
    let mut s = Store::create(Memory::default(), &draft(), &chair(), "Start\n").unwrap();
    s.save("main", &edit("blocks/a1/a1b2", "45")).unwrap();
    s.save("main", &edit("blocks/a1/a1c3", "Fin")).unwrap();
    let next = s.candidate("main", &[]).unwrap();
    // One passage changes again and the other returns to its committed wording.
    s.save("main", &edit("blocks/a1/a1b2", "60")).unwrap();
    s.save("main", &edit("blocks/a1/a1c3", "Signatures"))
        .unwrap();
    let id = s.commit(&next, &chair(), &chair(), "Session\n").unwrap();
    assert_eq!(s.files(id).unwrap()["blocks/a1/a1b2"], b"45");
    assert_eq!(s.files(id).unwrap()["blocks/a1/a1c3"], b"Fin");
    let now = s.current("main").unwrap();
    assert_eq!(now["blocks/a1/a1b2"], b"60");
    assert_eq!(now["blocks/a1/a1c3"], b"Signatures");
}

#[test]
fn a_stale_preview_is_refused() {
    let folder = Folder::new("two");
    let path = folder.file("p.docgit");
    let one = Store::create(
        Sqlite::create(&path).unwrap(),
        &draft(),
        &chair(),
        "Start\n",
    );
    let mut one = one.unwrap();
    let mut two = Store::open(Sqlite::open(&path).unwrap()).unwrap();
    one.save("main", &edit("blocks/a1/a1b2", "45")).unwrap();
    let stale = two.candidate("main", &[]).unwrap();
    commit(&mut one, "main", "First\n");
    one.save("main", &edit("blocks/a1/a1b2", "60")).unwrap();
    let before = seen(&one);
    let objects = one.backend().object_ids().unwrap();
    let result = two.commit(&stale, &chair(), &chair(), "Second\n");
    assert_eq!(result, Err(Error::Moved("refs/heads/main".into())));
    assert_eq!(seen(&one), before);
    assert_eq!(one.backend().object_ids().unwrap(), objects);
}

#[test]
fn damage_names_the_commits_that_need_the_object() {
    let folder = Folder::new("damage");
    let path = folder.file("p.docgit");
    let s = Store::create(
        Sqlite::create(&path).unwrap(),
        &draft(),
        &chair(),
        "Start\n",
    );
    let mut s = s.unwrap();
    s.save("main", &edit("blocks/a1/a1b2", "A distinct wording."))
        .unwrap();
    let second = commit(&mut s, "main", "2");
    s.save("main", &edit("outline", "s1\ns2\n")).unwrap();
    let third = commit(&mut s, "main", "3");
    s.save("main", &edit("blocks/a1/a1b2", "Another wording."))
        .unwrap();
    let fourth = commit(&mut s, "main", "4");
    drop(s);

    let db = rusqlite::Connection::open(&path).unwrap();
    let rows: Vec<(i64, Vec<u8>)> = db
        .prepare("SELECT rowid, data FROM object WHERE kind='blob' AND size=19")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let [(row, data)] = &rows[..] else {
        panic!("one object expected")
    };
    let set = "UPDATE object SET data=? WHERE rowid=?";
    let mut harmless = 0;
    for at in 0..data.len() {
        let mut bad = data.clone();
        bad[at] ^= 0x10;
        db.execute(set, rusqlite::params![bad, row]).unwrap();
        let s = Store::open(Sqlite::open(&path).unwrap()).unwrap();
        let damage = s.verify().unwrap();
        if damage.is_empty() {
            // Unused bits at the end of the compressed data. The text itself is intact.
            let text = &s.files(third).unwrap()["blocks/a1/a1b2"];
            assert_eq!(text, b"A distinct wording.");
            harmless += 1;
            continue;
        }
        let (id, commits) = damage.first_key_value().unwrap();
        assert_eq!(damage.len(), 1);
        assert!(
            commits
                .iter()
                .eq(&std::collections::BTreeSet::from([second, third]))
        );
        assert_eq!(s.files(third), Err(Error::Damaged(*id)));
        assert!(s.files(fourth).is_ok(), "the rest still opens");
    }
    assert!(harmless <= 1);
    // Well-formed data that holds other words of the same length.
    let raw = b"blob 19\0A distinct meaning.";
    let other = miniz_oxide::deflate::compress_to_vec_zlib(raw, 6);
    db.execute(set, rusqlite::params![other, row]).unwrap();
    let s = Store::open(Sqlite::open(&path).unwrap()).unwrap();
    assert!(matches!(s.files(third), Err(Error::Damaged(_))));
    assert_eq!(s.verify().unwrap().len(), 1);
    db.execute(set, rusqlite::params![&data[..5], row]).unwrap();
    assert_eq!(
        Store::open(Sqlite::open(&path).unwrap())
            .unwrap()
            .verify()
            .unwrap()
            .len(),
        1
    );
    db.execute("DELETE FROM object WHERE rowid=?", [row])
        .unwrap();
    let damage = Store::open(Sqlite::open(&path).unwrap())
        .unwrap()
        .verify()
        .unwrap();
    assert_eq!(damage.into_values().next().unwrap().len(), 2);
}

#[test]
fn a_newer_project_opens_read_only_and_other_files_are_refused() {
    let folder = Folder::new("version");
    let path = folder.file("p.docgit");
    drop(
        Store::create(
            Sqlite::create(&path).unwrap(),
            &draft(),
            &chair(),
            "Start\n",
        )
        .unwrap(),
    );
    assert!(matches!(Sqlite::create(&path), Err(Error::Exists(_))));
    let db = rusqlite::Connection::open(&path).unwrap();
    db.pragma_update(None, "user_version", VERSION + 1).unwrap();
    drop(db);
    let bytes = std::fs::read(&path).unwrap();
    let mut s = Store::open(Sqlite::open(&path).unwrap()).unwrap();
    let head = s.branches().unwrap()["main"];
    assert_eq!(s.files(head).unwrap(), draft());
    assert_eq!(s.save("main", &edit("outline", "x")), Err(Error::ReadOnly));
    assert_eq!(s.branch("x", head, &chair()), Err(Error::ReadOnly));
    drop(s);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);

    // A file that brings a trigger along is not one of ours.
    let hostile = folder.file("hostile.docgit");
    drop(
        Store::create(
            Sqlite::create(&hostile).unwrap(),
            &draft(),
            &chair(),
            "Start\n",
        )
        .unwrap(),
    );
    let db = rusqlite::Connection::open(&hostile).unwrap();
    db.execute_batch("CREATE TRIGGER t AFTER INSERT ON ref BEGIN DELETE FROM object; END")
        .unwrap();
    drop(db);
    assert!(matches!(Sqlite::open(&hostile), Err(Error::NotAProject)));

    let other = folder.file("other");
    std::fs::write(
        &other,
        "Not a database, but long enough to look like one. ".repeat(40),
    )
    .unwrap();
    assert!(matches!(Sqlite::open(&other), Err(Error::NotAProject)));
    std::fs::write(&other, "").unwrap();
    assert!(matches!(Sqlite::open(&other), Err(Error::NotAProject)));
    assert!(Sqlite::open(&folder.file("absent")).is_err());
    assert!(!folder.file("absent").exists());
}

#[test]
fn unsafe_names_are_refused() {
    let mut s = Store::create(Memory::default(), &draft(), &chair(), "Start\n").unwrap();
    let head = s.branches().unwrap()["main"];
    for name in [
        "", "a b", "a..b", ".a", "a/", "/a", "a//b", "a.lock", "a:b", "a~1", "@", "-a", "a\n",
        "a.", "HEAD", "a@{b",
    ] {
        assert_eq!(
            s.branch(name, head, &chair()),
            Err(Error::InvalidName(name.into()))
        );
    }
    s.branch("idée/présidence", head, &chair()).unwrap();
    for name in ["main", "main/x", "idée"] {
        assert_eq!(
            s.branch(name, head, &chair()),
            Err(Error::Exists(name.into()))
        );
    }
    s.rename_branch("main", "main/x", &chair()).unwrap();
    for path in [
        "",
        "/a",
        "a/../b",
        ".git/config",
        "a//b",
        "a\\b",
        "a b",
        "é",
    ] {
        assert_eq!(
            s.save("main/x", &edit(path, "")),
            Err(Error::InvalidName(path.into()))
        );
    }
    let bad = Signature {
        name: "A <b>".into(),
        ..chair()
    };
    assert!(s.delete_branch("main/x", &bad).is_err());
    s.delete_branch("idée/présidence", &chair()).unwrap();
    assert_eq!(s.delete_branch("main/x", &chair()), Err(Error::LastBranch));
}

#[test]
fn interrupt_each_write_while_closing_a_session() {
    use docgit_core::project::Project;
    use serde_json::json;
    let left = Rc::new(Cell::new(usize::MAX));
    let backend = Failing {
        inner: Memory::default(),
        left: left.clone(),
        cut: Rc::new(|| {}),
    };
    let mut req = json!({"title":"Agreement","message":"Draft","text":"First","who":"Chair","seed":"a".repeat(32),"time":1700000000});
    let mut project = Project::create(backend, &req).unwrap();
    let initial = project.run(&json!({"do":"points"}));
    for n in 0..50 {
        req["do"] = json!("negotiate");
        req["mode"] = json!("close-session");
        req["head"] = initial["head"].clone();
        let preview = project.run(&req);
        req["do"] = json!("finish");
        req["token"] = preview["token"].clone();
        req["message"] = json!("Session 3");
        left.set(n);
        let done = project.run(&req);
        left.set(usize::MAX);
        project = Project::open(project.into_store().into_backend()).unwrap();
        let now = project.run(&json!({"do":"points"}));
        if done["error"].is_null() {
            assert_ne!(now["head"], initial["head"]);
            assert!(n > 2);
            return;
        }
        assert_eq!(now, initial);
    }
    panic!("session never committed");
}

// Inspect raw pages as well as zlib streams, including stale data
// that is no longer reachable through SQLite or the object graph.
fn assert_absent_from_file(bytes: &[u8], needle: &[u8]) {
    let absent = |data: &[u8]| !data.windows(needle.len()).any(|s| s == needle);
    assert!(absent(bytes));
    for (offset, header) in bytes.windows(2).enumerate() {
        if header[0] == 0x78
            && u16::from_be_bytes([header[0], header[1]]) % 31 == 0
            && let Ok(data) =
                miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&bytes[offset..], 1 << 20)
        {
            assert!(absent(&data), "found text in stream at byte {offset}");
        }
    }
}

#[test]
fn removal_is_previewed_and_cleans_later_backups() {
    use docgit_core::project::Project;
    use serde_json::json;
    let dir = Folder::new("remove");
    let path = dir.file("original.docgit");
    let backup = dir.file("backup.docgit");
    let mut req = json!({"title":"Project","message":"First","text":"Keep Secret-CODE here","seed":"12345678901234567890123456789012","who":"Chair","time":1700000000});
    let mut p = Project::create(Sqlite::create(&path).unwrap(), &req).unwrap();
    let before = p.store().branches().unwrap();
    let packed = p
        .store()
        .backend()
        .object_ids()
        .unwrap()
        .into_iter()
        .map(|id| p.store().backend().object(id).unwrap().unwrap().data)
        .find(|bytes| {
            miniz_oxide::inflate::decompress_to_vec_zlib(bytes)
                .unwrap()
                .windows(11)
                .any(|s| s == b"Secret-CODE")
        })
        .unwrap();
    req["do"] = json!("cleanup");
    req["literal"] = json!("Secret-CODE");
    let plan = p.run(&req);
    assert!(plan["token"].is_string(), "{plan}");
    assert_eq!(before, p.store().branches().unwrap());
    req["confirm"] = json!("stale");
    assert_eq!(p.run(&req)["error"], "moved");
    assert_eq!(before, p.store().branches().unwrap());
    req["confirm"] = plan["token"].clone();
    let answer = p.run(&req);
    assert_eq!(answer["removed"], 1, "{answer}");
    assert!(p.store().verify().unwrap().is_empty());
    p.store().backend().copy_to(&backup).unwrap();
    drop(p);
    for file in [path, backup] {
        let bytes = std::fs::read(&file).unwrap();
        assert!(!bytes.windows(packed.len()).any(|s| s == packed));
        assert_absent_from_file(&bytes, b"Secret-CODE");
        let mut p = Project::open(Sqlite::open(&file).unwrap()).unwrap();
        let state = p.run(&json!({"do":"state"}));
        assert_eq!(state["doc"][0]["runs"][0][0], "Keep ███████████ here");
    }
}

#[test]
fn unused_objects_wait_for_recovery() {
    use docgit_core::project::Project;
    use serde_json::json;
    let dir = Folder::new("recover-objects");
    let path = dir.file("p.docgit");
    let mut s = Store::create(Sqlite::create(&path).unwrap(), &draft(), &chair(), "First").unwrap();
    let loose = s.keep(b"unused picture").unwrap();
    let mut p = Project::open(s.into_backend()).unwrap();
    for (day, count) in [(0, 0), (89, 0), (91, 1)] {
        let request =
            json!({"do":"cleanup","who":"Chair","time":1_700_000_000+day*86400,"prune":true});
        let answer = p.run(&request);
        assert_eq!(answer["removed"], count, "{answer}");
        assert_eq!(p.store().has(loose).unwrap(), count == 0);
        assert!(p.store().verify().unwrap().is_empty());
    }
}

#[test]
fn an_interrupted_join_adds_nothing() {
    use docgit_core::project::Project;
    use serde_json::json;
    let left = Rc::new(Cell::new(usize::MAX));
    let folder = Folder::new("join-cut");
    let backend = Failing {
        inner: Sqlite::create(&folder.file("ours.docgit")).unwrap(),
        left: left.clone(),
        cut: Rc::new(|| {}),
    };
    let mut req = json!({"title":"Agreement","message":"Draft","text":"First","who":"Chair","seed":"a".repeat(32),"time":1700000000});
    let mut ours = Project::create(backend, &req).unwrap();
    let copy = folder.file("theirs.docgit");
    ours.store().backend().inner.copy_to(&copy).unwrap();
    let mut theirs = Project::open(Sqlite::open(&copy).unwrap()).unwrap();
    // Both exported, one has a commit, and one has text that is not committed.
    let mut export = json!({"branch":"main","format":"docx","who":"Chair","time":1700000001});
    ours.export(&export).unwrap();
    export["time"] = json!(1700000002);
    theirs.export(&export).unwrap();
    let mut doc = theirs.run(&json!({"do":"state"}))["doc"].clone();
    for text in ["Second", "Third"] {
        doc[0]["runs"] = json!([[text]]);
        req["do"] = json!("save");
        req["doc"] = doc.clone();
        assert!(theirs.run(&req)["error"].is_null());
        if text == "Second" {
            for action in ["prepare", "commit"] {
                req["do"] = json!(action);
                assert!(theirs.run(&req)["error"].is_null());
            }
        }
    }
    let bundle = theirs.original(&json!({"do":"bundle"})).unwrap();
    let exports = |p: &Project<Failing<Sqlite>>| p.store().backend().references().unwrap()["refs/docgit/exports"];
    let before = (seen(ours.store()), exports(&ours));
    for n in 0..80 {
        req["do"] = json!("join");
        req["suffix"] = json!("copy");
        req["confirm"] = json!(null);
        assert!(ours.run_with(&req, &bundle)["error"].is_null());
        req["confirm"] = json!(true);
        left.set(n);
        let done = ours.run(&req);
        left.set(usize::MAX);
        if done["error"].is_null() {
            assert!(n > 10, "{n}");
            assert_eq!(ours.store().branches().unwrap().len(), 2);
            assert_ne!(exports(&ours), before.1);
            assert!(ours.store().verify().unwrap().is_empty());
            return;
        }
        assert_eq!((seen(ours.store()), exports(&ours)), before, "write {n}");
    }
    panic!("never joined");
}

#[test]
fn masking_requires_consent_for_originals_and_rechecks_uncommitted_text() {
    use docgit_core::project::Project;
    use serde_json::json;
    let folder = Folder::new("mask-originals");
    let path = folder.file("plan.docgit");
    let mut req = json!({"title":"Project","message":"First","file":"terms.md","seed":"12345678901234567890123456789012","who":"Chair","time":1700000000});
    let source = b"A Secret-**CODE** here.";
    let mut p = Project::from_document(Sqlite::create(&path).unwrap(), &req, source).unwrap();
    let original = p.store().branches().unwrap()["main"];
    let mut doc = p.run(&json!({"do":"state"}))["doc"].clone();
    assert_eq!(doc[0]["runs"][1][0], "CODE");
    req["do"] = json!("cleanup");
    req["literal"] = json!("Secret-CODE");
    assert_eq!(p.run(&req)["error"], "originals");
    req["stripOriginals"] = json!(true);
    let plan = p.run(&req);
    assert_eq!(plan["originals"], 1, "{plan}");
    assert_eq!(plan["matches"], 1);
    assert_eq!(
        p.original(&json!({"commit":original.to_string()})).unwrap(),
        source
    );
    doc[0]["runs"][2][0] = json!(" plus Secret-CODE.");
    assert!(p.run(&json!({"do":"save","doc":doc}))["error"].is_null());
    req["confirm"] = plan["token"].clone();
    assert_eq!(p.run(&req)["error"], "moved");
    assert_eq!(p.store().branches().unwrap()["main"], original);
    req["confirm"] = json!(null);
    let plan = p.run(&req);
    assert_eq!(plan["working"][0]["count"], 2, "{plan}");
    req["confirm"] = plan["token"].clone();
    let result = p.run(&req);
    assert_eq!(result["compacted"], true, "{result}");
    assert_eq!(result["matches"], 3);
    let backup = folder.file("later.docgit");
    p.store().backend().copy_to(&backup).unwrap();
    drop(p);
    for file in [&path, &backup] {
        let bytes = std::fs::read(file).unwrap();
        assert_absent_from_file(&bytes, b"Secret-CODE");
        assert_absent_from_file(&bytes, source);
    }
    let mut p = Project::open(Sqlite::hold(&path).unwrap()).unwrap();
    assert!(p.store().verify().unwrap().is_empty());
    let head = p.store().branches().unwrap()["main"];
    assert!(p.original(&json!({"commit":head.to_string()})).is_err());
    let state = p.run(&json!({"do":"state"}));
    assert_eq!(state["uncommitted"], true);
    assert_eq!(state["masked"], true);
    assert_eq!(state["doc"][0]["runs"][1][0], "████");
    assert_eq!(state["doc"][0]["runs"][2][0], " plus ███████████.");
    req["literal"] = json!("plus");
    req["stripOriginals"] = json!(false);
    req["confirm"] = json!(null);
    let next = p.run(&req);
    assert_eq!(next["originals"], 0, "{next}");
    assert_eq!(next["matches"], 1);
}
