//! The text of a Word document with its structure: headings, lists, tables, emphasis, links and
//! footnotes. Whatever else it holds is named, so that the person can be told what is missing.
use super::{Error, export::Stamp, zip::Package};
use crate::document::{
    Align, BREAK, Block, HIGHLIGHTS, Layout, Mark, Marks, NOTE, Page, Style, leaves,
};
use roxmltree::{Document, Node, ParsingOptions};
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

/// The largest file accepted, pictures included.
pub const LIMIT: usize = 20 << 20;
/// Real documents stay far below, even with tables inside tables.
const DEPTH: usize = 250;
/// Text and cells that a short file could ask to repeat without end.
const REPEATED: usize = 8 << 20;

/// What the file holds that is not kept, or not as it was. The interface has a sentence for each name.
pub type Found = BTreeSet<&'static str>;

pub struct Word {
    /// The document as if every tracked change were accepted. Blocks have no ID yet.
    pub blocks: Vec<Block>,
    pub page: Page,
    /// The text of each paragraph, item and cell of `blocks`, without footnotes.
    pub lines: Vec<String>,
    /// The text as if every one were rejected. Only when the file has some.
    pub rejected: Option<Vec<String>>,
    pub found: Found,
}

const MAIN: [&str; 2] = [
    "http://schemas.openxmlformats.org/wordprocessingml/2006/main",
    "http://purl.oclc.org/ooxml/wordprocessingml/main",
];

/// The name of a Word element, or of another kind that matters here.
fn name<'a>(node: Node<'a, '_>) -> &'a str {
    let space = node.tag_name().namespace().unwrap_or_default();
    match node.tag_name().name() {
        name if MAIN.contains(&space) => name,
        "AlternateContent" => "AlternateContent",
        "oMath" | "oMathPara" => "oMath",
        _ => "",
    }
}

fn child<'a, 'i>(node: Node<'a, 'i>, wanted: &str) -> Option<Node<'a, 'i>> {
    node.children().find(|n| name(*n) == wanted)
}

fn value<'a>(node: Node<'a, '_>, wanted: &str) -> Option<&'a str> {
    let found = node.attributes().find(|a| a.name() == wanted);
    found.map(|a| a.value())
}

/// A switch such as `<w:vanish/>`, which can also be written as turned off.
fn on(node: Option<Node>) -> bool {
    node.is_some_and(|n| !matches!(value(n, "val"), Some("0" | "false" | "off")))
}

fn text(bytes: Vec<u8>) -> Result<String, Error> {
    let wide = |bytes: &[u8], read: fn([u8; 2]) -> u16| {
        let units: Vec<_> = bytes.chunks_exact(2).map(|c| read([c[0], c[1]])).collect();
        String::from_utf16(&units).map_err(|_| Error::Unreadable)
    };
    match &bytes[..] {
        [0xff, 0xfe, rest @ ..] => wide(rest, u16::from_le_bytes),
        [0xfe, 0xff, rest @ ..] => wide(rest, u16::from_be_bytes),
        [0xef, 0xbb, 0xbf, rest @ ..] => {
            String::from_utf8(rest.to_vec()).map_err(|_| Error::Unreadable)
        }
        _ => String::from_utf8(bytes).map_err(|_| Error::Unreadable),
    }
}

/// The reader below calls itself for each level, so it must not run out of stack.
fn too_deep(document: &Document) -> bool {
    // A node always comes after its parent.
    let mut depths: Vec<usize> = Vec::new();
    document.root().descendants().any(|node| {
        let depth = node.parent().map_or(0, |p| depths[p.id().get_usize()] + 1);
        depths.push(depth);
        depth > DEPTH
    })
}

/// Document types and entities are refused by the parser.
fn parse(xml: &str) -> Result<Document<'_>, Error> {
    let options = ParsingOptions {
        nodes_limit: 4_000_000,
        ..ParsingOptions::default()
    };
    let document = Document::parse_with_options(xml, options).map_err(|e| match e {
        roxmltree::Error::NodesLimitReached => Error::TooLarge,
        _ => Error::Unreadable,
    })?;
    match too_deep(&document) {
        true => Err(Error::Unreadable),
        false => Ok(document),
    }
}

/// What a relationship file names: the kind, the target and whether it is outside the package.
struct Link {
    id: String,
    kind: String,
    to: String,
    outside: bool,
}

fn links(package: &Package, path: &str) -> Result<Vec<Link>, Error> {
    let Some(bytes) = package.get(path)? else {
        return Ok(Vec::new());
    };
    let xml = text(bytes)?;
    let links = parse(&xml)?;
    let read = |n: Node| {
        Some(Link {
            id: value(n, "Id").unwrap_or_default().to_owned(),
            kind: value(n, "Type")?.rsplit('/').next()?.to_owned(),
            to: value(n, "Target")?.to_owned(),
            outside: value(n, "TargetMode") == Some("External"),
        })
    };
    Ok(links.root_element().children().filter_map(read).collect())
}

/// The path of a part named in `folder`.
fn inside(folder: &str, to: &str) -> String {
    match to.strip_prefix('/') {
        Some(path) => path.to_owned(),
        None if folder.is_empty() => to.to_owned(),
        None => format!("{folder}/{to}"),
    }
}

