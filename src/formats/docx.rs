//! The text of a Word document, one line for each paragraph. Whatever is not text is named, so
//! that the person can be told what is missing.
use super::{Error, zip::Package};
use roxmltree::{Document, Node, ParsingOptions};
use std::collections::{BTreeMap, BTreeSet};

/// The largest file accepted, pictures included.
pub const LIMIT: usize = 20 << 20;
/// Real documents stay far below, even with tables inside tables.
const DEPTH: usize = 250;

/// What the file holds beyond plain text. The interface has a sentence for each name.
pub type Found = BTreeSet<&'static str>;

pub struct Word {
    /// The text as if every tracked change were accepted.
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

/// The part of this kind that a relationship file names.
fn target(package: &Package, links: &str, kind: &str) -> Result<Option<String>, Error> {
    let Some(bytes) = package.get(links)? else {
        return Ok(None);
    };
    let xml = text(bytes)?;
    let links = parse(&xml)?;
    let found = (links.root_element().children()).find(|n| {
        let named = value(*n, "Type").and_then(|t| t.rsplit('/').next());
        named == Some(kind) && value(*n, "TargetMode") != Some("External")
    });
    Ok(found.and_then(|n| value(n, "Target")).map(str::to_owned))
}

/// Paragraph styles that number their paragraphs.
fn numbered(xml: &str) -> Result<BTreeSet<String>, Error> {
    let styles = parse(xml)?;
    let mut above = BTreeMap::new();
    let mut found = BTreeSet::new();
    for style in styles.root_element().children() {
        let Some(id) = value(style, "styleId") else {
            continue;
        };
        if let Some(base) = child(style, "basedOn").and_then(|n| value(n, "val")) {
            above.insert(id, base);
        }
        if child(style, "pPr").is_some_and(|p| child(p, "numPr").is_some()) {
            found.insert(id.to_owned());
        }
    }
    // Real chains are short. The limit also stops a circle.
    for _ in 0..12 {
        let next = above.iter().filter(|(_, base)| found.contains(**base));
        let next: Vec<_> = next.map(|(id, _)| (*id).to_owned()).collect();
        found.extend(next);
    }
    Ok(found)
}

struct Reader<'a> {
    accept: bool,
    numbered: &'a BTreeSet<String>,
    lines: Vec<String>,
    line: String,
    /// The end of the last paragraph was itself added or deleted, so the next one continues it.
    joined: bool,
    tracked: bool,
    found: Found,
}

