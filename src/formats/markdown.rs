//! Markdown enters the same review pipeline as a Word document. No HTML is rendered.
use super::{
    Error,
    docx::{Found, Word},
};
use crate::document::{BREAK, Block, Mark, Marks, NOTE, Style, leaves};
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
                        line.style = Some(Style::Cell { header });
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
        lines: leaves(&blocks).map(Block::bare).collect(),
        blocks,
        found,
        rejected: None,
    })
}