/// Emphasis that a style or a run sets, or takes away.
#[derive(Clone, Copy, Default)]
struct Look {
    /// Bold, italic, underlined, struck.
    on: [Option<bool>; 4],
    /// These say `Some(None)` where they take away what a style sets.
    color: Option<Option<u32>>,
    highlight: Option<Option<&'static str>>,
    raised: Option<Option<bool>>,
    size: Option<u16>,
}

impl Look {
    fn read(properties: Option<Node>) -> Self {
        let Some(p) = properties else {
            return Self::default();
        };
        let switch = |name: &str| child(p, name).map(|n| on(Some(n)));
        let get = |name: &str| child(p, name).and_then(|n| value(n, "val"));
        let line = child(p, "u").map(|n| !matches!(value(n, "val"), Some("none")));
        Self {
            on: [
                switch("b"),
                switch("i"),
                line,
                switch("strike").or(switch("dstrike")),
            ],
            // Black is the colour of any text, whether it is said or not.
            color: get("color").map(|hex| {
                let color = u32::from_str_radix(hex, 16).ok();
                color.filter(|n| hex.len() == 6 && *n > 0)
            }),
            highlight: get("highlight").map(|n| HIGHLIGHTS.into_iter().find(|h| *h == n)),
            raised: get("vertAlign").map(|to| match to {
                "superscript" => Some(true),
                "subscript" => Some(false),
                _ => None,
            }),
            size: get("sz")
                .and_then(|n| n.parse().ok())
                .filter(|n| (2..=400).contains(n)),
        }
    }

    /// What a paragraph style says of all its text is the look of that style, and not of words.
    fn plain(self) -> Self {
        Self {
            on: self.on,
            ..Self::default()
        }
    }

    /// This look, then whatever it leaves open.
    fn over(self, below: Self) -> Self {
        let mut on = self.on;
        for (on, below) in on.iter_mut().zip(below.on) {
            *on = on.or(below);
        }
        Self {
            on,
            color: self.color.or(below.color),
            highlight: self.highlight.or(below.highlight),
            raised: self.raised.or(below.raised),
            size: self.size.or(below.size),
        }
    }
}

/// A list, and the level in it.
type Place = (Option<String>, Option<usize>);

fn place(properties: Option<Node>) -> Option<Place> {
    let n = child(properties?, "numPr")?;
    let get = |name| child(n, name).and_then(|n| value(n, "val"));
    let level = get("ilvl").and_then(|n| n.parse().ok());
    Some((get("numId").map(str::to_owned), level))
}

/// What a named style says, once the styles it is based on are applied.
#[derive(Clone, Default)]
struct Named {
    above: Option<String>,
    heading: Option<u64>,
    /// Said by the style itself and not by the one below: a body text style can cancel it.
    quote: bool,
    list: Option<Place>,
    align: Option<Align>,
    look: Look,
}

fn align(properties: Option<Node>) -> Option<Align> {
    let to = child(properties?, "jc").and_then(|n| value(n, "val"))?;
    Some(match to {
        "center" => Align::Center,
        "right" | "end" => Align::End,
        "both" | "distribute" => Align::Justify,
        _ => Align::Start,
    })
}

fn outline(properties: Option<Node>) -> Option<u64> {
    let level = child(properties?, "outlineLvl").and_then(|n| value(n, "val"))?;
    level.parse().ok()
}

#[derive(Default)]
struct Styles {
    named: BTreeMap<String, Named>,
    /// The style of paragraphs that name none.
    usual: Option<String>,
}

impl Styles {
    fn read(xml: &str) -> Result<Self, Error> {
        let document = parse(xml)?;
        let mut out = Self::default();
        for style in document.root_element().children() {
            let Some(id) = value(style, "styleId") else {
                continue;
            };
            let properties = child(style, "pPr");
            // The built-in names are in English in every language of Word.
            let called = child(style, "name").and_then(|n| value(n, "val"));
            let called = called.unwrap_or_default().to_lowercase();
            let level = called.strip_prefix("heading ").and_then(|n| n.parse().ok());
            let level: Option<u64> = level.map(|n: u64| n.saturating_sub(1));
            let heading = match called.as_str() {
                "title" => Some(0),
                _ => outline(properties).or(level),
            };
            let kind = value(style, "type");
            if kind == Some("paragraph") && matches!(value(style, "default"), Some("1" | "true")) {
                out.usual = Some(id.to_owned());
            }
            let named = Named {
                above: (child(style, "basedOn").and_then(|n| value(n, "val"))).map(str::to_owned),
                heading,
                quote: matches!(called.as_str(), "quote" | "intense quote"),
                list: place(properties),
                align: align(properties),
                look: Look::read(child(style, "rPr")),
            };
            out.named.insert(id.to_owned(), named);
        }
        Ok(out)
    }

