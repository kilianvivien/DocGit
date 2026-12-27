//! Documents that DocGit reads but does not write: older Word files, RTF, PDF, books, slides and
//! spreadsheets. anydoc reads the file, and this turns what it found into blocks of DocGit. What
//! is lost is named. Nothing is loaded from outside the file.
use anydoc::{
    ConvertError, Format,
    model::{self, CellSlot, Inline, LinkTarget, MarkerKind, TableKind},
};
use serde_json::{Map, Value, json};
use std::{
    cell::Cell,
    collections::{BTreeSet, HashMap},
    panic::{AssertUnwindSafe, catch_unwind},
    sync::Once,
};

/// The endings of these files. The core keeps the originals under the same ones.
pub const ENDINGS: [&str; 20] = [
    "doc", "rtf", "pdf", "epub", "pptx", "pptm", "ppsx", "ppsm", "ppt", "pps", "pot", "xlsx",
    "xlsm", "xlsb", "xls", "ods", "odp", "csv", "tsv", "tab",
];
const LIMIT: usize = 20 << 20;
/// A line break inside a block, as in the core.
const BREAK: char = '\u{2028}';
const NOTE: char = '\u{fffc}';
/// More would stop the page. The core has a limit for the text itself.
const CELLS: usize = 60_000;
const DEPTH: usize = 60;

fn ending(name: &str) -> Option<String> {
    let (_, end) = name.rsplit_once('.')?;
    Some(end.to_ascii_lowercase())
}

/// Whether a file with this name is read here, and not by the core.
pub fn reads(name: &str) -> bool {
    ending(name).is_some_and(|end| ENDINGS.contains(&&*end))
}

thread_local! {
    /// anydoc only logs that it skipped a part. Its message is never kept, only that there was one.
    static SKIPPED: Cell<bool> = const { Cell::new(false) };
}
struct Listener;
impl log::Log for Listener {
    fn enabled(&self, about: &log::Metadata) -> bool {
        about.level() <= log::Level::Warn && about.target().starts_with("anydoc")
    }
    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            SKIPPED.set(true);
        }
    }
    fn flush(&self) {}
}

/// `{"read": …}` for the request to the core, or `{"error": …}`.
pub fn read(name: &str, file: &[u8]) -> Value {
    static LISTEN: Once = Once::new();
    LISTEN.call_once(|| {
        // Another logger of the app stays, and then nothing is said about skipped parts.
        if log::set_logger(&Listener).is_ok() {
            log::set_max_level(log::LevelFilter::Warn);
        }
    });
    SKIPPED.set(false);
    let done = catch_unwind(AssertUnwindSafe(|| convert(name, file)));
    match done.unwrap_or(Err("broken")) {
        Ok(mut read) => {
            if SKIPPED.get() {
                let found = read["found"].as_array_mut().expect("a list");
                found.push(json!("skipped"));
            }
            json!({ "read": read })
        }
        Err(error) => json!({ "error": error }),
    }
}

fn code(error: ConvertError) -> &'static str {
    match error {
        ConvertError::Encrypted => "protected",
        ConvertError::NeedsOcr { .. } => "scanned",
        _ => "broken",
    }
}

fn convert(name: &str, file: &[u8]) -> Result<Value, &'static str> {
    if file.len() > LIMIT {
        return Err("file");
    }
    let end = ending(name).unwrap_or_default();
    // Many files called .doc are RTF inside, so the content decides.
    let known = Format::from_bytes(file).or_else(|| match &*end {
        "tsv" | "tab" => Some(Format::Csv),
        end => Format::from_extension(end),
    });
    let format = known.ok_or("document")?;
    if format == Format::Csv && (file.is_empty() || file.contains(&0) && !wide(file)) {
        return Err("document");
    }
    let mut found = BTreeSet::from(["converted"]);
    if format == Format::Pdf {
        found.insert("pdf");
        let markdown = anydoc::to_markdown_bytes(file, format).map_err(code)?;
        return Ok(json!({"markdown": markdown, "found": found}));
    }
    // The reader keeps deleted words beside the inserted ones. An RTF says that it has some, and
    // for the others the person must look.
    let has = |word: &[u8]| file.windows(word.len()).any(|part| part == word);
    if match format {
        Format::Rtf => has(b"\\deleted") || has(b"\\revised"),
        format => matches!(format, Format::Doc | Format::Docx | Format::Odt),
    } {
        found.insert("revisions");
    }
    if matches!(format, Format::Excel | Format::Ods) {
        found.insert("formulas");
    }
    let document = anydoc::to_document(file, format).map_err(code)?;
    let mut writer = Writer {
        notes: document.notes.iter().map(|n| (&*n.id, n)).collect(),
        found,
        out: Vec::new(),
        cells: 0,
    };
    writer.blocks(&document.blocks, 0, false, 0)?;
    if writer.out.is_empty() {
        return Err("empty");
    }
    Ok(json!({"blocks": writer.out, "found": writer.found}))
}

