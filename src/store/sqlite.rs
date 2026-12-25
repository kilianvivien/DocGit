//! A project in one SQLite file, for desktop and for tests.
use super::{Backend, Edit, Edits, Error, Id, Kind, Move, Operation, Packed, Result};
use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, params};
use std::{collections::BTreeMap, path::Path, time::Duration};

/// "DocG", so that other programs can recognize the file.
pub const APPLICATION: i32 = 0x446f_6347;
pub const VERSION: i32 = 1;

const SCHEMA: &str = "
CREATE TABLE object(id BLOB PRIMARY KEY, kind TEXT NOT NULL, size INTEGER NOT NULL, data BLOB NOT NULL);
CREATE TABLE ref(name TEXT PRIMARY KEY, target BLOB NOT NULL);
CREATE TABLE operation(id INTEGER PRIMARY KEY, time TEXT NOT NULL, kind TEXT NOT NULL, who TEXT NOT NULL);
CREATE TABLE ref_log(operation INTEGER NOT NULL, name TEXT NOT NULL, before BLOB, after BLOB);
CREATE TABLE working(branch TEXT, path TEXT, data BLOB, PRIMARY KEY(branch, path));
CREATE TABLE excluded(branch TEXT, item TEXT, PRIMARY KEY(branch, item));
CREATE TABLE cache(key TEXT PRIMARY KEY, value BLOB);
";

pub struct Sqlite {
    db: Connection,
    writable: bool,
    /// The tables are created in the same transaction as the first commit.
    empty: bool,
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        Error::Storage(error.to_string())
    }
}

fn configure(db: &Connection) -> Result<()> {
    db.busy_timeout(Duration::from_secs(2))?;
    // A received file must not run code of its own.
    db.pragma_update(None, "trusted_schema", false)?;
    db.pragma_update(None, "synchronous", "FULL")?;
    Ok(())
}

impl Sqlite {
    /// Start a project in a new file. An existing one is never replaced.
    pub fn create(path: &Path) -> Result<Self> {
        if path.metadata().is_ok_and(|m| m.len() > 0) {
            return Err(Error::Exists(path.display().to_string()));
        }
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE;
        let db = Connection::open_with_flags(path, flags)?;
        configure(&db)?;
        Ok(Self {
            db,
            writable: true,
            empty: true,
        })
    }

    /// Open a project. A newer format opens read-only and is never rewritten.
    pub fn open(path: &Path) -> Result<Self> {
        let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        let number = |name| db.pragma_query_value(None, name, |row| row.get::<_, i32>(0));
        // Anything unreadable here is not a database at all.
        if number("application_id").map_err(|_| Error::NotAProject)? != APPLICATION {
            return Err(Error::NotAProject);
        }
        let version = number("user_version")?;
        if version < 1 {
            return Err(Error::NotAProject);
        }
        if version > VERSION {
            let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
            db.pragma_update(None, "trusted_schema", false)?;
            return Ok(Self {
                db,
                writable: false,
                empty: false,
            });
        }
        configure(&db)?;
        let writable = !db.is_readonly("main")?;
        Ok(Self {
            db,
            writable,
            empty: false,
        })
    }

    fn run(&self, sql: &str, values: impl rusqlite::Params) -> Result<()> {
        self.db.prepare_cached(sql)?.execute(values)?;
        Ok(())
    }