    fn get(&self, id: Option<&str>) -> Named {
        let mut out = Named::default();
        let mut next = id.map(str::to_owned);
        // Real chains are short. The limit also stops a circle.
        for _ in 0..12 {
            let Some(style) = next.and_then(|id| self.named.get(&id)) else {
                break;
            };
            out.heading = out.heading.or(style.heading);
            out.quote |= style.quote;
            out.align = out.align.or(style.align);
            out.look = out.look.over(style.look);
            out.list = match (out.list, &style.list) {
                (Some((list, level)), Some(below)) => {
                    Some((list.or(below.0.clone()), level.or(below.1)))
                }
                (own, below) => own.or(below.clone()),
            };
            next = style.above.clone();
        }
        out
    }
}

/// How each level of each list is numbered: with bullets or not, and with which words.
#[derive(Default)]
struct Lists(BTreeMap<String, Rc<Levels>>);

type Levels = BTreeMap<usize, (bool, String)>;

impl Lists {
    fn read(xml: &str) -> Result<Self, Error> {
        let document = parse(xml)?;
        let mut shapes = BTreeMap::new();
        let mut out = BTreeMap::new();
        for node in document.root_element().children() {
            let get = |node, name| child(node, name).and_then(|n| value(n, "val"));
            match name(node) {
                "abstractNum" => {
                    let levels = node.children().filter(|n| name(*n) == "lvl");
                    let levels = levels.filter_map(|n| {
                        let words = get(n, "lvlText").unwrap_or_default().to_owned();
                        let bullet = get(n, "numFmt") == Some("bullet");
                        Some((value(n, "ilvl")?.parse().ok()?, (bullet, words)))
                    });
                    let id = value(node, "abstractNumId").unwrap_or_default();
                    shapes.insert(id, Rc::new(levels.collect::<Levels>()));
                }
                // The definitions always come first.
                "num" => {
                    let shape = get(node, "abstractNumId").and_then(|id| shapes.get(id));
                    let id = value(node, "numId").unwrap_or_default();
                    out.insert(id.to_owned(), shape.cloned().unwrap_or_default());
                }
                _ => {}
            }
        }
        Ok(Self(out))
    }
}

/// Everything in the package that the text refers to.
#[derive(Default)]
struct Parts {
    styles: Styles,
    lists: Lists,
    /// Where links lead, by their number in the main part.
    links: BTreeMap<String, Mark>,
}

/// Rows and cells can be wrapped in the same things as paragraphs.
fn gather<'n>(parent: Node<'n, 'n>, wanted: &str, out: &mut Vec<Node<'n, 'n>>) {
    for node in parent.children() {
        match name(node) {
            kind if kind == wanted => out.push(node),
            "sdt" => {
                if let Some(content) = child(node, "sdtContent") {
                    gather(content, wanted, out);
                }
            }
            "customXml" => gather(node, wanted, out),
            _ => {}
        }
    }
}

struct Reader<'a> {
    accept: bool,
    /// Changes of this author and time are part of the text already.
    settled: Option<&'a Stamp>,
    parts: &'a Parts,
    /// Footnotes and endnotes by kind and number, already read.
    notes: &'a BTreeMap<(&'static str, String), Block>,
    blocks: Vec<Block>,
    text: String,
    marks: Marks,
    held: Vec<Block>,
    /// The end of the last paragraph was itself added or deleted, so the next one continues it.
    joined: bool,
    /// The style of the paragraph being read, and the look of its text.
    style: Style,
    layout: Layout,
    look: Look,
    link: Option<Mark>,
    /// Where a page break stands in the text of the paragraph.
    broken: Option<usize>,
    /// The next paragraph starts a new page.
    turned: bool,
    tracked: bool,
    found: Found,
    repeated: usize,
}