impl Reader<'_> {
    /// Whether the content of a tracked change belongs to this reading.
    fn shown(&mut self, name: &str) -> bool {
        self.tracked = true;
        matches!(name, "ins" | "moveTo" | "cellIns") == self.accept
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
                hidden |= !self.shown(kind);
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
        let line = std::mem::take(&mut self.line);
        self.lines.extend(line.split('\n').map(str::to_owned));
        self.joined = false;
    }

    /// Nothing follows a joined paragraph here, so what it holds stands alone.
    fn close(&mut self) {
        if self.joined && !self.line.is_empty() {
            self.end();
        }
        self.joined = false;
    }

    fn blocks(&mut self, parent: Node) {
        for node in parent.children() {
            match name(node) {
                "p" => self.paragraph(node),
                "tbl" => {
                    self.close();
                    self.found.insert("tables");
                    self.formatting(child(node, "tblPr"));
                    self.blocks(node);
                    self.close();
                }
                "tr" => {
                    self.formatting(child(node, "trPr"));
                    if !self.hidden(child(node, "trPr")) {
                        self.blocks(node);
                    }
                }
                "tc" => {
                    self.formatting(child(node, "tcPr"));
                    if !self.hidden(child(node, "tcPr")) {
                        self.close();
                        self.blocks(node);
                        self.close();
                    }
                }
                kind @ ("ins" | "del" | "moveFrom" | "moveTo") => {
                    if self.shown(kind) {
                        self.blocks(node);
                    }
                }
                "sdt" => {
                    if let Some(content) = child(node, "sdtContent") {
                        self.blocks(content);
                    }
                }
                "customXml" | "smartTag" => self.blocks(node),
                "AlternateContent" => {
                    if let Some(first) = node.children().find(Node::is_element) {
                        self.blocks(first);
                    }
                }
                "altChunk" => drop(self.found.insert("objects")),
                "oMath" => drop(self.found.insert("equations")),
                "sectPr" => self.section(node),
                _ => {}
            }
        }
    }

    fn section(&mut self, node: Node) {
        let kinds = ["headerReference", "footerReference"];
        if node.children().any(|n| kinds.contains(&name(n))) {
            self.found.insert("headers");
        }
        self.formatting(Some(node));
    }

    fn paragraph(&mut self, node: Node) {
        let properties = child(node, "pPr");
        let mark = properties.and_then(|p| child(p, "rPr"));
        if let Some(p) = properties {
            let own = child(p, "numPr").map(|n| {
                let list = child(n, "numId").and_then(|n| value(n, "val"));
                list != Some("0")
            });
            let style = child(p, "pStyle").and_then(|n| value(n, "val"));
            if own.unwrap_or(style.is_some_and(|s| self.numbered.contains(s))) {
                self.found.insert("numbering");
            }
            if let Some(section) = child(p, "sectPr") {
                self.section(section);
            }
        }
        self.formatting(properties);
        self.formatting(mark);
        self.inline(node);
        match self.hidden(mark) {
            true => self.joined = true,
            false => self.end(),
        }
    }

    fn inline(&mut self, parent: Node) {
        for node in parent.children() {
            match name(node) {
                "pPr" | "rPr" => {}
                "r" => {
                    let properties = child(node, "rPr");
                    self.formatting(properties);
                    if on(properties.and_then(|p| child(p, "vanish"))) {
                        self.found.insert("hidden");
                    }
                    self.inline(node);
                }
                "t" | "delText" => {
                    let written = node.text().unwrap_or_default();
                    let written = written.replace(['\n', '\r'], " ");
                    // Word drops the spaces around a text that does not ask to keep them.
                    let space = ("http://www.w3.org/XML/1998/namespace", "space");
                    let keep = node.ancestors().find_map(|n| n.attribute(space));
                    self.line.push_str(match keep {
                        Some("preserve") => &written,
                        _ => written.trim_matches([' ', '\t']),
                    });
                }
                "tab" | "ptab" => self.line.push('\t'),
                "noBreakHyphen" => self.line.push('\u{2011}'),
                "softHyphen" => self.line.push('\u{ad}'),
                "cr" => self.line.push('\n'),
                // The others start a page or a column.
                "br" if matches!(value(node, "type"), None | Some("textWrapping")) => {
                    self.line.push('\n');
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
                    self.line.push(symbol.unwrap_or('\u{fffd}'));
                }
                kind @ ("ins" | "del" | "moveFrom" | "moveTo") => {
                    if self.shown(kind) {
                        self.inline(node);
                    }
                }
                "sdt" => {
                    if let Some(content) = child(node, "sdtContent") {
                        self.inline(content);
                    }
                }
                "ruby" => {
                    if let Some(base) = child(node, "rubyBase") {
                        self.inline(base);
                    }
                }
                "AlternateContent" => {
                    if let Some(first) = node.children().find(Node::is_element) {
                        self.inline(first);
                    }
                }
                "hyperlink" | "smartTag" | "customXml" | "dir" | "bdo" => self.inline(node),
                "fldSimple" => {
                    self.found.insert("fields");
                    self.inline(node);
                }
                "instrText" | "delInstrText" => drop(self.found.insert("fields")),
                "footnoteReference" | "endnoteReference" => drop(self.found.insert("notes")),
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
}

pub fn read(file: &[u8]) -> Result<Word, Error> {
    if file.len() > LIMIT {
        return Err(Error::TooLarge);
    }
    let package = Package::open(file)?;
    // Another kind of package, such as a spreadsheet, has a main part of its own.
    let main = target(&package, "_rels/.rels", "officeDocument")?.ok_or(Error::NotADocument)?;
    let main = main.trim_start_matches('/').to_owned();
    let xml = text(package.get(&main)?.ok_or(Error::Unreadable)?)?;
    let document = parse(&xml)?;
    if name(document.root_element()) != "document" {
        return Err(Error::NotADocument);
    }
    let body = child(document.root_element(), "body").ok_or(Error::Unreadable)?;

    let (folder, file) = main.rsplit_once('/').unwrap_or(("", &main));
    let styles = target(&package, &format!("{folder}/_rels/{file}.rels"), "styles")?;
    let styles = styles.map(|path| match path.starts_with('/') {
        true => path,
        false => format!("{folder}/{path}"),
    });
    let styles = styles.map_or(Ok(None), |path| package.get(&path))?;
    let numbered = styles.map_or(Ok(BTreeSet::new()), |bytes| numbered(&text(bytes)?))?;

    let reading = |accept| {
        let mut reader = Reader {
            accept,
            numbered: &numbered,
            lines: Vec::new(),
            line: String::new(),
            joined: false,
            tracked: false,
            found: Found::new(),
        };
        reader.blocks(body);
        reader.close();
        if reader.lines.is_empty() {
            reader.lines.push(String::new());
        }
        reader
    };
    let accepted = reading(true);
    let rejected = reading(false);
    let mut found = accepted.found;
    found.extend(&rejected.found);
    let tracked = accepted.tracked || rejected.tracked;
    Ok(Word {
        lines: accepted.lines,
        rejected: tracked.then_some(rejected.lines),
        found,
    })
}