/// Text in UTF-16 starts with a mark.
fn wide(file: &[u8]) -> bool {
    file.starts_with(&[0xff, 0xfe]) || file.starts_with(&[0xfe, 0xff])
}

type Runs = Vec<Value>;

struct Writer<'a> {
    notes: HashMap<&'a str, &'a model::Note>,
    found: BTreeSet<&'static str>,
    out: Vec<Value>,
    cells: usize,
}

/// Only what the core takes: no controls, and no character that stands for something else.
fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\n' | '\u{b}' | '\u{2029}' => out.push(BREAK),
            NOTE => out.push('\u{fffd}'),
            '\t' => out.push(c),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// The same links as in the core.
fn safe(to: &str) -> bool {
    let known = ["http://", "https://", "mailto:"].iter().any(|scheme| {
        (to.get(..scheme.len())).is_some_and(|start| start.eq_ignore_ascii_case(scheme))
    });
    known && to.len() <= 2000 && !to.contains(|c: char| c.is_control() || c.is_whitespace())
}

fn blank(runs: &Runs) -> bool {
    let words = |run: &Value| run[0].as_str().is_some_and(|text| !text.trim().is_empty());
    !runs
        .iter()
        .any(|run| run.get("note").is_some() || words(run))
}

fn block(kind: &str, runs: Runs) -> Map<String, Value> {
    Map::from_iter([
        ("kind".to_owned(), json!(kind)),
        ("runs".to_owned(), json!(runs)),
    ])
}

impl<'a> Writer<'a> {
    fn push(&mut self, kind: &str, runs: Runs, more: &[(&str, Value)]) {
        if !blank(&runs) {
            let mut new = block(kind, runs);
            new.extend(more.iter().map(|(k, v)| ((*k).to_owned(), v.clone())));
            self.out.push(Value::Object(new));
        }
    }

    /// The runs of a paragraph. `bare` is inside a footnote, which has none of its own.
    fn runs(&mut self, inlines: &'a [Inline], link: Option<&str>, bare: bool, out: &mut Runs) {
        for inline in inlines {
            let mut say = |text: &str, marks: &[&str]| {
                let text = clean(text);
                if !text.is_empty() {
                    let link = link.map(|to| format!("link:{to}"));
                    let marks = marks.iter().map(|m| (*m).to_owned()).chain(link);
                    out.push([text].into_iter().chain(marks).collect());
                }
            };
            match inline {
                Inline::Text { text, style } => {
                    let marks = [
                        (style.bold, "strong"),
                        (style.italic, "em"),
                        (style.strike, "strike"),
                        (style.code, "code"),
                    ];
                    let marks: Vec<_> = (marks.iter()).filter(|m| m.0).map(|m| m.1).collect();
                    say(text, &marks);
                }
                Inline::LineBreak => say("\n", &[]),
                Inline::Math(text) => {
                    self.found.insert("formula");
                    say(text, &[]);
                }
                Inline::Checkbox(on) => say(if *on { "☑" } else { "☐" }, &[]),
                Inline::Image { .. } => {
                    self.found.insert("pictures");
                }
                Inline::Anchor(_) => {}
                Inline::Link { content, target } => {
                    let to = match target {
                        LinkTarget::External(to) if safe(to) => Some(&**to),
                        // To another place in the same text.
                        LinkTarget::Anchor(_) => None,
                        _ => {
                            self.found.insert("unsafeLink");
                            None
                        }
                    };
                    self.runs(content, to.or(link), bare, out);
                }
                Inline::NoteRef(id) => match self.notes.get(&**id).copied() {
                    Some(note) if !bare => {
                        if note.kind == model::NoteKind::Endnote {
                            self.found.insert("notes");
                        }
                        let mut inner = Runs::new();
                        self.flat(&note.blocks, true, 0, &mut inner);
                        out.push(json!({"note": block("note", inner)}));
                    }
                    _ => {
                        self.found.insert("lost");
                    }
                },
            }
        }
    }

