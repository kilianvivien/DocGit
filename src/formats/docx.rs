//! The text of a Word document with its structure: headings, lists, tables, emphasis, links and
//! footnotes. Whatever else it holds is named, so that the person can be told what is missing.
use super::{Error, Remark, Spot, export::Stamp, zip::Package};
use crate::document::{
    Align, BREAK, Block, CELL_PICTURES, DOWN, Form, HIGHLIGHTS, Item, Join, LEFT, Layout, Mark,
    Marks, NOTE, Page, Para, Places, RIGHT, Stand, Style, TITLES, TOP, leaves,
};
use crate::numbers::Numbers;
use crate::picture::Picture;
use roxmltree::{Document, Node, ParsingOptions};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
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
    pub remarks: Vec<Remark>,
    /// Where the blocks that are one paragraph or one table of the main part stand in it.
    pub(super) sources: Vec<(Range<usize>, Range<usize>)>,
    /// The size and the font of words that name none.
    pub(super) usual: (Option<u16>, Option<String>),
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

pub(super) fn text(bytes: Vec<u8>) -> Result<String, Error> {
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
pub(super) fn parse(xml: &str) -> Result<Document<'_>, Error> {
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
pub(super) struct Link {
    pub(super) id: String,
    pub(super) kind: String,
    pub(super) to: String,
    pub(super) outside: bool,
}

pub(super) fn links(package: &Package, path: &str) -> Result<Vec<Link>, Error> {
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
pub(super) fn inside(folder: &str, to: &str) -> String {
    match to.strip_prefix('/') {
        Some(path) => path.to_owned(),
        None if folder.is_empty() => to.to_owned(),
        None => format!("{folder}/{to}"),
    }
}

/// The fonts that a theme gives to headings and to the text.
#[derive(Default)]
struct Theme {
    major: Option<String>,
    minor: Option<String>,
}

impl Theme {
    fn read(xml: &str) -> Result<Self, Error> {
        let document = parse(xml)?;
        let font = |which: &str| {
            let fonts = document
                .descendants()
                .find(|n| n.tag_name().name() == which)?;
            let latin = fonts.children().find(|n| n.tag_name().name() == "latin")?;
            Some(value(latin, "typeface")?.to_owned()).filter(|name| !name.is_empty())
        };
        Ok(Self {
            major: font("majorFont"),
            minor: font("minorFont"),
        })
    }

    /// The font that `rFonts` gives to Latin letters. A name that cannot be kept is no name.
    fn name(&self, fonts: Node) -> Option<String> {
        let themed = value(fonts, "asciiTheme").or(value(fonts, "hAnsiTheme"));
        let name = match themed {
            Some(name) if name.starts_with("major") => self.major.clone(),
            Some(_) => self.minor.clone(),
            None => None,
        };
        let direct = value(fonts, "ascii").or(value(fonts, "hAnsi"));
        let name = name.or(direct.map(|n| n.trim().to_owned()))?;
        Mark::parse(&format!("font:{name}")).map(|_| name)
    }
}

/// Emphasis that a style or a run sets, or takes away.
#[derive(Clone, Default)]
pub(super) struct Look {
    /// Bold, italic, underlined, struck.
    pub(super) on: [Option<bool>; 4],
    /// These say `Some(None)` where they take away what a style sets.
    pub(super) color: Option<Option<u32>>,
    pub(super) highlight: Option<Option<&'static str>>,
    pub(super) raised: Option<Option<bool>>,
    /// In capitals, and whether in small ones.
    pub(super) caps: Option<Option<bool>>,
    pub(super) size: Option<u16>,
    pub(super) font: Option<String>,
    pub(super) code: Option<bool>,
}

impl Look {
    fn read(properties: Option<Node>, theme: &Theme) -> Self {
        let Some(p) = properties else {
            return Self::default();
        };
        let switch = |name: &str| child(p, name).map(|n| on(Some(n)));
        let get = |name: &str| child(p, name).and_then(|n| value(n, "val"));
        let line = child(p, "u").map(|n| !matches!(value(n, "val"), Some("none")));
        let caps = match (switch("caps"), switch("smallCaps")) {
            (None, None) => None,
            (Some(true), _) => Some(Some(false)),
            (_, Some(true)) => Some(Some(true)),
            _ => Some(None),
        };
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
            caps,
            size: get("sz")
                .and_then(|n| n.parse().ok())
                .filter(|n| (2..=400).contains(n)),
            font: child(p, "rFonts").and_then(|n| theme.name(n)),
            code: None,
        }
    }

    /// What a paragraph style says of all its text is the look of that style, and not of words.
    pub(super) fn plain(self) -> Self {
        Self {
            on: self.on,
            caps: self.caps,
            ..Self::default()
        }
    }

    /// This look, then whatever it leaves open.
    pub(super) fn over(self, below: Self) -> Self {
        let mut on = self.on;
        for (on, below) in on.iter_mut().zip(below.on) {
            *on = on.or(below);
        }
        Self {
            on,
            color: self.color.or(below.color),
            highlight: self.highlight.or(below.highlight),
            raised: self.raised.or(below.raised),
            caps: self.caps.or(below.caps),
            size: self.size.or(below.size),
            font: self.font.or(below.font),
            code: self.code.or(below.code),
        }
    }
}

/// Whether words have a look that DocGit does not have, such as letters set wide apart.
fn odd(properties: Option<Node>) -> bool {
    let Some(p) = properties else { return false };
    let get = |name: &str| child(p, name).and_then(|n| value(n, "val"));
    let moved = |name: &str, usual: &str| get(name).is_some_and(|n| n != usual);
    moved("spacing", "0")
        || moved("position", "0")
        || moved("w", "100")
        || moved("effect", "none")
        || moved("em", "none")
        || get("u").is_some_and(|n| !matches!(n, "none" | "single" | "words"))
        || get("bdr").is_some_and(|n| !matches!(n, "none" | "nil"))
        || painted(child(p, "shd")).is_some()
        || ["dstrike", "outline", "shadow", "emboss", "imprint"]
            .iter()
            .any(|name| on(child(p, name)))
}

/// The colour that a shading puts behind something.
fn painted(shade: Option<Node>) -> Option<u32> {
    let color = value(shade?, "fill").filter(|hex| hex.len() == 6)?;
    u32::from_str_radix(color, 16).ok()
}

fn drawn_line(line: Node) -> bool {
    !matches!(value(line, "val"), None | Some("none" | "nil"))
}

/// Whether a paragraph has a line or a colour around it.
fn framed(properties: Option<Node>) -> bool {
    let Some(p) = properties else { return false };
    let lines = child(p, "pBdr").into_iter().flat_map(|n| n.children());
    lines.filter(Node::is_element).any(drawn_line) || painted(child(p, "shd")).is_some()
}

/// Whether a paragraph says where its tabs stop.
fn stops(properties: Option<Node>) -> bool {
    let all = properties.and_then(|p| child(p, "tabs"));
    let mut all = all.into_iter().flat_map(|n| n.children());
    all.any(|n| name(n) == "tab" && value(n, "val") != Some("clear"))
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
    space: Space,
    /// An entry of a table of contents.
    entry: bool,
    /// The lines that a table draws, or says that it has not.
    lines: Lines,
    look: Look,
    /// Lines or colours around its paragraphs, and places for tabs.
    framed: bool,
    stops: bool,
    /// Somebody made it for this file.
    custom: bool,
    /// Its tables have colours that no cell says.
    painted: bool,
}

/// Above, at the right, below and at the left of a table, and between its rows and columns.
type Lines = [Option<bool>; 6];

/// The indentation of a paragraph and the space around it, as far as it is said.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Space {
    pub(super) indent: Option<i32>,
    pub(super) first: Option<i32>,
    pub(super) before: Option<u16>,
    pub(super) after: Option<u16>,
    pub(super) line: Option<u16>,
}

