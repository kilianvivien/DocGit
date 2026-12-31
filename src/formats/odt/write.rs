//! Write a new package from public blocks only, and read it again before anyone gets it.
use super::super::zip::Archive;
use super::{
    super::{
        Error, Remark, docx,
        export::{
            Kind, Parts, Piece, Revisions, Stamp, Step, both, escape, heard, ready, same, steps,
            whole,
        },
    },
    MIME, read_after,
    styles::paint,
};
use crate::{
    document::{
        AROUND, Align, BREAK, Block, Form, Join, Mark, NOTE, Page, Places, SIDES, Stand, Style,
        TITLES, leaves,
    },
    numbers::{Number, Numbers},
    picture::Picture,
};
use std::{collections::BTreeMap, mem::take};

const SPACES: &str = r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0" office:version="1.3""#;

/// Where a paragraph of a cell starts among its words, until the paragraphs are made. No text has
/// this character.
const START: char = '\0';
/// The same among words that were removed.
const NEXT: &str = "</text:p><text:p>";

/// Twentieths of a point.
fn size(n: impl Into<f64>) -> String {
    format!("{}pt", n.into() / 20.0)
}

/// The first space of a run could come after another one, so it is always said.
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut spaced = true;
    for c in text.chars() {
        match c {
            ' ' if spaced => out += "<text:s/>",
            '\t' => out += "<text:tab/>",
            BREAK | '\n' => out += "<text:line-break/>",
            c => out += &escape(c.encode_utf8(&mut [0; 4])),
        }
        spaced = c == ' ';
    }
    out
}

#[derive(Default)]
struct Writer {
    /// Numbers, comments and contents go by the same rules as in a Word copy.
    parts: Parts,
    /// The styles of passages, each written once, by what they say.
    looks: BTreeMap<String, String>,
    fonts: BTreeMap<String, String>,
    regions: String,
    changes: usize,
    lists: usize,
    last: BTreeMap<usize, usize>,
    tables: usize,
    /// How much was written, so that a short text cannot ask for a file without end.
    size: usize,
}

