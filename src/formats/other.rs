//! What the reader made of another kind of document. It is a crate of its own, because the browser
//! loads it only when a file needs it. Its answer is checked here like any other input.
use super::{
    Error,
    docx::{Found, Word},
    markdown,
};
use crate::document::{Block, Page, leaves};
use serde_json::{Value, json};

/// The endings under which the original is kept. The reader has the same list.
pub const ENDINGS: [&str; 20] = [
    "doc", "rtf", "pdf", "epub", "pptx", "pptm", "ppsx", "ppsm", "ppt", "pps", "pot", "xlsx",
    "xlsm", "xlsb", "xls", "ods", "odp", "csv", "tsv", "tab",
];
/// What the reader can say about a file. The interface has a sentence for each.
const NAMES: [&str; 14] = [
    "converted",
    "formula",
    "formulas",
    "levels",
    "lost",
    "merged",
    "notes",
    "numbering",
    "pdf",
    "pictures",
    "revisions",
    "skipped",
    "unsafeLink",
    "html",
];

pub fn ending(name: &str) -> Option<&'static str> {
    let (_, end) = name.rsplit_once('.')?;
    ENDINGS.into_iter().find(|e| e.eq_ignore_ascii_case(end))
}

pub fn read(from: &Value) -> Result<Word, Error> {
    let mut found = Found::new();
    for name in from["found"].as_array().ok_or(Error::NotADocument)? {
        let known = NAMES.into_iter().find(|n| name == n);
        found.insert(known.ok_or(Error::Unreadable)?);
    }
    if let Some(text) = from["markdown"].as_str() {
        let mut word = markdown::read(text.as_bytes())?;
        word.found.append(&mut found);
        return Ok(word);
    }
    let blocks = from["blocks"].as_array().ok_or(Error::NotADocument)?;
    let blocks: Vec<Block> = (blocks.iter())
        .map(|block| {
            let mut block = block.clone();
            name(&mut block);
            Block::parse(&block, None).map(Block::unnamed)
        })
        .collect::<Option<_>>()
        .ok_or(Error::Unreadable)?;
    if blocks.is_empty() {
        return Err(Error::NotADocument);
    }
    Ok(Word {
        sources: Vec::new(),
        usual: (None, None),
        remarks: Vec::new(),
        lines: leaves(&blocks).map(Block::bare).collect(),
        blocks,
        page: Page::default(),
        found,
        rejected: None,
    })
}

/// The check of a block asks for an ID, which the reader does not give.
fn name(block: &mut Value) {
    block["id"] = json!("0000000000000000");
    for cell in (block["rows"].as_array_mut().into_iter().flatten())
        .filter_map(Value::as_array_mut)
        .flatten()
    {
        name(cell);
    }
    for run in block["runs"].as_array_mut().into_iter().flatten() {
        if let Some(note) = run.get_mut("note") {
            name(note);
        }
    }
}
