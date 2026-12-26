//! Build a fresh package from public document blocks only. Never copy unknown parts,
//! revision XML, author metadata or attachments from an imported file.
use super::{Error, docx};
use crate::{
    compare,
    document::{Align, BREAK, Block, Mark, NOTE, Page, Style, leaves},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Cursor, Write},
};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const REL: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn numbering() -> String {
    let mut xml = format!(r#"<w:numbering xmlns:w="{W}">"#);
    let mut instances = String::new();
    for (id, kind) in [(1, "bullet"), (2, "decimal"), (3, "decimal")] {
        xml += &format!(r#"<w:abstractNum w:abstractNumId="{id}">"#);
        for i in 0..4 {
            let label = match id {
                1 => "•".to_string(),
                2 => format!("%{}.", i + 1),
                _ => "Article %1".into(),
            };
            // The number of an article is a part of its line.
            let (left, hanging, after) = match id {
                3 => (0, 0, r#"<w:suff w:val="space"/>"#),
                _ => (400 * (i + 1), 360, ""),
            };
            xml += &format!(
                r#"<w:lvl w:ilvl="{i}"><w:start w:val="1"/><w:numFmt w:val="{kind}"/>{after}<w:lvlText w:val="{label}"/><w:pPr><w:ind w:left="{left}" w:hanging="{hanging}"/></w:pPr></w:lvl>"#
            );
        }
        xml += "</w:abstractNum>";
        instances += &format!(r#"<w:num w:numId="{id}"><w:abstractNumId w:val="{id}"/></w:num>"#);
    }
    xml + &instances + "</w:numbering>"
}

/// Whose changes a copy shows, and when they were made. Word knows a change by both.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub who: String,
    pub date: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Same,
    Ins,
    Del,
}

/// A character of a paragraph. A footnote comes with its body, and with the earlier one.
struct Piece<'a> {
    char: char,
    marks: BTreeSet<Mark>,
    kind: Kind,
    note: Option<(&'a Block, Option<&'a Block>)>,
}

fn whole(block: &Block, kind: Kind) -> Vec<Piece<'_>> {
    let mut notes = block.notes.iter();
    let piece = |(char, marks)| Piece {
        char,
        marks,
        kind,
        note: (char == NOTE)
            .then(|| notes.next())
            .flatten()
            .map(|n| (n, None)),
    };
    block.text.chars().zip(block.marks()).map(piece).collect()
}

/// The words that go, stay and come. What stays has the marks of the new text.
fn both<'a>(old: &'a Block, new: &'a Block) -> Vec<Piece<'a>> {
    let (mut was, mut now) = (
        whole(old, Kind::Del).into_iter(),
        whole(new, Kind::Ins).into_iter(),
    );
    let mut out = Vec::new();
    for (kind, run) in compare(&old.text, &new.text) {
        for _ in run.chars() {
            match kind {
                "del" => out.extend(was.next()),
                "ins" => out.extend(now.next()),
                _ => {
                    let before = was.next().and_then(|p| p.note);
                    out.extend(now.next().map(|p| Piece {
                        kind: Kind::Same,
                        note: p.note.map(|(note, _)| (note, before.map(|b| b.0))),
                        ..p
                    }));
                }
            }
        }
    }
    out
}

#[derive(Default)]
struct Parts {
    links: String,
    notes: String,
    count: usize,
    stamp: Option<Stamp>,
    changes: usize,
}

impl Parts {
    /// The element that says who added or removed something, still open.
    fn change(&mut self, kind: Kind) -> String {
        let (name, Some(stamp)) = (if kind == Kind::Ins { "ins" } else { "del" }, &self.stamp)
        else {
            return String::new();
        };
        self.changes += 1;
        format!(
            r#"<w:{name} w:id="{}" w:author="{}" w:date="{}""#,
            self.changes,
            escape(&stamp.who),
            stamp.date
        )
    }

    fn paragraph(&mut self, block: &Block) -> Result<String, Error> {
        self.written(block, whole(block, Kind::Same), Kind::Same)
    }

    /// `end` says whether the end of the paragraph itself was added or removed.
    fn written(&mut self, block: &Block, pieces: Vec<Piece>, end: Kind) -> Result<String, Error> {
        let mut xml = String::from("<w:p><w:pPr>");
        let page = if block.layout.page {
            "<w:pageBreakBefore/>"
        } else {
            ""
        };
        let list = |id, level| {
            format!(r#"<w:numPr><w:ilvl w:val="{level}"/><w:numId w:val="{id}"/></w:numPr>"#)
        };
        match block.style {
            Style::Heading { level, numbered } => {
                xml += &format!(r#"<w:pStyle w:val="Heading{level}"/>{page}"#);
                if numbered {
                    xml += &list(3, 0);
                }
            }
            Style::Item { level, ordered } => {
                xml += page;
                xml += &list(if ordered { 2 } else { 1 }, level - 1);
            }
            Style::Quote => xml += &format!(r#"<w:pStyle w:val="Quote"/>{page}"#),
            _ => xml += page,
        }
        xml += match block.layout.align {
            Align::Start => "",
            Align::Center => r#"<w:jc w:val="center"/>"#,
            Align::End => r#"<w:jc w:val="right"/>"#,
            Align::Justify => r#"<w:jc w:val="both"/>"#,
        };
        if end != Kind::Same {
            xml += &format!("<w:rPr>{}/></w:rPr>", self.change(end));
        }
        xml += "</w:pPr>";
        if block.style == Style::Note {
            xml += "<w:r><w:footnoteRef/><w:tab/></w:r>";
        }
        let mut pieces = pieces.into_iter().peekable();
        while let Some(piece) = pieces.next() {
            if xml.len() + self.links.len() + self.notes.len() > docx::LIMIT {
                return Err(Error::TooLarge);
            }
            let (open, close) = match piece.kind {
                Kind::Same => (String::new(), ""),
                Kind::Ins => (self.change(Kind::Ins) + ">", "</w:ins>"),
                Kind::Del => (self.change(Kind::Del) + ">", "</w:del>"),
            };
            if piece.char == NOTE {
                let (note, before) = piece.note.ok_or(Error::Unreadable)?;
                self.count += 1;
                let id = self.count;
                let body = match before {
                    Some(before) => self.written(note, both(before, note), Kind::Same)?,
                    None => self.paragraph(note)?,
                };
                self.notes += &format!(r#"<w:footnote w:id="{id}">{body}</w:footnote>"#);
                xml += &format!(r#"{open}<w:r><w:footnoteReference w:id="{id}"/></w:r>{close}"#);
                continue;
            }
            let mut props = String::new();
            let mut link = false;
            let colored = piece.marks.iter().any(|m| matches!(m, Mark::Color(_)));
            for mark in &piece.marks {
                props += &match mark {
                    Mark::Strong => "<w:b/>".to_owned(),
                    Mark::Em => "<w:i/>".into(),
                    Mark::Strike => "<w:strike/>".into(),
                    Mark::Underline => r#"<w:u w:val="single"/>"#.into(),
                    Mark::Super => r#"<w:vertAlign w:val="superscript"/>"#.into(),
                    Mark::Sub => r#"<w:vertAlign w:val="subscript"/>"#.into(),
                    Mark::Highlight(name) => format!(r#"<w:highlight w:val="{name}"/>"#),
                    Mark::Color(color) => format!(r#"<w:color w:val="{}"/>"#, &color[1..]),
                    Mark::Size(size) => {
                        format!(r#"<w:sz w:val="{size}"/><w:szCs w:val="{size}"/>"#)
                    }
                    Mark::Link(url) => {
                        if Mark::parse(&mark.name()).is_none() || block.style == Style::Note {
                            return Err(Error::Unreadable);
                        }
                        let id = self.links.len();
                        self.links += &format!(
                            r#"<Relationship Id="link{id}" Type="{R}/hyperlink" Target="{}" TargetMode="External"/>"#,
                            escape(url)
                        );
                        xml += &format!(r#"<w:hyperlink r:id="link{id}">"#);
                        link = true;
                        let color = if colored {
                            ""
                        } else {
                            r#"<w:color w:val="255DA0"/>"#
                        };
                        format!(r#"{color}<w:u w:val="single"/>"#)
                    }
                }
            }
            let mut run = piece.char.to_string();
            while let Some(next) = pieces.next_if(|next| {
                next.char != NOTE && next.marks == piece.marks && next.kind == piece.kind
            }) {
                run.push(next.char);
            }
            let t = if piece.kind == Kind::Del {
                "delText"
            } else {
                "t"
            };
            let between =
                |what: &str| format!(r#"</w:{t}><w:{what}/><w:{t} xml:space="preserve">"#);
            let text = escape(&run)
                .replace(BREAK, &between("br"))
                .replace('\t', &between("tab"));
            xml += &format!(
                r#"{open}<w:r><w:rPr>{props}</w:rPr><w:{t} xml:space="preserve">{text}</w:{t}></w:r>{close}"#
            );
            if link {
                xml += "</w:hyperlink>";
            }
        }
        Ok(xml + "</w:p>")
    }

    fn row(&mut self, old: Option<&[Block]>, new: &[Block], kind: Kind) -> Result<String, Error> {
        let mut xml = String::from("<w:tr>");
        let header = (new.iter()).all(|cell| cell.style == Style::Cell { header: true });
        if header || kind != Kind::Same {
            xml += "<w:trPr>";
            if header {
                xml += "<w:tblHeader/>";
            }
            if kind != Kind::Same {
                xml += &(self.change(kind) + "/>");
            }
            xml += "</w:trPr>";
        }
        for (i, cell) in new.iter().enumerate() {
            let pieces = match old.and_then(|row| row.get(i)) {
                Some(before) => both(before, cell),
                None => whole(cell, kind),
            };
            xml += "<w:tc>";
            xml += &self.written(cell, pieces, Kind::Same)?;
            xml += "</w:tc>";
        }
        match xml.len() > docx::LIMIT {
            true => Err(Error::TooLarge),
            false => Ok(xml + "</w:tr>"),
        }
    }

    fn table(
        &mut self,
        old: Option<&Block>,
        new: &Block,
        kind: Kind,
        landscape: bool,
    ) -> Result<String, Error> {
        let mut xml = String::from(if landscape {
            r#"<w:tbl><w:tblPr><w:tblW w:w="5000" w:type="pct"/><w:tblBorders><w:bottom w:val="single"/><w:insideH w:val="single"/><w:insideV w:val="single"/></w:tblBorders></w:tblPr><w:tblGrid>"#
        } else {
            r#"<w:tbl><w:tblPr><w:tblStyle w:val="Grid"/><w:tblW w:w="5000" w:type="pct"/><w:tblLook w:val="0000" w:firstRow="0"/></w:tblPr><w:tblGrid>"#
        });
        // The first row stands out only when it holds titles.
        let titles = (new.rows.first())
            .is_some_and(|row| row.iter().all(|c| c.style == Style::Cell { header: true }));
        if titles {
            xml = xml.replace(r#""0000" w:firstRow="0""#, r#""0020" w:firstRow="1""#);
        }
        let wide = |b: &Block| b.rows.first().map(Vec::len).ok_or(Error::Unreadable);
        for _ in 0..wide(new)?.max(old.map_or(Ok(0), wide)?) {
            xml += "<w:gridCol/>";
        }
        xml += "</w:tblGrid>";
        let none = Vec::new();
        let was = old.map_or(&none, |b| &b.rows);
        // A row stays when it has the same cells. A column that comes or goes replaces every row.
        let names = |row: &Vec<Block>| row.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
        for step in steps(was, &new.rows, names, |_, _| true) {
            xml += &match step {
                Step::Keep(old, new) => self.row(Some(old), new, Kind::Same)?,
                Step::Del(old) => self.row(None, old, Kind::Del)?,
                Step::Ins(new) => {
                    let kind = if old.is_some() { Kind::Ins } else { kind };
                    self.row(None, new, kind)?
                }
            };
            if xml.len() > docx::LIMIT {
                return Err(Error::TooLarge);
            }
        }
        Ok(xml + "</w:tbl>")
    }
}

enum Step<'a, T> {
    Keep(&'a T, &'a T),
    Del(&'a T),
    Ins(&'a T),
}

/// Both orders in one: without what came it is the old one, without what went it is the new one.
/// Something that moved goes in one place and comes in another.
fn steps<'a, T, K: Ord>(
    old: &'a [T],
    new: &'a [T],
    key: impl Fn(&T) -> K,
    fits: impl Fn(&T, &T) -> bool,
) -> Vec<Step<'a, T>> {
    let known: BTreeMap<K, usize> = old.iter().enumerate().map(|(i, t)| (key(t), i)).collect();
    let pairs: Vec<_> = (new.iter().enumerate())
        .filter_map(|(j, t)| {
            let i = *known.get(&key(t))?;
            fits(&old[i], t).then_some((i, j))
        })
        .collect();
    let stays = crate::document::steady(&pairs.iter().map(|p| p.0).collect::<Vec<_>>());
    let mut out = Vec::new();
    let (mut i, mut j) = (0, 0);
    for ((a, b), _) in pairs.into_iter().zip(stays).filter(|(_, stays)| *stays) {
        out.extend(old[i..a].iter().map(Step::Del));
        out.extend(new[j..b].iter().map(Step::Ins));
        out.push(Step::Keep(&old[a], &new[b]));
        (i, j) = (a + 1, b + 1);
    }
    out.extend(old[i..].iter().map(Step::Del));
    out.extend(new[j..].iter().map(Step::Ins));
    out
}

/// A copy that shows what turns `old` into `new` as tracked changes. `None` when nothing does.
/// Refusing them all gives the old text back, and accepting them gives the new one.
pub fn tracked(
    old: &[Block],
    new: &[Block],
    page: &Page,
    stamp: Stamp,
) -> Result<Option<Vec<u8>>, Error> {
    let mut parts = Parts {
        stamp: Some(stamp),
        ..Parts::default()
    };
    let is_table = |b: &Block| b.style == Style::Table;
    let mut steps = steps(
        old,
        new,
        |b| b.id.clone(),
        |a, b| is_table(a) == is_table(b),
    );
    // Without a paragraph that stays before them, the last ones of both texts share one end.
    let tail = (steps.iter())
        .rposition(|s| match s {
            Step::Keep(..) => true,
            Step::Del(b) | Step::Ins(b) => is_table(b),
        })
        .map_or(0, |i| i + 1);
    let alone = tail == 0 || !matches!(steps[tail - 1], Step::Keep(_, b) if !is_table(b));
    let gone = (steps[tail..].iter()).rposition(|s| matches!(s, Step::Del(_)));
    if let (true, Some(i), Some(Step::Ins(new))) = (alone, gone, steps.last())
        && let Step::Del(old) = steps[tail + i]
    {
        let both = Step::Keep(old, *new);
        steps.pop();
        steps.push(both);
        steps.remove(tail + i);
    }
    let mut heir = None;
    let mut ends: Vec<_> = (steps.iter())
        .map(|step| match step {
            Step::Keep(..) => Kind::Same,
            Step::Del(_) => Kind::Del,
            Step::Ins(_) => Kind::Ins,
        })
        .collect();
    // The last paragraph of a file cannot go. After a paragraph that stays, the end that comes or
    // goes is the one before.
    let paragraph = |step: &Step<Block>| match step {
        Step::Keep(_, b) | Step::Del(b) | Step::Ins(b) => !is_table(b),
    };
    let last = (steps.iter().zip(&ends)).rposition(|(s, end)| *end == Kind::Same || !paragraph(s));
    if let Some(last) = last.filter(|&i| ends[i] == Kind::Same && paragraph(&steps[i])) {
        ends.remove(last);
        ends.push(Kind::Same);
        // Once the last one has gone, its end belongs to the last paragraph of the new text.
        if matches!(steps.last(), Some(Step::Del(_))) {
            heir = steps.iter().rev().find_map(|step| match step {
                Step::Keep(_, b) | Step::Ins(b) => Some((b.style.clone(), b.layout)),
                Step::Del(_) => None,
            });
        }
    }
    let mut body = String::new();
    let count = steps.len();
    for (i, (step, end)) in steps.iter().zip(ends).enumerate() {
        body += &match step {
            Step::Keep(old, new) if is_table(new) => {
                parts.table(Some(old), new, Kind::Same, false)?
            }
            Step::Keep(old, new) => parts.written(new, both(old, new), end)?,
            Step::Del(b) if is_table(b) => parts.table(None, b, Kind::Del, false)?,
            Step::Ins(b) if is_table(b) => parts.table(None, b, Kind::Ins, false)?,
            Step::Del(b) => {
                let own = || (b.style.clone(), b.layout);
                let (style, layout) = heir.take_if(|_| i + 1 == count).unwrap_or_else(own);
                let mut shown = Block::new(String::new(), style, "");
                shown.layout = layout;
                parts.written(&shown, whole(b, Kind::Del), end)?
            }
            Step::Ins(b) => parts.written(b, whole(b, Kind::Ins), end)?,
        };
        if body.len() > docx::LIMIT {
            return Err(Error::TooLarge);
        }
    }
    if parts.changes == 0 {
        return Ok(None);
    }
    let file = package(&body, parts, page)?;
    let check = docx::read(&file)?;
    let lines: Vec<_> = leaves(old).map(Block::bare).collect();
    match same(new, &check.blocks) && check.rejected == Some(lines) && check.page == *page {
        true => Ok(Some(file)),
        false => Err(Error::Unreadable),
    }
}

pub fn clean(blocks: &[Block], page: &Page) -> Result<Vec<u8>, Error> {
    write_copy(blocks, page, false)
}
/// The table of positions. The names of its rows and columns stay in sight.
pub fn table(blocks: &[Block], page: &Page) -> Result<Vec<u8>, Error> {
    write_copy(blocks, page, true)
}
fn write_copy(blocks: &[Block], page: &Page, wide: bool) -> Result<Vec<u8>, Error> {
    let mut parts = Parts::default();
    let mut body = String::new();
    for block in blocks {
        body += &match block.style {
            Style::Table => parts.table(None, block, Kind::Same, wide)?,
            _ => parts.paragraph(block)?,
        };
        if body.len() > docx::LIMIT {
            return Err(Error::TooLarge);
        }
    }
    let file = package(&body, parts, page)?;
    let check = docx::read(&file)?;
    match check.rejected.is_none() && same(blocks, &check.blocks) && check.page == *page {
        true => Ok(file),
        false => Err(Error::Unreadable),
    }
}

/// The setup of the pages, the parts it needs and how the document finds them.
fn section(page: &Page) -> (String, Vec<(&'static str, String)>) {
    let mut out = String::from("<w:sectPr>");
    let mut parts = Vec::new();
    let (w, h) = page.size();
    let [top, right, bottom, left] = page.margins;
    let width = w - left - right;
    for (name, tag, texts) in [
        ("header", "hdr", &page.header),
        ("footer", "ftr", &page.footer),
    ] {
        if texts.iter().all(String::is_empty) {
            continue;
        }
        let mut line = String::new();
        for (i, text) in texts.iter().enumerate() {
            if texts[i..].iter().all(String::is_empty) {
                break;
            }
            if i > 0 {
                line += "<w:r><w:tab/></w:r>";
            }
            let run = |text: &str| match text.is_empty() {
                true => String::new(),
                false => format!(
                    r#"<w:r><w:t xml:space="preserve">{}</w:t></w:r>"#,
                    escape(text)
                ),
            };
            let mut rest = text.as_str();
            while let Some(at) = rest.find("{page") {
                let (field, length) = match &rest[at..] {
                    s if s.starts_with("{page}") => ("PAGE", 6),
                    s if s.starts_with("{pages}") => ("NUMPAGES", 7),
                    _ => ("", 5),
                };
                if field.is_empty() {
                    line += &run(&rest[..at + length]);
                } else {
                    line += &run(&rest[..at]);
                    line += &format!(
                        r#"<w:fldSimple w:instr=" {field} "><w:r><w:t>1</w:t></w:r></w:fldSimple>"#
                    );
                }
                rest = &rest[at + length..];
            }
            line += &run(rest);
        }
        out += &format!(r#"<w:{name}Reference w:type="default" r:id="{name}"/>"#);
        parts.push((
            name,
            format!(
                r#"<w:{tag} xmlns:w="{W}"><w:p><w:pPr><w:pStyle w:val="PageText"/><w:tabs><w:tab w:val="center" w:pos="{}"/><w:tab w:val="right" w:pos="{width}"/></w:tabs></w:pPr>{line}</w:p></w:{tag}>"#,
                width / 2
            ),
        ));
    }
    let turned = if page.landscape {
        r#" w:orient="landscape""#
    } else {
        ""
    };
    out += &format!(
        r#"<w:pgSz w:w="{w}" w:h="{h}"{turned}/><w:pgMar w:top="{top}" w:right="{right}" w:bottom="{bottom}" w:left="{left}" w:header="{}" w:footer="{}" w:gutter="0"/>"#,
        (top / 2).saturating_sub(90),
        (bottom / 2).saturating_sub(90)
    );
    if page.cover {
        // Without a header of its own, the first page has none.
        out += "<w:titlePg/>";
    }
    (out + "</w:sectPr>", parts)
}

fn package(content: &str, parts: Parts, page: &Page) -> Result<Vec<u8>, Error> {
    let mut body = format!(r#"<w:document xmlns:w="{W}" xmlns:r="{R}"><w:body>{content}"#);
    let (setup, around) = section(page);
    body += &setup;
    body += "</w:body></w:document>";
    // The same measures as in `pages.rs`, so that both cut the text at about the same places.
    let mut styles = format!(
        r#"<w:styles xmlns:w="{W}"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Times New Roman" w:hAnsi="Times New Roman" w:cs="Times New Roman"/><w:sz w:val="22"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:before="120" w:after="0" w:line="276" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type="table" w:styleId="Grid"><w:name w:val="Table Grid"/><w:pPr><w:spacing w:before="0"/></w:pPr><w:tblPr><w:tblBorders><w:top w:val="single" w:sz="4" w:color="9A9A9F"/><w:left w:val="single" w:sz="4" w:color="9A9A9F"/><w:bottom w:val="single" w:sz="4" w:color="9A9A9F"/><w:right w:val="single" w:sz="4" w:color="9A9A9F"/><w:insideH w:val="single" w:sz="4" w:color="9A9A9F"/><w:insideV w:val="single" w:sz="4" w:color="9A9A9F"/></w:tblBorders><w:tblCellMar><w:top w:w="60" w:type="dxa"/><w:left w:w="100" w:type="dxa"/><w:bottom w:w="60" w:type="dxa"/><w:right w:w="100" w:type="dxa"/></w:tblCellMar></w:tblPr><w:tblStylePr w:type="firstRow"><w:rPr><w:b/></w:rPr><w:tcPr><w:shd w:val="clear" w:fill="F0F0F2"/></w:tcPr></w:tblStylePr></w:style><w:style w:type="paragraph" w:styleId="Quote"><w:name w:val="Quote"/><w:pPr><w:ind w:left="560" w:right="560"/></w:pPr></w:style>"#
    );
    for level in 1..=3 {
        styles += &format!(
            r#"<w:style w:type="paragraph" w:styleId="Heading{level}"><w:name w:val="heading {level}"/><w:pPr><w:keepNext/><w:spacing w:before="{}"/><w:outlineLvl w:val="{}"/></w:pPr><w:rPr><w:b/><w:sz w:val="{}"/></w:rPr></w:style>"#,
            360 - level * 40,
            level - 1,
            40 - level * 4
        );
    }
    styles += r#"<w:style w:type="paragraph" w:styleId="PageText"><w:name w:val="Page text"/><w:rPr><w:color w:val="55555A"/><w:sz w:val="18"/></w:rPr></w:style></w:styles>"#;
    let mut types = String::from(
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>"#,
    );
    let mut rels = format!(r#"<Relationships xmlns="{REL}">{}"#, parts.links);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let mut add = |name: &str, data: &str| -> Result<(), Error> {
        zip.start_file(
            name,
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .map_err(|_| Error::Unreadable)?;
        zip.write_all(data.as_bytes())
            .map_err(|_| Error::Unreadable)
    };
    add(
        "_rels/.rels",
        &format!(
            r#"<Relationships xmlns="{REL}"><Relationship Id="main" Type="{R}/officeDocument" Target="word/document.xml"/></Relationships>"#
        ),
    )?;
    add("word/document.xml", &body)?;
    let notes = format!(
        r#"<w:footnotes xmlns:w="{W}">{}</w:footnotes>"#,
        parts.notes
    );
    for (kind, data) in [
        ("styles", styles),
        ("numbering", numbering()),
        ("footnotes", notes),
    ] {
        if kind == "footnotes" && parts.count == 0 {
            continue;
        }
        types += &format!(
            r#"<Override PartName="/word/{kind}.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.{kind}+xml"/>"#
        );
        rels += &format!(r#"<Relationship Id="{kind}" Type="{R}/{kind}" Target="{kind}.xml"/>"#);
        add(&format!("word/{kind}.xml"), &data)?;
    }
    for (kind, data) in around {
        types += &format!(
            r#"<Override PartName="/word/{kind}1.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.{kind}+xml"/>"#
        );
        rels += &format!(r#"<Relationship Id="{kind}" Type="{R}/{kind}" Target="{kind}1.xml"/>"#);
        add(&format!("word/{kind}1.xml"), &data)?;
    }
    add("word/_rels/document.xml.rels", &(rels + "</Relationships>"))?;
    add("[Content_Types].xml", &(types + "</Types>"))?;
    Ok(zip.finish().map_err(|_| Error::Unreadable)?.into_inner())
}

fn same(a: &[Block], b: &[Block]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            x.text == y.text
                && x.style == y.style
                && x.layout == y.layout
                && same(&x.notes, &y.notes)
                && x.rows.len() == y.rows.len()
                && x.rows.iter().zip(&y.rows).all(|(l, r)| same(l, r))
        })
}
