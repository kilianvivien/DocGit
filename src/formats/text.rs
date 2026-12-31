//! Plain text, and what a rich text becomes where there is little room for form. Each line is a
//! paragraph, and a form feed starts a page.
use super::{
    Error,
    docx::{Found, Word},
};
use crate::{
    document::{BREAK, Block, Form, Join, Layout, Mark, Marks, NOTE, Page, Style},
    numbers::Numbers,
};
use std::collections::BTreeSet;

pub fn read(file: &[u8]) -> Result<Word, Error> {
    if file.len() > 2 << 20 {
        return Err(Error::TooLarge);
    }
    let source = std::str::from_utf8(file).map_err(|_| Error::NotADocument)?;
    let source = source.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let odd = |c: char| c.is_control() && !matches!(c, '\t' | '\r' | '\n' | '\u{c}');
    if source.contains(odd) {
        return Err(Error::NotADocument);
    }
    let source = source.replace(['\r', BREAK, '\u{2029}'], "\n");
    let mut blocks = Vec::new();
    for line in source.strip_suffix('\n').unwrap_or(&source).split('\n') {
        for (i, part) in line.split('\u{c}').enumerate() {
            // Before the first form feed there may be no text at all.
            if i == 0 && part.is_empty() && line.len() > part.len() {
                continue;
            }
            let mut block = Block::new(String::new(), Style::Paragraph, part);
            block.layout.page = i > 0;
            blocks.push(block);
        }
    }
    Ok(Word {
        remarks: Vec::new(),
        lines: blocks.iter().map(Block::bare).collect(),
        blocks,
        page: Page::default(),
        found: Found::new(),
        rejected: None,
        sources: Vec::new(),
        usual: (None, None),
    })
}

/// Write paragraphs that are nothing but text. Any other content is refused, never flattened.
pub fn write(blocks: &[Block]) -> Result<Vec<u8>, Error> {
    let bare = |b: &Block| {
        let layout = Layout {
            page: b.layout.page,
            ..Layout::default()
        };
        let odd = |c: char| c.is_control() && c != '\t' || c == BREAK;
        b.style == Style::Paragraph
            && b.layout == layout
            && b.notes.is_empty()
            && b.marks().iter().all(BTreeSet::is_empty)
            && !b.text.contains(odd)
    };
    match blocks.iter().all(bare) {
        true => Ok(join(blocks).into_bytes()),
        false => Err(Error::Unreadable),
    }
}

fn join(blocks: &[Block]) -> String {
    let mut out = String::new();
    for block in blocks {
        if block.layout.page {
            out.push('\u{c}');
        }
        out += &block.text.replace(BREAK, "\n");
        out.push('\n');
    }
    out
}

/// The same blocks, with only what Markdown has, or with none of it for plain text. Numbers and
/// footnotes become part of the text. Also names what is left out or changed.
fn simple(blocks: &[Block], page: &Page, markdown: bool) -> (Vec<Block>, Found) {
    let mut found = Found::new();
    if *page != Page::default() {
        found.insert("page");
    }
    let mut notes = Vec::new();
    let mut numbers = Numbers::default();
    let mut out: Vec<Block> = Vec::new();
    for block in blocks {
        let number = numbers.next(block);
        let mut new = match &block.style {
            Style::Contents => {
                found.insert("contents");
                continue;
            }
            Style::Image(picture) => {
                found.insert("pictures");
                let text = match picture.alt.trim() {
                    "" => continue,
                    alt => format!("[{alt}]"),
                };
                Block::new(String::new(), Style::Paragraph, &text)
            }
            Style::Table => {
                let mut table = Block::new(String::new(), Style::Table, "");
                for (i, row) in block.rows.iter().enumerate() {
                    let cells = row.iter().map(|cell| {
                        if cell.layout.join != Join::Alone {
                            found.insert("merged");
                        }
                        let mut new = words(cell, markdown, &mut notes, &mut found);
                        let mut about = String::new();
                        for picture in cell.style.pictures() {
                            found.insert("pictures");
                            if !picture.alt.trim().is_empty() {
                                about += &format!("[{}] ", picture.alt.trim());
                            }
                        }
                        if !about.is_empty() {
                            let layout = new.layout;
                            lead(&mut new, &about);
                            new.layout = layout;
                        }
                        // A row stays on one line.
                        new.text = new.text.replace([BREAK, '\t'], " ");
                        // Markdown always starts a table with its headings.
                        new.style = Style::cell(i == 0);
                        new
                    });
                    table.rows.push(cells.collect());
                }
                table
            }
            _ => words(block, markdown, &mut notes, &mut found),
        };
        match &block.style {
            Style::Heading { level, .. } => {
                if let Some(number) = &number {
                    found.insert("numbers");
                    lead(&mut new, &format!("{} ", number.label));
                }
                new.text = new.text.replace(BREAK, " ");
                if markdown {
                    new.style = Style::Heading {
                        level: *level,
                        numbered: false,
                    };
                }
            }
            Style::Item { level, ordered } => {
                let above = match out.last().map(|b| &b.style) {
                    Some(Style::Item { level, .. }) => *level,
                    _ => 0,
                };
                // A letter or a number under an article is part of what people refer to.
                let own = *ordered && block.layout.form != Form::Usual;
                if markdown && !own {
                    new.style = Style::Item {
                        level: (*level).min(above + 1),
                        ordered: *ordered,
                    };
                } else {
                    let label = number.map_or("-".into(), |n| n.label);
                    if own {
                        found.insert("numbers");
                    }
                    let edge = if markdown {
                        0
                    } else {
                        2 * (*level as usize - 1)
                    };
                    lead(&mut new, &format!("{}{label} ", " ".repeat(edge)));
                }
            }
            Style::Quote if markdown => new.style = Style::Quote,
            _ => {}
        }
        if markdown {
            // Lines without words have no place at the edge of a paragraph.
            let kept = new.text.trim_end_matches(BREAK);
            let marks = new.marks()[..kept.chars().count()].to_vec();
            let rows = std::mem::take(&mut new.rows);
            new = Block::found(new.style, kept.to_owned(), &marks, vec![]);
            new.rows = rows;
        } else {
            new.layout.page = block.layout.page;
        }
        out.push(new);
    }
    for (i, note) in notes.iter().enumerate() {
        let mut new = note.clone();
        lead(&mut new, &format!("[{}] ", i + 1));
        out.push(new);
    }
    if !notes.is_empty() {
        found.insert("notes");
    }
    (out, found)
}

