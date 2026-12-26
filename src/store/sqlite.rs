//! SQLite's native library, for desktop and for tests.
use super::{
    Error, Result,
    sql::{Database, Sql, Value},
};
use rusqlite::{Connection, OpenFlags, params_from_iter, types};
use std::{path::Path, time::Duration};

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
        let native = connect(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        let protected = native.0.is_readonly("main")?;
        let mut project = Self::attach(native)?;
        if protected {
            project.protect();
        }
        Ok(project)
    }

    /// Open a project for the desktop app, which must be its only writer. Another program that
    /// has it open is reported, and no file is left beside it once it is closed.
    pub fn hold(path: &Path) -> Result<Self> {
        let mut project = Self::open(path)?;
        if project.writable {
            project.claim()?;
        } else {
            project.protect();
        }
        Ok(project)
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
