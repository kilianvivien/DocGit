//! OpenDocument text. Read only packaged XML, never follow links or load objects.
use super::{
    Error, Remark, Spot,
    docx::{self, Word},
    export::{Revisions, Stamp, escape, runs},
    zip::Package,
};
use crate::document::{BREAK, Block, NOTE, Page, Style, leaves};
use roxmltree::Node;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Cursor, Write},
};
use zip::{ZipWriter, write::SimpleFileOptions};

const MIME: &str = "application/vnd.oasis.opendocument.text";
const OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";
fn attr<'a>(n: Node<'a, '_>, key: &str) -> &'a str {
    n.attributes()
        .find(|a| a.name() == key)
        .map_or("", |a| a.value())
}
fn tag<'a>(n: Node<'a, '_>) -> &'a str {
    n.tag_name().name()
}
fn value(n: Node, key: &str) -> String {
    n.descendants()
        .find(|c| tag(*c) == key)
        .and_then(|c| c.text())
        .unwrap_or_default()
        .into()
}
fn plain(n: Node) -> String {
    let mut text = String::new();
    for c in n.descendants() {
        match tag(c) {
            "s" => text.extend(std::iter::repeat_n(' ', attr(c, "c").parse().unwrap_or(1))),
            "tab" => text.push('\t'),
            "line-break" => text.push(BREAK),
            _ if c.is_text() => text.push_str(c.text().unwrap_or_default()),
            _ => {}
        }
    }
    text
}
#[derive(Default)]
struct Reader {
    remarks: Vec<Remark>,
    open: BTreeMap<String, usize>,
    deleted: BTreeMap<String, String>,
    insertions: BTreeSet<String>,
    inserting: BTreeSet<String>,
    before: Vec<String>,
    tracked: bool,
    size: usize,
}
impl Reader {
    fn inline(&mut self, n: Node, text: &mut String, at: &mut usize) -> Result<(), Error> {
        let piece = match tag(n) {
            _ if n.is_text() => n
                .text()
                .unwrap_or("")
                .replace(['\n', '\r', '\t'], " ")
                .replace(NOTE, "�"),
            "s" => {
                let count = attr(n, "c").parse::<usize>().unwrap_or(1);
                if count > 65536 {
                    return Err(Error::TooLarge);
                }
                " ".repeat(count)
            }
            "line-break" => BREAK.to_string(),
            "tab" => "\t".into(),
            "annotation" => {
                let line = self.before.len() - 1;
                self.open.insert(attr(n, "name").into(), self.remarks.len());
                let content = n
                    .children()
                    .filter(|c| tag(*c) == "p")
                    .map(plain)
                    .collect::<Vec<_>>()
                    .join("\n");
                self.remarks.push(Remark {
                    who: value(n, "creator"),
                    date: value(n, "date"),
                    text: content,
                    places: vec![Spot {
                        line,
                        from: *at,
                        to: *at,
                    }],
                    ..Default::default()
                });
                return Ok(());
            }
            "annotation-end" => {
                if let Some(i) = self.open.remove(attr(n, "name")) {
                    let r = &mut self.remarks[i];
                    let spot = &mut r.places[0];
                    if spot.line + 1 == self.before.len() {
                        spot.to = *at;
                        self.size += text.len();
                        if self.size > 16 << 20 {
                            return Err(Error::TooLarge);
                        }
                        r.quote = text.chars().skip(spot.from).collect()
                    } else {
                        r.places.clear()
                    }
                }
                return Ok(());
            }
            "change-start" => {
                let id = attr(n, "change-id");
                // Formatting revisions also have ranges. Their words belong
                // to both readings of the document.
                if self.insertions.contains(id) {
                    self.inserting.insert(id.into());
                    self.tracked = true;
                }
                return Ok(());
            }
            "change-end" => {
                self.inserting.remove(attr(n, "change-id"));
                return Ok(());
            }
            "change" => {
                if let Some(words) = self.deleted.remove(attr(n, "change-id")) {
                    self.before.last_mut().unwrap().push_str(&words);
                    self.tracked = true;
                }
                return Ok(());
            }
            "frame" | "note" | "tracked-changes" | "object" | "script" => return Ok(()),
            _ => {
                for c in n.children() {
                    self.inline(c, text, at)?
                }
                return Ok(());
            }
        };
        self.size += piece.len();
        if self.size > 16 << 20 {
            return Err(Error::TooLarge);
        }
        if self.inserting.is_empty() {
            self.before.last_mut().unwrap().push_str(&piece)
        }
        *at += piece.chars().count();
        text.push_str(&piece);
        Ok(())
    }
    fn blocks(&mut self, parent: Node, out: &mut Vec<Block>) -> Result<(), Error> {
        for n in parent.children().filter(Node::is_element) {
            match tag(n) {
                "p" | "h" => {
                    if self.before.len() >= 100000 {
                        return Err(Error::TooLarge);
                    }
                    let level = attr(n, "outline-level").parse().unwrap_or(1u64).clamp(1, 3);
                    let depth = n.ancestors().filter(|c| tag(*c) == "list").count();
                    let style = if tag(n) == "h" {
                        Style::Heading {
                            level,
                            numbered: false,
                        }
                    } else if depth > 0 {
                        Style::Item {
                            level: depth.min(4) as u64,
                            ordered: false,
                        }
                    } else {
                        Style::Paragraph
                    };
                    let mut text = String::new();
                    self.before.push(String::new());
                    self.inline(n, &mut text, &mut 0)?;
                    out.push(Block::new(String::new(), style, &text));
                }
                "table" => {
                    let mut table = Block::new(String::new(), Style::Table, "");
                    for row in n.descendants().filter(|c| tag(*c) == "table-row") {
                        let header = row.ancestors().any(|a| tag(a) == "table-header-rows");
                        let mut cells = Vec::new();
                        for c in row.children().filter(|c| tag(*c) == "table-cell") {
                            let mut cell = String::new();
                            self.before.push(String::new());
                            let mut at = 0;
                            for p in c.children().filter(|c| tag(*c) == "p") {
                                if at > 0 {
                                    cell.push(BREAK);
                                    at += 1;
                                    self.before.last_mut().unwrap().push(BREAK)
                                }
                                self.inline(p, &mut cell, &mut at)?;
                            }
                            cells.push(Block::new(String::new(), Style::Cell { header }, &cell));
                        }
                        if cells.is_empty()
                            || table.rows.first().is_some_and(|r| r.len() != cells.len())
                        {
                            return Err(Error::Unreadable);
                        }
                        table.rows.push(cells)
                    }
                    if table.rows.is_empty() {
                        return Err(Error::Unreadable);
                    }
                    out.push(table)
                }
                "section" | "list" | "list-item" | "list-header" => self.blocks(n, out)?,
                _ => {}
            }
        }
        Ok(())
    }
}

