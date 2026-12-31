//! Build a package from public document blocks. What it takes from an imported file has passed
//! the list in `reuse.rs`: never unknown parts, revision XML, author metadata or attachments.
use super::reuse::{self, Kept, Tally};
use super::zip::Archive;
use super::{Error, Remark, docx};
use crate::{
    compare,
    document::{
        Align, BREAK, Block, Document, Form, Join, Layout, Mark, NOTE, Page, Para, Paragraph,
        SIDES, Stand, Style, leaves,
    },
    numbers::{Number, Numbers},
    pages,
    picture::Picture,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    iter::Peekable,
    rc::Rc,
    sync::Arc,
    vec,
};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const REL: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const DRAWING: &str = "http://schemas.openxmlformats.org/drawingml/2006";
const PICTURE: &str = "http://schemas.openxmlformats.org/drawingml/2006/picture";

/// The names that a part with pictures uses.
fn spaces() -> String {
    format!(
        r#"xmlns:w="{W}" xmlns:r="{R}" xmlns:wp="{DRAWING}/wordprocessingDrawing" xmlns:a="{DRAWING}/main" xmlns:pic="{PICTURE}""#
    )
}

pub(super) fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// A list of the copy. DocGit gives each block its number, and the list has to count up to it.
#[derive(Default)]
pub(super) struct Counter {
    /// The numbers under the headings: `1.2`. Whether the first one is that of an article.
    pub(super) legal: Option<bool>,
    pub(super) forms: [Option<Form>; 9],
    pub(super) starts: [usize; 9],
    pub(super) counts: [usize; 9],
}

impl Counter {
    /// Count to this number, if this list can.
    fn reach(&mut self, number: &Number, at: usize) -> bool {
        let mut counts = self.counts;
        for (count, start) in counts.iter_mut().zip(self.starts).take(at) {
            *count = (*count).max(start);
        }
        counts[at] = if counts[at] == 0 {
            self.starts[at]
        } else {
            counts[at] + 1
        };
        counts[at + 1..].fill(0);
        let fits = match number.form {
            None => counts[..=at] == number.parts[..],
            Some(form) => {
                counts[at] == number.parts[0] && self.forms[at].is_none_or(|own| own == form)
            }
        };
        if fits {
            self.counts = counts;
            self.forms[at] = number.form;
        }
        fits
    }

