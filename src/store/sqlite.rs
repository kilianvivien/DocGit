//! SQLite's native library, for desktop and for tests.
use super::{
    Error, Result,
    sql::{Database, FORMAT, Format, Sql, Value},
};
use rusqlite::{Connection, OpenFlags, params_from_iter, types};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

/// A connection. When it holds the write lock, also which file it locked.
pub struct Native(Connection, Option<Place>);

/// The number of a file on its disk. Windows does not let an open file be replaced.
type Place = (u64, u64);

#[cfg(unix)]
fn place(path: &str) -> Option<Place> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(path).ok().map(|m| (m.dev(), m.ino()))
}
#[cfg(not(unix))]
fn place(_: &str) -> Option<Place> {
    Some((0, 0))
}

/// With the lock held, SQLite keeps an empty journal beside the project, even after closing. Remove
/// it, unless another file took the name meanwhile: a journal there would belong to that one.
impl Drop for Native {
    fn drop(&mut self) {
        if self.1.is_some() && self.0.path().and_then(place) == self.1 {
            for pragma in [
                "locking_mode=NORMAL",
                "journal_mode=TRUNCATE",
                "journal_mode=DELETE",
            ] {
                let _ = self.run(&format!("PRAGMA {pragma}"), &[]);
            }
        }
    }
}

/// A project in a file on disk.
pub type Sqlite = Database<Native>;

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        use rusqlite::ErrorCode::{DatabaseBusy, DatabaseLocked};
        if matches!(
            error.sqlite_error_code(),
            Some(DatabaseBusy | DatabaseLocked)
        ) {
            return Self::Busy;
        }
        Error::Storage(error.to_string())
    }
}

fn native(value: &Value) -> types::Value {
    match value.clone() {
        Value::Null => types::Value::Null,
        Value::Int(n) => types::Value::Integer(n),
        Value::Text(text) => types::Value::Text(text),
        Value::Blob(bytes) => types::Value::Blob(bytes),
    }
}

impl Sql for Native {
    fn run(&self, statement: &str, values: &[Value]) -> Result<Vec<Vec<Value>>> {
        let mut statement = self.0.prepare_cached(statement)?;
        let columns = statement.column_count();
        let mut rows = statement.query(params_from_iter(values.iter().map(native)))?;
        let mut found = Vec::new();
        while let Some(row) = rows.next()? {
            let read = |i| {
                Ok(match row.get(i)? {
                    types::Value::Null => Value::Null,
                    types::Value::Integer(n) => Value::Int(n),
                    types::Value::Text(text) => Value::Text(text),
                    types::Value::Blob(bytes) => Value::Blob(bytes),
                    types::Value::Real(_) => {
                        return Err(Error::Storage(
                            "unexpected number in the project file".into(),
                        ));
                    }
                })
            };
            found.push((0..columns).map(read).collect::<Result<_>>()?);
        }
        Ok(found)
    }
}

fn connect(path: &Path, flags: OpenFlags) -> Result<Native> {
    let db = Connection::open_with_flags(path, flags)?;
    db.busy_timeout(Duration::from_secs(2))?;
    Ok(Native(db, None))
}

impl Sqlite {
    /// Start a project in a new file. An existing one is never replaced.
    pub fn create(path: &Path) -> Result<Self> {
        if path.metadata().is_ok_and(|m| m.len() > 0) {
            return Err(Error::Exists(path.display().to_string()));
        }
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE;
        Self::start(connect(path, flags)?)
    }

    /// Open a project. A newer format, or a protected file, opens read-only.
    pub fn open(path: &Path) -> Result<Self> {
        Self::open_as(path, &FORMAT)
    }