impl<'a> Reader<'a> {
    fn new(
        accept: bool,
        settled: Option<&'a Stamp>,
        parts: &'a Parts,
        notes: &'a BTreeMap<(&'static str, String), Block>,
    ) -> Self {
        Self {
            accept,
            settled,
            parts,
            notes,
            blocks: Vec::new(),
            text: String::new(),
            marks: Marks::new(),
            held: Vec::new(),
            joined: false,
            style: Style::Paragraph,
            layout: Layout::default(),
            look: Look::default(),
            link: None,
            broken: None,
            turned: false,
            tracked: false,
            found: Found::new(),
            repeated: 0,
        }
    }

    /// Whether there is room to repeat this much.
    fn room(&mut self, size: usize) -> bool {
        self.repeated = self.repeated.saturating_add(size);
        self.repeated <= REPEATED
    }

    /// Whether the content of a tracked change belongs to this reading.
    fn shown(&mut self, node: Node) -> bool {
        let added = matches!(name(node), "ins" | "moveTo" | "cellIns");
        let settled = self.settled.is_some_and(|s| {
            value(node, "author") == Some(&s.who) && value(node, "date") == Some(&s.date)
        });
        if settled {
            return added;
        }
        self.tracked = true;
        added == self.accept
    }

    /// Whether these properties say that the thing they describe is not in this reading.
    fn hidden(&mut self, properties: Option<Node>) -> bool {
        let marks = properties.into_iter().flat_map(|p| p.children());
        let mut hidden = false;
        for mark in marks {
            let kind = name(mark);
            if matches!(
                kind,
                "ins" | "del" | "moveFrom" | "moveTo" | "cellIns" | "cellDel"
            ) {
                hidden |= !self.shown(mark);
            }
            if kind == "cellMerge" {
                self.found.insert("format");
            }
        }
        hidden
    }

    fn formatting(&mut self, properties: Option<Node>) {
        let changed = |p: Node| p.children().any(|n| name(n).ends_with("PrChange"));
        if properties.is_some_and(changed) {
            self.found.insert("format");
        }
    }

    fn end(&mut self) {
        let text = std::mem::take(&mut self.text);
        let marks = std::mem::take(&mut self.marks);
        let held = std::mem::take(&mut self.held);
        let style = std::mem::replace(&mut self.style, Style::Paragraph);
        let mut layout = std::mem::take(&mut self.layout);
        layout.page |= std::mem::take(&mut self.turned);
        match self.broken.take() {
            Some(0) if !text.is_empty() => layout.page = true,
            Some(at) => {
                // In the middle of a paragraph, it moves to the next one.
                if at < text.len() {
                    self.found.insert("breaks");
                }
                self.turned = true;
            }
            None => {}
        }
        let mut block = Block::found(style, text, &marks, held);
        block.layout = layout;
        self.blocks.push(block);
        self.joined = false;
    }

    /// Nothing follows a joined paragraph here, so what it holds stands alone.
    fn close(&mut self) {
        if self.joined && !self.text.is_empty() {
            self.end();
        }
        self.joined = false;
    }

    fn write(&mut self, text: &str, look: Look) {
        let mut with = BTreeSet::new();
        let kinds = [Mark::Strong, Mark::Em, Mark::Underline, Mark::Strike];
        for (mark, on) in kinds.into_iter().zip(look.on) {
            // A link is underlined already, and a heading has a look of its own.
            let own = match mark {
                Mark::Underline => self.link.is_some(),
                Mark::Strong => matches!(self.style, Style::Heading { .. }),
                _ => false,
            };
            if on == Some(true) && !own {
                with.insert(mark);
            }
        }
        // The usual colours of links say nothing more than the link.
        let usual = [0x255da0, 0x0563c1, 0x0000ff, 0x467886];
        let color = look.color.flatten();
        let color = color.filter(|n| self.link.is_none() || !usual.contains(n));
        with.extend(color.map(|n| Mark::Color(format!("#{n:06x}"))));
        with.extend((look.highlight.flatten()).map(|name| Mark::Highlight(name.to_owned())));
        let raised = |up| if up { Mark::Super } else { Mark::Sub };
        with.extend(look.raised.flatten().map(raised));
        with.extend(look.size.map(Mark::Size));
        with.extend(self.link.clone());
        self.marks.extend(text.chars().map(|_| with.clone()));
        self.text
            .extend(text.chars().map(|c| if c == NOTE { '\u{fffd}' } else { c }));
    }

    fn body(&mut self, parent: Node) {
        for node in parent.children() {
            match name(node) {
                "p" => self.paragraph(node),
                "tbl" => {
                    self.close();
                    self.table(node);
                }
                "ins" | "del" | "moveFrom" | "moveTo" => {
                    if self.shown(node) {
                        self.body(node);
                    }
                }
                "sdt" => {
                    if let Some(content) = child(node, "sdtContent") {
                        self.body(content);
                    }
                }
                "customXml" | "smartTag" => self.body(node),
                "AlternateContent" => {
                    if let Some(first) = node.children().find(Node::is_element) {
                        self.body(first);
                    }
                }
                "altChunk" => drop(self.found.insert("objects")),
                "oMath" => drop(self.found.insert("equations")),
                "sectPr" => self.formatting(Some(node)),
                _ => {}
            }
        }
    }

    fn table(&mut self, node: Node) {
        self.formatting(child(node, "tblPr"));
        if std::mem::take(&mut self.turned) {
            self.found.insert("breaks");
        }
        let mut rows = Vec::new();
        gather(node, "tr", &mut rows);
        let mut table = Block::found(Style::Table, String::new(), &Marks::new(), Vec::new());
        for row in rows {
            let properties = child(row, "trPr");
            self.formatting(properties);
            if self.hidden(properties) {
                continue;
            }
            let get = |name| {
                let skipped = child(properties?, name).and_then(|n| value(n, "val"))?;
                skipped.parse::<usize>().ok()
            };
            let style = Style::Cell {
                header: on(properties.and_then(|p| child(p, "tblHeader"))),
            };
            let blank = || Block::found(style.clone(), String::new(), &Marks::new(), Vec::new());
            let mut cells = vec![blank(); get("gridBefore").unwrap_or_default().min(63)];
            let mut found = Vec::new();
            gather(row, "tc", &mut found);
            for cell in found {
                let properties = child(cell, "tcPr");
                self.formatting(properties);
                if self.hidden(properties) {
                    continue;
                }
                let above = std::mem::take(&mut self.blocks);
                self.body(cell);
                self.close();
                let inner = std::mem::replace(&mut self.blocks, above);
                cells.push(self.cell(style.clone(), &inner));
                let span = properties.and_then(|p| child(p, "gridSpan"));
                let span = span.and_then(|n| value(n, "val")?.parse::<usize>().ok());
                // Word itself stops at 63 columns.
                let more = span.unwrap_or(1).clamp(1, 63) - 1;
                let merged = properties.is_some_and(|p| child(p, "vMerge").is_some());
                if more > 0 || merged {
                    self.found.insert("merged");
                }
                if self.room(more * 64) {
                    cells.extend((0..more).map(|_| blank()));
                }
            }
            if !cells.is_empty() {
                table.rows.push(cells);
            }
        }
        let wide = table.rows.iter().map(Vec::len).max().unwrap_or_default();
        let blanks: usize = table.rows.iter().map(|row| wide - row.len()).sum();
        if !self.room(blanks.saturating_mul(64)) {
            return;
        }
        for row in &mut table.rows {
            let last = Block::found(
                row[0].style.clone(),
                String::new(),
                &Marks::new(),
                Vec::new(),
            );
            row.resize(wide, last);
        }
        if !table.rows.is_empty() {
            self.blocks.push(table);
        }
    }

    /// A cell is one text. Its paragraphs become lines of it.
    fn cell(&mut self, style: Style, inner: &[Block]) -> Block {
        if inner.iter().any(|b| b.style == Style::Table) {
            self.found.insert("merged");
        }
        let (mut text, mut marks, mut notes) = (String::new(), Marks::new(), Vec::new());
        for (i, block) in leaves(inner).enumerate() {
            if i > 0 {
                text.push(BREAK);
                marks.push(BTreeSet::new());
            }
            text += &block.text;
            marks.extend(block.marks());
            notes.extend(block.notes.iter().cloned());
        }
        let mut first = leaves(inner).map(|b| b.layout.align);
        let align = first.next().unwrap_or_default();
        let mut cell = Block::found(style, text, &marks, notes);
        if cell.style != Style::Note && first.all(|other| other == align) {
            cell.layout.align = align;
        }
        cell
    }

    /// The style of a paragraph, and the look of its text.
    fn styled(&mut self, properties: Option<Node>) -> (Style, Look) {
        let own = properties.and_then(|p| child(p, "pStyle"));
        let id = own.and_then(|n| value(n, "val"));
        let named = (self.parts.styles).get(id.or(self.parts.styles.usual.as_deref()));
        let (mut list, mut level) = named.list.unwrap_or_default();
        if let Some(direct) = place(properties) {
            (list, level) = (direct.0.or(list), direct.1.or(level));
        }
        let at = level.unwrap_or_default();
        // List 0 takes a paragraph out of the list of its style.
        let list = list.filter(|id| id != "0").map(|id| {
            let levels = self.parts.lists.0.get(&id);
            levels.and_then(|l| l.get(&at)).cloned().unwrap_or_default()
        });
        // Level 9 stands for body text.
        let heading = outline(properties).or(named.heading).filter(|n| *n < 9);
        let style = if let Some(level) = heading {
            let article = |(_, words): &(bool, String)| words.to_lowercase().starts_with("article");
            let numbered = list.as_ref().is_some_and(article);
            if list.is_some() && !numbered {
                self.found.insert("numbering");
            }
            Style::Heading {
                level: level.min(2) + 1,
                numbered,
            }
        } else if let Some((bullet, _)) = list {
            if !bullet {
                self.found.insert("numbering");
            }
            Style::Item {
                level: at.min(3) as u64 + 1,
                ordered: !bullet,
            }
        } else if named.quote {
            Style::Quote
        } else {
            Style::Paragraph
        };
        self.layout = Layout {
            align: align(properties).or(named.align).unwrap_or_default(),
            page: on(properties.and_then(|p| child(p, "pageBreakBefore"))),
        };
        (style, named.look.plain())
    }

    fn paragraph(&mut self, node: Node) {
        let properties = child(node, "pPr");
        let mark = properties.and_then(|p| child(p, "rPr"));
        if let Some(section) = properties.and_then(|p| child(p, "sectPr")) {
            self.formatting(Some(section));
        }
        self.formatting(properties);
        self.formatting(mark);
        // Of paragraphs that were joined, the last one gives the style, as in Word.
        (self.style, self.look) = self.styled(properties);
        self.inline(node, self.look);
        match self.hidden(mark) {
            true => self.joined = true,
            false => self.end(),
        }
    }

    fn inline(&mut self, parent: Node, look: Look) {
        for node in parent.children() {
            match name(node) {
                "pPr" | "rPr" => {}
                "r" => {
                    let properties = child(node, "rPr");
                    self.formatting(properties);
                    if on(properties.and_then(|p| child(p, "vanish"))) {
                        self.found.insert("hidden");
                    }
                    let style = properties.and_then(|p| child(p, "rStyle"));
                    let named = style.and_then(|n| value(n, "val"));
                    let named = named.map(|id| self.parts.styles.get(Some(id)).look);
                    let look = named.unwrap_or_default().over(look);
                    self.inline(node, Look::read(properties).over(look));
                }
                "t" | "delText" => {
                    let written = node.text().unwrap_or_default();
                    let written = written.replace(['\n', '\r'], " ");
                    // Word drops the spaces around a text that does not ask to keep them.
                    let space = ("http://www.w3.org/XML/1998/namespace", "space");
                    let keep = node.ancestors().find_map(|n| n.attribute(space));
                    let written = match keep {
                        Some("preserve") => &written,
                        _ => written.trim_matches([' ', '\t']),
                    };
                    self.write(written, look);
                }
                "tab" | "ptab" => self.write("\t", look),
                "noBreakHyphen" => self.write("\u{2011}", look),
                "softHyphen" => self.write("\u{ad}", look),
                "cr" => self.write("\u{2028}", Look::default()),
                // The others start a page or a column.
                "br" if matches!(value(node, "type"), None | Some("textWrapping")) => {
                    self.write("\u{2028}", Look::default());
                }
                "br" if value(node, "type") == Some("page") => {
                    self.broken.get_or_insert(self.text.len());
                }
                "sym" => {
                    let code = value(node, "char").and_then(|c| u32::from_str_radix(c, 16).ok());
                    let symbol = code.and_then(char::from_u32).filter(|c| {
                        // Symbol fonts give private numbers to their pictures.
                        !c.is_control() && !('\u{e000}'..='\u{f8ff}').contains(c)
                    });
                    if symbol.is_none() {
                        self.found.insert("symbols");
                    }
                    self.write(&symbol.unwrap_or('\u{fffd}').to_string(), look);
                }
                "ins" | "del" | "moveFrom" | "moveTo" => {
                    if self.shown(node) {
                        self.inline(node, look);
                    }
                }
                "sdt" => {
                    if let Some(content) = child(node, "sdtContent") {
                        self.inline(content, look);
                    }
                }
                "ruby" => {
                    if let Some(base) = child(node, "rubyBase") {
                        self.inline(base, look);
                    }
                }
                "AlternateContent" => {
                    if let Some(first) = node.children().find(Node::is_element) {
                        self.inline(first, look);
                    }
                }
                "hyperlink" => {
                    let to = value(node, "id").and_then(|id| self.parts.links.get(id));
                    let above = std::mem::replace(&mut self.link, to.cloned());
                    self.inline(node, look);
                    self.link = above;
                }
                "smartTag" | "customXml" | "dir" | "bdo" => self.inline(node, look),
                "fldSimple" => {
                    self.found.insert("fields");
                    self.inline(node, look);
                }
                "instrText" | "delInstrText" => drop(self.found.insert("fields")),
                "footnoteReference" => self.note("footnote", node),
                "endnoteReference" => self.note("endnote", node),
                "commentReference" => drop(self.found.insert("comments")),
                "drawing" | "pict" => {
                    let boxed = node.descendants().any(|n| name(n) == "txbxContent");
                    let kind = if boxed { "boxes" } else { "images" };
                    self.found.insert(kind);
                }
                "object" | "control" | "contentPart" | "subDoc" => {
                    self.found.insert("objects");
                }
                "oMath" => drop(self.found.insert("equations")),
                _ => {}
            }
        }
    }

    fn note(&mut self, kind: &'static str, node: Node) {
        self.found.insert("notes");
        let id = value(node, "id").unwrap_or_default().to_owned();
        if let Some(body) = self.notes.get(&(kind, id)) {
            if self.room(body.text.len()) {
                self.held.push(body.clone());
                self.text.push(NOTE);
                self.marks.push(BTreeSet::new());
            }
        } else {
            self.found.insert("lost");
        }
    }
}

