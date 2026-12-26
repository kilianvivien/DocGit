//! A project in one SQLite file. The statements are the same on every platform.
//! Only the way to reach SQLite differs.
use super::{Backend, Edit, Edits, Error, Id, Kind, Move, Operation, Packed, Result};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Null,
    Int(i64),
    Text(String),
    Blob(Vec<u8>),
}

/// A connection to SQLite. `run` executes one statement and returns all its rows.
pub trait Sql {
    fn run(&self, statement: &str, values: &[Value]) -> Result<Vec<Vec<Value>>>;
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<Id> for Value {
    fn from(id: Id) -> Self {
        Self::Blob(id.0.to_vec())
    }
}

impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Null, Into::into)
    }
}

/// A value of another type than expected means that something else wrote the file.
fn odd<T>() -> Result<T> {
    Err(Error::Storage(
        "unexpected value in the project file".into(),
    ))
}

impl Value {
    fn int(&self) -> Result<i64> {
        match self {
            Self::Int(n) => Ok(*n),
            _ => odd(),
        }
    }
    fn text(&self) -> Result<String> {
        match self {
            Self::Text(text) => Ok(text.clone()),
            _ => odd(),
        }
    }
    fn blob(&self) -> Result<Vec<u8>> {
        match self {
            Self::Blob(bytes) => Ok(bytes.clone()),
            _ => odd(),
        }
    }
    fn id(&self) -> Result<Id> {
        self.blob()?.try_into().map(Id).or_else(|_| odd())
    }
    fn maybe<T>(&self, read: impl Fn(&Self) -> Result<T>) -> Result<Option<T>> {
        match self {
            Self::Null => Ok(None),
            value => read(value).map(Some),
        }
    }
}

/// "DocG", so that other programs can recognize the file.
pub const APPLICATION: i32 = 0x446f_6347;
pub const VERSION: i32 = 1;

const SCHEMA: [&str; 7] = [
    "CREATE TABLE object(id BLOB PRIMARY KEY, kind TEXT NOT NULL, size INTEGER NOT NULL, data BLOB NOT NULL)",
    "CREATE TABLE ref(name TEXT PRIMARY KEY, target BLOB NOT NULL)",
    "CREATE TABLE operation(id INTEGER PRIMARY KEY, time TEXT NOT NULL, kind TEXT NOT NULL, who TEXT NOT NULL)",
    "CREATE TABLE ref_log(operation INTEGER NOT NULL, name TEXT NOT NULL, before BLOB, after BLOB)",
    "CREATE TABLE working(branch TEXT, path TEXT, data BLOB, PRIMARY KEY(branch, path))",
    "CREATE TABLE excluded(branch TEXT, item TEXT, PRIMARY KEY(branch, item))",
    "CREATE TABLE cache(key TEXT PRIMARY KEY, value BLOB)",
];

pub struct Database<C> {
    pub(super) db: C,
    pub(super) writable: bool,
    newer: bool,
    /// The tables are created in the same transaction as the first commit.
    empty: bool,
}

/// What `attach` found in a file.
enum Format {
    Current,
    Newer,
}

fn inspect(db: &impl Sql) -> Result<Format> {
    // Anything unreadable here is not a database at all.
    let number = |name: &str| -> Result<i64> {
        let rows = db.run(&format!("PRAGMA {name}"), &[]);
        rows.map_err(|error| match error {
            Error::Busy => error,
            _ => Error::NotAProject,
        })?[0][0]
            .int()
    };
    if number("application_id")? != APPLICATION as i64 {
        return Err(Error::NotAProject);
    }
    match number("user_version")? {
        version if version > VERSION as i64 => return Ok(Format::Newer),
        version if version == VERSION as i64 => {}
        _ => return Err(Error::NotAProject),
    }
    // A trigger or a view in a received file could change what our statements do.
    let found = db.run("SELECT sql FROM sqlite_schema WHERE sql IS NOT NULL", &[])?;
    let known = |row: &Vec<Value>| matches!(&row[0], Value::Text(sql) if SCHEMA.contains(&&**sql));
    if found.len() != SCHEMA.len() || !found.iter().all(known) {
        return Err(Error::NotAProject);
    }
    Ok(Format::Current)
}