impl Space {
    fn read(properties: Option<Node>, found: &mut bool) -> Self {
        let number = |node: Option<Node>, key: &str| value(node?, key)?.parse::<f64>().ok();
        let (ind, gap) = match properties {
            Some(p) => (child(p, "ind"), child(p, "spacing")),
            None => (None, None),
        };
        let twips = |key: &str| number(ind, key).map(|n| n.clamp(-4000.0, 8000.0) as i32);
        let above = |key: &str| number(gap, key).map(|n| n.clamp(0.0, 2400.0) as u16);
        // Only a multiple of the usual distance can follow the size of the text.
        let exact = gap
            .and_then(|n| value(n, "lineRule"))
            .is_some_and(|r| r != "auto");
        *found |= exact;
        let line = number(gap, "line").filter(|_| !exact);
        Self {
            indent: twips("start").or(twips("left")),
            first: twips("hanging").map(|n| -n).or(twips("firstLine")),
            before: above("before"),
            after: above("after"),
            line: line.map(|n| n.clamp(200.0, 960.0) as u16),
        }
    }

    pub(super) fn over(self, below: Self) -> Self {
        Self {
            indent: self.indent.or(below.indent),
            first: self.first.or(below.first),
            before: self.before.or(below.before),
            after: self.after.or(below.after),
            line: self.line.or(below.line),
        }
    }
}

impl Space {
    pub(super) fn layout(self, align: Align, page: bool, form: Form) -> Layout {
        let indent = self.indent.unwrap_or(0).max(0);
        let first = self.first.unwrap_or(0).clamp(-4000, 4000).max(-indent);
        Layout {
            align,
            page,
            indent: indent as u16,
            first: first as i16,
            before: self.before,
            after: self.after,
            line: self.line,
            form,
            ..Layout::default()
        }
    }
}

/// Whether each border that a table or a cell names shows anything.
fn lines(properties: Option<Node>, wanted: &str) -> Lines {
    let borders = properties.and_then(|p| child(p, wanted));
    let get = |a: &str, b: &str| {
        let borders = borders?;
        child(borders, a).or(child(borders, b)).map(drawn_line)
    };
    [
        get("top", "top"),
        get("right", "end"),
        get("bottom", "bottom"),
        get("left", "start"),
        get("insideH", "insideH"),
        get("insideV", "insideV"),
    ]
}

/// Whether a line of a table is thick, coloured or dashed. Here they are all alike.
fn fancy(borders: Node) -> bool {
    // The last three are those of our own table of positions.
    const PLAIN: [&str; 6] = ["auto", "000000", "9A9A9F", "91A8BD", "CFDAE6", "DCE5ED"];
    let lines = borders
        .children()
        .filter(|n| n.is_element() && drawn_line(*n));
    { lines }.any(|n| {
        let wide = value(n, "sz").and_then(|n| n.parse::<u32>().ok());
        value(n, "val") != Some("single")
            || wide.is_some_and(|n| n > 8)
            || value(n, "color").is_some_and(|c| !PLAIN.contains(&c))
            || matches!(name(n), "tl2br" | "tr2bl")
    })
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
pub(super) struct Styles {
    named: BTreeMap<String, Named>,
    /// The style of paragraphs that name none.
    pub(super) usual: Option<String>,
    /// What the file says of all its text.
    pub(super) font: Option<String>,
    pub(super) size: Option<u16>,
}

impl Styles {
    fn read(xml: &str, theme: &Theme) -> Result<Self, Error> {
        let document = parse(xml)?;
        let mut out = Self::default();
        let all = child(document.root_element(), "docDefaults");
        let all = all.and_then(|n| child(child(n, "rPrDefault")?, "rPr"));
        let all = Look::read(all, theme);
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
                // What a style says of the space around its paragraphs is its own look.
                space: Space {
                    before: None,
                    after: None,
                    line: None,
                    ..Space::read(properties, &mut false)
                },
                entry: called.starts_with("toc ") && called != "toc heading",
                lines: lines(child(style, "tblPr"), "tblBorders"),
                framed: framed(properties),
                stops: stops(properties),
                custom: kind == Some("paragraph")
                    && matches!(value(style, "customStyle"), Some("1" | "true")),
                painted: kind == Some("table")
                    && style
                        .descendants()
                        .any(|n| name(n) == "shd" && painted(Some(n)).is_some_and(|c| c != TITLES)),
                look: Look {
                    code: (kind == Some("character")
                        && matches!(called.as_str(), "code" | "html code" | "verbatim char"))
                    .then_some(true),
                    ..Look::read(child(style, "rPr"), theme)
                },
            };
            out.named.insert(id.to_owned(), named);
        }
        let usual = out.get(out.usual.as_deref()).look.over(all);
        (out.font, out.size) = (usual.font, usual.size);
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
            out.space = out.space.over(style.space);
            out.entry |= style.entry;
            for (own, below) in out.lines.iter_mut().zip(style.lines) {
                *own = own.or(below);
            }
            out.framed |= style.framed;
            out.stops |= style.stops;
            out.painted |= style.painted;
            out.look = out.look.over(style.look.clone());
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

/// How each level of each list is numbered.
#[derive(Default)]
pub(super) struct Lists(BTreeMap<String, List>);

#[derive(Clone, Default)]
pub(super) struct List {
    /// Lists of the same shape count together.
    pub(super) shape: String,
    pub(super) levels: Rc<Levels>,
    /// Where this list starts again.
    pub(super) starts: BTreeMap<usize, usize>,
}

pub(super) type Levels = BTreeMap<usize, Level>;

#[derive(Clone, Default)]
pub(super) struct Level {
    /// The name of the way of counting: `bullet`, `decimal`…
    pub(super) kind: String,
    /// `%1.%2` stands for the numbers of the first two levels.
    pub(super) words: String,
    pub(super) start: usize,
}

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
                        let start = get(n, "start").and_then(|n| n.parse().ok());
                        let level = Level {
                            kind: get(n, "numFmt").unwrap_or("decimal").to_owned(),
                            words,
                            start: start.unwrap_or(1),
                        };
                        Some((value(n, "ilvl")?.parse().ok()?, level))
                    });
                    let id = value(node, "abstractNumId").unwrap_or_default();
                    shapes.insert(id, Rc::new(levels.collect::<Levels>()));
                }
                // The definitions always come first.
                "num" => {
                    let shape = get(node, "abstractNumId").unwrap_or_default();
                    let starts = node.children().filter(|n| name(*n) == "lvlOverride");
                    let starts = starts.filter_map(|n| {
                        let start = get(n, "startOverride")?.parse().ok()?;
                        Some((value(n, "ilvl")?.parse().ok()?, start))
                    });
                    let list = List {
                        shape: shape.to_owned(),
                        levels: shapes.get(shape).cloned().unwrap_or_default(),
                        starts: starts.collect(),
                    };
                    let id = value(node, "numId").unwrap_or_default();
                    out.insert(id.to_owned(), list);
                }
                _ => {}
            }
        }
        Ok(Self(out))
    }
}

/// Everything in the package that the text refers to.
#[derive(Default)]
pub(super) struct Parts {
    theme: Theme,
    pub(super) styles: Styles,
    pub(super) lists: Lists,
    /// Where links lead, by their number in the main part.
    pub(super) links: BTreeMap<String, Mark>,
    /// The files of the pictures, by their number in the main part.
    pub(super) pictures: BTreeMap<String, Vec<u8>>,
    /// The place of each comment in the list, by its number in the main part.
    pub(super) remarks: BTreeMap<String, usize>,
}