/// The size that nearly all words name, if there is one: it says nothing of any of them.
fn usual_size(blocks: &[Block]) -> Option<Mark> {
    let mut sizes: BTreeMap<Mark, usize> = BTreeMap::new();
    let mut all = 0;
    for block in leaves(blocks) {
        for (c, marks) in block.text.chars().zip(block.marks()) {
            if c.is_whitespace() || matches!(block.style, Style::Heading { .. }) {
                continue;
            }
            all += 1;
            let size = marks.into_iter().find(|m| matches!(m, Mark::Size(_)));
            *size.map_or(&mut 0, |m| sizes.entry(m).or_default()) += 1;
        }
    }
    let found = sizes.into_iter().max_by_key(|(_, count)| *count)?;
    (found.1 * 10 >= all * 9).then_some(found.0)
}

/// The footnotes or endnotes of a document, by their number.
fn notes(
    xml: &str,
    kind: &'static str,
    parts: &Parts,
    accept: bool,
    settled: Option<&Stamp>,
    out: &mut BTreeMap<(&'static str, String), Block>,
) -> Result<bool, Error> {
    let document = parse(xml)?;
    let mut tracked = false;
    let none = BTreeMap::new();
    for node in document.root_element().children() {
        // The others are the lines drawn above the notes.
        if name(node) != kind || value(node, "type").is_some_and(|t| t != "normal") {
            continue;
        }
        let mut reader = Reader::new(accept, settled, parts, &none);
        reader.body(node);
        reader.close();
        tracked |= reader.tracked;
        let blocks = std::mem::take(&mut reader.blocks);
        let body = reader.cell(Style::Note, &blocks);
        // Word puts a space between the number and the text.
        let skipped = body
            .text
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .count();
        let text = body.text.chars().skip(skipped).collect();
        let body = Block::found(
            Style::Note,
            text,
            &body.marks()[skipped..].to_vec(),
            Vec::new(),
        );
        out.insert(
            (kind, value(node, "id").unwrap_or_default().to_owned()),
            body,
        );
    }
    Ok(tracked)
}

/// The words of a header or a footer, in its three places. What cannot be kept is reported.
fn around(xml: &str, found: &mut Found) -> Result<[String; 3], Error> {
    /// The place, the texts, and the field being read with whether its result follows.
    struct Words<'a> {
        at: usize,
        texts: [String; 3],
        field: Option<(String, bool)>,
        found: &'a mut Found,
    }
    impl Words<'_> {
        fn number(&mut self, instruction: &str) {
            match instruction.split_whitespace().next() {
                Some("PAGE") => self.texts[self.at] += "{page}",
                Some("NUMPAGES" | "SECTIONPAGES") => self.texts[self.at] += "{pages}",
                _ => drop(self.found.insert("headers")),
            }
        }
        fn read(&mut self, parent: Node) {
            for node in parent.children().filter(Node::is_element) {
                match name(node) {
                    "t" if self.field.is_none() => {
                        let text = node.text().unwrap_or_default();
                        let kept = text.chars().filter(|c| !c.is_control());
                        self.texts[self.at].extend(kept);
                    }
                    "instrText" => {
                        if let Some((instruction, false)) = &mut self.field {
                            *instruction += node.text().unwrap_or_default();
                        }
                    }
                    "fldChar" => match value(node, "fldCharType") {
                        Some("begin") => self.field = Some((String::new(), false)),
                        Some("separate") => {
                            if let Some(field) = &mut self.field {
                                field.1 = true;
                            }
                        }
                        _ => {
                            if let Some((instruction, _)) = self.field.take() {
                                self.number(&instruction);
                            }
                        }
                    },
                    "fldSimple" => {
                        let instruction = value(node, "instr").unwrap_or_default();
                        self.number(instruction);
                    }
                    "tab" if name(parent) == "r" => match self.at {
                        2 => drop(self.found.insert("headers")),
                        _ => self.at += 1,
                    },
                    "ptab" => {
                        self.at = match value(node, "alignment") {
                            Some("center") => 1,
                            Some("right") => 2,
                            _ => 0,
                        }
                    }
                    "rPr" => {
                        let plain = ["rStyle", "sz", "szCs", "lang", "noProof", "rFonts"];
                        let mut inner = node.children().filter(Node::is_element);
                        if inner.any(|n| !plain.contains(&name(n))) {
                            self.found.insert("headers");
                        }
                    }
                    "tbl" | "drawing" | "pict" | "object" | "br" => {
                        self.found.insert("headers");
                    }
                    "del" | "moveFrom" | "pPr" | "t" => {}
                    _ => self.read(node),
                }
            }
        }
    }
    let document = parse(xml)?;
    let mut paragraphs = Vec::new();
    gather(document.root_element(), "p", &mut paragraphs);
    let mut out: Option<[String; 3]> = None;
    for paragraph in paragraphs {
        let start = match align(child(paragraph, "pPr")) {
            Some(Align::Center) => 1,
            Some(Align::End) => 2,
            _ => 0,
        };
        let mut words = Words {
            at: start,
            texts: Default::default(),
            field: None,
            found: &mut *found,
        };
        words.read(paragraph);
        let texts = words.texts.map(|text| {
            let text = text.trim();
            text.chars().take(200).collect::<String>()
        });
        if texts.iter().all(String::is_empty) {
            continue;
        }
        match &mut out {
            None => out = Some(texts),
            // More lines than one do not fit. Those that use another place can stay.
            Some(out) => {
                for (old, new) in out.iter_mut().zip(texts) {
                    if old.is_empty() {
                        *old = new;
                    } else if !new.is_empty() {
                        found.insert("headers");
                    }
                }
            }
        }
    }
    if name(document.root_element()) != "hdr" && name(document.root_element()) != "ftr" {
        found.insert("headers");
    }
    Ok(out.unwrap_or_default())
}