pub fn read(file: &[u8]) -> Result<Word, Error> {
    if file.len() > docx::LIMIT {
        return Err(Error::TooLarge);
    }
    let package = Package::open(file)?;
    if package.get("mimetype")?.as_deref() != Some(MIME.as_bytes()) {
        return Err(Error::NotADocument);
    }
    let data = package.get("content.xml")?.ok_or(Error::Unreadable)?;
    let xml = docx::parse(std::str::from_utf8(&data).map_err(|_| Error::Unreadable)?)?;
    let body = xml
        .descendants()
        .find(|n| n.has_tag_name((OFFICE, "text")))
        .ok_or(Error::NotADocument)?;
    // Bound the expansion of repeated spaces in annotations and deleted
    // material too. Reject nested revision containers before collecting text.
    let mut spaces = 0usize;
    for node in body.descendants().filter(Node::is_element) {
        // Flattening these structures could shift every later cell.
        if tag(node) == "covered-table-cell"
            || (tag(node) == "table" && node.ancestors().skip(1).any(|p| tag(p) == "table"))
            || (matches!(tag(node), "table-cell" | "table-row")
                && [
                    "number-columns-repeated",
                    "number-rows-repeated",
                    "number-columns-spanned",
                    "number-rows-spanned",
                ]
                .iter()
                .any(|a| !matches!(attr(node, a), "" | "1")))
        {
            return Err(Error::Unreadable);
        }
        if tag(node) == "s" {
            spaces = spaces.saturating_add(attr(node, "c").parse().unwrap_or(1));
            if spaces > 2 << 20 {
                return Err(Error::TooLarge);
            }
        }
        if matches!(tag(node), "annotation" | "changed-region")
            && node.ancestors().skip(1).any(|p| tag(p) == tag(node))
        {
            return Err(Error::Unreadable);
        }
    }
    let mut reader = Reader::default();
    for region in body.descendants().filter(|c| tag(*c) == "changed-region") {
        if region.children().any(|c| tag(c) == "insertion") {
            reader.insertions.insert(attr(region, "id").into());
        }
        if let Some(del) = region.children().find(|c| tag(*c) == "deletion") {
            let words = del
                .children()
                .filter(|c| tag(*c) == "p")
                .map(plain)
                .collect::<Vec<_>>()
                .join(" ");
            reader.deleted.insert(attr(region, "id").into(), words);
        }
    }
    let mut blocks = Vec::new();
    reader.blocks(body, &mut blocks)?;
    if blocks.is_empty() || !reader.inserting.is_empty() {
        return Err(Error::Unreadable);
    }
    Ok(Word {
        lines: leaves(&blocks).map(Block::bare).collect(),
        blocks,
        page: Page::default(),
        found: ["odt"].into(),
        remarks: reader.remarks,
        rejected: reader.tracked.then_some(reader.before),
    })
}