/// Layout that the editor cannot show on its own line.
pub(super) fn positioned(n: Node) -> bool {
    match n.tag_name().name() {
        "anchor" => true,
        "srcRect" => n.attributes().any(|a| a.value() != "0"),
        _ => false,
    }
}

/// A picture in the text, or nothing when there is another kind of drawing.
fn drawn(node: Node, pictures: &BTreeMap<String, Vec<u8>>) -> Option<Picture> {
    let all = |wanted: &str| {
        let found: Vec<_> = node
            .descendants()
            .filter(|n| n.tag_name().name() == wanted)
            .collect();
        found
    };
    let drawing = name(node) == "drawing";
    let blips = all(if drawing { "blip" } else { "imagedata" });
    let [blip] = blips[..] else { return None };
    // A drawing with more in it than a picture would lose the rest.
    if ["wsp", "wgp", "txbxContent", "group"]
        .iter()
        .any(|n| !all(n).is_empty())
    {
        return None;
    }
    let id = value(blip, if drawing { "embed" } else { "id" })?;
    let file = pictures.get(id)?;
    let side = |n: f64| (n.is_finite() && n > 0.0).then_some(n.round().min(65535.0) as u16);
    let (size, alt) = if drawing {
        let extent = all("extent").into_iter().next();
        let side = |key| side(value(extent?, key)?.parse::<f64>().ok()? / 635.0);
        let about = all("docPr").into_iter().next();
        let alt = about.and_then(|n| value(n, "descr"));
        (side("cx").zip(side("cy")), alt)
    } else {
        let shape = all("shape").into_iter().next();
        let style = shape.and_then(|n| value(n, "style")).unwrap_or_default();
        let get = |key: &str| {
            let pair = style.split(';').filter_map(|p| p.split_once(':'));
            let (_, size) = { pair }.find(|(k, _)| k.trim() == key)?;
            side(size.trim().strip_suffix("pt")?.parse::<f64>().ok()? * 20.0)
        };
        let alt = shape.and_then(|n| value(n, "alt"));
        (get("width").zip(get("height")), alt)
    };
    Picture::new(file.clone(), size, alt.unwrap_or_default())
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

/// Tracked changes that we wrote into a file before it was sent.
#[derive(Clone, Copy)]
pub struct Ours<'a> {
    pub stamps: &'a [Stamp],
    /// Whether they belong to the text that was sent, or were only proposed.
    pub taken: bool,
}

pub(super) struct Reader<'a> {
    pub(super) accept: bool,
    /// Changes that are not those of the author of the file.
    pub(super) settled: Option<Ours<'a>>,
    pub(super) parts: &'a Parts,
    links: &'a BTreeMap<String, Mark>,
    /// Footnotes and endnotes by kind and number, already read.
    pub(super) notes: &'a BTreeMap<(&'static str, String), Block>,
    pub(super) blocks: Vec<Block>,
    pub(super) text: String,
    pub(super) marks: Marks,
    pub(super) held: Vec<Block>,
    /// The pictures and marked objects of the paragraph, each with its place in the text.
    pub(super) drawn: Vec<(usize, Block)>,
    /// The end of the last paragraph was itself added or deleted, so the next one continues it.
    pub(super) joined: bool,
    /// The style of the paragraph being read, and the look of its text.
    pub(super) style: Style,
    pub(super) layout: Layout,
    pub(super) look: Look,
    pub(super) link: Option<Mark>,
    /// Where a page break stands in the text of the paragraph.
    pub(super) broken: Option<usize>,
    /// The next paragraph starts a new page.
    pub(super) turned: bool,
    pub(super) tracked: bool,
    pub(super) found: Found,
    pub(super) repeated: usize,
    /// How far each list has counted, and which ones have begun.
    pub(super) counts: BTreeMap<String, [usize; 9]>,
    pub(super) begun: BTreeSet<String>,
    /// How many numbers the last numbered heading shows, such as 2 for `1.2`.
    pub(super) depth: usize,
    /// The number of the paragraph being read with how many the file shows, and those of the
    /// blocks.
    pub(super) number: Option<(usize, usize)>,
    pub(super) numbers: BTreeMap<usize, (usize, usize)>,
    /// The paragraph being read is an entry of a table of contents.
    pub(super) entry: bool,
    /// It says where its tabs stop.
    pub(super) stops: bool,
    /// Comments whose words are being read, those that have some, and those without any here.
    pub(super) open: BTreeSet<usize>,
    pub(super) marked: BTreeSet<usize>,
    pub(super) bare: BTreeSet<usize>,
    /// Those that are about a paragraph, because they stand between its words.
    pub(super) whole: BTreeSet<usize>,
    /// Those about a block without words, such as a picture, by its place. Not in tables.
    pub(super) pinned: Vec<(usize, usize)>,
    pub(super) deep: bool,
    sources: Vec<(Range<usize>, Range<usize>)>,
}

/// More than these at one place are read, but not placed.
const TOGETHER: usize = 50;