/// The setup of the pages. DocGit has one for the whole document.
fn setup(
    body: Node,
    load: &impl Fn(&str) -> Result<Option<String>, Error>,
    found: &mut Found,
) -> Result<Page, Error> {
    let mut sections = Vec::new();
    for node in body.children() {
        match name(node) {
            "sectPr" => sections.push(node),
            "p" => {
                let section = child(node, "pPr").and_then(|p| child(p, "sectPr"));
                sections.extend(section);
            }
            _ => {}
        }
    }
    let mut page = Page::default();
    let mut sizes = BTreeSet::new();
    // A section without a header of its own has that of the one before.
    let mut parts: BTreeMap<(&str, &str), &str> = BTreeMap::new();
    for section in &sections {
        let number = |node: &str, key: &str| -> Option<u16> {
            let number = value(child(*section, node)?, key)?.trim_start_matches('-');
            Some(number.parse::<f64>().ok()?.min(65535.0) as u16)
        };
        if let (Some(w), Some(h)) = (number("pgSz", "w"), number("pgSz", "h")) {
            sizes.insert((w, h));
            page.landscape = w > h;
            let near = |letter| {
                let (a, b) = (Page {
                    letter,
                    ..page.clone()
                })
                .size();
                a.abs_diff(w) <= 30 && b.abs_diff(h) <= 30
            };
            let (letter, a4) = (near(true), near(false));
            page.letter = letter;
            if !letter && !a4 {
                found.insert("paper");
            }
        }
        let usual = Page::default().margins;
        page.margins = [("top", 0), ("right", 1), ("bottom", 2), ("left", 3)]
            .map(|(key, i)| number("pgMar", key).unwrap_or(usual[i]));
        page.cover = on(child(*section, "titlePg"));
        for node in section.children() {
            let kind = name(node);
            if let ("headerReference" | "footerReference", Some(id)) = (kind, value(node, "id")) {
                let key = (kind, value(node, "type").unwrap_or("default"));
                if parts.insert(key, id).is_some_and(|old| old != id) {
                    found.insert("headers");
                }
            }
        }
    }
    if sizes.len() > 1 {
        found.insert("paper");
    }
    if !page.fits() {
        page.margins = Page::default().margins;
        found.insert("paper");
    }
    let mut all = BTreeMap::new();
    for ((kind, which), id) in parts {
        // The first page only has its own when the section says so.
        if which == "first" && !page.cover {
            continue;
        }
        if let Some(xml) = load(id)? {
            all.insert((kind, which), around(&xml, found)?);
        }
    }
    let none = <[String; 3]>::default();
    for (kind, to) in [
        ("headerReference", &mut page.header),
        ("footerReference", &mut page.footer),
    ] {
        let get = |which| all.get(&(kind, which)).unwrap_or(&none);
        *to = get("default").clone();
        if get("first") != &none || (get("even") != &none && get("even") != to) {
            found.insert("headers");
        }
    }
    Ok(page)
}