    /// Several blocks as the lines of one, for a cell and a footnote.
    fn flat(&mut self, blocks: &'a [model::Block], bare: bool, depth: usize, out: &mut Runs) {
        if depth > DEPTH {
            self.found.insert("skipped");
            return;
        }
        for (i, block) in blocks.iter().enumerate() {
            if i > 0 && !blank(out) {
                out.push(json!([BREAK]));
            }
            match block {
                model::Block::Heading { content, .. } | model::Block::Paragraph(content) => {
                    self.runs(content, None, bare, out);
                }
                model::Block::List(list) => {
                    for (at, item) in list.items.iter().enumerate() {
                        if at > 0 {
                            out.push(json!([BREAK]));
                        }
                        out.push(json!([clean(&label(list, item, at)) + " "]));
                        self.flat(&item.blocks, bare, depth + 1, out);
                    }
                }
                model::Block::Table(table) => {
                    self.found.insert("merged");
                    let cells = table.grid.iter().flatten().filter_map(|slot| match slot {
                        CellSlot::Origin(cell) if !cell.is_empty() => Some(cell),
                        _ => None,
                    });
                    for (at, cell) in cells.enumerate() {
                        if at > 0 {
                            out.push(json!([" · "]));
                        }
                        self.flat(&cell.blocks, bare, depth + 1, out);
                    }
                }
                model::Block::BlockQuote(inner) => self.flat(inner, bare, depth + 1, out),
                model::Block::CodeBlock { text, .. } => {
                    out.push(json!([clean(text.trim_end()), "code"]));
                }
                model::Block::Math(text) => {
                    self.found.insert("formula");
                    out.push(json!([clean(text)]));
                }
                model::Block::Rule => {}
            }
        }
        // An empty block at the end leaves a break behind.
        while out.last().is_some_and(|run| *run == json!([BREAK])) {
            out.pop();
        }
    }