    fn rows<T>(
        &self,
        sql: &str,
        values: impl rusqlite::Params,
        read: impl FnMut(&Row) -> rusqlite::Result<T>,
    ) -> Result<Vec<T>> {
        let mut statement = self.db.prepare_cached(sql)?;
        let rows = statement.query_map(values, read)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

fn id(row: &Row, column: usize) -> rusqlite::Result<Id> {
    row.get(column).map(Id)
}

fn maybe_id(row: &Row, column: usize) -> rusqlite::Result<Option<Id>> {
    row.get::<_, Option<[u8; 32]>>(column).map(|id| id.map(Id))
}

impl Backend for Sqlite {
    fn writable(&self) -> bool {
        self.writable
    }
    fn begin(&mut self) -> Result<()> {
        // Take the write lock first, so what is read next cannot change underneath.
        self.db.execute_batch("BEGIN IMMEDIATE")?;
        if self.empty {
            self.db.execute_batch(SCHEMA)?;
            self.db.pragma_update(None, "application_id", APPLICATION)?;
            self.db.pragma_update(None, "user_version", VERSION)?;
        }
        Ok(())
    }
    fn commit(&mut self) -> Result<()> {
        self.db.execute_batch("COMMIT")?;
        self.empty = false;
        Ok(())
    }
    fn rollback(&mut self) {
        // SQLite may already have rolled back by itself. Then there is nothing left to do.
        if !self.db.is_autocommit() {
            let _ = self.db.execute_batch("ROLLBACK");
        }
    }
    fn object(&self, wanted: Id) -> Result<Option<Packed>> {
        let mut query = self
            .db
            .prepare_cached("SELECT kind, size, data FROM object WHERE id=?")?;
        let row = query
            .query_row([wanted.0], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?, row.get(2)?))
            })
            .optional()?;
        row.map(|(kind, size, data)| {
            Ok(Packed {
                kind: Kind::parse(&kind).ok_or(Error::Damaged(wanted))?,
                size: size.try_into().map_err(|_| Error::Damaged(wanted))?,
                data,
            })
        })
        .transpose()
    }
    fn object_ids(&self) -> Result<Vec<Id>> {
        self.rows("SELECT id FROM object ORDER BY id", [], |row| id(row, 0))
    }
    fn add_object(&mut self, id: Id, object: &Packed) -> Result<()> {
        self.run(
            "INSERT OR IGNORE INTO object VALUES(?,?,?,?)",
            params![id.0, object.kind.name(), object.size as i64, object.data],
        )
    }
    fn references(&self) -> Result<BTreeMap<String, Id>> {
        let rows = self.rows("SELECT name, target FROM ref", [], |row| {
            Ok((row.get(0)?, id(row, 1)?))
        })?;
        Ok(rows.into_iter().collect())
    }
    fn set_reference(&mut self, name: &str, target: Option<Id>) -> Result<()> {
        match target {
            Some(id) => self.run(
                "INSERT OR REPLACE INTO ref VALUES(?,?)",
                params![name, id.0],
            ),
            None => self.run("DELETE FROM ref WHERE name=?", [name]),
        }
    }
    fn operations(&self) -> Result<Vec<Operation>> {
        let mut operations = self.rows(
            "SELECT id, time, kind, who FROM operation ORDER BY id",
            [],
            |row| {
                Ok(Operation {
                    id: row.get(0)?,
                    time: row.get(1)?,
                    kind: row.get(2)?,
                    who: row.get(3)?,
                    moves: Vec::new(),
                })
            },
        )?;
        let moves = self.rows(
            "SELECT operation, name, before, after FROM ref_log ORDER BY rowid",
            [],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    Move {
                        name: row.get(1)?,
                        before: maybe_id(row, 2)?,
                        after: maybe_id(row, 3)?,
                    },
                ))
            },
        )?;
        for (operation, change) in moves {
            if let Ok(i) = operations.binary_search_by_key(&operation, |o| o.id) {
                operations[i].moves.push(change);
            }
        }
        Ok(operations)
    }
    fn add_operation(&mut self, time: &str, kind: &str, who: &str) -> Result<i64> {
        self.run(
            "INSERT INTO operation(time, kind, who) VALUES(?,?,?)",
            [time, kind, who],
        )?;
        Ok(self.db.last_insert_rowid())
    }
    fn add_move(&mut self, operation: i64, change: &Move) -> Result<()> {
        self.run(
            "INSERT INTO ref_log VALUES(?,?,?,?)",
            params![
                operation,
                change.name,
                change.before.map(|id| id.0),
                change.after.map(|id| id.0)
            ],
        )
    }
    fn working(&self, branch: &str) -> Result<Edits> {
        let rows = self.rows(
            "SELECT path, data FROM working WHERE branch=?",
            [branch],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        Ok(rows.into_iter().collect())
    }
    fn set_working(&mut self, branch: &str, path: &str, edit: Option<&Edit>) -> Result<()> {
        match edit {
            Some(data) => self.run(
                "INSERT OR REPLACE INTO working VALUES(?,?,?)",
                params![branch, path, data],
            ),
            None => self.run(
                "DELETE FROM working WHERE branch=? AND path=?",
                [branch, path],
            ),
        }
    }
    fn rename_working(&mut self, from: &str, to: &str) -> Result<()> {
        self.run("UPDATE working SET branch=? WHERE branch=?", [to, from])
    }
}