pub fn read(file: &[u8]) -> Result<Word, Error> {
    read_after(file, None)
}

/// Read a file that came with tracked changes of our own. They are not changes of its author.
pub fn read_after(file: &[u8], settled: Option<&Stamp>) -> Result<Word, Error> {
    if file.len() > LIMIT {
        return Err(Error::TooLarge);
    }
    let package = Package::open(file)?;
    // Another kind of package, such as a spreadsheet, has a main part of its own.
    let main = links(&package, "_rels/.rels")?.into_iter();
    let main = { main }.find(|l| l.kind == "officeDocument" && !l.outside);
    let main = inside("", &main.ok_or(Error::NotADocument)?.to);
    let xml = text(package.get(&main)?.ok_or(Error::Unreadable)?)?;
    let document = parse(&xml)?;
    if name(document.root_element()) != "document" {
        return Err(Error::NotADocument);
    }
    let body = child(document.root_element(), "body").ok_or(Error::Unreadable)?;

    let (folder, file) = main.rsplit_once('/').unwrap_or(("", &main));
    let near = links(&package, &inside(folder, &format!("_rels/{file}.rels")))?;
    let part = |kind: &str| -> Result<Option<String>, Error> {
        let Some(link) = near.iter().find(|l| l.kind == kind && !l.outside) else {
            return Ok(None);
        };
        package
            .get(&inside(folder, &link.to))?
            .map(text)
            .transpose()
    };
    let outside = near.iter().filter(|l| l.kind == "hyperlink" && l.outside);
    let outside =
        outside.filter_map(|l| Some((l.id.clone(), Mark::parse(&format!("link:{}", l.to))?)));
    let parts = Parts {
        styles: part("styles")?.map_or(Ok(Styles::default()), |xml| Styles::read(&xml))?,
        lists: part("numbering")?.map_or(Ok(Lists::default()), |xml| Lists::read(&xml))?,
        links: outside.collect(),
    };
    let foot = [
        ("footnote", part("footnotes")?),
        ("endnote", part("endnotes")?),
    ];

    let reading = |accept| {
        let mut found = BTreeMap::new();
        let mut tracked = false;
        for (kind, xml) in &foot {
            if let Some(xml) = xml {
                tracked |= notes(xml, kind, &parts, accept, settled, &mut found)?;
            }
        }
        let mut reader = Reader::new(accept, settled, &parts, &found);
        reader.tracked = tracked;
        reader.body(body);
        reader.close();
        if reader.blocks.is_empty() {
            reader.end();
        }
        match reader.repeated > REPEATED {
            true => Err(Error::TooLarge),
            false => Ok((reader.blocks, reader.tracked, reader.found)),
        }
    };
    let (mut blocks, one, mut found) = reading(true)?;
    if let Some(size) = usual_size(&blocks) {
        blocks.iter_mut().for_each(|block| block.unmark(&size));
    }
    let (rejected, other, more) = reading(false)?;
    found.extend(more);
    let load = |id: &str| -> Result<Option<String>, Error> {
        let Some(link) = near.iter().find(|l| l.id == id && !l.outside) else {
            return Ok(None);
        };
        package
            .get(&inside(folder, &link.to))?
            .map(text)
            .transpose()
    };
    let page = setup(body, &load, &mut found)?;
    let lines = |blocks: &[Block]| leaves(blocks).map(Block::bare).collect();
    Ok(Word {
        lines: lines(&blocks),
        page,
        rejected: (one || other).then(|| lines(&rejected)),
        blocks,
        found,
    })
}