impl Writer {
    fn style(&mut self, letter: char, family: &str, parent: &str, inner: &str) -> String {
        let parent = match parent {
            "" => String::new(),
            name => format!(r#" style:parent-style-name="{name}""#),
        };
        let key = format!(r#"style:family="{family}"{parent}>{inner}"#);
        let next = self.looks.len() + 1;
        let name = self
            .looks
            .entry(key)
            .or_insert_with(|| format!("{letter}{next}"));
        name.clone()
    }

    fn font(&mut self, name: &str) -> String {
        let next = self.fonts.len() + 1;
        let id = self.fonts.entry(name.to_owned());
        id.or_insert_with(|| format!("F{next}")).clone()
    }

    /// Record a tracked change and say its number.
    fn region(&mut self, removed: Option<&str>, stamp: Option<&Stamp>) -> String {
        self.changes += 1;
        let id = format!("ct{}", self.changes);
        let (who, date) = stamp.map_or(("", ""), |s| (&s.who, &s.date));
        let info = format!(
            "<office:change-info><dc:creator>{}</dc:creator><dc:date>{}</dc:date></office:change-info>",
            escape(who),
            escape(date)
        );
        let change = match removed {
            Some(words) => format!("<text:deletion>{info}{words}</text:deletion>"),
            None => format!("<text:insertion>{info}</text:insertion>"),
        };
        self.regions += &format!(
            r#"<text:changed-region xml:id="{id}" text:id="{id}">{change}</text:changed-region>"#
        );
        id
    }

    fn added(&mut self, stamp: Option<&Stamp>) -> [String; 2] {
        let own = self.parts.stamp.clone();
        let id = self.region(None, stamp.or(own.as_ref()));
        ["start", "end"].map(|edge| format!(r#"<text:change-{edge} text:change-id="{id}"/>"#))
    }

    fn removed(&mut self, words: &str, stamp: Option<&Stamp>) -> String {
        let own = self.parts.stamp.clone();
        let id = self.region(Some(words), stamp.or(own.as_ref()));
        format!(r#"<text:change text:change-id="{id}"/>"#)
    }

    /// The comments that start or end up to this character.
    fn edge(&self, edges: &mut Vec<(usize, u8, usize)>, at: usize) -> String {
        let mut xml = String::new();
        while edges.first().is_some_and(|e| e.0 <= at) {
            let (_, rank, i) = edges.remove(0);
            if rank != 1 {
                // One that stands at a single place has no end.
                if rank == 0 {
                    xml += &format!(r#"<office:annotation-end office:name="a{i}"/>"#);
                }
                continue;
            }
            let remark = &self.parts.remarks[i];
            // An answer comes after its question, and after the other answers.
            let first = (0..i)
                .rev()
                .find(|j| self.parts.remarks[*j].parent.is_none());
            let parent = match (remark.parent, first) {
                (Some(_), Some(first)) => format!(r#" loext:parent-name="a{first}""#),
                _ => String::new(),
            };
            let lines: String = (remark.text.split('\n'))
                .map(|line| format!("<text:p>{}</text:p>", encode(line)))
                .collect();
            xml += &format!(
                r#"<office:annotation office:name="a{i}" loext:resolved="{}"{parent}><dc:creator>{}</dc:creator><dc:date>{}</dc:date>{lines}</office:annotation>"#,
                remark.done,
                escape(&remark.who),
                escape(&remark.date)
            );
        }
        xml
    }

    /// Words with one look.
    fn run(&mut self, piece: &Piece, text: &str) -> Result<String, Error> {
        let mut props = String::new();
        let (mut code, mut link) = (false, None);
        for mark in &piece.marks {
            props += &match mark {
                Mark::Strong => r#" fo:font-weight="bold""#.to_owned(),
                Mark::Em => r#" fo:font-style="italic""#.into(),
                Mark::Underline => {
                    r#" style:text-underline-style="solid" style:text-underline-width="auto" style:text-underline-color="font-color""#.into()
                }
                Mark::Strike => {
                    r#" style:text-line-through-style="solid" style:text-line-through-type="single""#.into()
                }
                Mark::Super => r#" style:text-position="super 58%""#.into(),
                Mark::Sub => r#" style:text-position="sub 58%""#.into(),
                Mark::Caps => r#" fo:text-transform="uppercase""#.into(),
                Mark::SmallCaps => r#" fo:font-variant="small-caps""#.into(),
                Mark::Highlight(name) => format!(r##" fo:background-color="#{:06x}""##, paint(name)),
                Mark::Color(color) => format!(r#" fo:color="{color}""#),
                Mark::Size(n) => format!(r#" fo:font-size="{}""#, size(*n * 10)),
                Mark::Font(name) => format!(r#" style:font-name="{}""#, self.font(name)),
                Mark::Code => {
                    code = true;
                    String::new()
                }
                // Only while a file is read.
                Mark::Remark(_) | Mark::Para(_) => String::new(),
                Mark::Link(to) => {
                    if Mark::parse(&mark.name()).is_none() {
                        return Err(Error::Unreadable);
                    }
                    link = Some(escape(to));
                    String::new()
                }
            };
        }
        let mut xml = encode(text);
        if code || !props.is_empty() {
            let parent = if code { "Source_20_Text" } else { "" };
            let inner = format!("<style:text-properties{props}/>");
            let name = self.style('T', "text", parent, &inner);
            xml = format!(r#"<text:span text:style-name="{name}">{xml}</text:span>"#);
        }
        Ok(match link {
            Some(to) => format!(
                r#"<text:a xlink:type="simple" xlink:href="{to}" text:style-name="Internet_20_link" text:visited-style-name="Visited_20_Internet_20_Link">{xml}</text:a>"#
            ),
            None => xml,
        })
    }

    /// The words of a paragraph, with what came and went.
    fn words(&mut self, block: &Block, pieces: Vec<Piece>) -> Result<String, Error> {
        let mut edges = self.parts.edges.remove(&block.id).unwrap_or_default();
        let mut out = String::new();
        let mut at = 0;
        let mut pieces = pieces.into_iter().peekable();
        while let Some(piece) = pieces.next() {
            let (kind, author) = (piece.kind, piece.author.clone());
            let mut inner = String::new();
            let mut next = Some(piece);
            while let Some(piece) = next.take() {
                // Deleted words have no place in the new text.
                let step = usize::from(kind != Kind::Del);
                if step == 1 {
                    inner += &self.edge(&mut edges, at);
                }
                at += step;
                self.size += 1;
                if piece.char == NOTE {
                    let (note, before) = piece.note.ok_or(Error::Unreadable)?;
                    self.parts.count += 1;
                    let id = self.parts.count;
                    let pieces = match before {
                        Some(before) => both(before, note, &mut self.parts.revisions),
                        None => whole(note, Kind::Same),
                    };
                    let body = self.words(note, pieces)?;
                    inner += &format!(
                        r#"<text:note text:id="ftn{id}" text:note-class="footnote"><text:note-citation>{id}</text:note-citation><text:note-body><text:p text:style-name="Footnote">{body}</text:p></text:note-body></text:note>"#
                    );
                } else if piece.para().is_some() {
                    match kind {
                        Kind::Del => inner += NEXT,
                        _ => inner.push(START),
                    }
                } else {
                    let mut run = piece.char.to_string();
                    while let Some(next) = pieces.next_if(|next| {
                        next.char != NOTE
                            && next.marks == piece.marks
                            && next.kind == kind
                            && next.author == author
                            && (step == 0 || edges.first().is_none_or(|e| e.0 > at))
                    }) {
                        run.push(next.char);
                        at += step;
                    }
                    self.size += run.len();
                    inner += &self.run(&piece, &run)?;
                }
                if self.size > docx::LIMIT || out.len() + inner.len() > docx::LIMIT {
                    return Err(Error::TooLarge);
                }
                next = pieces.next_if(|next| next.kind == kind && next.author == author);
            }
            out += &match kind {
                Kind::Same => inner,
                Kind::Ins => {
                    let [start, end] = self.added(author.as_deref());
                    start + &inner + &end
                }
                Kind::Del => self.removed(&format!("<text:p>{inner}</text:p>"), author.as_deref()),
            };
        }
        out += &self.edge(&mut edges, usize::MAX);
        Ok(out)
    }

    fn picture(&mut self, block: &Block) -> Result<String, Error> {
        let Style::Image(picture) = &block.style else {
            return Err(Error::Unreadable);
        };
        let mut edges = self.parts.edges.remove(&block.id).unwrap_or_default();
        let (before, after) = (self.edge(&mut edges, 0), self.edge(&mut edges, usize::MAX));
        // Without words, a comment has to stand before the picture as a whole.
        Ok(before + &self.drawing(picture)? + &after)
    }

    /// The pictures of a cell, each in a paragraph above the words.
    fn pictured(&mut self, cell: &Block, lead: &str) -> Result<String, Error> {
        let mut xml = String::new();
        for picture in cell.style.pictures() {
            let mut alone = Block::new(String::new(), Style::cell(cell.style.titled()), "");
            alone.layout.align = cell.layout.align;
            let look = self.looks(&alone, None);
            let lead = if xml.is_empty() { lead } else { "" };
            let drawing = self.drawing(picture)?;
            xml += &format!(r#"<text:p text:style-name="{look}">{lead}{drawing}</text:p>"#);
        }
        Ok(xml)
    }

    /// A picture among the words of a paragraph.
    fn drawing(&mut self, picture: &Picture) -> Result<String, Error> {
        let file = picture.bytes.0.clone().ok_or(Error::Unreadable)?;
        let kind = kind(&file);
        self.parts.pictures.insert(picture.asset.clone(), file);
        self.parts.drawings += 1;
        let graphic = self.style(
            'G',
            "graphic",
            "Graphics",
            r#"<style:graphic-properties style:vertical-pos="top" style:vertical-rel="baseline"/>"#,
        );
        Ok(frame(picture, self.parts.drawings, &graphic, kind))
    }

    /// The style of a paragraph: the one of its kind, and what it says itself.
    fn looks(&mut self, block: &Block, clause: Option<u64>) -> String {
        let layout = block.layout;
        let mut props = String::new();
        let mut put = |key: &str, value: String| props += &format!(r#" {key}="{value}""#);
        if let Some(level) = clause {
            put("fo:margin-left", size(720.0 * level as f64));
            put("fo:text-indent", size(-720.0));
        } else if layout.indent > 0 || layout.first != 0 {
            put("fo:margin-left", size(layout.indent));
            put("fo:text-indent", size(layout.first));
        }
        if let Some(n) = layout.before {
            put("fo:margin-top", size(n));
        }
        if let Some(n) = layout.after {
            put("fo:margin-bottom", size(n));
        }
        if let Some(n) = layout.line {
            put("fo:line-height", format!("{:.3}%", f64::from(n) / 2.4));
        }
        match layout.align {
            Align::Start => {}
            Align::Center => put("fo:text-align", "center".into()),
            Align::End => put("fo:text-align", "end".into()),
            Align::Justify => put("fo:text-align", "justify".into()),
        }
        if layout.page {
            put("fo:break-before", "page".into());
        }
        let parent = match block.style {
            Style::Heading { level, .. } => format!("Heading_20_{level}"),
            Style::Item { .. } => "List_20_Paragraph".into(),
            Style::Quote => "Quotations".into(),
            Style::Cell { header: true, .. } => "Table_20_Heading".into(),
            Style::Cell { .. } => "Table_20_Contents".into(),
            _ => "Standard".into(),
        };
        if props.is_empty() {
            return parent;
        }
        let inner = format!("<style:paragraph-properties{props}/>");
        self.style('P', "paragraph", &parent, &inner)
    }

    /// A paragraph with its number, and with the edges of changes that go over its ends.
    fn paragraph(
        &mut self,
        block: &Block,
        pieces: Vec<Piece>,
        [lead, trail]: [String; 2],
    ) -> Result<String, Error> {
        let number = self.parts.numbers.next(block);
        let legal = |n: &Number| n.form.is_none();
        let (clause, list) = match (&block.style, &number) {
            (Style::Item { level, .. }, Some(n)) => (
                legal(n).then_some(*level),
                Some(self.parts.place(n, *level)),
            ),
            (Style::Item { level, .. }, None) => (None, Some((1, *level as usize - 1))),
            (Style::Heading { level, .. }, Some(n)) => (None, Some(self.parts.place(n, *level))),
            _ => (None, None),
        };
        if matches!(block.style, Style::Cell { .. }) {
            let words = self.words(block, pieces)?;
            return Ok(self.inside(block, lead + &words + &trail));
        }
        let look = self.looks(block, clause);
        let mut inner = String::new();
        if let Some(i) = self.parts.headings.iter().position(|h| h.0 == block.id) {
            inner += &format!(r#"<text:bookmark text:name="_Toc{i}"/>"#);
        }
        inner += &match block.style {
            Style::Image(_) => self.picture(block)?,
            _ => self.words(block, pieces)?,
        };
        let (name, level) = match block.style {
            Style::Heading { level, .. } => ("h", format!(r#" text:outline-level="{level}""#)),
            _ => ("p", String::new()),
        };
        let mut xml = format!(
            r#"<text:{name} text:style-name="{look}"{level}>{lead}{inner}{trail}</text:{name}>"#
        );
        if let Some((id, at)) = list {
            xml = self.item(id, at, xml);
        }
        Ok(xml)
    }

    /// The paragraphs of a cell, with their words.
    fn inside(&mut self, cell: &Block, words: String) -> String {
        let mut counts = Numbers::default();
        let mut out = String::new();
        for (part, words) in cell.paragraphs().into_iter().zip(words.split(START)) {
            let mut alone = Block::new(String::new(), Style::cell(cell.style.titled()), "");
            alone.layout.align = part.align;
            let look = self.looks(&alone, None);
            let xml = format!(r#"<text:p text:style-name="{look}">{words}</text:p>"#);
            let number = counts.next(&part.block());
            out += &match (part.item, number) {
                (None, _) => xml,
                (Some(item), None) => self.item(1, usize::from(item.level) - 1, xml),
                (Some(item), Some(number)) => {
                    let (id, at) = self.parts.place(&number, item.level.into());
                    self.item(id, at, xml)
                }
            };
        }
        out
    }

    /// A paragraph at this level of a list.
    fn item(&mut self, id: usize, at: usize, mut xml: String) -> String {
        for i in (0..=at).rev() {
            xml = format!("<text:list-item>{xml}</text:list-item>");
            if i > 0 {
                xml = format!("<text:list>{xml}</text:list>");
            }
        }
        self.lists += 1;
        // Bullets do not count, so each stands alone.
        let goes = match self.last.insert(id, self.lists).filter(|_| id > 1) {
            Some(last) => format!(r#" text:continue-list="list{last}""#),
            None => String::new(),
        };
        format!(
            r#"<text:list xml:id="list{}" text:style-name="L{id}"{goes}>{xml}</text:list>"#,
            self.lists
        )
    }

    /// A paragraph that went, as a part of what a change removed. It keeps no number.
    fn gone(&mut self, block: &Block) -> Result<String, Error> {
        let look = self.looks(block, None);
        let inner = match block.style {
            Style::Image(_) => self.picture(block)?,
            _ => {
                let words = self.words(block, whole(block, Kind::Same))?;
                words.replace(START, NEXT)
            }
        };
        Ok(match block.style {
            Style::Heading { level, .. } => format!(
                r#"<text:h text:style-name="{look}" text:outline-level="{level}">{inner}</text:h>"#
            ),
            _ => format!(r#"<text:p text:style-name="{look}">{inner}</text:p>"#),
        })
    }

    fn contents(&mut self, page: &Page, turn: bool) -> String {
        let [_, right, _, left] = page.margins;
        let width = page.size().0 - left - right;
        let headings = take(&mut self.parts.headings);
        let mut lines = String::new();
        for i in 0..headings.len().max(1) {
            let level = headings.get(i).map_or(1, |h| h.1);
            let turn = if turn && i == 0 {
                r#" fo:break-before="page""#
            } else {
                ""
            };
            let inner = format!(
                r#"<style:paragraph-properties{turn}><style:tab-stops><style:tab-stop style:position="{}" style:type="right" style:leader-style="dotted" style:leader-text="."/></style:tab-stops></style:paragraph-properties>"#,
                size(width - 280 * (u16::from(level) - 1))
            );
            let look = self.style('P', "paragraph", &format!("Contents_20_{level}"), &inner);
            let entry = headings.get(i).map_or(String::new(), |(_, _, text, page)| {
                format!(
                    r##"<text:a xlink:type="simple" xlink:href="#_Toc{i}">{}<text:tab/>{page}</text:a>"##,
                    encode(text)
                )
            });
            lines += &format!(r#"<text:p text:style-name="{look}">{entry}</text:p>"#);
        }
        self.parts.headings = headings;
        self.tables += 1;
        let entries: String = (1..=3)
            .map(|n| format!(r#"<text:table-of-content-entry-template text:outline-level="{n}" text:style-name="Contents_20_{n}"><text:index-entry-link-start/><text:index-entry-chapter/><text:index-entry-text/><text:index-entry-tab-stop style:type="right" style:leader-char="."/><text:index-entry-page-number/><text:index-entry-link-end/></text:table-of-content-entry-template>"#))
            .collect();
        format!(
            r#"<text:table-of-content text:name="Contents{0}"><text:table-of-content-source text:outline-level="3">{entries}</text:table-of-content-source><text:index-body>{lines}</text:index-body></text:table-of-content>"#,
            self.tables
        )
    }

    fn row(
        &mut self,
        old: Option<&[Block]>,
        new: &[Block],
        kind: Kind,
        places: &[Option<(usize, usize)>],
        bare: bool,
    ) -> Result<String, Error> {
        let mut xml = match kind {
            Kind::Same => "<table:table-row>".to_owned(),
            // Writer knows a row that came or went by this, and by the changes in its cells.
            _ => {
                let inner = r#"<style:table-row-properties loext:text-changes-only="false"/>"#;
                let name = self.style('R', "table-row", "", inner);
                format!(r#"<table:table-row table:style-name="{name}">"#)
            }
        };
        for (i, cell) in new.iter().enumerate() {
            let place = places.get(i).copied().flatten();
            let pieces = match old.and_then(|row| row.get(i)) {
                Some(before) => both(before, cell, &mut self.parts.revisions),
                None => whole(cell, Kind::Same),
            };
            let mut edges = [String::new(), String::new()];
            match kind {
                Kind::Ins => edges = self.added(None),
                Kind::Del => {
                    let words = self.pictured(cell, "")? + &self.gone(cell)?;
                    let look = self.looks(cell, None);
                    let change = self.removed(&words, None);
                    let words = format!(r#"<text:p text:style-name="{look}">{change}</text:p>"#);
                    xml += &self.cell(cell, place, bare, &words);
                    continue;
                }
                Kind::Same => {}
            }
            let mut words = String::new();
            if !cell.style.pictures().is_empty() {
                words = self.pictured(cell, &take(&mut edges[0]))?;
            }
            // Without words, the last paragraph is that of the picture.
            let list = cell.layout.item.is_some();
            let bare_words = pieces.is_empty() && kind == Kind::Same && !list;
            if words.is_empty() || !bare_words || self.parts.edges.contains_key(&cell.id) {
                words += &self.paragraph(cell, pieces, edges)?;
            }
            xml += &self.cell(cell, place, bare, &words);
        }
        Ok(xml + "</table:table-row>")
    }

    fn cell(
        &mut self,
        cell: &Block,
        place: Option<(usize, usize)>,
        bare: bool,
        words: &str,
    ) -> String {
        if cell.layout.join != Join::Alone {
            return format!("<table:covered-table-cell>{words}</table:covered-table-cell>");
        }
        let line = |drawn: bool| match drawn {
            false => "none",
            true => "0.5pt solid #9a9a9f",
        };
        let sides = (cell.layout.edges).unwrap_or(if bare { 0 } else { AROUND });
        let lines = match sides {
            0 | AROUND => format!(r#" fo:border="{}""#, line(sides > 0)),
            _ => (SIDES.iter().zip(["top", "right", "bottom", "left"]))
                .map(|(side, name)| format!(r#" fo:border-{name}="{}""#, line(sides & side.0 > 0)))
                .collect(),
        };
        let usual = (!bare && cell.style.titled()).then_some(TITLES);
        let shade = (cell.layout.fill.or(usual)).map_or(String::new(), |n| {
            format!(r##" fo:background-color="#{n:06x}""##)
        });
        let stand = match cell.layout.stand {
            Stand::Top => "",
            Stand::Middle => r#" style:vertical-align="middle""#,
            Stand::Bottom => r#" style:vertical-align="bottom""#,
        };
        let inner = format!(
            r#"<style:table-cell-properties fo:padding-top="3pt" fo:padding-bottom="3pt" fo:padding-left="5pt" fo:padding-right="5pt"{lines}{shade}{stand}/>"#
        );
        let look = self.style('C', "table-cell", "", &inner);
        let mut spans = String::new();
        if let Some((w, h)) = place.filter(|p| *p != (1, 1)) {
            spans =
                format!(r#" table:number-columns-spanned="{w}" table:number-rows-spanned="{h}""#);
        }
        format!(
            r#"<table:table-cell table:style-name="{look}"{spans} office:value-type="string">{words}</table:table-cell>"#
        )
    }

    fn table(&mut self, old: Option<&Block>, new: &Block, kind: Kind) -> Result<String, Error> {
        self.tables += 1;
        let first = new.rows.first().ok_or(Error::Unreadable)?;
        let widths: Vec<_> = first.iter().map(|c| c.layout.column).collect();
        let whole = widths
            .iter()
            .try_fold(0u32, |all, w| Some(all + u32::from((*w)?)));
        let inner = match whole {
            Some(whole) => format!(
                r#"<style:table-properties style:width="{}" table:align="left"/>"#,
                size(whole)
            ),
            None => r#"<style:table-properties table:align="margins"/>"#.into(),
        };
        let look = self.style('B', "table", "", &inner);
        let mut xml = format!(
            r#"<table:table table:name="Table{}" table:style-name="{look}">"#,
            self.tables
        );
        for width in widths {
            // Without a width of its own, a column shares the page with the others.
            let inner = match width.filter(|_| whole.is_some()) {
                Some(w) => format!(
                    r#"<style:table-column-properties style:column-width="{}"/>"#,
                    size(w)
                ),
                None => r#"<style:table-column-properties style:rel-column-width="1*"/>"#.into(),
            };
            let look = self.style('D', "table-column", "", &inner);
            xml += &format!(r#"<table:table-column table:style-name="{look}"/>"#);
        }
        let none = Vec::new();
        let was = old.map_or(&none, |b| &b.rows);
        // A row stays when it has the same cells. A column that comes or goes replaces every row.
        let names = |row: &Vec<Block>| row.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
        let (gone, here) = (old.map_or_else(Vec::new, Block::grid), new.grid());
        let (mut i, mut j) = (0, 0);
        let mut heading = true;
        let mut titles = String::new();
        for step in steps(was, &new.rows, names, |_, _| true) {
            let bare = new.layout.bare;
            let (row, line) = match step {
                Step::Keep(old, new) => {
                    (i, j) = (i + 1, j + 1);
                    (
                        new,
                        self.row(Some(old), new, Kind::Same, &here[j - 1], bare)?,
                    )
                }
                Step::Del(old) => {
                    i += 1;
                    (old, self.row(None, old, Kind::Del, &gone[i - 1], bare)?)
                }
                Step::Ins(new) => {
                    j += 1;
                    let kind = if old.is_some() { Kind::Ins } else { kind };
                    (new, self.row(None, new, kind, &here[j - 1], bare)?)
                }
            };
            // Titles that come again on each page are the first rows.
            let title = (row.iter()).all(|c| c.style.titled());
            if heading && title {
                titles += &line;
                continue;
            }
            if take(&mut heading) && !titles.is_empty() {
                xml += &format!(
                    "<table:table-header-rows>{}</table:table-header-rows>",
                    take(&mut titles)
                );
            }
            xml += &line;
            if xml.len() > docx::LIMIT {
                return Err(Error::TooLarge);
            }
        }
        if !titles.is_empty() {
            xml += &format!("<table:table-header-rows>{titles}</table:table-header-rows>");
        }
        Ok(xml + "</table:table>")
    }

    /// The whole text, with what turns the old one into it.
    fn body(&mut self, mut steps: Vec<Step<Block>>, page: &Page) -> Result<String, Error> {
        let apart = |b: &Block| matches!(b.style, Style::Table | Style::Contents);
        let line = |step: &Step<Block>| match step {
            Step::Keep(_, b) | Step::Del(b) | Step::Ins(b) => !apart(b),
        };
        let keep = |step: Option<&Step<Block>>| {
            step.is_some_and(|s| matches!(s, Step::Keep(..)) && line(s))
        };
        let mut out = String::new();
        let mut at = 0;
        let mut lead = String::new();
        while at < steps.len() {
            let mut end = at;
            while end < steps.len() && line(&steps[end]) && !matches!(steps[end], Step::Keep(..)) {
                end += 1;
            }
            if end == at {
                out += &match steps[at] {
                    Step::Keep(old, new) if line(&steps[at]) => {
                        let pieces = both(old, new, &mut self.parts.revisions);
                        // What comes after the last paragraph before a table hangs on its end.
                        let mut trail = String::new();
                        let mut late = Vec::new();
                        let mut next = at + 1;
                        while next < steps.len()
                            && line(&steps[next])
                            && !matches!(steps[next], Step::Keep(..))
                        {
                            next += 1;
                        }
                        if next > at + 1 && !keep(steps.get(next)) {
                            let (gone, came) = split(&steps[at + 1..next]);
                            if !gone.is_empty() {
                                let mut words = "<text:p/>".to_owned();
                                for block in gone {
                                    words += &self.gone(block)?;
                                }
                                trail += &self.removed(&words, None);
                            }
                            late = came;
                        }
                        let mut edges = [String::new(), String::new()];
                        if !late.is_empty() {
                            edges = self.added(None);
                        }
                        let [start, finish] = edges;
                        let own = [take(&mut lead), trail + &start];
                        let mut xml = self.paragraph(new, pieces, own)?;
                        let count = late.len();
                        for (i, block) in late.into_iter().enumerate() {
                            let finish = if i + 1 == count { &finish } else { "" };
                            let own = [String::new(), finish.to_owned()];
                            xml += &self.paragraph(block, whole(block, Kind::Same), own)?;
                        }
                        if next > at + 1 && !keep(steps.get(next)) {
                            at = next - 1;
                        }
                        xml
                    }
                    Step::Keep(old, new) if new.style == Style::Table => {
                        self.table(Some(old), new, Kind::Same)?
                    }
                    Step::Keep(_, new) => self.contents(page, new.layout.page),
                    Step::Ins(new) if new.style == Style::Table => {
                        self.table(None, new, Kind::Ins)?
                    }
                    Step::Del(old) if old.style == Style::Table => {
                        self.table(None, old, Kind::Del)?
                    }
                    Step::Ins(new) => {
                        let [start, end] = self.added(None);
                        start + &self.contents(page, new.layout.page) + &end
                    }
                    Step::Del(old) => {
                        let words = self.contents(page, old.layout.page);
                        self.removed(&words, None)
                    }
                };
                at += 1;
            } else {
                let next = keep(steps.get(end));
                let (mut gone, mut came) = split(&steps[at..end]);
                // With no paragraph beside them that stays, the last ones share one end.
                let pair = |a: &Block, b: &Block| {
                    !matches!(a.style, Style::Image(_)) && !matches!(b.style, Style::Image(_))
                };
                if !next
                    && let (Some(&old), Some(&new)) = (gone.last(), came.last())
                    && pair(old, new)
                {
                    gone.pop();
                    came.pop();
                    let all = gone.into_iter().map(Step::Del);
                    let all = all.chain(came.into_iter().map(Step::Ins));
                    let all: Vec<_> = all.chain([Step::Keep(old, new)]).collect();
                    steps.splice(at..end, all);
                    continue;
                }
                let mut start = String::new();
                if !came.is_empty() {
                    let [open, close] = self.added(None);
                    match next {
                        true => (start, lead) = (open, close),
                        false => {
                            out += &open;
                            lead = close;
                        }
                    }
                }
                for block in came {
                    let own = [take(&mut start), String::new()];
                    out += &self.paragraph(block, whole(block, Kind::Same), own)?;
                }
                if !next {
                    out += &take(&mut lead);
                }
                if !gone.is_empty() {
                    let mut words = String::new();
                    for block in gone {
                        words += &self.gone(block)?;
                    }
                    match next {
                        true => lead += &self.removed(&(words + "<text:p/>"), None),
                        false => out += &self.removed(&words, None),
                    }
                }
                at = end;
            }
            if out.len() > docx::LIMIT {
                return Err(Error::TooLarge);
            }
        }
        Ok(out)
    }
}

/// What went and what came, each in its order.
fn split<'a>(steps: &[Step<'a, Block>]) -> (Vec<&'a Block>, Vec<&'a Block>) {
    let (mut gone, mut came) = (Vec::new(), Vec::new());
    for step in steps {
        match step {
            Step::Del(b) => gone.push(*b),
            Step::Ins(b) => came.push(*b),
            Step::Keep(..) => {}
        }
    }
    (gone, came)
}

fn frame(picture: &Picture, n: usize, style: &str, kind: &str) -> String {
    format!(
        r#"<draw:frame draw:style-name="{style}" draw:name="Picture {n}" text:anchor-type="as-char" svg:width="{}" svg:height="{}"><draw:image xlink:href="Pictures/{}.{kind}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/><svg:desc>{}</svg:desc></draw:frame>"#,
        size(picture.width),
        size(picture.height),
        &picture.asset[..40],
        escape(&picture.alt)
    )
}

fn kind(file: &[u8]) -> &'static str {
    if file.starts_with(b"\x89PNG") {
        "png"
    } else {
        "jpeg"
    }
}

/// The style of a list. The first one has bullets, the others are those of the numbers.
fn lists(parts: &Parts) -> String {
    let level = |kind: &str, i: usize, attrs: &str, after: &str, left: usize, hang: usize| {
        format!(
            r#"<text:list-level-style-{kind} text:level="{}"{attrs}><style:list-level-properties text:list-level-position-and-space-mode="label-alignment"><style:list-level-label-alignment text:label-followed-by="{after}" fo:text-indent="-{}" fo:margin-left="{}"/></style:list-level-properties></text:list-level-style-{kind}>"#,
            i + 1,
            size(hang as f64),
            size(left as f64)
        )
    };
    let mut out = String::from(r#"<text:list-style style:name="L1">"#);
    for i in 0..4 {
        let sign = if i % 2 == 0 { "•" } else { "◦" };
        let attrs = format!(r#" text:bullet-char="{sign}""#);
        out += &level("bullet", i, &attrs, "listtab", 400 * (i + 1), 360);
    }
    out += "</text:list-style>";
    for (n, list) in parts.lists.iter().enumerate() {
        out += &format!(r#"<text:list-style style:name="L{}">"#, n + 2);
        for i in 0..9 {
            let start = list.starts[i].max(1);
            let (attrs, after, left, hang) = match (list.legal, list.forms[i]) {
                (Some(true), _) if i == 0 => (
                    r#" style:num-format="1" style:num-prefix="Article ""#.to_owned(),
                    "space",
                    0,
                    0,
                ),
                (Some(_), _) => (
                    format!(r#" style:num-format="1" text:display-levels="{}""#, i + 1),
                    if i == 0 { "space" } else { "listtab" },
                    0,
                    0,
                ),
                (None, form) => {
                    let (kind, end) = match form {
                        Some(Form::Letter) => ("a", ")"),
                        Some(Form::Roman) => ("i", ")"),
                        _ => ("1", "."),
                    };
                    let attrs = format!(r#" style:num-format="{kind}" style:num-suffix="{end}""#);
                    (attrs, "listtab", 400 * (i + 1), 360)
                }
            };
            let attrs = format!(r#"{attrs} text:start-value="{start}""#);
            out += &level("number", i, &attrs, after, left, hang);
        }
        out += "</text:list-style>";
    }
    out
}

/// The styles that a person sees in Writer, and the pages. The same measures as in a Word copy.
fn looks(page: &Page) -> String {
    let font = match page.font.as_str() {
        "" => "Times New Roman".to_owned(),
        name => escape(name),
    };
    let text = f64::from(page.text) * 10.0;
    let style = |name: &str, shown: &str, parent: &str, more: &str, para: &str, words: &str| {
        let parent = match parent {
            "" => String::new(),
            parent => format!(r#" style:parent-style-name="{parent}""#),
        };
        format!(
            r#"<style:style style:name="{name}" style:display-name="{shown}" style:family="paragraph"{parent}{more}><style:paragraph-properties{para}/><style:text-properties{words}/></style:style>"#
        )
    };
    let mut out = format!(
        r#"<office:styles><style:default-style style:family="paragraph"><style:paragraph-properties fo:margin-top="6pt" fo:margin-bottom="0pt" fo:line-height="115%" style:tab-stop-distance="35.4pt"/><style:text-properties style:use-window-font-color="true" style:font-name="Text" fo:font-size="{}"/></style:default-style><style:default-style style:family="graphic"/>"#,
        size(text)
    );
    out += r#"<style:style style:name="Standard" style:family="paragraph" style:class="text"/>"#;
    for level in 1..=3u16 {
        out += &style(
            &format!("Heading_20_{level}"),
            &format!("Heading {level}"),
            "Standard",
            &format!(r#" style:next-style-name="Standard" style:default-outline-level="{level}""#),
            &format!(
                r#" fo:keep-with-next="always" fo:margin-top="{}""#,
                size(360 - level * 40)
            ),
            &format!(
                r#" fo:font-weight="bold" fo:font-size="{}""#,
                size((page.text + 18 - level * 4) * 10)
            ),
        );
        let left = size(280 * (level - 1));
        out += &style(
            &format!("Contents_20_{level}"),
            &format!("Contents {level}"),
            "Standard",
            "",
            &format!(r#" fo:margin-top="3pt" fo:margin-left="{left}""#),
            "",
        );
    }
    let grey = r##" fo:color="#55555a" fo:font-size="9pt""##;
    for (name, shown, para, words) in [
        (
            "List_20_Paragraph",
            "List Paragraph",
            r#" fo:margin-top="3pt""#,
            "",
        ),
        (
            "Quotations",
            "Quotations",
            r#" fo:margin-left="28pt" fo:margin-right="28pt""#,
            "",
        ),
        (
            "Footnote",
            "Footnote",
            r#" fo:margin-top="0pt" fo:line-height="100%""#,
            r#" fo:font-size="9pt""#,
        ),
        (
            "Table_20_Contents",
            "Table Contents",
            r#" fo:margin-top="0pt""#,
            "",
        ),
        (
            "Table_20_Heading",
            "Table Heading",
            r#" fo:margin-top="0pt""#,
            r#" fo:font-weight="bold""#,
        ),
    ] {
        out += &style(name, shown, "Standard", "", para, words);
    }
    let [top, right, bottom, left] = page.margins;
    let (w, h) = page.size();
    let width = w - left - right;
    out += &format!(
        r##"<style:style style:name="Page_20_Text" style:display-name="Page Text" style:family="paragraph" style:parent-style-name="Standard"><style:paragraph-properties fo:margin-top="0pt" fo:line-height="100%"><style:tab-stops><style:tab-stop style:position="{}" style:type="center"/><style:tab-stop style:position="{}" style:type="right"/></style:tab-stops></style:paragraph-properties><style:text-properties{grey}/></style:style><style:style style:name="Internet_20_link" style:display-name="Internet link" style:family="text"><style:text-properties fo:color="#255da0" style:text-underline-style="solid"/></style:style><style:style style:name="Visited_20_Internet_20_Link" style:display-name="Visited Internet Link" style:family="text"><style:text-properties fo:color="#255da0" style:text-underline-style="solid"/></style:style><style:style style:name="Source_20_Text" style:display-name="Source Text" style:family="text"><style:text-properties style:font-name="Code"/></style:style><style:style style:name="Graphics" style:family="graphic"/><text:notes-configuration text:note-class="footnote" style:num-format="1" text:start-value="0" text:footnotes-position="page"/></office:styles>"##,
        size(width / 2),
        size(width)
    );
    let mut margins = [top, right, bottom, left];
    let mut areas = String::new();
    let mut master = String::new();
    for (name, texts, pictures, side, gap) in [
        ("header", &page.header, &page.header_pictures, 0, "bottom"),
        ("footer", &page.footer, &page.footer_pictures, 2, "top"),
    ] {
        areas += &format!("<style:{name}-style>");
        if texts.iter().any(|t| !t.is_empty()) || pictures.iter().any(Option::is_some) {
            // It takes its place between its own margin and the text.
            let all = margins[side];
            margins[side] = page.start(side == 2);
            areas += &format!(
                r#"<style:header-footer-properties fo:min-height="{}" fo:margin-{gap}="0pt" style:dynamic-spacing="false"/>"#,
                size(all - margins[side])
            );
            master += &format!(
                r#"<style:{name}><text:p text:style-name="Page_20_Text">{}</text:p></style:{name}>"#,
                around(texts, pictures)
            );
            if page.cover {
                master += &format!(
                    r#"<style:{name}-first><text:p text:style-name="Page_20_Text"/></style:{name}-first>"#
                );
            }
        }
        areas += &format!("</style:{name}-style>");
    }
    let turned = if page.landscape {
        "landscape"
    } else {
        "portrait"
    };
    let sides: String = ["top", "right", "bottom", "left"]
        .iter()
        .zip(margins)
        .map(|(name, n)| format!(r#" fo:margin-{name}="{}""#, size(n)))
        .collect();
    format!(
        r#"<office:document-styles {SPACES}><office:font-face-decls><style:font-face style:name="Text" svg:font-family="'{font}'"/><style:font-face style:name="Code" svg:font-family="'Courier New'" style:font-pitch="fixed"/></office:font-face-decls>{out}<office:automatic-styles><style:style style:name="Mark" style:family="graphic" style:parent-style-name="Graphics"><style:graphic-properties style:vertical-pos="middle" style:vertical-rel="text"/></style:style><style:page-layout style:name="Page"><style:page-layout-properties fo:page-width="{}" fo:page-height="{}" style:print-orientation="{turned}" style:num-format="1"{sides}/>{areas}</style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name="Standard" style:page-layout-name="Page">{master}</style:master-page></office:master-styles></office:document-styles>"#,
        size(w),
        size(h)
    )
}

/// The three places of a header, with their pictures and the numbers of the pages.
fn around(texts: &[String; 3], pictures: &Places) -> String {
    let mut line = String::new();
    for (i, text) in texts.iter().enumerate() {
        let none = pictures[i..].iter().all(Option::is_none);
        if none && texts[i..].iter().all(String::is_empty) {
            break;
        }
        if i > 0 {
            line += "<text:tab/>";
        }
        if let Some(picture) = &pictures[i] {
            let file = picture.bytes.0.as_ref();
            let kind = file.map_or("png", |file| kind(file));
            line += &frame(picture, i + 1, "Mark", kind);
            if !text.is_empty() {
                line += "<text:s/>";
            }
        }
        line += &encode(text)
            .replace(
                "{pages}",
                r#"<text:page-count style:num-format="1">1</text:page-count>"#,
            )
            .replace(
                "{page}",
                r#"<text:page-number text:select-page="current">1</text:page-number>"#,
            );
    }
    line
}

pub fn write(
    blocks: &[Block],
    page: &Page,
    remarks: &[Remark],
    tracking: Option<(&[Block], &Stamp)>,
) -> Result<Option<Vec<u8>>, Error> {
    let tracking = tracking.map(|(old, stamp)| (old, Some(stamp.clone())));
    write_with(blocks, page, remarks, tracking, Revisions::new())
}

/// The text, or a copy that shows what turns an earlier one into it. `None` when nothing does.
pub(crate) fn write_with(
    blocks: &[Block],
    page: &Page,
    remarks: &[Remark],
    tracking: Option<(&[Block], Option<Stamp>)>,
    revisions: Revisions,
) -> Result<Option<Vec<u8>>, Error> {
    let page = &page.fitted();
    let tracked = tracking.is_some();
    let (old, stamp) = tracking.unwrap_or((blocks, None));
    let plain = |b: &Block| {
        let mut b = ready(b, page);
        if matches!(b.style, Style::Object(_)) {
            b.style = Style::Paragraph;
        }
        b
    };
    let old: Vec<_> = old.iter().map(plain).collect();
    let new: Vec<_> = blocks.iter().map(plain).collect();
    let mut writer = Writer::default();
    writer.parts.stamp = stamp;
    writer.parts.revisions = revisions;
    writer.parts.index(&new, page);
    writer.parts.remark(&new, remarks);
    let apart = |b: &Block| matches!(b.style, Style::Table | Style::Contents | Style::Image(_));
    // Cells that are joined another way cannot be shown as a change of their text.
    let joins =
        |b: &Block| -> Vec<Join> { b.rows.iter().flatten().map(|c| c.layout.join).collect() };
    let merged = |b: &Block| joins(b).iter().any(|j| *j != Join::Alone);
    // Every row has as many cells, so a table with another column is another table.
    let wide = |b: &Block| b.rows.first().map(Vec::len);
    let alike = |a: &Block, b: &Block| {
        wide(a) == wide(b)
            && (a.style == b.style || (!apart(a) && !apart(b)))
            && (!(merged(a) || merged(b)) || joins(a) == joins(b))
    };
    let body = {
        let steps = match tracked {
            // Blocks read from a file have no names yet.
            false => new.iter().map(|b| Step::Keep(b, b)).collect(),
            true => steps(&old, &new, |b| b.id.clone(), alike),
        };
        writer.body(steps, page)?
    };
    if !writer.parts.revisions.is_empty() {
        return Err(Error::Unreadable);
    }
    if tracked && writer.changes == 0 {
        return Ok(None);
    }
    let file = package(&body, writer, page)?;
    let check = read_after(&file, None)?;
    let (new, page) = &super::super::export::settled(&new, page);
    let sorted = |list: &[Remark]| {
        let mut list = list.to_vec();
        list.sort_by_key(|r| (r.date.clone(), r.who.clone(), r.text.clone(), r.done));
        list
    };
    // Writer keeps comments where they stand, and not in a list of their own.
    let placed: Vec<_> = (remarks.iter())
        .filter(|r| {
            !r.parent
                .map_or(&r.places, |p| &remarks[p].places)
                .is_empty()
        })
        .map(|r| Remark {
            parent: None,
            places: vec![super::super::Spot {
                line: 0,
                from: 0,
                to: 0,
            }],
            ..r.clone()
        })
        .collect();
    let lines: Vec<_> = leaves(&old).map(Block::bare).collect();
    let good = same(new, &check.blocks)
        && check.page == *page
        && check.rejected == tracked.then_some(lines)
        && heard(&sorted(&placed), &sorted(&check.remarks));
    match good {
        true => Ok(Some(file)),
        false => Err(Error::Unreadable),
    }
}

fn package(body: &str, mut writer: Writer, page: &Page) -> Result<Vec<u8>, Error> {
    for picture in page.pictures() {
        let file = picture.bytes.0.clone().ok_or(Error::Unreadable)?;
        writer.parts.pictures.insert(picture.asset.clone(), file);
    }
    let mut fonts: String = writer
        .fonts
        .iter()
        .map(|(name, id)| {
            format!(
                r#"<style:font-face style:name="{id}" svg:font-family="'{}'"/>"#,
                escape(name)
            )
        })
        .collect();
    fonts += r#"<style:font-face style:name="Code" svg:font-family="'Courier New'" style:font-pitch="fixed"/>"#;
    let looks: String = writer
        .looks
        .iter()
        .map(|(own, name)| format!(r#"<style:style style:name="{name}" {own}</style:style>"#))
        .collect();
    let regions = match writer.regions.is_empty() {
        true => String::new(),
        false => format!(
            "<text:tracked-changes>{}</text:tracked-changes>",
            writer.regions
        ),
    };
    let content = format!(
        r#"<office:document-content {SPACES}><office:font-face-decls>{fonts}</office:font-face-decls><office:automatic-styles>{looks}{}</office:automatic-styles><office:body><office:text>{regions}{body}</office:text></office:body></office:document-content>"#,
        lists(&writer.parts)
    );
    let entry = |path: &str, kind: &str| {
        format!(
            r#"<manifest:file-entry manifest:full-path="{path}" manifest:media-type="{kind}"/>"#
        )
    };
    let mut list =
        entry("/", MIME) + &entry("content.xml", "text/xml") + &entry("styles.xml", "text/xml");
    let mut files = vec![
        ("mimetype".to_owned(), MIME.as_bytes().to_vec()),
        ("content.xml".into(), content.into_bytes()),
        ("styles.xml".into(), self::looks(page).into_bytes()),
    ];
    for (name, data) in &writer.parts.pictures {
        let kind = kind(data);
        let path = format!("Pictures/{}.{kind}", &name[..40]);
        list += &entry(&path, &format!("image/{kind}"));
        files.push((path, data.to_vec()));
    }
    let manifest = format!(
        r#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3">{list}</manifest:manifest>"#
    );
    files.push(("META-INF/manifest.xml".into(), manifest.into_bytes()));
    let mut zip = Archive::default();
    for (path, data) in files {
        zip.add(&path, &data)?;
    }
    zip.finish()
}
