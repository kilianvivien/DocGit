//! SQLite's native library, for desktop and for tests.
use super::{
    Error, Result,
    sql::{Database, Sql, Value},
};
use rusqlite::{Connection, OpenFlags, params_from_iter, types};
use std::{path::Path, time::Duration};

pub struct Native(Connection);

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
    Ok(Native(db))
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