fn encode(s: &str) -> String {
    escape(s)
        .replace(' ', "<text:s/>")
        .replace('\t', "<text:tab/>")
        .replace([BREAK, '\n'], "<text:line-break/>")
}

#[derive(Default)]
struct Writer {
    changes: String,
    next: usize,
    line: usize,
    edges: BTreeMap<(usize, usize), String>,
}
impl Writer {
    fn paragraph(
        &mut self,
        b: &Block,
        tracking: Option<(&Block, &Stamp)>,
        edits: &mut Revisions,
    ) -> Result<String, Error> {
        if !b.notes.is_empty() || matches!(b.style, Style::Contents | Style::Image(_)) {
            return Err(Error::Unreadable);
        }
        let (open, close) = match b.style {
            Style::Heading { level, .. } => (
                format!(r#"<text:h text:outline-level="{level}">"#),
                "</text:h>",
            ),
            Style::Item { .. } => (
                "<text:list><text:list-item><text:p>".into(),
                "</text:p></text:list-item></text:list>",
            ),
            _ => ("<text:p>".into(), "</text:p>"),
        };
        let mut out = open;
        let mut at = 0;
        let runs = match tracking {
            Some((old, _)) => runs(old, b, edits),
            None => vec![("same", b.text.clone(), None)],
        };
        for (kind, words, author) in runs {
            let mut end = String::new();
            if matches!(kind, "ins" | "del") {
                let stamp = author.as_deref().unwrap_or(tracking.unwrap().1);
                self.next += 1;
                let id = format!("ct{}", self.next);
                let info = format!(
                    "<office:change-info><dc:creator>{}</dc:creator><dc:date>{}</dc:date></office:change-info>",
                    escape(&stamp.who),
                    escape(&stamp.date)
                );
                let change = if kind == "del" {
                    out += &format!(r#"<text:change text:change-id="{id}"/>"#);
                    format!(
                        "<text:deletion>{info}<text:p>{}</text:p></text:deletion>",
                        encode(&words)
                    )
                } else {
                    out += &format!(r#"<text:change-start text:change-id="{id}"/>"#);
                    end = format!(r#"<text:change-end text:change-id="{id}"/>"#);
                    format!("<text:insertion>{info}</text:insertion>")
                };
                self.changes += &format!(
                    r#"<text:changed-region xml:id="{id}" text:id="{id}">{change}</text:changed-region>"#
                );
                if kind == "del" {
                    continue;
                }
            }
            for c in words.chars() {
                if let Some(edge) = self.edges.remove(&(self.line, at)) {
                    out += &edge
                }
                out += &encode(&c.to_string());
                at += 1;
            }
            out += &end;
        }
        if let Some(edge) = self.edges.remove(&(self.line, at)) {
            out += &edge
        }
        self.line += 1;
        Ok(out + close)
    }
}

/// For tracked copies require matching paragraphs. Never guess which moved
/// paragraph or deleted row belongs to which change.
pub fn write(
    blocks: &[Block],
    remarks: &[Remark],
    tracking: Option<(&[Block], &Stamp)>,
) -> Result<Vec<u8>, Error> {
    write_with(blocks, remarks, tracking, Revisions::new())
}
pub(crate) fn write_with(
    blocks: &[Block],
    remarks: &[Remark],
    tracking: Option<(&[Block], &Stamp)>,
    mut edits: Revisions,
) -> Result<Vec<u8>, Error> {
    let mut writer = Writer::default();
    for (i, r) in remarks.iter().enumerate() {
        let places = &r.parent.and_then(|p| remarks.get(p)).unwrap_or(r).places;
        let [spot] = places.as_slice() else {
            return Err(Error::Unreadable);
        };
        *writer.edges.entry((spot.line, spot.from)).or_default() += &format!(
            r#"<office:annotation office:name="a{i}"><dc:creator>{}</dc:creator><dc:date>{}</dc:date><text:p>{}</text:p></office:annotation>"#,
            escape(&r.who),
            escape(&r.date),
            encode(&r.text)
        );
        if spot.to > spot.from {
            *writer.edges.entry((spot.line, spot.to)).or_default() +=
                &format!(r#"<office:annotation-end office:name="a{i}"/>"#)
        }
    }
    let mut old = tracking.map(|(blocks, stamp)| (leaves(blocks), stamp));
    let mut paragraph = |block: &Block| -> Result<String, Error> {
        let pair = match old.as_mut() {
            Some((iter, stamp)) => Some((
                iter.next()
                    .filter(|b| b.id == block.id)
                    .ok_or(Error::Unreadable)?,
                *stamp,
            )),
            None => None,
        };
        writer.paragraph(block, pair, &mut edits)
    };
    let mut body = String::new();
    for (i, b) in blocks.iter().enumerate() {
        if b.style != Style::Table {
            body += &paragraph(b)?;
            continue;
        }
        body += &format!(r#"<table:table table:name="Table{i}">"#);
        for _ in b.rows.first().ok_or(Error::Unreadable)? {
            body += "<table:table-column/>"
        }
        for row in &b.rows {
            body += "<table:table-row>";
            for cell in row {
                body += "<table:table-cell>";
                body += &paragraph(cell)?;
                body += "</table:table-cell>"
            }
            body += "</table:table-row>"
        }
        body += "</table:table>"
    }
    if !edits.is_empty()
        || old.is_some_and(|(mut i, _)| i.next().is_some())
        || !writer.edges.is_empty()
    {
        return Err(Error::Unreadable);
    }
    let changes = if writer.next > 0 {
        format!(
            "<text:tracked-changes>{}</text:tracked-changes>",
            writer.changes
        )
    } else {
        String::new()
    };
    let content = format!(
        r#"<office:document-content xmlns:office="{OFFICE}" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/" office:version="1.3"><office:body><office:text>{changes}{body}</office:text></office:body></office:document-content>"#
    );
    let manifest = format!(
        r#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3"><manifest:file-entry manifest:full-path="/" manifest:media-type="{MIME}"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/></manifest:manifest>"#
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (path, data) in [
        ("mimetype", MIME),
        ("content.xml", &content),
        ("META-INF/manifest.xml", &manifest),
    ] {
        zip.start_file(path, SimpleFileOptions::default())
            .map_err(|_| Error::Unreadable)?;
        zip.write_all(data.as_bytes())
            .map_err(|_| Error::TooLarge)?;
    }
    let bytes = zip.finish().map_err(|_| Error::Unreadable)?.into_inner();
    let check = read(&bytes)?;
    if let Some((before, _)) = tracking
        && writer.next > 0
        && check
            .rejected
            .as_ref()
            .is_none_or(|lines| lines.iter().ne(leaves(before).map(|b| &b.text)))
    {
        return Err(Error::Unreadable);
    }
    if check.lines.iter().ne(leaves(blocks).map(|b| &b.text)) {
        return Err(Error::Unreadable);
    }
    Ok(bytes)
}