impl<'a> Reader<'a> {
    pub(super) fn new(
        accept: bool,
        settled: Option<Ours<'a>>,
        parts: &'a Parts,
        notes: &'a BTreeMap<(&'static str, String), Block>,
    ) -> Self {
        Self {
            accept,
            settled,
            parts,
            links: &parts.links,
            notes,
            blocks: Vec::new(),
            text: String::new(),
            marks: Marks::new(),
            held: Vec::new(),
            drawn: Vec::new(),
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
            counts: BTreeMap::new(),
            begun: BTreeSet::new(),
            depth: 0,
            number: None,
            numbers: BTreeMap::new(),
            entry: false,
            stops: false,
            pinned: Vec::new(),
            deep: false,
            sources: Vec::new(),
            open: BTreeSet::new(),
            marked: BTreeSet::new(),
            bare: BTreeSet::new(),
            whole: BTreeSet::new(),
        }
    }

    /// Count one more paragraph of a list, as Word does.
    pub(super) fn count(&mut self, id: &str, list: &List, at: usize) -> usize {
        let counts = self.counts.entry(list.shape.clone()).or_default();
        if self.begun.insert(id.to_owned()) {
            for (level, start) in &list.starts {
                if let Some(count) = counts.get_mut(*level) {
                    *count = start.saturating_sub(1);
                    if *level < at {
                        *count += 1;
                    }
                }
            }
        }
        let start = |at: usize| list.levels.get(&at).map_or(1, |l| l.start);
        let own = &mut counts[at];
        *own = if *own == 0 { start(at) } else { *own + 1 };
        let n = *own;
        counts[at + 1..].fill(0);
        n
    }

    /// Whether the numbers that DocGit gives are those of the file.
    pub(super) fn recount(&mut self) {
        let mut numbers = Numbers::default();
        for (i, block) in self.blocks.iter().enumerate() {
            let own = numbers.next(block);
            let own = own.and_then(|n| Some((*n.parts.last()?, n.parts.len())));
            if own != self.numbers.get(&i).copied() {
                self.found.insert("numbering");
            }
        }
    }

    /// Whether there is room to repeat this much.
    pub(super) fn room(&mut self, size: usize) -> bool {
        self.repeated = self.repeated.saturating_add(size);
        self.repeated <= REPEATED
    }

    /// Whether the content of a tracked change belongs to this reading.
    fn shown(&mut self, node: Node) -> bool {
        let added = matches!(name(node), "ins" | "moveTo" | "cellIns");
        let own = |s: &Stamp| {
            value(node, "author") == Some(&s.who) && value(node, "date") == Some(&s.date)
        };
        if let Some(ours) = self.settled.filter(|ours| ours.stamps.iter().any(own)) {
            return added == ours.taken;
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

    pub(super) fn image(&mut self, picture: Picture) {
        self.drawn.push((
            self.text.len(),
            Block::new(String::new(), Style::Image(picture), ""),
        ));
    }

    fn object(&mut self, node: Node, kind: &'static str) {
        let block = super::objects::read(node, kind);
        self.found.insert(match kind {
            "box" | "drawing"
                if matches!(&block.style,Style::Object(o) if o.xml.is_some()) && !self.deep =>
            {
                "shapes"
            }
            "box" => "boxes",
            "equation"
                if matches!(&block.style,Style::Object(o) if o.xml.is_some()) && !self.deep =>
            {
                "math"
            }
            "equation" => "equations",
            "drawing" => "drawings",
            _ => "objects",
        });
        self.drawn.push((self.text.len(), block));
    }

    pub(super) fn end(&mut self) {
        let text = std::mem::take(&mut self.text);
        let mut marks = std::mem::take(&mut self.marks);
        let bare = std::mem::take(&mut self.bare);
        if text.trim().is_empty() && !self.deep {
            let here = bare.iter().chain(&self.open);
            let new = here.filter(|n| !self.marked.contains(n));
            self.pinned.extend(new.map(|n| (self.blocks.len(), *n)));
        }
        for number in bare {
            if !self.marked.contains(&number) && !text.trim().is_empty() {
                for with in &mut marks {
                    with.insert(Mark::Remark(number));
                }
                self.whole.insert(number);
            }
        }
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
        // A picture stands on a line of its own here: before the text, or else below it.
        let drawn = std::mem::take(&mut self.drawn);
        let alone = !drawn.is_empty() && text.trim().is_empty() && held.is_empty();
        if !alone
            && drawn
                .iter()
                .any(|(_, b)| matches!(b.style, Style::Image(_)))
        {
            self.found.insert("inline");
        }
        let (own, deep) = (layout, self.deep);
        let mut below = Vec::new();
        for (at, mut block) in drawn {
            block.layout = Layout { page: false, ..own };
            // Its cell takes the place of its paragraph.
            if !deep {
                block.layout = block.layout.of(&block.style);
            }
            if alone || text[..at].trim().is_empty() {
                block.layout.page = std::mem::take(&mut layout.page);
                self.blocks.push(block);
            } else {
                below.push(block);
            }
        }
        if alone {
            self.number = None;
            self.joined = false;
            return;
        }
        let mut block = Block::found(style, text, &marks, held);
        block.layout = layout.of(&block.style);
        if let Some(number) = self.number.take() {
            self.numbers.insert(self.blocks.len(), number);
        }
        self.blocks.push(block);
        self.blocks.extend(below);
        self.joined = false;
    }

    /// Nothing follows a joined paragraph here, so what it holds stands alone.
    pub(super) fn close(&mut self) {
        if self.joined && !(self.text.is_empty() && self.drawn.is_empty()) {
            self.end();
        }
        self.joined = false;
    }

    pub(super) fn write(&mut self, text: &str, look: Look) {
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
        let usual = [0x255da0, 0x0563c1, 0x0000ff, 0x467886, 0x000080];
        let color = look.color.flatten();
        let color = color.filter(|n| self.link.is_none() || !usual.contains(n));
        with.extend(color.map(|n| Mark::Color(format!("#{n:06x}"))));
        with.extend((look.highlight.flatten()).map(|name| Mark::Highlight(name.to_owned())));
        let raised = |up| if up { Mark::Super } else { Mark::Sub };
        with.extend(look.raised.flatten().map(raised));
        let capitals = |small| if small { Mark::SmallCaps } else { Mark::Caps };
        with.extend(look.caps.flatten().map(capitals));
        with.extend(look.size.map(Mark::Size));
        match look.code {
            Some(true) => drop(with.insert(Mark::Code)),
            _ => with.extend(look.font.map(Mark::Font)),
        }
        with.extend(self.link.clone());
        if !text.is_empty() {
            with.extend(self.open.iter().map(|n| Mark::Remark(*n)));
            self.marked.extend(&self.open);
        }
        self.marks.extend(text.chars().map(|_| with.clone()));
        self.text
            .extend(text.chars().map(|c| if c == NOTE { '\u{fffd}' } else { c }));
    }

    fn body(&mut self, parent: Node) {
        for node in parent.children() {
            match name(node) {
                kind @ ("p" | "tbl") => {
                    let at = self.blocks.len();
                    // What another paragraph began or turned does not stand for itself.
                    let whole = !self.deep && !self.joined && !self.turned;
                    if kind == "p" {
                        self.paragraph(node);
                    } else {
                        self.close();
                        self.table(node);
                    }
                    if whole && !self.joined && !self.turned && self.blocks.len() > at {
                        self.sources.push((at..self.blocks.len(), node.range()));
                    }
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
                "commentRangeStart" | "commentRangeEnd" => self.remark(node),
                "bookmarkStart" => self.bookmark(node),
                "altChunk" => drop(self.found.insert("objects")),
                "oMath" => {
                    self.close();
                    self.object(node, "equation");
                    self.end();
                }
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
        let properties = child(node, "tblPr");
        let named = properties.and_then(|p| child(p, "tblStyle"));
        let named = named.and_then(|n| value(n, "val"));
        let named = self.parts.styles.get(named);
        // A table that says nothing of lines has none.
        let mut around = lines(properties, "tblBorders");
        for (own, below) in around.iter_mut().zip(named.lines) {
            *own = own.or(below);
        }
        let borders = properties.and_then(|p| child(p, "tblBorders"));
        if named.painted || borders.is_some_and(fancy) {
            self.found.insert("cells");
        }
        // The lines that each cell names itself.
        let mut sides: Vec<Vec<Lines>> = Vec::new();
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
            let style = Style::cell(on(properties.and_then(|p| child(p, "tblHeader"))));
            let blank = || Block::found(style.clone(), String::new(), &Marks::new(), Vec::new());
            let mut cells = vec![blank(); get("gridBefore").unwrap_or_default().min(63)];
            let mut edges = vec![Lines::default(); cells.len()];
            let mut found = Vec::new();
            gather(row, "tc", &mut found);
            for cell in found {
                let properties = child(cell, "tcPr");
                self.formatting(properties);
                if self.hidden(properties) {
                    continue;
                }
                let above = std::mem::take(&mut self.blocks);
                let numbers = std::mem::take(&mut self.numbers);
                let deep = std::mem::replace(&mut self.deep, true);
                self.body(cell);
                self.close();
                self.deep = deep;
                // A list starts again in each cell.
                self.recount();
                self.numbers = numbers;
                let inner = std::mem::replace(&mut self.blocks, above);
                cells.push(self.cell(style.clone(), &inner));
                let own = &mut cells.last_mut().expect("one was just added").layout;
                own.fill = painted(properties.and_then(|p| child(p, "shd")));
                let stand = properties.and_then(|p| child(p, "vAlign"));
                own.stand = match stand.and_then(|n| value(n, "val")) {
                    Some("center" | "both") => Stand::Middle,
                    Some("bottom") => Stand::Bottom,
                    _ => Stand::Top,
                };
                edges.push(lines(properties, "tcBorders"));
                let borders = properties.and_then(|p| child(p, "tcBorders"));
                let turned = properties.and_then(|p| child(p, "textDirection"));
                let turned = turned.and_then(|n| value(n, "val"));
                if borders.is_some_and(fancy) || !matches!(turned, None | Some("lrTb" | "tb")) {
                    self.found.insert("cells");
                }
                let span = properties.and_then(|p| child(p, "gridSpan"));
                let span = span.and_then(|n| value(n, "val")?.parse::<usize>().ok());
                // Word itself stops at 63 columns.
                let more = span.unwrap_or(1).clamp(1, 63) - 1;
                let above = properties.and_then(|p| child(p, "vMerge"));
                if above.is_some_and(|n| value(n, "val") != Some("restart")) {
                    let cell = cells.last_mut().expect("one was just added");
                    cell.layout.join = Join::Up;
                    if !cell.vacant() {
                        self.found.insert("merged");
                    }
                }
                if self.room(more * 64) {
                    cells.extend((0..more).map(|_| {
                        let mut cell = blank();
                        cell.layout.join = Join::Left;
                        cell
                    }));
                    let own = *edges.last().expect("one was just added");
                    edges.resize(cells.len(), own);
                }
            }
            if !cells.is_empty() {
                table.rows.push(cells);
                sides.push(edges);
            }
        }
        let wide = table.rows.iter().map(Vec::len).max().unwrap_or_default();
        let blanks: usize = table.rows.iter().map(|row| wide - row.len()).sum();
        if !self.room(blanks.saturating_mul(64)) {
            return;
        }
        let widths: Vec<_> = child(node, "tblGrid")
            .into_iter()
            .flat_map(|grid| grid.children())
            .filter(|n| name(*n) == "gridCol")
            .map(|n| {
                value(n, "w")
                    .and_then(|v| v.parse::<u16>().ok())
                    .filter(|w| *w > 0)
            })
            .collect();
        for row in &mut table.rows {
            let last = Block::found(
                Style::cell(row[0].style.titled()),
                String::new(),
                &Marks::new(),
                Vec::new(),
            );
            row.resize(wide, last);
            // Equal columns already use the full available width. Keep
            // their canonical form independent of the source paper size.
            if widths.windows(2).any(|w| w[0] != w[1]) {
                for (cell, width) in row.iter_mut().zip(&widths) {
                    cell.layout.column = *width
                }
            }
        }
        if !table.rows.is_empty() {
            let high = table.rows.len();
            let place = |r: usize, c: usize| {
                let own = sides[r].get(c).copied().unwrap_or_default();
                let at = |i: usize, edge: bool, inside: usize| {
                    let usual = if edge { around[i] } else { around[inside] };
                    own[i].or(usual).unwrap_or(false)
                };
                let shown = [
                    (TOP, at(0, r == 0, 4)),
                    (RIGHT, at(1, c + 1 == wide, 5)),
                    (DOWN, at(2, r + 1 == high, 4)),
                    (LEFT, at(3, c == 0, 5)),
                ];
                shown.iter().filter(|s| s.1).map(|s| s.0).sum::<u8>()
            };
            let all = (0..high).map(|r| (0..wide).map(|c| place(r, c)).collect());
            let mut table = table.tidy();
            table.outlined(all.collect());
            self.blocks.push(table);
        }
    }

    /// What a paragraph of a cell keeps of its list.
    fn counted(&mut self, block: &Block) -> Option<Item> {
        match block.style {
            Style::Cell { .. } => block.layout.item,
            Style::Item { level, ordered } => {
                let form = match block.layout.form {
                    Form::Decimal => {
                        self.found.insert("numbering");
                        Form::Usual
                    }
                    form => form,
                };
                Some(Item {
                    ordered,
                    form,
                    level: level as u8,
                })
            }
            _ => None,
        }
    }

    /// The place that a link or a reference leads to. Those with a line are of the program.
    pub(super) fn bookmark(&mut self, node: Node) {
        if value(node, "name").is_some_and(|name| !name.starts_with('_')) {
            self.found.insert("bookmarks");
        }
    }

    /// A cell is one text, below its pictures. Its breaks say where a paragraph starts. A note has
    /// only lines.
    pub(super) fn cell(&mut self, mut style: Style, inner: &[Block]) -> Block {
        if inner.iter().any(|b| b.style == Style::Table) {
            self.found.insert("merged");
        }
        let (all, inner): (Vec<_>, Vec<_>) =
            (inner.iter().cloned()).partition(|b| matches!(b.style, Style::Image(_)));
        let inner = &inner;
        match &mut style {
            Style::Cell { pictures, .. } => {
                let known = all.iter().flat_map(|b| b.style.pictures());
                pictures.extend(known.take(CELL_PICTURES).cloned());
                if all.len() > CELL_PICTURES {
                    self.found.insert("images");
                }
            }
            // A note has only words.
            _ if !all.is_empty() => drop(self.found.insert("images")),
            _ => {}
        }
        let (mut text, mut marks, mut notes) = (String::new(), Marks::new(), Vec::new());
        let inside = matches!(style, Style::Cell { .. });
        let wordless = leaves(inner).all(|b| b.text.is_empty()) && leaves(inner).count() < 2;
        let align = match all.first().filter(|_| wordless) {
            Some(picture) => picture.layout.align,
            None => (leaves(inner).next()).map_or(Align::Start, |b| b.layout.align),
        };
        let mut list = None;
        for (i, block) in leaves(inner).enumerate() {
            let item = if inside { self.counted(block) } else { None };
            let own = block.layout;
            let spaced = own.before.or(own.after).or(own.line).is_some();
            if inside
                && (matches!(block.style, Style::Heading { .. } | Style::Quote)
                    || own.indent > 0
                    || own.first != 0
                    || spaced)
            {
                self.found.insert("cells");
            }
            if i == 0 {
                list = item;
            } else {
                text.push(BREAK);
                let align = Some(own.align).filter(|own| *own != align);
                let start = Mark::Para(Para { item, align });
                marks.push(inside.then_some(start).into_iter().collect());
            }
            text += &block.text;
            marks.extend(block.marks());
            notes.extend(block.notes.iter().cloned());
        }
        if !text.is_empty() && all.iter().any(|b| b.layout.align != align) {
            self.found.insert("inline");
        }
        let mut cell = Block::found(style, text, &marks, notes);
        if inside {
            (cell.layout.align, cell.layout.item) = (align, list);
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
            let list = self.parts.lists.0.get(&id).cloned().unwrap_or_default();
            (id, list)
        });
        // Level 9 stands for body text.
        let heading = outline(properties).or(named.heading).filter(|n| *n < 9);
        self.entry = named.entry;
        if !named.entry {
            let direct = |name| on(properties.and_then(|p| child(p, name)));
            let own = id.and_then(|id| self.parts.styles.named.get(id));
            for (lost, kind) in [
                (named.framed || framed(properties), "frames"),
                (own.is_some_and(|own| own.custom), "styles"),
                // A title stays with what follows it here too.
                (
                    heading.is_none() && (direct("keepNext") || direct("keepLines")),
                    "flow",
                ),
            ] {
                if lost {
                    self.found.insert(kind);
                }
            }
        }
        self.stops = named.stops || stops(properties);
        let (style, form) = self.listed(list, at, heading, named.quote);
        let mut fixed = false;
        let space = Space::read(properties, &mut fixed).over(named.space);
        if fixed {
            self.found.insert("spacing");
        }
        self.layout = space.layout(
            align(properties).or(named.align).unwrap_or_default(),
            on(properties.and_then(|p| child(p, "pageBreakBefore"))),
            form,
        );
        (style, named.look.plain())
    }

    /// The style of a paragraph at this level of a list, and how it counts.
    pub(super) fn listed(
        &mut self,
        list: Option<(String, List)>,
        at: usize,
        heading: Option<u64>,
        quote: bool,
    ) -> (Style, Form) {
        let own = |(_, list): &(String, List)| list.levels.get(&at).cloned().unwrap_or_default();
        let shape = list.as_ref().map(own);
        let counts = shape
            .as_ref()
            .is_some_and(|l| l.kind != "bullet" && l.kind != "none");
        // How many numbers it shows, and whether DocGit writes them in the same way.
        let words = shape.as_ref().map_or("", |l| l.words.as_str());
        let shown = words.matches('%').count();
        self.number = match &list {
            Some((id, list)) if counts && at < 9 && !self.entry => {
                Some((self.count(id, list, at), shown))
            }
            _ => None,
        };
        let kind = shape.as_ref().map_or("", |l| l.kind.as_str());
        let plain: String = words.chars().filter(|c| !c.is_whitespace()).collect();
        let dotted = |from: usize| -> String {
            let all: Vec<_> = (from..=at + 1).map(|n| format!("%{n}")).collect();
            all.join(".")
        };
        let many = shown > 1 || (shown == 1 && plain == format!("%{}", at + 1));
        let mut form = Form::Usual;
        let mut exact = true;
        let style = if let Some(level) = heading {
            let numbered = counts && shown > 0;
            if numbered && !words.to_lowercase().starts_with("article") {
                form = Form::Decimal;
                exact = kind == "decimal" && plain.trim_end_matches('.') == dotted(1);
            }
            if numbered {
                self.depth = shown;
            } else if counts {
                self.number = None;
            }
            Style::Heading {
                level: level.min(2) + 1,
                numbered,
            }
        } else if list.is_some() && kind != "none" {
            let mut level = at + 1;
            if counts {
                let end = format!("%{}", at + 1);
                form = match kind {
                    "decimal" if many => Form::Decimal,
                    "lowerLetter" | "upperLetter" => Form::Letter,
                    "lowerRoman" | "upperRoman" => Form::Roman,
                    _ => Form::Usual,
                };
                exact = match form {
                    Form::Decimal => {
                        plain.trim_end_matches('.') == dotted(at + 2 - shown.min(at + 1))
                    }
                    Form::Usual => kind == "decimal" && plain == end + ".",
                    _ => kind.starts_with("lower") && plain == end + ")",
                };
                // A clause counts its level from the heading above it.
                if form == Form::Decimal {
                    level = shown.saturating_sub(self.depth).max(1);
                }
            }
            if level > 4 {
                self.found.insert("numbering");
            }
            Style::Item {
                level: level.min(4) as u64,
                ordered: counts,
            }
        } else if quote {
            Style::Quote
        } else {
            Style::Paragraph
        };
        if !exact {
            self.found.insert("numbering");
        }
        (style, form)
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
        if self.entry {
            // The entries follow the headings here too. Where they stand is all there is to keep.
            if self
                .blocks
                .last()
                .is_none_or(|b| b.style != Style::Contents)
            {
                self.style = Style::Contents;
                self.end();
            }
            return;
        }
        self.inline(node, self.look.clone());
        if self.stops && self.text.contains('\t') {
            self.found.insert("tabs");
        }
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
                    if odd(properties) {
                        self.found.insert("effects");
                    }
                    let style = properties.and_then(|p| child(p, "rStyle"));
                    let named = style.and_then(|n| value(n, "val"));
                    let named = named.map(|id| self.parts.styles.get(Some(id)).look);
                    let look = named.unwrap_or_default().over(look.clone());
                    let own = Look::read(properties, &self.parts.theme);
                    self.inline(node, own.over(look));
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
                    self.write(written, look.clone());
                }
                "tab" | "ptab" => self.write("\t", look.clone()),
                "noBreakHyphen" => self.write("\u{2011}", look.clone()),
                "softHyphen" => self.write("\u{ad}", look.clone()),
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
                    self.write(&symbol.unwrap_or('\u{fffd}').to_string(), look.clone());
                }
                "ins" | "del" | "moveFrom" | "moveTo" => {
                    if self.shown(node) {
                        self.inline(node, look.clone());
                    }
                }
                "sdt" => {
                    if let Some(content) = child(node, "sdtContent") {
                        self.inline(content, look.clone());
                    }
                }
                "ruby" => {
                    if let Some(base) = child(node, "rubyBase") {
                        self.inline(base, look.clone());
                    }
                }
                "AlternateContent" => {
                    if let Some(first) = node.children().find(Node::is_element) {
                        self.inline(first, look.clone());
                    }
                }
                "hyperlink" => {
                    let to = value(node, "id").and_then(|id| self.links.get(id));
                    if value(node, "id").is_none() && value(node, "anchor").is_some() {
                        // It leads to a place in the text.
                        self.found.insert("fields");
                    }
                    let above = std::mem::replace(&mut self.link, to.cloned());
                    self.inline(node, look.clone());
                    self.link = above;
                }
                "smartTag" | "customXml" | "dir" | "bdo" => self.inline(node, look.clone()),
                "fldSimple" => {
                    self.found.insert("fields");
                    self.inline(node, look.clone());
                }
                "instrText" | "delInstrText" => drop(self.found.insert("fields")),
                "footnoteReference" => self.note("footnote", node),
                "endnoteReference" => self.note("endnote", node),
                "commentRangeStart" | "commentRangeEnd" | "commentReference" => self.remark(node),
                "drawing" | "pict" => {
                    if let Some(picture) = drawn(node, &self.parts.pictures) {
                        if node.descendants().any(positioned) {
                            self.found.insert("inline");
                        }
                        self.image(picture);
                        continue;
                    }
                    let boxed = node.descendants().any(|n| name(n) == "txbxContent");
                    if boxed {
                        self.object(node, "box");
                    } else if !node.children().any(|n| n.is_element())
                        || node
                            .descendants()
                            .any(|n| matches!(n.tag_name().name(), "blip" | "imagedata"))
                    {
                        self.found.insert("images");
                    } else {
                        self.object(node, "drawing");
                    }
                }
                "object" | "control" | "contentPart" | "subDoc" => self.object(node, "embedded"),
                "bookmarkStart" => self.bookmark(node),
                "oMath" => self.object(node, "equation"),
                _ => {}
            }
        }
    }

    /// The edges of the words that a comment is about, and the place of its sign.
    fn remark(&mut self, node: Node) {
        let id = value(node, "id").and_then(|id| self.parts.remarks.get(id));
        let Some(&number) = id else {
            if name(node) == "commentReference" {
                self.found.insert("comments");
            }
            return;
        };
        match name(node) {
            "commentRangeStart" if self.open.len() < TOGETHER => drop(self.open.insert(number)),
            "commentRangeStart" => {}
            "commentRangeEnd" => drop(self.open.remove(&number)),
            _ if self.bare.len() < TOGETHER => drop(self.bare.insert(number)),
            _ => {}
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

/// The comments of a file, in its order, by their numbers in the main part.
fn remarks(
    xml: Option<String>,
    threads: Option<String>,
) -> Result<(Vec<Remark>, BTreeMap<String, usize>), Error> {
    let (mut all, mut ids) = (Vec::new(), BTreeMap::new());
    let Some(xml) = xml else {
        return Ok((all, ids));
    };
    let document = parse(&xml)?;
    // The answers point to the last paragraph of a comment.
    let mut ends: BTreeMap<String, usize> = BTreeMap::new();
    for node in document.root_element().children() {
        if name(node) != "comment" {
            continue;
        }
        let mut lines = Vec::new();
        for p in node.descendants().filter(|n| name(*n) == "p") {
            let mut line = String::new();
            for part in p.descendants() {
                match name(part) {
                    "t" => line += part.text().unwrap_or_default(),
                    "tab" => line.push('\t'),
                    "br" | "cr" => line.push('\n'),
                    _ => {}
                }
            }
            lines.push(line);
            if let Some(id) = value(p, "paraId") {
                ends.insert(id.to_owned(), all.len());
            }
        }
        let who = value(node, "author").unwrap_or_default();
        let who = who.replace(char::is_control, " ");
        ids.insert(value(node, "id").unwrap_or_default().to_owned(), all.len());
        all.push(Remark {
            who: who.trim().chars().take(200).collect(),
            date: value(node, "date").unwrap_or_default().to_owned(),
            text: lines.join("\n").replace('\0', "").trim().to_owned(),
            ..Remark::default()
        });
    }
    if let Some(xml) = threads {
        for node in parse(&xml)?.root_element().children() {
            let end = |key| value(node, key).and_then(|id| ends.get(id)).copied();
            let Some(own) = end("paraId") else { continue };
            // An answer comes after what it answers, so none can go in circles.
            all[own].parent = end("paraIdParent").filter(|p| *p < own);
            all[own].done = matches!(value(node, "done"), Some("1" | "true"));
        }
    }
    Ok((all, ids))
}

/// Where the words of each comment are, and what they say.
fn places(blocks: &[Block]) -> BTreeMap<usize, (Vec<Spot>, String)> {
    let mut out: BTreeMap<usize, (Vec<Spot>, String)> = BTreeMap::new();
    for (line, block) in leaves(blocks).enumerate() {
        let mut here: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
        for (at, marks) in block.marks().iter().enumerate() {
            for mark in marks {
                if let Mark::Remark(number) = mark {
                    here.entry(*number).or_insert((at, at)).1 = at + 1;
                }
            }
        }
        for (number, (from, to)) in here {
            let (places, quote) = out.entry(number).or_default();
            if !places.is_empty() {
                quote.push('\n');
            }
            quote.extend(block.text.chars().skip(from).take(to - from));
            places.push(Spot { line, from, to });
        }
    }
    out
}

/// The size or the font that nearly all words name, if there is one: it says nothing of any of
/// them, and belongs to the whole document.
fn usual(blocks: &[Block], kind: fn(&Mark) -> bool) -> Option<Mark> {
    let mut sizes: BTreeMap<Mark, usize> = BTreeMap::new();
    let mut all = 0;
    for block in leaves(blocks) {
        for (c, marks) in block.text.chars().zip(block.marks()) {
            if c.is_whitespace() || matches!(block.style, Style::Heading { .. }) {
                continue;
            }
            all += 1;
            let size = marks.into_iter().find(kind);
            *size.map_or(&mut 0, |m| sizes.entry(m).or_default()) += 1;
        }
    }
    let found = sizes.into_iter().max_by_key(|(_, count)| *count)?;
    (found.1 * 10 >= all * 9).then_some(found.0)
}

/// Move the usual size and font of the words to the page. The few words that named none keep the
/// one they had. `size` and `font` are those of the document, if it says.
pub(super) fn plainly(
    blocks: &mut [Block],
    size: Option<u16>,
    font: Option<String>,
) -> (u16, String) {
    // The font of DocGit has letters as wide as those of this one.
    const OWN: &str = "Times New Roman";
    let sizes = |m: &Mark| matches!(m, Mark::Size(12..=48));
    let fonts = |m: &Mark| matches!(m, Mark::Font(_));
    let below = size.unwrap_or(22).clamp(12, 48);
    let under = font.unwrap_or_else(|| OWN.into());
    let mut out = (below, under.clone());
    if let Some(mark) = usual(blocks, sizes) {
        settled(blocks, &mark, Mark::Size(below));
        if let Mark::Size(size) = mark {
            out.0 = size;
        }
    }
    if let Some(mark) = usual(blocks, fonts) {
        settled(blocks, &mark, Mark::Font(under));
        if let Mark::Font(font) = mark {
            out.1 = font;
        }
    }
    out.1 = Some(out.1).filter(|f| f != OWN).unwrap_or_default();
    out
}
fn settled(blocks: &mut [Block], usual: &Mark, before: Mark) {
    let same = |a: &Mark| std::mem::discriminant(a) == std::mem::discriminant(usual);
    for block in blocks {
        if matches!(block.style, Style::Object(_)) {
            continue;
        }
        // A heading has a size of its own when it names none.
        if matches!(
            (&block.style, usual),
            (Style::Heading { .. }, Mark::Size(_))
        ) {
            continue;
        }
        if before != *usual && !matches!(block.style, Style::Heading { .. }) {
            block.fill(&before, &same);
        }
        block.unmark(usual);
    }
}

/// The footnotes or endnotes of a document, by their number.
fn notes(
    xml: &str,
    links: &BTreeMap<String, Mark>,
    kind: &'static str,
    parts: &Parts,
    accept: bool,
    settled: Option<Ours>,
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
        reader.deep = true;
        reader.links = links;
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

/// The words and the pictures of a header or a footer, in its three places.
type Around = ([String; 3], Places);

/// What cannot be kept is reported.
fn around(
    xml: &str,
    pictures: &BTreeMap<String, Vec<u8>>,
    found: &mut Found,
) -> Result<Around, Error> {
    /// The place, the texts, and the field being read with whether its result follows.
    struct Words<'a> {
        at: usize,
        texts: [String; 3],
        drawn: Places,
        pictures: &'a BTreeMap<String, Vec<u8>>,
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
        fn picture(&mut self, node: Node) {
            let Some(picture) = drawn(node, self.pictures) else {
                self.found.insert("headers");
                return;
            };
            let mut at = self.at;
            let all = |parent: Node<'_, '_>, name: &str| {
                let found = parent.descendants().find(|n| n.tag_name().name() == name);
                found.map(|n| n.id())
            };
            let get = |id| node.document().get_node(id);
            if let Some(anchor) = all(node, "anchor").and_then(get) {
                // It floats, so only the side that it stands at can be kept.
                self.found.insert("headers");
                let side = all(anchor, "positionH")
                    .and_then(get)
                    .and_then(|n| all(n, "align"))
                    .and_then(get);
                at = match side.and_then(|n| n.text()) {
                    Some("left" | "inside") => 0,
                    Some("center") => 1,
                    Some("right" | "outside") => 2,
                    _ => at,
                };
            } else if !self.texts[at].trim().is_empty() {
                self.found.insert("headers");
            }
            match &mut self.drawn[at] {
                Some(_) => drop(self.found.insert("headers")),
                empty => *empty = Some(picture),
            }
        }
        fn read(&mut self, parent: Node) {
            for node in parent.children().filter(Node::is_element) {
                match name(node) {
                    "drawing" | "pict" => self.picture(node),
                    "AlternateContent" => {
                        if let Some(first) = node.children().find(Node::is_element) {
                            self.read(first);
                        }
                    }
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
                    "tbl" | "object" | "br" => {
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
    let mut out: Option<Around> = None;
    for paragraph in paragraphs {
        let start = match align(child(paragraph, "pPr")) {
            Some(Align::Center) => 1,
            Some(Align::End) => 2,
            _ => 0,
        };
        let mut words = Words {
            at: start,
            texts: Default::default(),
            drawn: Default::default(),
            pictures,
            field: None,
            found: &mut *found,
        };
        words.read(paragraph);
        let drawn = words.drawn;
        let texts = words.texts.map(|text| {
            let text = text.trim();
            text.chars().take(200).collect::<String>()
        });
        if texts.iter().all(String::is_empty) && drawn.iter().all(Option::is_none) {
            continue;
        }
        match &mut out {
            None => out = Some((texts, drawn)),
            // More lines than one do not fit. Those that use another place can stay.
            Some(out) => {
                for (old, new) in out.0.iter_mut().zip(texts) {
                    if old.is_empty() {
                        *old = new;
                    } else if !new.is_empty() {
                        found.insert("headers");
                    }
                }
                for (old, new) in out.1.iter_mut().zip(drawn) {
                    if old.is_none() {
                        *old = new;
                    } else if new.is_some() {
                        found.insert("headers");
                    }
                }
            }
        }
    }
    if document.descendants().any(|n| name(n) == "tbl") {
        found.insert("headers");
    }
    if name(document.root_element()) != "hdr" && name(document.root_element()) != "ftr" {
        found.insert("headers");
    }
    Ok(out.unwrap_or_default())
}

/// A part of the file, and its pictures.
type Loaded = (String, BTreeMap<String, Vec<u8>>);

/// The setup of the pages. DocGit has one for the whole document.
fn setup(
    body: Node,
    load: &impl Fn(&str) -> Result<Option<Loaded>, Error>,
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
    let columns = |section: &Node| {
        let count = child(*section, "cols").and_then(|n| value(n, "num"));
        count.is_some_and(|n| n != "1")
    };
    if sections.len() > 1 || sections.iter().any(columns) {
        found.insert("columns");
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
        if let Some((xml, pictures)) = load(id)? {
            all.insert((kind, which), around(&xml, &pictures, found)?);
        }
    }
    let none = Around::default();
    for (kind, texts, pictures) in [
        (
            "headerReference",
            &mut page.header,
            &mut page.header_pictures,
        ),
        (
            "footerReference",
            &mut page.footer,
            &mut page.footer_pictures,
        ),
    ] {
        let get = |which| all.get(&(kind, which)).unwrap_or(&none);
        let usual = get("default");
        (*texts, *pictures) = usual.clone();
        if get("first") != &none || (get("even") != &none && get("even") != usual) {
            found.insert("headers");
        }
    }
    // A picture that is higher than its margin is made smaller.
    if page.fitted() != page {
        found.insert("headers");
    }
    Ok(page)
}

/// The text as one reading gives it, whether it has tracked changes, what it leaves out, and the
/// comments about whole paragraphs or about blocks without words.
pub(super) type Reading = (
    Vec<Block>,
    bool,
    Found,
    BTreeSet<usize>,
    Vec<(usize, usize)>,
);

impl Reader<'_> {
    pub(super) fn conclude(mut self) -> Result<Reading, Error> {
        self.close();
        if self.blocks.is_empty() {
            self.end();
        }
        self.recount();
        match self.repeated > REPEATED {
            true => Err(Error::TooLarge),
            false => Ok((
                self.blocks,
                self.tracked,
                self.found,
                self.whole,
                self.pinned,
            )),
        }
    }
}

/// Both readings of a file together. The page has only the size and the font of its text.
pub(super) fn settle(
    (mut blocks, one, mut found, whole, pinned): Reading,
    (mut rejected, other, more, before, _): Reading,
    mut remarks: Vec<Remark>,
    size_below: Option<u16>,
    font_below: Option<String>,
) -> Word {
    let mut about = places(&blocks);
    for (block, number) in pinned {
        let line = leaves(&blocks[..block]).count();
        let (from, to) = (0, 0);
        let place = about.entry(number).or_default();
        place.0.push(Spot { line, from, to });
        place.0.sort_by_key(|spot| spot.line);
    }
    let (size, font) = plainly(&mut blocks, size_below, font_below);
    let earlier = places(&rejected);
    for (number, remark) in remarks.iter_mut().enumerate() {
        // About deleted words, which are not in the text any more.
        let said = earlier.get(&number).is_some_and(|e| !e.1.is_empty());
        let bare = |about: &(Vec<Spot>, String)| about.1.is_empty();
        let bare = whole.contains(&number) || about.get(&number).is_some_and(bare);
        let gone = bare && said && !before.contains(&number);
        if let Some((_, quote)) = earlier.get(&number) {
            remark.quote = quote.clone();
        }
        if let Some((places, quote)) = about.get(&number).filter(|_| !gone) {
            (remark.places, remark.quote) = (places.clone(), quote.clone());
        }
    }
    let read = blocks.iter_mut().chain(&mut rejected);
    read.for_each(Block::unremark);
    found.extend(more);
    let page = Page {
        text: size,
        font,
        ..Page::default()
    };
    let lines = |blocks: &[Block]| leaves(blocks).map(Block::bare).collect();
    Word {
        lines: lines(&blocks),
        page,
        rejected: (one || other).then(|| lines(&rejected)),
        blocks,
        found,
        remarks,
        sources: Vec::new(),
        usual: (None, None),
    }
}

pub fn read(file: &[u8]) -> Result<Word, Error> {
    read_after(file, None)
}

/// Read a file that came with tracked changes of our own. They are not changes of its author.
pub fn read_after(file: &[u8], settled: Option<Ours>) -> Result<Word, Error> {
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
    let external = |links: &[Link]| {
        links
            .iter()
            .filter(|l| l.kind == "hyperlink" && l.outside)
            .filter_map(|l| Some((l.id.clone(), Mark::parse(&format!("link:{}", l.to))?)))
            .collect::<BTreeMap<_, _>>()
    };
    let note_links = |kind: &str| -> Result<_, Error> {
        let Some(link) = near.iter().find(|l| l.kind == kind && !l.outside) else {
            return Ok(BTreeMap::new());
        };
        let path = inside(folder, &link.to);
        let (base, file) = path.rsplit_once('/').unwrap_or(("", &path));
        Ok(external(&links(
            &package,
            &inside(base, &format!("_rels/{file}.rels")),
        )?))
    };
    let theme = part("theme")?.map_or(Ok(Theme::default()), |xml| Theme::read(&xml))?;
    let images = |near: &[Link], folder: &str| -> Result<BTreeMap<String, Vec<u8>>, Error> {
        let mut pictures = BTreeMap::new();
        for link in near.iter().filter(|l| l.kind == "image" && !l.outside) {
            if let Some(bytes) = package.get(&inside(folder, &link.to))? {
                pictures.insert(link.id.clone(), bytes);
            }
        }
        Ok(pictures)
    };
    let pictures = images(&near, folder)?;
    let (remarks, ids) = remarks(part("comments")?, part("commentsExtended")?)?;
    let parts = Parts {
        remarks: ids,
        styles: part("styles")?.map_or(Ok(Styles::default()), |xml| Styles::read(&xml, &theme))?,
        theme,
        lists: part("numbering")?.map_or(Ok(Lists::default()), |xml| Lists::read(&xml))?,
        links: external(&near),
        pictures,
    };
    let foot = [
        ("footnote", part("footnotes")?, note_links("footnotes")?),
        ("endnote", part("endnotes")?, note_links("endnotes")?),
    ];

    let mut sources = Vec::new();
    let mut reading = |accept| {
        let mut found = BTreeMap::new();
        let mut tracked = false;
        for (kind, xml, links) in &foot {
            if let Some(xml) = xml {
                tracked |= notes(xml, links, kind, &parts, accept, settled, &mut found)?;
            }
        }
        let mut reader = Reader::new(accept, settled, &parts, &found);
        reader.tracked = tracked;
        reader.body(body);
        if accept {
            sources = std::mem::take(&mut reader.sources);
        }
        reader.conclude()
    };
    let mut word = settle(
        reading(true)?,
        reading(false)?,
        remarks,
        parts.styles.size,
        parts.styles.font.clone(),
    );
    word.sources = sources;
    word.usual = (parts.styles.size, parts.styles.font.clone());
    let load = |id: &str| -> Result<Option<Loaded>, Error> {
        let Some(link) = near.iter().find(|l| l.id == id && !l.outside) else {
            return Ok(None);
        };
        let path = inside(folder, &link.to);
        let Some(xml) = package.get(&path)? else {
            return Ok(None);
        };
        // The links of a header are its own.
        let (folder, file) = path.rsplit_once('/').unwrap_or(("", &path));
        let near = links(&package, &inside(folder, &format!("_rels/{file}.rels")))?;
        Ok(Some((text(xml)?, images(&near, folder)?)))
    };
    let page = setup(body, &load, &mut word.found)?;
    word.page = Page {
        text: word.page.text,
        font: std::mem::take(&mut word.page.font),
        ..page
    };
    Ok(word)
}
