//! SQLite in the browser is a separate module. The worker passes statements between the two.
use crate::{
    project::{Project, code},
    store::{Database, Error, Result, Sql, Value},
};
use serde_json::json;
use std::cell::RefCell;

#[link(wasm_import_module = "sqlite")]
unsafe extern "C" {
    /// Run a statement. The answer is its length, or a negative number after an error.
    fn run(statement: *const u8, length: usize, values: *const u8, size: usize) -> i32;
    /// Copy the answer of the last statement.
    fn take(into: *mut u8);
}

struct Host;

/// Each value is a tag, a length and its bytes, in little-endian order.
fn write(values: &[Value]) -> Vec<u8> {
    let mut out = Vec::new();
    for value in values {
        let number;
        let (tag, bytes): (u8, &[u8]) = match value {
            Value::Null => (0, &[]),
            Value::Int(n) => {
                number = n.to_le_bytes();
                (1, &number)
            }
            Value::Text(text) => (2, text.as_bytes()),
            Value::Blob(bytes) => (3, bytes),
        };
        out.push(tag);
        out.extend((bytes.len() as u32).to_le_bytes());
        out.extend(bytes);
    }
    out
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(head)
    }
    fn number(&mut self) -> Option<usize> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?) as usize)
    }
    fn value(&mut self) -> Option<Value> {
        let tag = self.take(1)?[0];
        let length = self.number()?;
        let bytes = self.take(length)?;
        Some(match tag {
            0 => Value::Null,
            1 => Value::Int(i64::from_le_bytes(bytes.try_into().ok()?)),
            2 => Value::Text(String::from_utf8(bytes.to_vec()).ok()?),
            3 => Value::Blob(bytes.to_vec()),
            _ => return None,
        })
    }
}

fn read(data: &[u8]) -> Option<Vec<Vec<Value>>> {
    let mut data = Reader(data);
    let (rows, columns) = (data.number()?, data.number()?);
    (0..rows)
        .map(|_| (0..columns).map(|_| data.value()).collect())
        .collect()
}

impl Sql for Host {
    fn run(&self, statement: &str, values: &[Value]) -> Result<Vec<Vec<Value>>> {
        let values = write(values);
        // The host reads both slices before it returns.
        let size = unsafe {
            run(
                statement.as_ptr(),
                statement.len(),
                values.as_ptr(),
                values.len(),
            )
        };
        let size = usize::try_from(size).map_err(|_| Error::Storage("sqlite".into()))?;
        let mut answer = vec![0; size];
        // The host writes exactly the length it announced.
        unsafe { take(answer.as_mut_ptr()) };
        read(&answer).ok_or_else(|| Error::Storage("unreadable answer".into()))
    }
}

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static ANSWER: RefCell<String> = const { RefCell::new(String::new()) };
    static OPEN: RefCell<Option<Project<Database<Host>>>> = const { RefCell::new(None) };
}

#[unsafe(no_mangle)]
pub extern "C" fn project_input(length: usize) -> *mut u8 {
    INPUT.with_borrow_mut(|input| {
        *input = vec![0; length];
        input.as_mut_ptr()
    })
}

/// Answer the JSON request in the input. The worker opens the database first.
#[unsafe(no_mangle)]
pub extern "C" fn project_run() -> *const u8 {
    let input = INPUT.take();
    let answer = match serde_json::from_slice(&input) {
        Err(_) => json!({"error": "storage"}),
        Ok(request) => OPEN.with_borrow_mut(|open| {
            let request: serde_json::Value = request;
            let next = match request["do"].as_str() {
                Some("create") => {
                    Database::start(Host).and_then(|db| Project::create(db, &request))
                }
                Some("open") => Database::attach(Host).and_then(Project::open),
                _ => {
                    return match open {
                        Some(project) => project.run(&request),
                        None => json!({"error": "unknown"}),
                    };
                }
            };
            match next {
                Ok(project) => open.insert(project).run(&json!({"do": "state"})),
                Err(error) => {
                    *open = None;
                    json!({"error": code(&error)})
                }
            }
        }),
    };
    ANSWER.with_borrow_mut(|out| {
        *out = answer.to_string();
        out.as_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn project_answer() -> usize {
    ANSWER.with_borrow(String::len)
}