    fn xml(&self, id: usize) -> String {
        let mut xml = format!(
            r#"<w:abstractNum w:abstractNumId="{id}"><w:multiLevelType w:val="multilevel"/>"#
        );
        for i in 0..9 {
            let all: Vec<_> = (1..=i + 1).map(|n| format!("%{n}")).collect();
            let (kind, words) = match (self.legal, self.forms[i]) {
                (Some(true), _) if i == 0 => ("decimal", "Article %1".to_owned()),
                (Some(_), _) => ("decimal", all.join(".")),
                (None, Some(Form::Letter)) => ("lowerLetter", format!("%{})", i + 1)),
                (None, Some(Form::Roman)) => ("lowerRoman", format!("%{})", i + 1)),
                _ => ("decimal", format!("%{}.", i + 1)),
            };
            // The number of a heading is a part of its line.
            let (after, left, hanging) = match self.legal {
                Some(_) if i == 0 => (r#"<w:suff w:val="space"/>"#, 0, 0),
                Some(_) => ("", 0, 0),
                None => ("", 400 * (i + 1), 360),
            };
            let start = self.starts[i];
            xml += &format!(
                r#"<w:lvl w:ilvl="{i}"><w:start w:val="{start}"/><w:numFmt w:val="{kind}"/>{after}<w:lvlText w:val="{words}"/><w:pPr><w:ind w:left="{left}" w:hanging="{hanging}"/></w:pPr></w:lvl>"#
            );
        }
        xml + "</w:abstractNum>"
    }
}

/// `theirs` has the lists that come from the original, with numbers up to `base`.
fn numbering(lists: &[Counter], base: usize, theirs: (String, String)) -> String {
    let (mut xml, mut instances) = theirs;
    let first = base + 1;
    xml = format!(r#"<w:numbering xmlns:w="{W}">{xml}<w:abstractNum w:abstractNumId="{first}">"#);
    for i in 0..4 {
        let left = 400 * (i + 1);
        let sign = if i % 2 == 0 { "•" } else { "◦" };
        xml += &format!(
            r#"<w:lvl w:ilvl="{i}"><w:start w:val="1"/><w:numFmt w:val="bullet"/><w:lvlText w:val="{sign}"/><w:pPr><w:ind w:left="{left}" w:hanging="360"/></w:pPr></w:lvl>"#
        );
    }
    xml += "</w:abstractNum>";
    for id in 1..lists.len() + 2 {
        let own = base + id;
        if id > 1 {
            xml += &lists[id - 2].xml(own);
        }
        let id = own;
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
pub(super) enum Kind {
    Same,
    Ins,
    Del,
}

pub(crate) type Revision = (&'static str, String, Option<Arc<Stamp>>);
pub(crate) type Revisions = BTreeMap<String, Vec<Revision>>;

pub(crate) fn runs(old: &Block, new: &Block, edits: &mut Revisions) -> Vec<Revision> {
    edits.remove(&new.id).unwrap_or_else(|| {
        compare(&old.text, &new.text)
            .into_iter()
            .map(|(kind, text)| (kind, text, None))
            .collect()
    })
}

/// A character of a paragraph. A footnote comes with its body, and with the earlier one.
pub(super) struct Piece<'a> {
    pub(super) author: Option<Arc<Stamp>>,
    pub(super) char: char,
    pub(super) marks: BTreeSet<Mark>,
    pub(super) kind: Kind,
    pub(super) note: Option<(&'a Block, Option<&'a Block>)>,
}

pub(super) fn whole(block: &Block, kind: Kind) -> Vec<Piece<'_>> {
    let mut notes = block.notes.iter();
    let piece = |(char, marks)| Piece {
        author: None,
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
pub(super) fn both<'a>(old: &'a Block, new: &'a Block, edits: &mut Revisions) -> Vec<Piece<'a>> {
    let (mut was, mut now) = (
        whole(old, Kind::Del).into_iter(),
        whole(new, Kind::Ins).into_iter(),
    );
    let mut out = Vec::new();
    for (kind, run, author) in runs(old, new, edits) {
        for _ in run.chars() {
            match kind {
                "del" | "ins" => {
                    let source = if kind == "del" { &mut was } else { &mut now };
                    out.extend(source.next().map(|piece| Piece {
                        author: author.clone(),
                        ..piece
                    }));
                }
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

impl Piece<'_> {
    /// The paragraph of a cell that starts after this character.
    pub(super) fn para(&self) -> Option<Para> {
        self.marks.iter().find_map(|m| match m {
            Mark::Para(para) => Some(*para),
            _ => None,
        })
    }
}

/// A paragraph of a cell in a copy: what it is, and whether its end is new or gone.
struct Part {
    paragraph: Paragraph,
    end: Kind,
    author: Option<Arc<Stamp>>,
}

/// The paragraphs of a cell with its changes. Of those that are joined, the last one says what
/// they are, so one whose end is gone can stay what it was.
fn parts(cell: &Block, pieces: &[Piece]) -> Vec<Part> {
    let first = Para {
        item: cell.layout.item,
        align: None,
    };
    let (mut was, mut now) = (first, first);
    let mut out = Vec::new();
    let mut add = |para: Para, end, author| {
        out.push(Part {
            paragraph: Paragraph {
                from: 0,
                to: 0,
                item: para.item,
                align: para.align.unwrap_or(cell.layout.align),
            },
            end,
            author,
        });
    };
    for piece in pieces {
        let Some(next) = piece.para() else { continue };
        let own = if piece.kind == Kind::Del { was } else { now };
        add(own, piece.kind, piece.author.clone());
        if piece.kind != Kind::Ins {
            was = next;
        }
        if piece.kind != Kind::Del {
            now = next;
        }
    }
    // A cell that goes as a whole.
    let gone = !cell.text.is_empty() && pieces.iter().all(|p| p.kind == Kind::Del);
    add(if gone { was } else { now }, Kind::Same, None);
    out
}

fn aligned(align: Align) -> &'static str {
    match align {
        Align::Start => "",
        Align::Center => r#"<w:jc w:val="center"/>"#,
        Align::End => r#"<w:jc w:val="right"/>"#,
        Align::Justify => r#"<w:jc w:val="both"/>"#,
    }
}

/// A place in the text of a block, whether a comment ends, starts or stands there, and which one.
pub(super) type Edge = (usize, u8, usize);

#[derive(Default)]
pub(super) struct Parts {
    pub(super) links: String,
    note_links: String,
    pub(super) notes: String,
    pub(super) count: usize,
    pub(super) stamp: Option<Stamp>,
    pub(super) revisions: Revisions,
    /// The files of the pictures by their hash.
    pub(super) pictures: BTreeMap<String, Arc<Vec<u8>>>,
    pub(super) drawings: usize,
    pub(super) changes: usize,
    pub(super) numbers: Numbers,
    pub(super) lists: Vec<Counter>,
    /// The comments, and by the ID of a block those that start and end in it.
    pub(super) remarks: Vec<Remark>,
    pub(super) edges: BTreeMap<String, Vec<Edge>>,
    /// The headings by ID: their level, name and page. Only for a table of contents.
    pub(super) headings: Vec<(String, u8, String, usize)>,
    /// The properties of the paragraphs of the cell being written, the last one first.
    shapes: Vec<reuse::Shape>,
    /// What the copy keeps of the file that the project began with.
    kept: Option<Rc<Kept>>,
}

impl Parts {
    /// The name of one of our styles in this copy.
    fn style(&self, ours: &str) -> String {
        match &self.kept {
            Some(kept) => reuse::escaped(&kept.style(ours)),
            None => ours.to_owned(),
        }
    }

    fn base(&self) -> usize {
        self.kept.as_ref().map_or(0, |kept| kept.base)
    }

    /// Where the table of contents finds a heading.
    fn anchor(&self, block: &Block) -> String {
        let at = self.headings.iter().position(|h| h.0 == block.id);
        at.map_or_else(String::new, |i| {
            format!(r#"<w:bookmarkStart w:id="{i}" w:name="_Toc{i}"/><w:bookmarkEnd w:id="{i}"/>"#)
        })
    }

    /// A passage that nobody touched, with its original XML.
    fn untouched(&mut self, block: &Block) -> Result<Option<String>, Error> {
        let Some(kept) = self.kept.clone() else {
            return Ok(None);
        };
        let cells = block.rows.iter().flatten();
        if { cells }
            .chain([block])
            .any(|b| self.edges.contains_key(&b.id) || self.revisions.contains_key(&b.id))
        {
            return Ok(None);
        }
        let Some((shape, body)) = kept.whole(block) else {
            return Ok(None);
        };
        if block.style == Style::Table {
            return self.pieces(body).map(Some);
        }
        self.numbers.next(block);
        let start = shape.xml("") + &self.anchor(block);
        Ok(Some(format!("<w:p>{start}{}</w:p>", self.pieces(body)?)))
    }

    /// Only join a picture paragraph when every member still stands beside the others.
    /// In a tracked copy a deletion between two members also breaks the group.
    fn group<'a>(
        &mut self,
        first: &Block,
        mut following: impl Iterator<Item = &'a Block>,
    ) -> Result<Option<(String, usize)>, Error> {
        let Some(kept) = self.kept.clone() else {
            return Ok(None);
        };
        let Some(group) = kept.groups.get(&first.id) else {
            return Ok(None);
        };
        if group.blocks.iter().any(|b| {
            following.next() != Some(b)
                || kept.refused.contains(&b.id)
                || self.edges.contains_key(&b.id)
                || self.revisions.contains_key(&b.id)
        }) {
            return Ok(None);
        }
        let mut start = group.shape.xml("");
        for b in &group.blocks {
            if !matches!(b.style, Style::Image(_) | Style::Object(_)) {
                self.numbers.next(b);
                start += &self.anchor(b);
            }
        }
        kept.grouped(group);
        let body = self.pieces(&group.body)?;
        Ok(Some((
            format!("<w:p>{start}{body}</w:p>"),
            group.blocks.len(),
        )))
    }

    /// Give what comes from the original the numbers of this copy.
    fn pieces(&mut self, pieces: &[reuse::Piece]) -> Result<String, Error> {
        let mut xml = String::new();
        for piece in pieces {
            match piece {
                reuse::Piece::Xml(own) => xml += own,
                reuse::Piece::Shape(layout) => xml += &self.shape_xml(layout),
                reuse::Piece::Drawing(layout, picture) => {
                    let id = self.register(picture)?;
                    xml += &layout.replace('\x01', &id.to_string());
                }
                reuse::Piece::Link(to) => {
                    let id = self.links.len();
                    self.links += &format!(
                        r#"<Relationship Id="link{id}" Type="{R}/hyperlink" Target="{to}" TargetMode="External"/>"#
                    );
                    xml += &format!(r#"<w:hyperlink r:id="link{id}">"#);
                }
                reuse::Piece::Note(body) => {
                    self.count += 1;
                    let id = self.count;
                    self.notes += &format!(r#"<w:footnote w:id="{id}">{body}</w:footnote>"#);
                    xml += &format!(r#"<w:footnoteReference w:id="{id}"/>"#);
                }
                reuse::Piece::Cell(_, _, cell) => xml += &self.pieces(&cell.inner)?,
                reuse::Piece::Live(live) => xml += &live.waiting(),
            }
            if xml.len() + self.links.len() + self.notes.len() > docx::LIMIT {
                return Err(Error::TooLarge);
            }
        }
        Ok(xml)
    }

    /// A table of the original with other words in some cells. The others keep their XML.
    fn edited(&mut self, old: &Block, new: &Block) -> Result<Option<String>, Error> {
        let Some(kept) = self.kept.clone() else {
            return Ok(None);
        };
        let names = |b: &Block| -> Vec<Vec<String>> {
            let row = |row: &Vec<Block>| row.iter().map(|c| c.id.clone()).collect();
            b.rows.iter().map(row).collect()
        };
        let Some((first, body)) = kept.table(new).filter(|_| names(old) == names(new)) else {
            return Ok(None);
        };
        let mut xml = String::new();
        for piece in body {
            let reuse::Piece::Cell(row, column, own) = piece else {
                xml += &self.pieces(std::slice::from_ref(piece))?;
                continue;
            };
            let get = |b: &'_ Block| b.rows.get(*row).and_then(|r| r.get(*column)).cloned();
            let (Some(first), Some(old), Some(new)) = (get(first), get(old), get(new)) else {
                return Ok(None);
            };
            let one = std::slice::from_ref::<Block>;
            let named = [
                &self.edges.contains_key(&new.id),
                &self.revisions.contains_key(&new.id),
            ]
            .iter()
            .any(|b| **b);
            if !named && same(one(&first), one(&new)) && same(one(&old), one(&new)) {
                xml += &self.pieces(&own.inner)?;
                continue;
            }
            xml += &self.pictured(&new, Kind::Same)?;
            let pieces = both(&old, &new, &mut self.revisions);
            // Paragraph by paragraph, as long as they are the same ones.
            let kinds = |b: &Block| -> Vec<_> {
                b.paragraphs().iter().map(|p| (p.item, p.align)).collect()
            };
            if own.shapes.len() == kinds(&first).len()
                && kinds(&first) == kinds(&new)
                && kinds(&old) == kinds(&new)
            {
                self.shapes = own.shapes.iter().rev().cloned().collect();
            }
            xml += &self.written(&new, pieces, Kind::Same)?;
            self.shapes.clear();
        }
        Ok(Some(xml))
    }

    /// The element that says who added or removed something, still open.
    fn change(&mut self, kind: Kind) -> String {
        self.attributed(kind, None)
    }
    fn attributed(&mut self, kind: Kind, author: Option<&Stamp>) -> String {
        let (name, Some(stamp)) = (
            if kind == Kind::Ins { "ins" } else { "del" },
            author.or(self.stamp.as_ref()),
        ) else {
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

    /// Where the comments go. One that is about several paragraphs spans them.
    pub(super) fn remark(&mut self, blocks: &[Block], remarks: &[Remark]) {
        let ids: Vec<_> = leaves(blocks).map(|b| &b.id).collect();
        for remark in remarks {
            // An answer stands where its question does.
            let places = match remark.parent {
                Some(parent) => &remarks[parent].places,
                None => &remark.places,
            };
            let (Some(first), Some(last)) = (places.first(), places.last()) else {
                continue;
            };
            let number = self.remarks.len();
            let alone = places.len() == 1 && first.from == first.to;
            // At one place, what ends there comes before what starts.
            for (spot, at, rank) in [
                (first, first.from, 1),
                (last, last.to, if alone { 2 } else { 0 }),
            ] {
                let edges = self.edges.entry(ids[spot.line].clone()).or_default();
                edges.push((at, rank, number));
            }
            self.remarks.push(remark.clone());
        }
        self.edges.values_mut().for_each(|edges| edges.sort());
    }

    /// The edges of the comments of a block up to this character, in its order.
    fn edge(edges: &mut Peekable<vec::IntoIter<Edge>>, at: usize) -> String {
        let mut xml = String::new();
        while let Some((_, rank, id)) = edges.next_if(|edge| edge.0 <= at) {
            xml += &match rank {
                1 => format!(r#"<w:commentRangeStart w:id="{id}"/>"#),
                _ => format!(
                    r#"<w:commentRangeEnd w:id="{id}"/><w:r><w:commentReference w:id="{id}"/></w:r>"#
                ),
            };
        }
        xml
    }
    fn edges(&self, block: &Block) -> Peekable<vec::IntoIter<Edge>> {
        let edges = self.edges.get(&block.id).cloned().unwrap_or_default();
        edges.into_iter().peekable()
    }

    /// Read the headings when a table of contents needs them.
    pub(super) fn index(&mut self, blocks: &[Block], page: &Page) {
        if blocks.iter().any(|b| b.style == Style::Contents) {
            let doc = Document::draft(blocks.to_vec(), page.clone());
            let outline = pages::layout(&doc).outline.into_iter();
            self.headings = outline
                .map(|e| (e.id, e.level, e.text, e.page + 1))
                .collect();
        }
    }

    /// The table of contents as Word makes it, so that Word can bring it up to date.
    fn contents(&mut self, page: &Page, turn: bool, kind: Kind) -> String {
        let field = |kind: &str| format!(r#"<w:r><w:fldChar w:fldCharType="{kind}"/></w:r>"#);
        let start = field("begin")
            + r#"<w:r><w:instrText xml:space="preserve"> TOC \o "1-3" \h </w:instrText></w:r>"#
            + &field("separate");
        let [_, right, _, left] = page.margins;
        let width = page.size().0 - left - right;
        let mut out = String::new();
        let headings = std::mem::take(&mut self.headings);
        let count = headings.len().max(1);
        for i in 0..count {
            let entry = headings.get(i);
            let level = entry.map_or(1, |e| e.1);
            let style = self.style(&format!("TOC{level}"));
            out += &format!(r#"<w:p><w:pPr><w:pStyle w:val="{style}"/>"#);
            if turn && i == 0 {
                out += "<w:pageBreakBefore/>";
            }
            out += &format!(
                r#"<w:tabs><w:tab w:val="right" w:leader="dot" w:pos="{width}"/></w:tabs>"#
            );
            if kind != Kind::Same {
                out += &format!("<w:rPr>{}/></w:rPr>", self.change(kind));
            }
            out += "</w:pPr>";
            if i == 0 {
                out += &start;
            }
            if let Some((_, _, text, page)) = entry {
                out += &format!(
                    r#"<w:hyperlink w:anchor="_Toc{i}"><w:r><w:t xml:space="preserve">{}</w:t></w:r><w:r><w:tab/></w:r><w:r><w:t>{page}</w:t></w:r></w:hyperlink>"#,
                    escape(text)
                );
            }
            if i + 1 == count {
                out += &field("end");
            }
            out += "</w:p>";
        }
        self.headings = headings;
        out
    }

    fn register(&mut self, picture: &Picture) -> Result<usize, Error> {
        let file = picture.bytes.0.clone().ok_or(Error::Unreadable)?;
        self.pictures.insert(picture.asset.clone(), file);
        self.drawings += 1;
        Ok(self.drawings)
    }

    /// A picture among the words of a paragraph.
    fn drawing(&mut self, picture: &Picture) -> Result<String, Error> {
        let id = self.register(picture)?;
        let (name, alt) = (&picture.asset[..40], escape(&picture.alt));
        let (w, h) = (
            u32::from(picture.width) * 635,
            u32::from(picture.height) * 635,
        );
        Ok(format!(
            r#"<w:r><w:drawing><wp:inline distT="0" distB="0" distL="0" distR="0"><wp:extent cx="{w}" cy="{h}"/><wp:docPr id="{id}" name="Picture {id}" descr="{alt}"/><a:graphic><a:graphicData uri="{PICTURE}"><pic:pic><pic:nvPicPr><pic:cNvPr id="{id}" name="Picture {id}"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="p{name}"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{w}" cy="{h}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>"#
        ))
    }

    /// The pictures of a cell, each in a paragraph above the words.
    fn pictured(&mut self, cell: &Block, kind: Kind) -> Result<String, Error> {
        let mut xml = String::new();
        for picture in cell.style.pictures() {
            let mut alone = Block::new(String::new(), Style::Image(picture.clone()), "");
            alone.layout.align = cell.layout.align;
            xml += &self.picture(&alone, picture, kind)?;
        }
        Ok(xml)
    }

    /// A picture, alone in its paragraph.
    fn picture(&mut self, block: &Block, picture: &Picture, kind: Kind) -> Result<String, Error> {
        let drawing = self.drawing(picture)?;
        self.atomic(block, &drawing, kind)
    }

    fn shape_xml(&mut self, xml: &str) -> String {
        self.drawings += 1;
        xml.replacen(
            r#"<wp:docPr id="1""#,
            &format!(r#"<wp:docPr id="{}""#, self.drawings),
            1,
        )
    }

    fn object(&mut self, block: &Block, kind: Kind) -> Result<String, Error> {
        let Style::Object(o) = &block.style else {
            return Err(Error::Unreadable);
        };
        let bytes = o.bytes.0.as_ref().ok_or(Error::Unreadable)?;
        let xml = super::objects::checked(bytes, o.kind, &block.text).ok_or(Error::Unreadable)?;
        let body = if o.kind == "equation" {
            xml
        } else {
            format!("<w:r>{}</w:r>", self.shape_xml(&xml))
        };
        self.atomic(block, &body, kind)
    }

    fn atomic(&mut self, block: &Block, drawing: &str, kind: Kind) -> Result<String, Error> {
        let mut xml = String::from("<w:p><w:pPr>");
        if block.layout.page {
            xml += "<w:pageBreakBefore/>";
        }
        xml += match block.layout.align {
            Align::Center => r#"<w:jc w:val="center"/>"#,
            Align::End => r#"<w:jc w:val="right"/>"#,
            Align::Justify => r#"<w:jc w:val="both"/>"#,
            Align::Start => "",
        };
        let mut edges = self.edges(block);
        let mut around = [String::new(), String::new()];
        if kind != Kind::Same {
            xml += &format!("<w:rPr>{}/></w:rPr>", self.change(kind));
            let name = if kind == Kind::Ins { "ins" } else { "del" };
            around = [self.change(kind) + ">", format!("</w:{name}>")];
        }
        let [mut open, mut close] = around;
        if edges.peek().is_some_and(|e| e.1 == 1) {
            let marks = Self::edge(&mut edges, 0);
            let (before, after) =
                marks.split_at(marks.find("<w:commentRangeEnd").unwrap_or(marks.len()));
            open = before.to_owned() + &open;
            close += after;
        }
        Ok(xml + &format!("</w:pPr>{open}{drawing}{close}</w:p>"))
    }

    /// The list and the level in it that give a block its number.
    pub(super) fn place(&mut self, number: &Number, level: u64) -> (usize, usize) {
        let legal = number.form.is_none().then_some(number.article);
        let at = match legal {
            Some(_) => number.parts.len() - 1,
            None => level as usize - 1,
        };
        let same = |list: &Counter| list.legal.is_some() == legal.is_some();
        let last = self.lists.iter().rposition(same);
        if let Some(last) = last
            && self.lists[last].legal == legal
            && self.lists[last].reach(number, at)
        {
            return (last + 2, at);
        }
        let mut list = Counter {
            legal,
            starts: [1; 9],
            ..Counter::default()
        };
        match legal {
            Some(_) => list.starts[..=at].copy_from_slice(&number.parts),
            None => list.starts[at] = number.parts[0],
        }
        list.reach(number, at);
        self.lists.push(list);
        (self.lists.len() + 1, at)
    }

    fn paragraph(&mut self, block: &Block) -> Result<String, Error> {
        self.written(block, whole(block, Kind::Same), Kind::Same)
    }

    /// The start of a paragraph in a cell.
    fn part(&mut self, part: Part, numbers: &mut Numbers) -> String {
        let mut xml = String::from("<w:p><w:pPr>");
        let number = numbers.next(&part.paragraph.block());
        if let Some(shape) = self.shapes.pop() {
            let change = match part.end {
                Kind::Same => String::new(),
                end => self.attributed(end, part.author.as_deref()) + "/>",
            };
            return format!("<w:p>{}", shape.xml(&change));
        }
        if let Some(item) = part.paragraph.item {
            let level = item.level.into();
            let (id, at) = match number {
                Some(number) => self.place(&number, level),
                None => (1, level as usize - 1),
            };
            xml += &format!(
                r#"<w:pStyle w:val="{}"/><w:numPr><w:ilvl w:val="{at}"/><w:numId w:val="{}"/></w:numPr>"#,
                self.style("Item"),
                self.base() + id
            );
        }
        xml += aligned(part.paragraph.align);
        if part.end != Kind::Same {
            let change = self.attributed(part.end, part.author.as_deref());
            xml += &format!("<w:rPr>{change}/></w:rPr>");
        }
        xml + "</w:pPr>"
    }

    /// `end` says whether the end of the paragraph itself was added or removed.
    fn written(
        &mut self,
        block: &Block,
        mut pieces: Vec<Piece>,
        end: Kind,
    ) -> Result<String, Error> {
        let cell = matches!(block.style, Style::Cell { .. });
        let kept = self.kept.clone();
        let refused = (kept.as_ref()).is_some_and(|kept| kept.refused.contains(&block.id));
        let shape = (kept.as_ref()).and_then(|kept| kept.shape(block).cloned());
        if let Some(kept) = &kept
            && !matches!(block.style, Style::Heading { .. } | Style::Note)
        {
            // The file has another usual size or font than most of its words.
            for piece in pieces.iter_mut().filter(|p| p.char != NOTE) {
                let has = |kind: fn(&Mark) -> bool| piece.marks.iter().any(kind);
                let (sized, faced) = (
                    has(|m| matches!(m, Mark::Size(_))),
                    has(|m| matches!(m, Mark::Font(_) | Mark::Code)),
                );
                piece
                    .marks
                    .extend(kept.size.filter(|_| !sized).map(Mark::Size));
                let font = kept.font.clone().filter(|_| !faced);
                piece.marks.extend(font.map(Mark::Font));
            }
        }
        let mut inner = match cell {
            true => parts(block, &pieces).into_iter(),
            false => Vec::new().into_iter(),
        };
        let mut counts = Numbers::default();
        let mut xml = String::from("<w:p><w:pPr>");
        let page = if block.layout.page {
            "<w:pageBreakBefore/>"
        } else {
            ""
        };
        let layout = block.layout;
        let mut space = String::new();
        for (key, value) in [
            ("before", layout.before),
            ("after", layout.after),
            ("line", layout.line),
        ] {
            space += &value.map_or(String::new(), |n| format!(r#" w:{key}="{n}""#));
        }
        if !space.is_empty() {
            space = format!("<w:spacing{space}/>");
        }
        let mut tail = space.clone();
        if layout.indent > 0 || layout.first != 0 {
            let first = match layout.first {
                n if n < 0 => format!(r#" w:hanging="{}""#, -n),
                n => format!(r#" w:firstLine="{n}""#),
            };
            tail += &format!(r#"<w:ind w:left="{}"{first}/>"#, layout.indent);
        }
        let number = self.numbers.next(block);
        let base = self.base();
        let list = |id: usize, level: usize| {
            let id = base + id;
            format!(r#"<w:numPr><w:ilvl w:val="{level}"/><w:numId w:val="{id}"/></w:numPr>"#)
        };
        match block.style {
            _ if shape.is_some() => {}
            Style::Heading { level, numbered } => {
                let style = self.style(&format!("Heading{level}"));
                xml += &format!(r#"<w:pStyle w:val="{style}"/>{page}"#);
                let lends = kept.as_ref().and_then(|kept| kept.lends);
                let theirs = lends == Some(reuse::Numbering::Theirs)
                    && (kept.as_ref()).is_some_and(|kept| kept.numbers(&format!("Heading{level}")));
                match number.filter(|_| numbered) {
                    Some(_) if theirs => {}
                    Some(number) => {
                        let (id, at) = self.place(&number, level);
                        xml += &list(id, at);
                    }
                    // The words may have a number already.
                    None if theirs => xml += r#"<w:numPr><w:numId w:val="0"/></w:numPr>"#,
                    None => {}
                }
            }
            Style::Item { level, .. } => {
                let style = self.style("Item");
                xml += &format!(r#"<w:pStyle w:val="{style}"/>{page}"#);
                let clause = number.as_ref().is_some_and(|n| n.form.is_none());
                let (id, at) = match number {
                    Some(number) => self.place(&number, level),
                    None => (1, level as usize - 1),
                };
                xml += &list(id, at);
                if clause {
                    let left = 720 * level;
                    tail = format!(
                        r#"<w:tabs><w:tab w:val="left" w:pos="{left}"/></w:tabs>{space}<w:ind w:left="{left}" w:hanging="720"/>"#
                    );
                }
            }
            Style::Quote => {
                let style = self.style("Quote");
                xml += &format!(r#"<w:pStyle w:val="{style}"/>{page}"#);
            }
            Style::Note if kept.as_ref().is_some_and(|kept| kept.has("Note")) => {
                xml += &format!(r#"<w:pStyle w:val="{}"/>"#, self.style("Note"));
            }
            _ => xml += page,
        }
        let change = match end {
            Kind::Same => String::new(),
            _ => self.change(end) + "/>",
        };
        if let Some(shape) = shape {
            xml = format!("<w:p>{}", shape.xml(&change));
        } else {
            if refused && layout.indent == 0 && layout.first == 0 && !tail.contains("<w:ind") {
                tail += r#"<w:ind w:left="0" w:firstLine="0"/>"#;
            }
            xml += &tail;
            xml += match layout.align {
                Align::Start if refused => r#"<w:jc w:val="left"/>"#,
                align => aligned(align),
            };
            if !change.is_empty() {
                xml += &format!("<w:rPr>{change}</w:rPr>");
            }
            xml += "</w:pPr>";
        }
        if let Some(first) = inner.next() {
            xml = self.part(first, &mut counts);
        }
        xml += &self.anchor(block);
        // What refers to these words goes on leading here.
        let [open, close] = kept
            .as_ref()
            .map(|kept| kept.edges(block))
            .unwrap_or_default();
        xml += &open;
        // Word itself never raises the number of a note.
        let raised = match kept.as_ref().is_some_and(|kept| kept.has("NoteNumber")) {
            true => format!(r#"<w:rStyle w:val="{}"/>"#, self.style("NoteNumber")),
            false => r#"<w:vertAlign w:val="superscript"/>"#.to_owned(),
        };
        if block.style == Style::Note {
            xml +=
                &format!("<w:r><w:rPr>{raised}</w:rPr><w:footnoteRef/></w:r><w:r><w:tab/></w:r>");
        }
        let mut edges = self.edges(block);
        let mut at = 0;
        let mut pieces = pieces.into_iter().peekable();
        while let Some(piece) = pieces.next() {
            // Deleted words have no place in the new text.
            let step = usize::from(piece.kind != Kind::Del);
            if step == 1 {
                xml += &Self::edge(&mut edges, at);
            }
            at += step;
            if xml.len() + self.links.len() + self.note_links.len() + self.notes.len() > docx::LIMIT
            {
                return Err(Error::TooLarge);
            }
            if piece.para().is_some()
                && let Some(next) = inner.next()
            {
                xml += "</w:p>";
                xml += &self.part(next, &mut counts);
                continue;
            }
            let (open, close) = match piece.kind {
                Kind::Same => (String::new(), ""),
                Kind::Ins => (
                    self.attributed(Kind::Ins, piece.author.as_deref()) + ">",
                    "</w:ins>",
                ),
                Kind::Del => (
                    self.attributed(Kind::Del, piece.author.as_deref()) + ">",
                    "</w:del>",
                ),
            };
            if piece.char == NOTE {
                let (note, before) = piece.note.ok_or(Error::Unreadable)?;
                self.count += 1;
                let id = self.count;
                let body = match before {
                    Some(before) => {
                        let pieces = both(before, note, &mut self.revisions);
                        self.written(note, pieces, Kind::Same)?
                    }
                    None => self.paragraph(note)?,
                };
                self.notes += &format!(r#"<w:footnote w:id="{id}">{body}</w:footnote>"#);
                xml += &format!(
                    r#"{open}<w:r><w:rPr>{raised}</w:rPr><w:footnoteReference w:id="{id}"/></w:r>{close}"#
                );
                continue;
            }
            // Word wants them in this order.
            let mut props: Vec<(u8, String)> = Vec::new();
            let mut link = false;
            if refused {
                // Whatever the style of the file says of the look, these words do not have it.
                let caps = [Mark::Caps, Mark::SmallCaps];
                for (rank, mark, off) in [
                    (2, Mark::Strong, r#"<w:b w:val="0"/>"#),
                    (3, Mark::Em, r#"<w:i w:val="0"/>"#),
                    (4, Mark::Caps, r#"<w:caps w:val="0"/>"#),
                    (4, Mark::SmallCaps, r#"<w:smallCaps w:val="0"/>"#),
                    (4, Mark::Strike, r#"<w:strike w:val="0"/>"#),
                    (8, Mark::Underline, r#"<w:u w:val="none"/>"#),
                ] {
                    let own = matches!(mark, Mark::Strong)
                        && matches!(block.style, Style::Heading { .. });
                    let other =
                        caps.contains(&mark) && caps.iter().any(|m| piece.marks.contains(m));
                    let linked = matches!(mark, Mark::Underline)
                        && piece.marks.iter().any(|m| matches!(m, Mark::Link(_)));
                    if !own && !other && !linked && !piece.marks.contains(&mark) {
                        props.push((rank, off.into()));
                    }
                }
            }
            let colored = piece.marks.iter().any(|m| matches!(m, Mark::Color(_)));
            for mark in &piece.marks {
                let prop = match mark {
                    Mark::Code => (0, format!(r#"<w:rStyle w:val="{}"/>"#, self.style("Code"))),
                    Mark::Font(name) => (
                        1,
                        format!(
                            r#"<w:rFonts w:ascii="{0}" w:hAnsi="{0}" w:cs="{0}"/>"#,
                            escape(name)
                        ),
                    ),
                    Mark::Strong => (2, "<w:b/>".into()),
                    Mark::Em => (3, "<w:i/>".into()),
                    Mark::Caps => (4, "<w:caps/>".into()),
                    Mark::SmallCaps => (4, "<w:smallCaps/>".into()),
                    Mark::Strike => (4, "<w:strike/>".into()),
                    Mark::Color(color) => (5, format!(r#"<w:color w:val="{}"/>"#, &color[1..])),
                    Mark::Size(size) => (
                        6,
                        format!(r#"<w:sz w:val="{size}"/><w:szCs w:val="{size}"/>"#),
                    ),
                    Mark::Highlight(name) => (7, format!(r#"<w:highlight w:val="{name}"/>"#)),
                    Mark::Underline => (8, r#"<w:u w:val="single"/>"#.into()),
                    Mark::Super => (9, r#"<w:vertAlign w:val="superscript"/>"#.into()),
                    Mark::Sub => (9, r#"<w:vertAlign w:val="subscript"/>"#.into()),
                    // Only while a file is read.
                    Mark::Remark(_) | Mark::Para(_) => continue,
                    Mark::Link(url) => {
                        if Mark::parse(&mark.name()).is_none() {
                            return Err(Error::Unreadable);
                        }
                        let links = if block.style == Style::Note {
                            &mut self.note_links
                        } else {
                            &mut self.links
                        };
                        let id = links.len();
                        *links += &format!(
                            r#"<Relationship Id="link{id}" Type="{R}/hyperlink" Target="{}" TargetMode="External"/>"#,
                            escape(url)
                        );
                        xml += &format!(r#"<w:hyperlink r:id="link{id}">"#);
                        link = true;
                        if !colored {
                            props.push((5, r#"<w:color w:val="255DA0"/>"#.into()));
                        }
                        // Underlined words need no second line.
                        match piece.marks.contains(&Mark::Underline) {
                            true => continue,
                            false => (8, r#"<w:u w:val="single"/>"#.into()),
                        }
                    }
                };
                props.push(prop);
            }
            props.sort();
            let props: String = props.into_iter().map(|p| p.1).collect();
            let mut run = piece.char.to_string();
            while let Some(next) = pieces.next_if(|next| {
                next.char != NOTE
                    && next.marks == piece.marks
                    && next.kind == piece.kind
                    && next.author == piece.author
                    && (step == 0 || edges.peek().is_none_or(|e| e.0 > at))
            }) {
                run.push(next.char);
                at += step;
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
        xml += &Self::edge(&mut edges, usize::MAX);
        Ok(xml + &close + "</w:p>")
    }

    /// `places` says which cells of the row are there, and `ups` which ones go on from above.
    fn row(
        &mut self,
        old: Option<&[Block]>,
        new: &[Block],
        kind: Kind,
        places: &[Option<(usize, usize)>],
        position_row: Option<usize>,
    ) -> Result<String, Error> {
        let mut xml = String::from("<w:tr>");
        let header = (new.iter()).all(|cell| cell.style.titled());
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
            if cell.layout.join == Join::Left {
                continue;
            }
            let left = |c: &&Block| c.layout.join == Join::Left;
            let wide = 1 + new[i + 1..].iter().take_while(left).count();
            let high = places[i].map_or(1, |(_, h)| h);
            let mut pieces = match old.and_then(|row| row.get(i)) {
                Some(before) => both(before, cell, &mut self.revisions),
                None => whole(cell, kind),
            };
            xml += "<w:tc><w:tcPr>";
            // Only the exported negotiation table gets this treatment. Keep every
            // identifier and word editable so a returned copy can still be matched.
            if let Some(row) = position_row {
                let last = i + 1 == new.len();
                let (fill, ink) = match (header, last, i) {
                    (true, true, _) => ("145D55", "#FFFFFF"),
                    (true, _, _) => ("223D60", "#FFFFFF"),
                    (_, true, _) => ("E9F5F1", "#164F49"),
                    (_, _, 0) => ("EAF0F7", "#365579"),
                    _ if row.is_multiple_of(2) => ("F4F7FB", "#20334C"),
                    _ => ("FFFFFF", "#20334C"),
                };
                if let Some(width) = cell.layout.column {
                    xml += &format!(r#"<w:tcW w:w="{width}" w:type="dxa"/>"#);
                }
                xml += &format!(r#"<w:shd w:val="clear" w:fill="{fill}"/>"#);
                for piece in &mut pieces {
                    piece.marks.insert(Mark::Color(ink.into()));
                    if header {
                        piece.marks.insert(Mark::Strong);
                    }
                    if !header && i == 0 {
                        piece.marks.insert(Mark::Size(16));
                    }
                }
            }
            if wide > 1 {
                xml += &format!(r#"<w:gridSpan w:val="{wide}"/>"#);
            }
            xml += match (cell.layout.join, high) {
                (Join::Up, _) => "<w:vMerge/>",
                (_, 2..) => r#"<w:vMerge w:val="restart"/>"#,
                _ => "",
            };
            let look = cell.layout;
            if let Some(edges) = look.edges.filter(|_| position_row.is_none()) {
                let side = |bit, name| match edges & bit {
                    0 => format!(r#"<w:{name} w:val="nil"/>"#),
                    _ => format!(r#"<w:{name} w:val="single" w:sz="4" w:color="9A9A9F"/>"#),
                };
                // Word wants them in this order.
                let [top, right, bottom, left] = SIDES.map(|side| side.0);
                xml += "<w:tcBorders>";
                for (bit, name) in [
                    (top, "top"),
                    (left, "left"),
                    (bottom, "bottom"),
                    (right, "right"),
                ] {
                    xml += &side(bit, name);
                }
                xml += "</w:tcBorders>";
            }
            if let Some(fill) = look.fill.filter(|_| position_row.is_none()) {
                xml += &format!(r#"<w:shd w:val="clear" w:color="auto" w:fill="{fill:06X}"/>"#);
            }
            xml += match look.stand {
                Stand::Top => "",
                Stand::Middle => r#"<w:vAlign w:val="center"/>"#,
                Stand::Bottom => r#"<w:vAlign w:val="bottom"/>"#,
            };
            xml += "</w:tcPr>";
            xml += &self.pictured(cell, kind)?;
            // Without words, the last paragraph is that of the picture.
            let list = look.item.is_some();
            if list || cell.vacant() || !pieces.is_empty() || self.edges.contains_key(&cell.id) {
                xml += &self.written(cell, pieces, Kind::Same)?;
            }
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
            r#"<w:tbl><w:tblPr><w:tblW w:w="5000" w:type="pct"/><w:tblBorders><w:bottom w:val="single" w:sz="8" w:color="91A8BD"/><w:insideH w:val="single" w:sz="4" w:color="CFDAE6"/><w:insideV w:val="single" w:sz="4" w:color="DCE5ED"/></w:tblBorders><w:tblLayout w:type="fixed"/><w:tblCellMar><w:top w:w="80" w:type="dxa"/><w:left w:w="130" w:type="dxa"/><w:bottom w:w="160" w:type="dxa"/><w:right w:w="130" w:type="dxa"/></w:tblCellMar></w:tblPr><w:tblGrid>"#
        } else if new.layout.bare {
            r#"<w:tbl><w:tblPr><w:tblStyle w:val="Plain"/><w:tblW w:w="5000" w:type="pct"/><w:tblLook w:val="0000" w:firstRow="0"/></w:tblPr><w:tblGrid>"#
        } else {
            r#"<w:tbl><w:tblPr><w:tblStyle w:val="Grid"/><w:tblW w:w="5000" w:type="pct"/><w:tblLook w:val="0000" w:firstRow="0"/></w:tblPr><w:tblGrid>"#
        });
        if self.kept.is_some() {
            for ours in ["Plain", "Grid"] {
                let name = |id: &str| format!(r#"<w:tblStyle w:val="{id}"/>"#);
                xml = xml.replace(&name(ours), &name(&self.style(ours)));
            }
        }
        // The first row stands out only when it holds titles.
        let titles = (new.rows.first()).is_some_and(|row| row.iter().all(|c| c.style.titled()));
        if titles {
            xml = xml.replace(r#""0000" w:firstRow="0""#, r#""0020" w:firstRow="1""#);
        }
        let wide = |b: &Block| b.rows.first().map(Vec::len).ok_or(Error::Unreadable);
        for i in 0..wide(new)?.max(old.map_or(Ok(0), wide)?) {
            if let Some(width) = new.rows[0].get(i).and_then(|c| c.layout.column) {
                xml += &format!(r#"<w:gridCol w:w="{width}"/>"#);
            } else {
                xml += "<w:gridCol/>";
            }
        }
        xml += "</w:tblGrid>";
        let none = Vec::new();
        let was = old.map_or(&none, |b| &b.rows);
        // A row stays when it has the same cells. A column that comes or goes replaces every row.
        let names = |row: &Vec<Block>| row.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
        let (gone, here) = (old.map_or_else(Vec::new, Block::grid), new.grid());
        let (mut i, mut j) = (0, 0);
        for step in steps(was, &new.rows, names, |_, _| true) {
            xml += &match step {
                Step::Keep(old, new) => {
                    (i, j) = (i + 1, j + 1);
                    self.row(Some(old), new, Kind::Same, &here[j - 1], None)?
                }
                Step::Del(old) => {
                    i += 1;
                    self.row(None, old, Kind::Del, &gone[i - 1], None)?
                }
                Step::Ins(new) => {
                    j += 1;
                    let kind = if old.is_some() { Kind::Ins } else { kind };
                    self.row(None, new, kind, &here[j - 1], landscape.then_some(j - 1))?
                }
            };
            if xml.len() > docx::LIMIT {
                return Err(Error::TooLarge);
            }
        }
        Ok(xml + "</w:tbl>")
    }
}

pub(super) enum Step<'a, T> {
    Keep(&'a T, &'a T),
    Del(&'a T),
    Ins(&'a T),
}

/// Both orders in one: without what came it is the old one, without what went it is the new one.
/// Something that moved goes in one place and comes in another.
pub(super) fn steps<'a, T, K: Ord>(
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

/// A block as the pages show it: joined cells fit together, and a picture fits the page.
pub(super) fn ready(block: &Block, page: &Page) -> Block {
    let mut block = block.tidy();
    if matches!(&block.style,Style::Object(o) if o.xml.is_none()) {
        block.style = Style::Paragraph;
    }
    if block.style == Style::Table {
        block.trim();
    }
    let (w, h) = page.size();
    let [top, right, bottom, left] = page.margins;
    block.fit(w - left - right, h - top - bottom);
    block
}

/// A copy that shows what turns `old` into `new` as tracked changes. `None` when nothing does.
/// Refusing them all gives the old text back, and accepting them gives the new one.
pub fn tracked(
    old: &[Block],
    new: &[Block],
    page: &Page,
    stamp: Stamp,
    remarks: &[Remark],
) -> Result<Option<Vec<u8>>, Error> {
    tracked_with(old, new, page, Some(stamp), remarks, Revisions::new())
}

pub(crate) fn tracked_with(
    old: &[Block],
    new: &[Block],
    page: &Page,
    stamp: Option<Stamp>,
    remarks: &[Remark],
    revisions: Revisions,
) -> Result<Option<Vec<u8>>, Error> {
    let mut misses = BTreeSet::new();
    track(old, new, page, stamp, remarks, revisions, None, &mut misses)
}

#[allow(clippy::too_many_arguments)]
fn track(
    old: &[Block],
    new: &[Block],
    page: &Page,
    stamp: Option<Stamp>,
    remarks: &[Remark],
    revisions: Revisions,
    kept: Option<Rc<Kept>>,
    misses: &mut BTreeSet<String>,
) -> Result<Option<Vec<u8>>, Error> {
    let page = &page.fitted();
    let mut parts = Parts {
        stamp,
        revisions,
        kept: kept.clone(),
        ..Parts::default()
    };
    let (old, new): (&Vec<_>, &Vec<_>) = (
        &old.iter().map(|b| ready(b, page)).collect(),
        &new.iter().map(|b| ready(b, page)).collect(),
    );
    parts.index(new, page);
    parts.remark(new, remarks);
    // Neither has a paragraph of its own to change.
    let is_table = |b: &Block| {
        matches!(
            b.style,
            Style::Table | Style::Contents | Style::Image(_) | Style::Object(_)
        )
    };
    // Cells that are joined another way cannot be shown as a change of their text.
    let joins = |b: &Block| -> Vec<Vec<Join>> {
        let row = |row: &Vec<Block>| row.iter().map(|c| c.layout.join).collect();
        b.rows.iter().map(row).collect()
    };
    let merged = |b: &Block| joins(b).iter().flatten().any(|j| *j != Join::Alone);
    let alike = |a: &Block, b: &Block| a.style == b.style || (!is_table(a) && !is_table(b));
    let mut steps = steps(
        old,
        new,
        |b| b.id.clone(),
        |a, b| alike(a, b) && (!(merged(a) || merged(b)) || joins(a) == joins(b)),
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
    let mut resume = 0;
    for (i, (step, end)) in steps.iter().zip(ends.iter().copied()).enumerate() {
        if i < resume {
            continue;
        }
        if let Step::Keep(_, first) = step {
            let following = steps[i..]
                .iter()
                .zip(&ends[i..])
                .map_while(|(step, end)| match step {
                    Step::Keep(a, b) if *end == Kind::Same && a == b => Some(*b),
                    _ => None,
                });
            if let Some((xml, len)) = parts.group(first, following)? {
                body += &xml;
                if body.len() > docx::LIMIT {
                    return Err(Error::TooLarge);
                }
                resume = i + len;
                continue;
            }
        }
        let (block, own) = match step {
            Step::Keep(_, b) => (b, Kind::Same),
            Step::Del(b) => (b, Kind::Del),
            Step::Ins(b) => (b, Kind::Ins),
        };
        if matches!(block.style, Style::Object(_)) {
            body += &parts.object(block, own)?;
            continue;
        }
        if let Style::Image(picture) = &block.style {
            body += &parts.picture(block, picture, own)?;
            continue;
        }
        if let Step::Keep(old, new) = step
            && end == Kind::Same
        {
            let one = std::slice::from_ref::<Block>;
            let mut known = None;
            if same(one(old), one(new)) {
                known = parts.untouched(new)?;
            }
            if known.is_none() && new.style == Style::Table {
                known = parts.edited(old, new)?;
            }
            if let Some(known) = known {
                body += &known;
                continue;
            }
        }
        body += &match step {
            Step::Keep(_, b) if b.style == Style::Contents => {
                parts.contents(page, b.layout.page, Kind::Same)
            }
            Step::Del(b) if b.style == Style::Contents => {
                parts.contents(page, b.layout.page, Kind::Del)
            }
            Step::Ins(b) if b.style == Style::Contents => {
                parts.contents(page, b.layout.page, Kind::Ins)
            }
            Step::Keep(old, new) if is_table(new) => {
                parts.table(Some(old), new, Kind::Same, false)?
            }
            Step::Keep(old, new) => {
                let pieces = both(old, new, &mut parts.revisions);
                parts.written(new, pieces, end)?
            }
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
    if !parts.revisions.is_empty() {
        return Err(Error::Unreadable);
    }
    if parts.changes == 0 {
        return Ok(None);
    }
    let file = package(&body, parts, page)?;
    let check = docx::read(&file)?;
    let (new, page) = &settled(new, page);
    let lines: Vec<_> = leaves(old).map(Block::bare).collect();
    differ(new, &check.blocks, misses);
    let heard = heard(remarks, &check.remarks) && counted(kept.as_deref(), &check.found);
    let returned = returned(kept.as_deref(), (new, page), (&check.blocks, &check.page));
    match returned && check.rejected == Some(lines) && heard {
        true => Ok(Some(file)),
        false => Err(Error::Unreadable),
    }
}

/// Which blocks did not come back as they were written.
fn differ(written: &[Block], read: &[Block], misses: &mut BTreeSet<String>) {
    if written.len() == read.len() {
        let pairs = written.chunks(1).zip(read.chunks(1));
        misses.extend(
            pairs
                .filter(|(a, b)| !same(a, b))
                .map(|(a, _)| a[0].id.clone()),
        );
    }
}

/// Whether the lists of a copy count as before.
fn counted(kept: Option<&Kept>, found: &docx::Found) -> bool {
    kept.is_none_or(|kept| {
        (kept.lends.is_none() && kept.found.contains("numbering")) || !found.contains("numbering")
    })
}

/// Whether a copy reads as it was written. One in the look of a template has the same words,
/// structure and emphasis, and may look otherwise.
fn returned(kept: Option<&Kept>, written: (&[Block], &Page), read: (&[Block], &Page)) -> bool {
    if kept.is_none_or(|kept| kept.lends.is_none()) {
        return same(written.0, read.0) && written.1 == read.1;
    }
    let paper = |page: &Page| Page {
        text: 0,
        font: String::new(),
        ..page.clone()
    };
    alike(written.0, read.0) && paper(written.1) == paper(read.1)
}

/// The same words, structure, links, notes and emphasis.
fn alike(written: &[Block], read: &[Block]) -> bool {
    // What a style adds is the look of the template. What the text says itself has to be there.
    let said = |b: &Block| -> Vec<BTreeSet<Mark>> {
        let says = |m: &Mark| {
            matches!(
                m,
                Mark::Strong
                    | Mark::Em
                    | Mark::Underline
                    | Mark::Strike
                    | Mark::Super
                    | Mark::Sub
                    | Mark::Highlight(_)
            )
        };
        let marks = b.marks().into_iter();
        marks
            .map(|m| m.into_iter().filter(says).collect())
            .collect()
    };
    let links = |b: &Block| -> Vec<Vec<Mark>> {
        let marks = b.marks().into_iter();
        marks
            .map(|m| {
                (m.into_iter())
                    .filter(|m| matches!(m, Mark::Link(_)))
                    .collect()
            })
            .collect()
    };
    let items = |b: &Block| -> Vec<_> { b.paragraphs().iter().map(|p| p.item).collect() };
    written.len() == read.len()
        && written.iter().zip(read).all(|(a, b)| {
            a.text == b.text
                && a.style == b.style
                && a.layout.form == b.layout.form
                && a.layout.join == b.layout.join
                && (!a.layout.page || b.layout.page)
                && items(a) == items(b)
                && links(a) == links(b)
                && said(a).iter().zip(&said(b)).all(|(a, b)| a.is_subset(b))
                && alike(&a.notes, &b.notes)
                && a.rows.len() == b.rows.len()
                && a.rows.iter().zip(&b.rows).all(|(l, r)| alike(l, r))
        })
}

/// A block without the look that a template decides: sizes, fonts and spaces, and in a heading
/// also colours and capitals.
fn undressed(block: &Block) -> Block {
    let mut block = block.clone();
    let heading = matches!(block.style, Style::Heading { .. });
    block.only(|m| match m {
        Mark::Size(_) | Mark::Font(_) => false,
        Mark::Color(_) | Mark::Caps | Mark::SmallCaps => !heading,
        _ => true,
    });
    let layout = &mut block.layout;
    (layout.indent, layout.first) = (0, 0);
    (layout.before, layout.after, layout.line) = (None, None, None);
    if layout.align == Align::Justify {
        layout.align = Align::Start;
    }
    block.notes = block.notes.iter().map(undressed).collect();
    for cell in block.rows.iter_mut().flatten() {
        *cell = undressed(cell);
    }
    block
}

/// Only the words and the structure, to compare a copy that has the look of a template.
pub(crate) fn plain(blocks: &[Block]) -> Vec<Block> {
    let plain = |block: &Block| {
        let mut block = block.clone();
        block.only(|m| matches!(m, Mark::Link(_) | Mark::Para(_)));
        block.layout = Layout {
            form: block.layout.form,
            join: block.layout.join,
            item: block.layout.item,
            ..Layout::default()
        };
        block.notes = plain(&block.notes);
        block.rows = block.rows.iter().map(|row| plain(row)).collect();
        block
    };
    blocks.iter().map(plain).collect()
}

/// A copy in the look of another file. Its styles, lists, headers, margins and settings are taken,
/// and none of its words. It is refused rather than written another way.
pub(crate) fn from_template(
    earlier: Earlier,
    blocks: &[Block],
    page: &Page,
    remarks: &[Remark],
    template: &[u8],
) -> Result<Option<Vec<u8>>, Error> {
    let word = docx::read(template)?;
    let mut kept = Kept::template(template, &word).ok_or(Error::Unreadable)?;
    let mut paper = word.page.clone();
    // Headers of the project stay when the template has none.
    let empty = |page: &Page| {
        [&page.header, &page.footer]
            .into_iter()
            .flatten()
            .all(String::is_empty)
            && ([&page.header_pictures, &page.footer_pictures].into_iter())
                .flatten()
                .all(Option::is_none)
    };
    if empty(&paper) && !empty(page) {
        paper.header.clone_from(&page.header);
        paper.footer.clone_from(&page.footer);
        paper.header_pictures.clone_from(&page.header_pictures);
        paper.footer_pictures.clone_from(&page.footer_pictures);
        paper.cover = page.cover;
    }
    if paper != word.page || paper != paper.fitted() {
        kept.repaginate();
    }
    let undress = |blocks: &[Block]| -> Vec<_> { blocks.iter().map(undressed).collect() };
    let blocks = undress(blocks);
    let earlier = earlier.map(|(old, stamp, edits)| (undress(old), stamp, edits));
    let mut kept = Rc::new(kept);
    for again in [true, false] {
        let own = Some(kept.clone());
        let mut misses = BTreeSet::new();
        let result = match &earlier {
            Some((old, stamp, edits)) => {
                let (stamp, edits) = (stamp.clone(), edits.clone());
                track(
                    old,
                    &blocks,
                    &paper,
                    stamp,
                    remarks,
                    edits,
                    own,
                    &mut misses,
                )
            }
            None => write_copy(&blocks, &paper, remarks, false, own, &mut misses).map(Some),
        };
        match result {
            Err(Error::Unreadable) if again => {}
            result => return result,
        }
        (Rc::get_mut(&mut kept).ok_or(Error::Unreadable)?).count_ourselves();
    }
    Err(Error::Unreadable)
}

pub fn clean(blocks: &[Block], page: &Page) -> Result<Vec<u8>, Error> {
    commented(blocks, page, &[])
}
/// The same with comments, which Word shows beside the text.
pub fn commented(blocks: &[Block], page: &Page, remarks: &[Remark]) -> Result<Vec<u8>, Error> {
    write_copy(blocks, page, remarks, false, None, &mut BTreeSet::new())
}
/// The table of positions. The names of its rows and columns stay in sight.
pub fn table(blocks: &[Block], page: &Page) -> Result<Vec<u8>, Error> {
    write_copy(blocks, page, &[], true, None, &mut BTreeSet::new())
}

/// The Word file that a project began with, and what the project read in it.
pub(crate) struct Source {
    pub(crate) file: Vec<u8>,
    pub(crate) blocks: Vec<Block>,
    pub(crate) page: Page,
}

/// An earlier text whose differences show as tracked changes, and who made them: one person, or
/// those that each change names.
pub(crate) type Earlier<'a> = Option<(&'a [Block], Option<Stamp>, Revisions)>;

/// A copy that starts from the original file. Whatever cannot be kept safely, or does not come
/// back as it was, is written anew. Without anything to keep, the copy is that of `commented`.
pub(crate) fn from_original(
    earlier: Earlier,
    blocks: &[Block],
    page: &Page,
    remarks: &[Remark],
    source: &Source,
) -> Result<(Option<Vec<u8>>, Tally), Error> {
    let none = Vec::new();
    let old = earlier.as_ref().map_or(&none[..], |e| e.0);
    let mut kept = Kept::read(&source.file, &source.blocks, &source.page);
    let same_words = (page.text, &page.font) == (source.page.text, &source.page.font);
    if let Some(kept) = &mut kept
        && *page != source.page
    {
        kept.repaginate();
    }
    // Each round makes anew what the last one got wrong. Two are enough for what is known.
    let mut kept = kept.filter(|_| same_words).map(Rc::new);
    for _ in 0..3 {
        let Some(own) = &mut kept else { break };
        let plan = Rc::get_mut(own).expect("nothing else holds it between two rounds");
        let mut tally = plan.plan(blocks, old);
        let mut misses = BTreeSet::new();
        let result = match &earlier {
            Some((old, stamp, edits)) => track(
                old,
                blocks,
                page,
                stamp.clone(),
                remarks,
                edits.clone(),
                Some(own.clone()),
                &mut misses,
            ),
            None => {
                write_copy(blocks, page, remarks, false, Some(own.clone()), &mut misses).map(Some)
            }
        };
        match result {
            Ok(None) => return Ok((None, tally)),
            Ok(file) => {
                own.finish(blocks, &mut tally);
                return Ok((file, tally));
            }
            Err(Error::TooLarge) => break,
            Err(_) => {}
        }
        let plan = Rc::get_mut(own).expect("the copy is written");
        let before = plan.refused.len();
        plan.refused.extend(misses);
        if plan.refused.len() == before {
            break;
        }
    }
    let file = match earlier {
        Some((old, stamp, edits)) => tracked_with(old, blocks, page, stamp, remarks, edits)?,
        None => Some(commented(blocks, page, remarks)?),
    };
    let made = blocks.len();
    Ok((
        file,
        Tally {
            made,
            ..Tally::default()
        },
    ))
}

fn write_copy(
    blocks: &[Block],
    page: &Page,
    remarks: &[Remark],
    wide: bool,
    kept: Option<Rc<Kept>>,
    misses: &mut BTreeSet<String>,
) -> Result<Vec<u8>, Error> {
    let page = &page.fitted();
    let mut parts = Parts {
        kept: kept.clone(),
        ..Parts::default()
    };
    let blocks = &(blocks.iter().map(|b| ready(b, page))).collect::<Vec<_>>();
    if !wide {
        parts.index(blocks, page);
        parts.remark(blocks, remarks);
    }
    let mut body = String::new();
    let mut remaining = blocks.iter();
    while let Some(block) = remaining.clone().next() {
        if let Some((xml, len)) = parts.group(block, remaining.clone())? {
            body += &xml;
            if body.len() > docx::LIMIT {
                return Err(Error::TooLarge);
            }
            remaining.nth(len - 1);
            continue;
        }
        remaining.next();
        let mut known = parts.untouched(block)?;
        if known.is_none() && block.style == Style::Table && !wide {
            known = parts.edited(block, block)?;
        }
        body += &match (known, &block.style) {
            (Some(known), _) => known,
            (_, Style::Object(_)) => parts.object(block, Kind::Same)?,
            (_, Style::Image(picture)) => parts.picture(block, picture, Kind::Same)?,
            (_, Style::Contents) => parts.contents(page, block.layout.page, Kind::Same),
            (_, Style::Table) => parts.table(None, block, Kind::Same, wide)?,
            _ => parts.paragraph(block)?,
        };
        if body.len() > docx::LIMIT {
            return Err(Error::TooLarge);
        }
    }
    let file = package(&body, parts, page)?;
    let check = docx::read(&file)?;
    let (mut blocks, page) = settled(blocks, page);
    let mut read = check.blocks;
    if wide {
        // This table has colours and lines of its own.
        for block in blocks.iter_mut().chain(&mut read) {
            block.layout.bare = false;
            for cell in block.rows.iter_mut().flatten() {
                (cell.layout.fill, cell.layout.edges) = (None, None);
            }
        }
    }
    differ(&blocks, &read, misses);
    let heard = heard(remarks, &check.remarks)
        && check.rejected.is_none()
        && counted(kept.as_deref(), &check.found);
    match heard && returned(kept.as_deref(), (&blocks, &page), (&read, &check.page)) {
        true => Ok(file),
        false => Err(Error::Unreadable),
    }
}

/// The document as it is read again: the size and the font of nearly all words are of the page.
pub(super) fn settled(blocks: &[Block], page: &Page) -> (Vec<Block>, Page) {
    let mut blocks = blocks.to_vec();
    let font = Some(page.font.clone()).filter(|font| !font.is_empty());
    let (text, font) = docx::plainly(&mut blocks, Some(page.text), font);
    let page = Page {
        text,
        font,
        ..page.clone()
    };
    (blocks, page)
}

/// Whether every comment with a place was read again as it was written.
pub(super) fn heard(written: &[Remark], read: &[Remark]) -> bool {
    let placed = |r: &&Remark| match r.parent {
        Some(parent) => !written[parent].places.is_empty(),
        None => !r.places.is_empty(),
    };
    let said = |r: &Remark| (r.who.clone(), r.date.clone(), r.text.clone(), r.done);
    written
        .iter()
        .filter(placed)
        .map(said)
        .eq(read.iter().map(said))
}

/// The comments, and which ones answer or settle another.
fn discussion(remarks: &[Remark]) -> [(&'static str, String); 2] {
    const W14: &str = "http://schemas.microsoft.com/office/word/2010/wordml";
    const W15: &str = "http://schemas.microsoft.com/office/word/2012/wordml";
    const MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";
    let mut all = format!(
        r#"<w:comments xmlns:w="{W}" xmlns:w14="{W14}" xmlns:mc="{MC}" mc:Ignorable="w14">"#
    );
    let mut threads =
        format!(r#"<w15:commentsEx xmlns:w15="{W15}" xmlns:mc="{MC}" mc:Ignorable="w15">"#);
    // Word wants eight digits, and none above 7FFFFFFF.
    let name = |i: usize| format!("{:08X}", 0x1000_0000 + i);
    let mut first = 0;
    for (i, remark) in remarks.iter().enumerate() {
        let initials: String = (remark.who.split_whitespace())
            .filter_map(|word| word.chars().next())
            .take(3)
            .collect();
        all += &format!(
            r#"<w:comment w:id="{i}" w:author="{}" w:date="{}" w:initials="{}">"#,
            escape(&remark.who),
            escape(&remark.date),
            escape(&initials)
        );
        let lines: Vec<_> = remark.text.split('\n').collect();
        for (j, line) in lines.iter().enumerate() {
            let last = match j + 1 == lines.len() {
                true => format!(r#" w14:paraId="{}""#, name(i)),
                false => String::new(),
            };
            all += &format!(
                r#"<w:p{last}><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
                escape(line)
            );
        }
        all += "</w:comment>";
        let parent = match remark.parent {
            Some(_) => format!(r#" w15:paraIdParent="{}""#, name(first)),
            None => {
                first = i;
                String::new()
            }
        };
        threads += &format!(
            r#"<w15:commentEx w15:paraId="{}"{parent} w15:done="{}"/>"#,
            name(i),
            u8::from(remark.done)
        );
    }
    [
        ("comments", all + "</w:comments>"),
        ("commentsExtended", threads + "</w15:commentsEx>"),
    ]
}

/// The setup of the pages, the parts it needs and how the document finds them.
type Section = (String, Vec<(&'static str, String)>);

fn section(page: &Page, all: &mut Parts, spaces: &str) -> Result<Section, Error> {
    let mut out = String::from("<w:sectPr>");
    let mut parts = Vec::new();
    let (w, h) = page.size();
    let [top, right, bottom, left] = page.margins;
    let width = w - left - right;
    for (name, tag, texts, pictures) in [
        ("header", "hdr", &page.header, &page.header_pictures),
        ("footer", "ftr", &page.footer, &page.footer_pictures),
    ] {
        let none = |from: usize| {
            texts[from..].iter().all(String::is_empty)
                && pictures[from..].iter().all(Option::is_none)
        };
        if none(0) {
            continue;
        }
        let mut line = String::new();
        for (i, text) in texts.iter().enumerate() {
            if none(i) {
                break;
            }
            if i > 0 {
                line += "<w:r><w:tab/></w:r>";
            }
            if let Some(picture) = &pictures[i] {
                line += &all.drawing(picture)?;
                if !text.is_empty() {
                    line += r#"<w:r><w:t xml:space="preserve"> </w:t></w:r>"#;
                }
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
        // The words stand in the middle of the picture, as on our pages.
        let middle = match pictures.iter().any(Option::is_some) {
            true => r#"<w:textAlignment w:val="center"/>"#,
            false => "",
        };
        out += &format!(r#"<w:{name}Reference w:type="default" r:id="{name}"/>"#);
        parts.push((
            name,
            format!(
                r#"<w:{tag} {spaces}><w:p><w:pPr><w:pStyle w:val="{}"/><w:tabs><w:tab w:val="center" w:pos="{}"/><w:tab w:val="right" w:pos="{width}"/></w:tabs>{middle}</w:pPr>{line}</w:p></w:{tag}>"#,
                all.style("PageText"),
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
        page.start(false),
        page.start(true)
    );
    if page.cover {
        // Without a header of its own, the first page has none.
        out += "<w:titlePg/>";
    }
    Ok((out + "</w:sectPr>", parts))
}

fn package(content: &str, mut parts: Parts, page: &Page) -> Result<Vec<u8>, Error> {
    let spaces = spaces();
    let kept = parts.kept.clone();
    let settled = kept.as_ref().map(|kept| kept.settle(content));
    let content = settled.as_deref().unwrap_or(content);
    let mut body = format!(r#"<w:document {spaces}><w:body>{content}"#);
    let (setup, mut around) = section(page, &mut parts, &spaces)?;
    body += kept
        .as_ref()
        .and_then(|kept| kept.section.as_ref())
        .unwrap_or(&setup);
    if kept.is_some() {
        // Sections of the file stay. Ours stand only for the headers that could not be kept.
        for kind in ["header", "footer"] {
            let name = format!(r#"<w:{kind}Reference w:type="default" r:id="{kind}"/>"#);
            if !around.iter().any(|(own, _)| *own == kind) {
                body = body.replace(&name, "");
            } else if !body.contains(&name) {
                around.retain(|(own, _)| *own != kind);
            }
        }
    }
    body += "</w:body></w:document>";
    // The same measures as in `pages.rs`, so that both cut the text at about the same places.
    let font = match page.font.as_str() {
        "" => "Times New Roman".to_owned(),
        name => escape(name),
    };
    let size = page.text;
    let mut styles = format!(
        r#"<w:styles xmlns:w="{W}"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="{font}" w:hAnsi="{font}" w:cs="{font}"/><w:sz w:val="{size}"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:before="120" w:after="0" w:line="276" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type="table" w:styleId="Grid"><w:name w:val="Table Grid"/><w:pPr><w:spacing w:before="0"/></w:pPr><w:tblPr><w:tblBorders><w:top w:val="single" w:sz="4" w:color="9A9A9F"/><w:left w:val="single" w:sz="4" w:color="9A9A9F"/><w:bottom w:val="single" w:sz="4" w:color="9A9A9F"/><w:right w:val="single" w:sz="4" w:color="9A9A9F"/><w:insideH w:val="single" w:sz="4" w:color="9A9A9F"/><w:insideV w:val="single" w:sz="4" w:color="9A9A9F"/></w:tblBorders><w:tblCellMar><w:top w:w="60" w:type="dxa"/><w:left w:w="100" w:type="dxa"/><w:bottom w:w="60" w:type="dxa"/><w:right w:w="100" w:type="dxa"/></w:tblCellMar></w:tblPr><w:tblStylePr w:type="firstRow"><w:rPr><w:b/></w:rPr><w:tcPr><w:shd w:val="clear" w:fill="F0F0F2"/></w:tcPr></w:tblStylePr></w:style><w:style w:type="table" w:styleId="Plain"><w:name w:val="Plain"/><w:pPr><w:spacing w:before="0"/></w:pPr><w:tblPr><w:tblCellMar><w:top w:w="60" w:type="dxa"/><w:left w:w="100" w:type="dxa"/><w:bottom w:w="60" w:type="dxa"/><w:right w:w="100" w:type="dxa"/></w:tblCellMar></w:tblPr></w:style><w:style w:type="character" w:styleId="Code"><w:name w:val="Code"/><w:rPr><w:rFonts w:ascii="Courier New" w:hAnsi="Courier New" w:cs="Courier New"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Item"><w:name w:val="List Paragraph"/><w:pPr><w:spacing w:before="60"/></w:pPr></w:style><w:style w:type="paragraph" w:styleId="Quote"><w:name w:val="Quote"/><w:pPr><w:ind w:left="560" w:right="560"/></w:pPr></w:style>"#
    );
    for level in 1..=3 {
        styles += &format!(
            r#"<w:style w:type="paragraph" w:styleId="Heading{level}"><w:name w:val="heading {level}"/><w:pPr><w:keepNext/><w:spacing w:before="{}"/><w:outlineLvl w:val="{}"/></w:pPr><w:rPr><w:b/><w:sz w:val="{}"/></w:rPr></w:style>"#,
            360 - level * 40,
            level - 1,
            size + 18 - level * 4
        );
    }
    for level in 1..=3 {
        styles += &format!(
            r#"<w:style w:type="paragraph" w:styleId="TOC{level}"><w:name w:val="toc {level}"/><w:pPr><w:spacing w:before="60"/><w:ind w:left="{}"/></w:pPr></w:style>"#,
            280 * (level - 1)
        );
    }
    styles += r#"<w:style w:type="paragraph" w:styleId="PageText"><w:name w:val="Page text"/><w:rPr><w:color w:val="55555A"/><w:sz w:val="18"/></w:rPr></w:style></w:styles>"#;
    let mut types = String::from(
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>"#,
    );
    let mut rels = format!(r#"<Relationships xmlns="{REL}">{}"#, parts.links);
    let mut zip = Archive::default();
    let mut add = |name: &str, data: &[u8]| zip.add(name, data);
    add(
        "_rels/.rels",
        &format!(
            r#"<Relationships xmlns="{REL}"><Relationship Id="main" Type="{R}/officeDocument" Target="word/document.xml"/></Relationships>"#
        )
        .into_bytes(),
    )?;
    add("word/document.xml", body.as_bytes())?;
    if !parts.note_links.is_empty() {
        let links = format!(
            r#"<Relationships xmlns="{REL}">{}</Relationships>"#,
            parts.note_links
        );
        add("word/_rels/footnotes.xml.rels", links.as_bytes())?;
    }
    let notes = format!(
        r#"<w:footnotes xmlns:w="{W}" xmlns:r="{R}">{}</w:footnotes>"#,
        parts.notes
    );
    let mut theirs = <(String, String)>::default();
    if let Some(kept) = &kept {
        let ours: BTreeMap<_, _> = (styles.trim_end_matches("</w:styles>"))
            .split("<w:style ")
            .skip(1)
            .filter_map(|style| {
                let id = style.split(r#"w:styleId=""#).nth(1)?.split('"').next()?;
                let own = parts.style(id);
                let named = |id: &str| format!(r#"w:styleId="{id}""#);
                Some((
                    own.clone(),
                    format!("<w:style {}", style.replacen(&named(id), &named(&own), 1)),
                ))
            })
            .collect();
        let mut used: String = body.clone() + &notes;
        used.extend(around.iter().map(|(_, xml)| xml.as_str()));
        for (id, (kind, inner)) in &kept.around {
            if !body.contains(&format!(r#"r:id="{}""#, reuse::escaped(id))) {
                continue;
            }
            used += inner;
            let tag = if *kind == "header" { "hdr" } else { "ftr" };
            let file = format!("original{}", used.len());
            types += &format!(
                r#"<Override PartName="/word/{file}.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.{kind}+xml"/>"#
            );
            rels += &format!(
                r#"<Relationship Id="{}" Type="{R}/{kind}" Target="{file}.xml"/>"#,
                reuse::escaped(id)
            );
            let xml = format!("<w:{tag} {spaces}>{inner}</w:{tag}>");
            add(&format!("word/{file}.xml"), xml.as_bytes())?;
        }
        styles = kept.sheet(&used, &ours);
        used += &styles;
        theirs = kept.lists_for(&used).ok_or(Error::Unreadable)?;
        if let Some(theme) = &kept.theme {
            types += r#"<Override PartName="/word/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>"#;
            rels += &format!(
                r#"<Relationship Id="theme" Type="{R}/theme" Target="theme/theme1.xml"/>"#
            );
            add("word/theme/theme1.xml", theme.as_bytes())?;
        }
        let mut settings = kept.settings.clone();
        if kept.section.is_none() {
            // Our pages are alike on both sides.
            settings = settings.replace("<w:evenAndOddHeaders/>", "");
        }
        types += r#"<Override PartName="/word/settings.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml"/>"#;
        rels +=
            &format!(r#"<Relationship Id="settings" Type="{R}/settings" Target="settings.xml"/>"#);
        let settings = format!(r#"<w:settings xmlns:w="{W}">{settings}</w:settings>"#);
        add("word/settings.xml", settings.as_bytes())?;
    }
    let numbers = numbering(&parts.lists, parts.base(), theirs);
    for (kind, data) in [
        ("styles", styles),
        ("numbering", numbers),
        ("footnotes", notes),
    ] {
        if kind == "footnotes" && parts.count == 0 {
            continue;
        }
        types += &format!(
            r#"<Override PartName="/word/{kind}.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.{kind}+xml"/>"#
        );
        rels += &format!(r#"<Relationship Id="{kind}" Type="{R}/{kind}" Target="{kind}.xml"/>"#);
        add(&format!("word/{kind}.xml"), data.as_bytes())?;
    }
    let discussion = match parts.remarks.is_empty() {
        true => None,
        false => Some(discussion(&parts.remarks)),
    };
    for (kind, data) in discussion.into_iter().flatten() {
        let from = match kind {
            "comments" => R,
            _ => "http://schemas.microsoft.com/office/2011/relationships",
        };
        types += &format!(
            r#"<Override PartName="/word/{kind}.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.{kind}+xml"/>"#
        );
        rels += &format!(r#"<Relationship Id="{kind}" Type="{from}/{kind}" Target="{kind}.xml"/>"#);
        add(&format!("word/{kind}.xml"), data.as_bytes())?;
    }
    for (kind, data) in around {
        types += &format!(
            r#"<Override PartName="/word/{kind}1.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.{kind}+xml"/>"#
        );
        rels += &format!(r#"<Relationship Id="{kind}" Type="{R}/{kind}" Target="{kind}1.xml"/>"#);
        add(&format!("word/{kind}1.xml"), data.as_bytes())?;
        let all = match kind {
            "header" => &page.header_pictures,
            _ => &page.footer_pictures,
        };
        let mut links = BTreeMap::new();
        for picture in all.iter().flatten() {
            let file = parts.pictures.get(&picture.asset);
            links.insert(&picture.asset, file.ok_or(Error::Unreadable)?);
        }
        if !links.is_empty() {
            let links: String = (links.iter())
                .map(|(name, data)| linked(name, data))
                .collect();
            let links = format!(r#"<Relationships xmlns="{REL}">{links}</Relationships>"#);
            add(&format!("word/_rels/{kind}1.xml.rels"), links.as_bytes())?;
        }
    }
    for (name, data) in &parts.pictures {
        rels += &linked(name, data);
        let (name, kind) = (&name[..40], kind(data));
        add(&format!("word/media/{name}.{kind}"), data)?;
    }
    if !parts.pictures.is_empty() {
        let kinds = ["png", "jpeg"]
            .map(|kind| format!(r#"<Default Extension="{kind}" ContentType="image/{kind}"/>"#));
        types = types.replacen("<Override", &(kinds.concat() + "<Override"), 1);
    }
    let rels = rels + "</Relationships>";
    add("word/_rels/document.xml.rels", rels.as_bytes())?;
    add("[Content_Types].xml", (types + "</Types>").as_bytes())?;
    zip.finish()
}

fn kind(file: &[u8]) -> &'static str {
    match file.starts_with(b"\x89PNG") {
        true => "png",
        false => "jpeg",
    }
}

/// What leads from a part to the file of a picture.
fn linked(name: &str, data: &[u8]) -> String {
    let (name, kind) = (&name[..40], kind(data));
    format!(r#"<Relationship Id="p{name}" Type="{R}/image" Target="media/{name}.{kind}"/>"#)
}

pub(super) fn same(a: &[Block], b: &[Block]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            x.text == y.text
                && x.style == y.style
                && x.layout == y.layout
                && x.paragraphs() == y.paragraphs()
                && same(&x.notes, &y.notes)
                && x.rows.len() == y.rows.len()
                && x.rows.iter().zip(&y.rows).all(|(l, r)| same(l, r))
        })
}