impl<C: Sql> Database<C> {
    /// Use an empty database for a new project.
    pub fn start(db: C) -> Result<Self> {
        db.run("PRAGMA trusted_schema=OFF", &[])?;
        db.run("PRAGMA synchronous=FULL", &[])?;
        if !db.run("SELECT 1 FROM sqlite_schema", &[])?.is_empty() {
            return Err(Error::Exists("project".into()));
        }
        Ok(Self {
            db,
            writable: true,
            newer: false,
            empty: true,
        })
    }

    /// Use an existing project. A newer format can be read and is never rewritten.
    pub fn attach(db: C) -> Result<Self> {
        // A received file must not run code of its own.
        db.run("PRAGMA trusted_schema=OFF", &[])?;
        let writable = matches!(inspect(&db)?, Format::Current);
        db.run("PRAGMA synchronous=FULL", &[])?;
        Ok(Self {
            db,
            writable,
            newer: !writable,
            empty: false,
        })
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn protect(&mut self) {
        self.writable = false;
    }

    fn run(&self, statement: &str, values: &[Value]) -> Result<()> {
        self.db.run(statement, values).map(|_| ())
    }
}

impl<C: Sql> Backend for Database<C> {
    fn maintenance(
        &mut self,
        request: &serde_json::Value,
        who: &super::Signature,
    ) -> Result<serde_json::Value> {
        super::maintenance::run(self, request, who)
    }
    fn compact(&self) -> Result<()> {
        self.run("VACUUM", &[])?;
        if self.db.run("PRAGMA quick_check", &[])? != [[Value::Text("ok".into())]] {
            return Err(Error::Unsupported);
        }
        Ok(())
    }
    fn writable(&self) -> bool {
        self.writable
    }
    fn newer(&self) -> bool {
        self.newer
    }
    fn removal_tokens(&self) -> Result<BTreeSet<Id>> {
        let keys = self
            .db
            .run("SELECT key FROM cache WHERE key LIKE 'removed/%'", &[])?;
        keys.into_iter()
            .map(|row| {
                row[0]
                    .text()?
                    .strip_prefix("removed/")
                    .and_then(Id::parse)
                    .ok_or(Error::Unsupported)
            })
            .collect()
    }
    fn removed(&self) -> Result<BTreeMap<Id, Id>> {
        let query = "SELECT value FROM cache WHERE key LIKE 'removed/%'";
        let mut all = BTreeMap::new();
        for row in self.db.run(query, &[])? {
            let plan: BTreeMap<String, String> =
                serde_json::from_slice(&row[0].blob()?).or_else(|_| odd())?;
            for (old, new) in plan {
                let pair = Id::parse(&old).zip(Id::parse(&new));
                all.extend([pair.map_or_else(odd, Ok)?]);
            }
        }
        Ok(all)
    }
    fn begin(&mut self) -> Result<()> {
        // Take the write lock first, so what is read next cannot change underneath.
        self.run("BEGIN IMMEDIATE", &[])?;
        if self.empty {
            for table in SCHEMA {
                self.run(table, &[])?;
            }
            self.run(&format!("PRAGMA application_id={APPLICATION}"), &[])?;
            self.run(&format!("PRAGMA user_version={VERSION}"), &[])?;
        }
        Ok(())
    }
    fn commit(&mut self) -> Result<()> {
        self.run("COMMIT", &[])?;
        self.empty = false;
        Ok(())
    }
    fn rollback(&mut self) {
        // This fails when SQLite has already rolled back. Then there is nothing left to do.
        let _ = self.run("ROLLBACK", &[]);
    }
    fn object(&self, id: Id) -> Result<Option<Packed>> {
        let rows = (self.db).run(
            "SELECT kind, size, data FROM object WHERE id=?",
            &[id.into()],
        )?;
        let Some(row) = rows.into_iter().next() else {
            return Ok(None);
        };
        let read = || {
            Some(Packed {
                kind: Kind::parse(&row[0].text().ok()?)?,
                size: row[1].int().ok()?.try_into().ok()?,
                data: row[2].blob().ok()?,
            })
        };
        read().map(Some).ok_or(Error::Damaged(id))
    }
    fn object_ids(&self) -> Result<Vec<Id>> {
        let rows = self.db.run("SELECT id FROM object ORDER BY id", &[])?;
        rows.iter().map(|row| row[0].id()).collect()
    }
    fn add_object(&mut self, id: Id, object: &Packed) -> Result<()> {
        let values = [
            id.into(),
            object.kind.name().into(),
            Value::Int(object.size as i64),
            Value::Blob(object.data.clone()),
        ];
        self.run("INSERT OR IGNORE INTO object VALUES(?,?,?,?)", &values)
    }
    fn references(&self) -> Result<BTreeMap<String, Id>> {
        let rows = self.db.run("SELECT name, target FROM ref", &[])?;
        (rows.iter())
            .map(|row| Ok((row[0].text()?, row[1].id()?)))
            .collect()
    }
    fn set_reference(&mut self, name: &str, target: Option<Id>) -> Result<()> {
        match target {
            Some(id) => self.run(
                "INSERT OR REPLACE INTO ref VALUES(?,?)",
                &[name.into(), id.into()],
            ),
            None => self.run("DELETE FROM ref WHERE name=?", &[name.into()]),
        }
    }
    fn operations(&self) -> Result<Vec<Operation>> {
        let query = "SELECT id, time, kind, who FROM operation ORDER BY id";
        let mut operations = Vec::new();
        for row in self.db.run(query, &[])? {
            operations.push(Operation {
                id: row[0].int()?,
                time: row[1].text()?,
                kind: row[2].text()?,
                who: row[3].text()?,
                moves: Vec::new(),
            });
        }
        let query = "SELECT operation, name, before, after FROM ref_log ORDER BY rowid";
        for row in self.db.run(query, &[])? {
            let operation = row[0].int()?;
            if let Ok(i) = operations.binary_search_by_key(&operation, |o| o.id) {
                operations[i].moves.push(Move {
                    name: row[1].text()?,
                    before: row[2].maybe(Value::id)?,
                    after: row[3].maybe(Value::id)?,
                });
            }
        }
        Ok(operations)
    }
    fn add_operation(&mut self, time: &str, kind: &str, who: &str) -> Result<i64> {
        let insert = "INSERT INTO operation(time, kind, who) VALUES(?,?,?) RETURNING id";
        let rows = (self.db).run(insert, &[time.into(), kind.into(), who.into()])?;
        rows.first().map_or_else(odd, |row| row[0].int())
    }
    fn add_move(&mut self, operation: i64, change: &Move) -> Result<()> {
        let values = [
            Value::Int(operation),
            change.name.as_str().into(),
            change.before.into(),
            change.after.into(),
        ];
        self.run("INSERT INTO ref_log VALUES(?,?,?,?)", &values)
    }
    fn working(&self, branch: &str) -> Result<Edits> {
        let query = "SELECT path, data FROM working WHERE branch=?";
        let rows = self.db.run(query, &[branch.into()])?;
        (rows.iter())
            .map(|row| Ok((row[0].text()?, row[1].maybe(Value::blob)?)))
            .collect()
    }
    fn set_working(&mut self, branch: &str, path: &str, edit: Option<&Edit>) -> Result<()> {
        let mut values = vec![branch.into(), path.into()];
        match edit {
            Some(data) => {
                values.push(data.clone().map_or(Value::Null, Value::Blob));
                self.run("INSERT OR REPLACE INTO working VALUES(?,?,?)", &values)
            }
            None => self.run("DELETE FROM working WHERE branch=? AND path=?", &values),
        }
    }
    fn rename_working(&mut self, from: &str, to: &str) -> Result<()> {
        self.run(
            "UPDATE working SET branch=? WHERE branch=?",
            &[to.into(), from.into()],
        )
    }
}
