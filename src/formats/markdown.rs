//! Markdown enters the same review pipeline as a Word document. No HTML is rendered.
//! It is written only for an ordinary file edited without a project.
use super::{
    Error,
    docx::{Found, Word},
};
use crate::document::{BREAK, Block, Mark, Marks, NOTE, Page, Style, leaves};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

#[derive(Default)]
struct Line {
    text: String,
    marks: Marks,
    style: Option<Style>,
}

impl Line {
    fn finish(&mut self, blocks: &mut Vec<Block>) {
        if let Some(style) = self.style.take() {
            blocks.push(Block::found(
                style,
                std::mem::take(&mut self.text),
                &self.marks,
                vec![],
            ));
            self.marks.clear();
        }
    }
}

pub fn read(file: &[u8]) -> Result<Word, Error> {
    if file.len() > 2 << 20 {
        return Err(Error::TooLarge);
    }
    let source = std::str::from_utf8(file).map_err(|_| Error::NotADocument)?;
    if source.contains(|c: char| c.is_control() && !matches!(c, '\t' | '\r' | '\n')) {
        return Err(Error::NotADocument);
    }
    let mut found = Found::new();
    let mut blocks = vec![];
    let mut line = Line::default();
    let mut lists = vec![];
    let mut quotes = 0;
    let mut spans: Vec<Option<Mark>> = vec![];
    let mut table = Block::new(String::new(), Style::Table, "");
    let mut header = false;
    let mut metadata = false;
    let mut budget = 16usize << 20;
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    for (index, event) in
        Parser::new_ext(source.trim_start_matches('\u{feff}'), options).enumerate()
    {
        if index > 200_000 || spans.len() + lists.len() + quotes > 64 {
            return Err(Error::TooLarge);
        }
        let paragraph = || {
            if quotes > 0 {
                Style::Quote
            } else {
                Style::Paragraph
            }
        };
        let piece = match event {
            Event::Start(Tag::MetadataBlock(_)) => {
                metadata = true;
                found.insert("metadata");
                continue;
            }
            Event::End(TagEnd::MetadataBlock(_)) => {
                metadata = false;
                continue;
            }
            _ if metadata => continue,
            Event::Start(tag) => {
                match tag {
                    Tag::Heading { level, .. } => {
                        line.finish(&mut blocks);
                        if level as u64 > 3 {
                            found.insert("levels");
                        }
                        line.style = Some(Style::Heading {
                            level: (level as u64).min(3),
                            numbered: false,
                        });
                    }
                    Tag::BlockQuote(_) => {
                        line.finish(&mut blocks);
                        quotes += 1;
                    }
                    Tag::List(start) => {
                        line.finish(&mut blocks);
                        if start.is_some_and(|s| s != 1) {
                            found.insert("numbering");
                        }
                        lists.push(start.is_some());
                    }
                    Tag::Item => {
                        line.finish(&mut blocks);
                        if lists.len() > 4 {
                            found.insert("levels");
                        }
                        line.style = Some(Style::Item {
                            level: lists.len().min(4) as u64,
                            ordered: *lists.last().ok_or(Error::Unreadable)?,
                        });
                    }
                    Tag::Paragraph => {
                        line.style.get_or_insert_with(paragraph);
                    }
                    Tag::Table(_) => {
                        line.finish(&mut blocks);
                    }
                    Tag::TableHead | Tag::TableRow => {
                        header = matches!(tag, Tag::TableHead);
                        table.rows.push(vec![]);
                    }
                    Tag::TableCell => {
                        line.style = Some(Style::cell(header));
                    }
                    Tag::Strong => spans.push(Some(Mark::Strong)),
                    Tag::Emphasis => spans.push(Some(Mark::Em)),
                    Tag::Strikethrough => spans.push(Some(Mark::Strike)),
                    Tag::Link { dest_url, .. } => {
                        let mark = Mark::parse(&format!("link:{dest_url}"));
                        if mark.is_none() {
                            found.insert("unsafeLink");
                        }
                        spans.push(mark);
                    }
                    Tag::Image { .. } => {
                        found.insert("images");
                    }
                    Tag::CodeBlock(_) => {
                        found.insert("code");
                        line.style.get_or_insert_with(paragraph);
                    }
                    _ => {}
                }
                continue;
            }
            Event::End(tag) => {
                match tag {
                    TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Link => {
                        spans.pop();
                    }
                    TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item | TagEnd::CodeBlock => {
                        line.finish(&mut blocks)
                    }
                    TagEnd::BlockQuote(_) => {
                        line.finish(&mut blocks);
                        quotes -= 1;
                    }
                    TagEnd::List(_) => {
                        lists.pop();
                    }
                    TagEnd::TableCell => {
                        line.finish(table.rows.last_mut().ok_or(Error::Unreadable)?)
                    }
                    TagEnd::Table => blocks.push(std::mem::replace(
                        &mut table,
                        Block::new(String::new(), Style::Table, ""),
                    )),
                    _ => {}
                }
                continue;
            }
            Event::Text(text) => text,
            Event::Code(text) => {
                found.insert("code");
                text
            }
            Event::SoftBreak => " ".into(),
            Event::HardBreak => "\n".into(),
            Event::Rule | Event::Html(_) | Event::InlineHtml(_) => {
                found.insert("html");
                continue;
            }
            _ => continue,
        };
        line.style.get_or_insert_with(paragraph);
        let marks: std::collections::BTreeSet<_> = spans.iter().flatten().cloned().collect();
        // A very long link can otherwise be multiplied by every character of its label.
        let cost = marks.iter().map(|m| m.name().len() + 32).sum::<usize>() + 1;
        budget = budget
            .checked_sub(cost.saturating_mul(piece.len()))
            .ok_or(Error::TooLarge)?;
        for c in piece.chars() {
            line.text.push(match c {
                '\n' => BREAK,
                NOTE => '\u{fffd}',
                _ => c,
            });
            line.marks.push(marks.clone());
        }
    }
    line.finish(&mut blocks);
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

/// Write blocks as Markdown. The result is read again: a text that Markdown cannot hold, such as
/// a footnote or an underlined word, is refused and never flattened. Empty paragraphs, which
/// Markdown does not have, are left out.
pub fn write(blocks: &[Block]) -> Result<Vec<u8>, Error> {
    let blocks: Vec<_> = (blocks.iter())
        .filter(|b| b.style != Style::Paragraph || !b.text.is_empty())
        .collect();
    let mut out = String::new();
    // The indentation and the last number of each open list level.
    let mut lists: Vec<(usize, usize, bool)> = vec![];
    let mut last: Option<&Style> = None;
    for block in &blocks {
        let item = matches!(block.style, Style::Item { .. });
        if last.is_some() {
            let close = item && matches!(last, Some(Style::Item { .. }));
            out += if close { "\n" } else { "\n\n" };
        }
        if !item {
            lists.clear();
        }
        match &block.style {
            Style::Paragraph => out += &inline(block, "\\\n"),
            Style::Heading { level, .. } => {
                out += &"#".repeat(*level as usize);
                out.push(' ');
                out += &inline(block, " ");
            }
            Style::Quote => {
                out += "> ";
                out += &inline(block, "\\\n> ");
            }
            Style::Item { level, ordered } => {
                let level = *level as usize;
                lists.truncate(level);
                if lists.len() + 1 < level {
                    return Err(Error::Unreadable);
                }
                if lists.len() == level && lists[level - 1].2 != *ordered {
                    lists.pop();
                }
                if lists.len() < level {
                    let indent = lists
                        .last()
                        .map_or(0, |(at, n, ordered)| at + bullet(*n, *ordered).len());
                    lists.push((indent, 0, *ordered));
                }
                let (indent, number, _) = &mut lists[level - 1];
                *number += 1;
                let bullet = bullet(*number, *ordered);
                out += &" ".repeat(*indent);
                out += &bullet;
                let rest = " ".repeat(*indent + bullet.len());
                out += &inline(block, &format!("\\\n{rest}"));
            }
            Style::Table => {
                for (i, row) in block.rows.iter().enumerate() {
                    out += if i > 0 { "\n|" } else { "|" };
                    for cell in row {
                        out += &format!(" {} |", inline(cell, " "));
                    }
                    if i == 0 {
                        out += "\n|";
                        out += &" --- |".repeat(row.len());
                    }
                }
            }
            // A table of contents follows the headings, and Markdown has none.
            Style::Cell { .. }
            | Style::Note
            | Style::Contents
            | Style::Image(_)
            | Style::Object(_) => {
                return Err(Error::Unreadable);
            }
        }
        if out.len() > 2 << 20 {
            return Err(Error::TooLarge);
        }
        last = Some(&block.style);
    }
    out.push('\n');
    if blocks.is_empty() {
        return Ok(out.into_bytes());
    }
    let check = read(out.as_bytes())?;
    let same = check.found.is_empty()
        && check.blocks.len() == blocks.len()
        && blocks.iter().zip(&check.blocks).all(|(a, b)| same(a, b));
    match same {
        true => Ok(out.into_bytes()),
        false => Err(Error::Unreadable),
    }
}

fn bullet(number: usize, ordered: bool) -> String {
    if ordered {
        format!("{number}. ")
    } else {
        "- ".into()
    }
}

/// The marks of each character. A space at the edge of a mark cannot carry it in Markdown, and
/// shows no difference, so spaces have only links.
fn visible(block: &Block) -> Marks {
    let mut marks = block.marks();
    for (c, marks) in block.text.chars().zip(&mut marks) {
        if c.is_whitespace() {
            marks.retain(|m| matches!(m, Mark::Link(_)));
        }
    }
    marks
}

fn same(a: &Block, b: &Block) -> bool {
    a.style == b.style
        && a.layout == b.layout
        && a.text == b.text
        && a.notes.is_empty()
        && visible(a) == visible(b)
        && a.rows.len() == b.rows.len()
        && (a.rows.iter().zip(&b.rows))
            .all(|(x, y)| x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same(x, y)))
}