    fn blocks(
        &mut self,
        blocks: &'a [model::Block],
        level: u64,
        quote: bool,
        depth: usize,
    ) -> Result<(), &'static str> {
        if depth > DEPTH {
            self.found.insert("skipped");
            return Ok(());
        }
        for block in blocks {
            match block {
                model::Block::Heading {
                    level: rank,
                    content,
                    ..
                } => {
                    if *rank > 3 {
                        self.found.insert("levels");
                    }
                    let mut runs = Runs::new();
                    self.runs(content, None, false, &mut runs);
                    self.push("heading", runs, &[("level", json!((*rank).clamp(1, 3)))]);
                }
                model::Block::Paragraph(content) => {
                    let mut runs = Runs::new();
                    self.runs(content, None, false, &mut runs);
                    self.push(if quote { "quote" } else { "paragraph" }, runs, &[]);
                }
                model::Block::List(list) => self.list(list, level + 1, depth)?,
                model::Block::Table(table) => self.table(table, level, quote, depth)?,
                model::Block::BlockQuote(inner) => self.blocks(inner, level, true, depth + 1)?,
                model::Block::CodeBlock { text, .. } => {
                    self.push(
                        "paragraph",
                        vec![json!([clean(text.trim_end()), "code"])],
                        &[],
                    );
                }
                model::Block::Math(text) => {
                    self.found.insert("formula");
                    self.push("paragraph", vec![json!([clean(text)])], &[]);
                }
                model::Block::Rule => {}
            }
        }
        Ok(())
    }

    fn list(
        &mut self,
        list: &'a model::List,
        level: u64,
        depth: usize,
    ) -> Result<(), &'static str> {
        if level > 4 {
            self.found.insert("levels");
        }
        if list.ordered() && list.start != 1
            || matches!(list.marker, MarkerKind::UpperAlpha | MarkerKind::UpperRoman)
        {
            self.found.insert("numbering");
        }
        for (at, item) in list.items.iter().enumerate() {
            let (first, rest) = match item.blocks.split_first() {
                Some((model::Block::Paragraph(content), rest)) => (&content[..], rest),
                _ => (&[][..], &item.blocks[..]),
            };
            let mut runs = Runs::new();
            // A number such as `1-a)` cannot be counted here, so it is part of the words.
            if item.marker_label.is_some() {
                self.found.insert("numbering");
                runs.push(json!([clean(&label(list, item, at)) + " "]));
            }
            self.runs(first, None, false, &mut runs);
            if item.marker_label.is_some() {
                self.push("paragraph", runs, &[]);
            } else {
                let mut more = vec![("level", json!(level.min(4)))];
                if list.ordered() {
                    more.push(("ordered", json!(true)));
                }
                match list.marker {
                    MarkerKind::LowerAlpha | MarkerKind::UpperAlpha => {
                        more.push(("form", json!("letter")));
                    }
                    MarkerKind::LowerRoman | MarkerKind::UpperRoman => {
                        more.push(("form", json!("roman")));
                    }
                    _ => {}
                }
                self.push("item", runs, &more);
            }
            self.blocks(rest, level, false, depth + 1)?;
        }
        Ok(())
    }

    fn table(
        &mut self,
        table: &'a model::Table,
        level: u64,
        quote: bool,
        depth: usize,
    ) -> Result<(), &'static str> {
        // A frame around a text is not a table.
        if table.kind == TableKind::Layout && table.is_single_cell() {
            if let CellSlot::Origin(cell) = &table.grid[0][0] {
                self.blocks(&cell.blocks, level, quote, depth + 1)?;
            }
            return Ok(());
        }
        let wide = table.grid.iter().map(Vec::len).max().unwrap_or(0);
        let mut rows: Vec<Vec<Value>> = Vec::new();
        let mut full = false;
        for (r, row) in table.grid.iter().enumerate() {
            self.cells += wide;
            if self.cells > CELLS {
                return Err("limit");
            }
            let mut out = Vec::with_capacity(wide);
            for c in 0..wide {
                let mut runs = Runs::new();
                let mut join = None;
                match row.get(c) {
                    Some(CellSlot::Origin(cell)) => self.flat(&cell.blocks, false, 0, &mut runs),
                    Some(CellSlot::Covered {
                        origin_row,
                        origin_col,
                    }) => {
                        join = Some(if *origin_col < c || *origin_row == r {
                            "left"
                        } else {
                            "up"
                        });
                    }
                    None => {}
                }
                full |= !blank(&runs);
                let mut cell = block("cell", runs);
                if r < table.header_rows {
                    cell.insert("header".into(), json!(true));
                }
                if let Some(join) = join {
                    cell.insert("join".into(), json!(join));
                }
                out.push(Value::Object(cell));
            }
            rows.push(out);
        }
        if full {
            self.out.push(json!({"kind": "table", "rows": rows}));
        }
        Ok(())
    }
}

/// What the file writes before an item, where that must be a part of the words.
fn label(list: &model::List, item: &model::ListItem, at: usize) -> String {
    match &item.marker_label {
        Some(label) => label.trim().to_owned(),
        None if list.ordered() => list.marker.label(list.start + at as u64),
        None => "•".to_owned(),
    }
}

/// The same for the browser: a name, a zero byte and the file go in, and JSON comes out.
#[cfg(target_arch = "wasm32")]
mod bridge {
    use std::cell::RefCell;
    thread_local! {
        static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
        static ANSWER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn reader_input(length: usize) -> *mut u8 {
        INPUT.with_borrow_mut(|input| {
            *input = vec![0; length];
            input.as_mut_ptr()
        })
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn reader_run() -> *const u8 {
        let input = INPUT.take();
        let end = input.iter().position(|b| *b == 0).unwrap_or(input.len());
        let name = String::from_utf8_lossy(&input[..end]);
        let file = input.get(end + 1..).unwrap_or_default();
        let answer = super::read(&name, file).to_string().into_bytes();
        ANSWER.with_borrow_mut(|out| {
            *out = answer;
            out.as_ptr()
        })
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn reader_answer() -> usize {
        ANSWER.with_borrow(Vec::len)
    }
}