/// Words before the text, without a mark.
fn lead(block: &mut Block, words: &str) {
    let mut marks = vec![BTreeSet::new(); words.chars().count()];
    marks.extend(block.marks());
    let text = format!("{words}{}", block.text);
    *block = Block::found(block.style.clone(), text, &marks, vec![]);
}

/// The text of one block, as a plain paragraph.
fn words(block: &Block, markdown: bool, notes: &mut Vec<Block>, found: &mut Found) -> Block {
    let plain = Layout {
        page: !markdown && block.layout.page,
        form: block.layout.form,
        join: block.layout.join,
        column: block.layout.column,
        ..Layout::default()
    };
    if block.layout != plain {
        found.insert("looks");
    }
    let mut own = block.notes.iter();
    // The numbers and points of the lists in a cell.
    let mut numbers = Numbers::default();
    let mut labels = (block.paragraphs().into_iter()).map(|part| {
        let number = numbers.next(&part.block());
        let label = number.map_or("-".into(), |n| n.label);
        part.item.map_or(String::new(), |_| label + " ")
    });
    let mut text = labels.next().unwrap_or_default();
    let mut marks = vec![BTreeSet::new(); text.chars().count()];
    let mut open: Option<(String, usize)> = None;
    let all = block.marks();
    let close = |open: &mut Option<(String, usize)>, text: &mut String, marks: &mut Marks| {
        if let Some((to, from)) = open.take()
            && !markdown
            && text[from..].trim() != to.trim_start_matches("mailto:")
        {
            *text += &format!(" <{to}>");
            marks.resize(text.chars().count(), BTreeSet::new());
        }
    };
    for (c, with) in block.text.chars().zip(&all) {
        let link = with.iter().find_map(|m| match m {
            Mark::Link(to) => Some(to.clone()),
            _ => None,
        });
        if open.as_ref().map(|o| &o.0) != link.as_ref() {
            close(&mut open, &mut text, &mut marks);
            open = link.map(|to| (to, text.len()));
        }
        if c == NOTE {
            if let Some(note) = own.next() {
                let body = words(note, markdown, &mut Vec::new(), found);
                notes.push(body);
                text += &format!("[{}]", notes.len());
                marks.resize(text.chars().count(), BTreeSet::new());
            }
            continue;
        }
        let kept = |m: &&Mark| match m {
            Mark::Strong | Mark::Em | Mark::Strike => markdown,
            Mark::Link(_) => markdown,
            _ => false,
        };
        // Where a paragraph starts is not a look.
        let start = with.iter().any(|m| matches!(m, Mark::Para(_)));
        // A link of plain text keeps its address, so only its look goes.
        if with
            .iter()
            .any(|m| !kept(&m) && !matches!(m, Mark::Link(_) | Mark::Para(_)))
        {
            found.insert("looks");
        }
        marks.push(with.iter().filter(kept).cloned().collect());
        text.push(c);
        if start {
            text += &labels.next().unwrap_or_default();
            marks.resize(text.chars().count(), BTreeSet::new());
        }
    }
    close(&mut open, &mut text, &mut marks);
    Block::found(Style::Paragraph, text, &marks, vec![])
}

/// A copy of a document in one of the two simple formats, and what it leaves out or changes.
pub fn copy(blocks: &[Block], page: &Page, markdown: bool) -> Result<(Vec<u8>, Found), Error> {
    let (blocks, found) = simple(blocks, page, markdown);
    if markdown {
        return Ok((super::markdown::write(&blocks)?, found));
    }
    let mut lines = Vec::new();
    for block in blocks {
        for row in &block.rows {
            let cells: Vec<_> = row.iter().map(|c| c.text.as_str()).collect();
            lines.push(Block::new(
                String::new(),
                Style::Paragraph,
                &cells.join("\t"),
            ));
        }
        if block.rows.is_empty() {
            lines.push(block);
        }
    }
    Ok((join(&lines).into_bytes(), found))
}