    fn open_as(path: &Path, format: &Format) -> Result<Self> {
        let native = connect(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        let protected = native.0.is_readonly("main")?;
        let mut project = Self::attach_as(native, format)?;
        if protected {
            project.protect();
        }
        Ok(project)
    }

    /// Open a project for the desktop app, which must be its only writer. Another program that
    /// has it open is reported, and no file is left beside it once it is closed.
    ///
    /// A project of an earlier format is brought to this one, after a copy of it was written
    /// beside it and read back. Without that copy, or when a step fails, it opens read-only.
    pub fn hold(path: &Path) -> Result<Self> {
        Self::hold_as(path, &FORMAT)
    }

    fn hold_as(path: &Path, format: &Format) -> Result<Self> {
        let mut project = Self::open_as(path, format)?;
        if project.writable {
            project.claim()?;
        } else if project.older() && !project.db.0.is_readonly("main")? {
            project.claim()?;
            if let Ok(copy) = project.keep_before(path)
                && project.upgrade(format).is_err()
            {
                // The project is as it was, so the copy we just made has no use.
                let _ = std::fs::remove_file(copy);
            }
        } else {
            project.protect();
        }
        Ok(project)
    }

    /// A copy beside the project, as it was. An earlier one is never replaced, and it has its name
    /// only once it is whole.
    fn keep_before(&self, path: &Path) -> Result<PathBuf> {
        let storage = |e: std::io::Error| Error::Storage(e.to_string());
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        // Room for the rest of the name on a disk that counts bytes.
        let name: String = name.chars().take(50).collect();
        let part = path.with_file_name(format!(".docgit-before-{name}"));
        let journal = path.with_file_name(format!(".docgit-before-{name}-journal"));
        let clean = || {
            let _ = std::fs::remove_file(&part);
            let _ = std::fs::remove_file(&journal);
        };
        // A program that was stopped can have left a part of one.
        clean();
        let whole = || -> Result<bool> {
            self.copy_to(&part)?;
            let kept = connect(&part, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
            Ok(kept.run("PRAGMA quick_check", &[])? == [[Value::Text("ok".into())]])
        };
        let done = match whole() {
            Ok(true) => (1..100)
                .map(|n| match n {
                    1 => format!("{name} (before upgrade).docgit"),
                    n => format!("{name} (before upgrade {n}).docgit"),
                })
                .map(|name| path.with_file_name(name))
                .find(|copy| copy.symlink_metadata().is_err())
                .ok_or_else(|| Error::Exists(path.display().to_string()))
                .and_then(|copy| {
                    std::fs::rename(&part, &copy)
                        .map(|()| copy)
                        .map_err(storage)
                }),
            Ok(false) => Err(Error::Unsupported),
            Err(error) => Err(error),
        };
        if done.is_err() {
            clean();
        }
        // The name is safe only once its folder is stored. Some disks refuse this.
        #[cfg(unix)]
        if let (Ok(_), Some(folder)) = (&done, path.parent()) {
            let _ = std::fs::File::open(folder).and_then(|folder| folder.sync_all());
        }
        done
    }

    /// Keep the write lock of a project until it is closed.
    pub fn claim(&mut self) -> Result<()> {
        // A write-ahead log leaves extra files and does not work on network drives.
        for pragma in [
            "locking_mode=EXCLUSIVE",
            "journal_mode=DELETE",
            // Only macOS knows the difference between handing data to the disk and storing it.
            "fullfsync=ON",
            "cache_size=-32000",
        ] {
            self.db.run(&format!("PRAGMA {pragma}"), &[])?;
        }
        self.db.run("BEGIN EXCLUSIVE", &[])?;
        self.db.run("COMMIT", &[])?;
        self.db.1 = self.db.0.path().and_then(place);
        Ok(())
    }

    /// Write a complete copy to a new file. Reading the project file directly would release its
    /// lock when the file is closed, so SQLite makes the copy.
    pub fn copy_to(&self, path: &Path) -> Result<()> {
        if path.symlink_metadata().is_ok() {
            return Err(Error::Exists(path.display().to_string()));
        }
        (self.db.0).backup("main", path, None::<fn(rusqlite::backup::Progress)>)?;
        Ok(())
    }

    /// Whether SQLite finds the file well formed.
    pub fn sound(&self) -> Result<bool> {
        Ok(self.db.run("PRAGMA quick_check", &[])? == [[Value::Text("ok".into())]])
    }
}

#[test]
fn full_database_rolls_back_the_whole_save_and_accepts_a_retry() {
    use crate::store::{Signature, Store};

    // Make SQLite return SQLITE_FULL without filling the machine's disk.
    let db = Sqlite::start(Native(Connection::open_in_memory().unwrap(), None)).unwrap();
    let who = Signature {
        name: "Ana".into(),
        time: 1700000000,
        offset: 0,
    };
    let files = [("a".into(), b"first".to_vec())].into();
    let mut store = Store::create(db, &files, &who, "Start").unwrap();
    store
        .save("main", &[("a".into(), Some(b"draft".to_vec()))].into())
        .unwrap();
    let before = store.current("main").unwrap();
    let heads = store.branches().unwrap();
    let edits = [
        ("a".into(), Some(b"replacement".to_vec())),
        ("b".into(), Some(vec![42; 1 << 20])),
    ]
    .into();
    // Setting a smaller limit clamps it to the current page count.
    store
        .backend()
        .db
        .run("PRAGMA max_page_count=1", &[])
        .unwrap();
    assert!(
        matches!(store.save("main", &edits), Err(Error::Storage(message)) if message.contains("full"))
    );
    assert_eq!(store.current("main").unwrap(), before);
    assert_eq!(store.branches().unwrap(), heads);
    assert!(store.verify().unwrap().is_empty());

    store
        .backend()
        .db
        .run("PRAGMA max_page_count=65536", &[])
        .unwrap();
    store.save("main", &edits).unwrap();
    assert_eq!(store.working("main").unwrap(), edits);
    assert!(store.backend().sound().unwrap());
}

#[test]
fn interrupted_masking_restores_history_and_allows_retry() {
    use crate::project::Project;
    use serde_json::json;
    let db = Sqlite::start(Native(Connection::open_in_memory().unwrap(), None)).unwrap();
    let mut project = Project::create(
        db,
        &json!({
            "title":"Plan","message":"First","text":"A synthetic example",
            "seed":"12345678901234567890123456789012","who":"Chair","time":1700000000
        }),
    )
    .unwrap();
    let before = project.store().branches().unwrap();
    let files = project.store().current("main").unwrap();
    let mut req = json!({"do":"cleanup","literal":"synthetic","who":"Chair","time":1700000000});
    req["confirm"] = project.run(&req)["token"].clone();
    assert!(req["confirm"].is_string());
    project.store().backend().db.run("CREATE TEMP TRIGGER fail_removal BEFORE DELETE ON object BEGIN SELECT RAISE(ABORT,'interrupted'); END",&[]).unwrap();
    assert!(project.run(&req)["error"].is_string());
    assert_eq!(project.store().branches().unwrap(), before);
    assert_eq!(project.store().current("main").unwrap(), files);
    assert!(project.store().verify().unwrap().is_empty());
    project
        .store()
        .backend()
        .db
        .run("DROP TRIGGER fail_removal", &[])
        .unwrap();
    assert_eq!(project.run(&req)["compacted"], true);
    assert_ne!(project.store().branches().unwrap(), before);
    assert!(project.store().verify().unwrap().is_empty());
}

#[cfg(all(test, target_os = "linux"))]
#[path = "../../tests/strace/mod.rs"]
mod strace;

#[cfg(test)]
mod upgrade {
    use super::*;
    use crate::project::Project;
    use crate::store::{Backend, VERSION, sql::Step};
    use serde_json::json;

    const OLD: &str = "CREATE TABLE cache(key TEXT PRIMARY KEY, value BLOB)";
    const NEW: &str = "CREATE TABLE added(name TEXT PRIMARY KEY)";
    const WRONG: &str = "CREATE TABLE surprise(name TEXT)";

    fn next(run: &'static [&'static str]) -> Format {
        let tables: Vec<_> = FORMAT.tables.iter().copied().chain([NEW]).collect();
        let step = Step {
            from: VERSION,
            had: FORMAT.tables,
            run,
        };
        assert!(FORMAT.tables.contains(&OLD));
        Format {
            version: VERSION + 1,
            tables: tables.leak(),
            steps: vec![step].leak(),
        }
    }
    fn copies(folder: &Path) -> Vec<String> {
        let all = std::fs::read_dir(folder).unwrap();
        let name = |e: std::io::Result<std::fs::DirEntry>| e.unwrap().file_name().into_string();
        let mut all: Vec<_> = all.map(|e| name(e).unwrap()).collect();
        all.sort();
        all
    }

    #[test]
    fn an_older_project_is_copied_first_and_a_failure_leaves_it_as_it_was() {
        let folder = std::env::temp_dir().join(format!("docgit-upgrade-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("Traité.docgit");
        let first = json!({"title": "Plan", "message": "First", "text": "One", "who": "Chair",
            "seed": "1".repeat(32), "time": 1_700_000_000});
        let made = Project::create(Sqlite::create(&path).unwrap(), &first).unwrap();
        let heads = made.store().branches().unwrap();
        drop(made);
        let before = std::fs::read(&path).unwrap();

        // Reading alone changes nothing.
        let read = Sqlite::open_as(&path, &next(&[NEW])).unwrap();
        assert!(!read.writable() && read.older() && !read.newer());
        drop(read);
        assert_eq!(copies(&folder), ["Traité.docgit"]);

        // A step that fails, and one that makes other tables than it should.
        for steps in [&[NEW, "no statement"][..], &[WRONG]] {
            let project = Sqlite::hold_as(&path, &next(steps)).unwrap();
            assert!(!project.writable() && project.older());
            drop(project);
            assert_eq!(copies(&folder), ["Traité.docgit"]);
            assert_eq!(std::fs::read(&path).unwrap(), before);
        }
        let project = Sqlite::hold_as(&path, &next(&[NEW])).unwrap();
        assert!(project.writable() && !project.older());
        drop(project);
        let kept = "Traité (before upgrade).docgit";
        assert_eq!(copies(&folder), [kept, "Traité.docgit"]);

        // This version refuses to write to the new one. The copy opens and has everything.
        assert!(Sqlite::open(&path).unwrap().newer());
        let kept = Project::open(Sqlite::hold(&folder.join(kept)).unwrap()).unwrap();
        assert_eq!(kept.store().branches().unwrap(), heads);
        drop(kept);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Run it with `cargo test -p docgit-core --lib -- --ignored`.
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "needs strace"]
    fn an_upgrade_stopped_at_each_write_loses_nothing() {
        use super::strace::{self, End, Fault};
        const NAME: &str = "Plan.docgit";
        let messages = |path: &Path| {
            let store = Sqlite::open_as(path, &next(&[NEW])).unwrap();
            assert!(store.sound().unwrap(), "{path:?}");
            let older = store.older();
            let project = Project::open(store).unwrap();
            assert!(project.store().verify().unwrap().is_empty(), "{path:?}");
            (older, project.store().branches().unwrap())
        };
        if let Some(folder) = strace::child() {
            strace::ready();
            let project = Sqlite::hold_as(&folder.join(NAME), &next(&[NEW]));
            strace::end(project.is_ok_and(|project| project.writable()));
        }
        let set = |folder: &Path| {
            let first = json!({"title": "Plan", "message": "First", "text": "One", "who": "Chair",
                "seed": "1".repeat(32), "time": 1_700_000_000});
            Project::create(Sqlite::create(&folder.join(NAME)).unwrap(), &first).unwrap();
        };
        let root = std::env::temp_dir().join(format!("docgit-steps-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let sample = root.join("sample");
        std::fs::create_dir_all(&sample).unwrap();
        set(&sample);
        let heads = messages(&sample.join(NAME)).1;
        let test = "store::sqlite::upgrade::an_upgrade_stopped_at_each_write_loses_nothing";
        strace::each(test, &root, set, |folder, fault, end| {
            let path = folder.join(NAME);
            let (older, now) = messages(&path);
            assert_eq!(now, heads);
            assert!(end != End::Done || !older);
            // Once the project has changed, the copy from before is whole.
            let copy = folder.join("Plan (before upgrade).docgit");
            if !older {
                assert_eq!(messages(&copy), (true, heads.clone()));
            } else if copy.exists() {
                // It has its name only when it is whole. A refused upgrade takes it away again.
                assert_eq!(messages(&copy), (true, heads.clone()));
                assert_ne!(fault, Fault::Full);
            }
            if fault == Fault::Full {
                assert_eq!(copies(folder).len(), if older { 1 } else { 2 });
            }
            // The next time, it works.
            let project = Sqlite::hold_as(&path, &next(&[NEW])).unwrap();
            assert!(project.writable() && !project.older());
            drop(project);
            assert_eq!(messages(&path), (false, heads.clone()));
            assert!(!copies(folder).iter().any(|name| name.starts_with('.')));
        });
        std::fs::remove_dir_all(&root).unwrap();
    }
}