fn inline(block: &Block, new_line: &str) -> String {
    let chars: Vec<char> = block.text.chars().collect();
    let marks = visible(block);
    // A space keeps the marks that continue on its other side.
    let marks: Vec<_> = (0..chars.len())
        .map(|i| {
            let mut here = marks[i].clone();
            if chars[i].is_whitespace() {
                let solid = |j: &usize| !chars[*j].is_whitespace();
                let before = (0..i).rev().find(solid);
                let after = (i + 1..chars.len()).find(solid);
                if let (Some(a), Some(b)) = (before, after) {
                    here.extend(marks[a].intersection(&marks[b]).cloned());
                }
            }
            here
        })
        .collect();
    let sign = |mark: &Mark| match mark {
        Mark::Strong => "**",
        Mark::Em => "*",
        Mark::Strike => "~~",
        // Not in Markdown. The check after writing refuses the text.
        Mark::Underline
        | Mark::Code
        | Mark::Font(_)
        | Mark::Super
        | Mark::Sub
        | Mark::Caps
        | Mark::SmallCaps
        | Mark::Para(_)
        | Mark::Highlight(_)
        | Mark::Color(_)
        | Mark::Size(_)
        | Mark::Remark(_)
        | Mark::Link(_) => "",
    };
    let shut = |open: &mut Vec<Mark>, out: &mut String| match open.pop() {
        Some(Mark::Link(to)) => {
            let to = to.replace('\\', "\\\\").replace('<', "%3C");
            *out += &format!("](<{}>)", to.replace('>', "%3E").replace('&', "&amp;"));
        }
        Some(mark) => *out += sign(&mark),
        None => {}
    };
    let mut out = String::new();
    let mut open: Vec<Mark> = vec![];
    for (i, c) in chars.iter().enumerate() {
        while open.iter().any(|mark| !marks[i].contains(mark)) {
            shut(&mut open, &mut out);
        }
        // A link goes outside, because its text cannot start or end in the middle of a mark.
        for mark in marks[i].iter().rev() {
            if !open.contains(mark) {
                if matches!(mark, Mark::Link(_)) {
                    while !open.is_empty() {
                        shut(&mut open, &mut out);
                    }
                    out.push('[');
                } else {
                    out += sign(mark);
                }
                open.push(mark.clone());
            }
        }
        let line = chars[..i].iter().rev().take_while(|c| **c != BREAK);
        let start = line.clone().next().is_some() && line.clone().all(char::is_ascii_digit);
        let edge = i == 0
            || i + 1 == chars.len()
            || chars[i - 1] == BREAK
            || chars[i + 1] == BREAK
            || matches!(chars[i - 1], ' ' | '\t');
        match c {
            &BREAK => out += new_line,
            ' ' | '\t' if edge || *c == '\t' => out += &format!("&#{};", *c as u32),
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '|' | '~' | '&' | '#' | '!' => {
                out.push('\\');
                out.push(*c);
            }
            // A list, a rule or a heading starts with these.
            '-' | '+' | '=' | ':' if i == 0 || chars[i - 1] == BREAK => {
                out.push('\\');
                out.push(*c);
            }
            '.' | ')' if start => {
                out.push('\\');
                out.push(*c);
            }
            _ => out.push(*c),
        }
    }
    while !open.is_empty() {
        shut(&mut open, &mut out);
    }
    out
}
