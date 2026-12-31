//! The document: blocks with an identity of their own, and the files that hold them in a commit.
use crate::{
    compare,
    picture::Picture,
    store::{Edits, Error, Files, Result},
};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Stands for a footnote in the text of a block. It is never part of what people write.
pub const NOTE: char = '\u{fffc}';
/// A line break inside a paragraph. A line feed ends the block in its file.
pub const BREAK: char = '\u{2028}';

/// In the order in which the editor nests them.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mark {
    Strong,
    Em,
    Underline,
    Strike,
    Super,
    Sub,
    /// Shown in capitals. The letters stay as they were typed.
    Caps,
    SmallCaps,
    /// In a font whose letters are all as wide.
    Code,
    /// One of the names that Word has for them.
    Highlight(String),
    /// `#rrggbb`, in lowercase.
    Color(String),
    /// In half points, as in Word.
    Size(u16),
    /// The name of a font, which this computer may not have.
    Font(String),
    Link(String),
    /// Only on a [`BREAK`] in a cell: a paragraph starts after it, and not only a line.
    Para(Para),
    /// Words that a comment of a file is about. Only while it is read, never in a document.
    Remark(usize),
}

/// A name that is safe in a style sheet and in a file.
fn font(name: &str) -> Option<String> {
    let odd = |c: char| c.is_control() || "\"'\\;:{}<>,".contains(c);
    let fits = !name.is_empty() && name.chars().count() <= 60 && name.trim() == name;
    (fits && !name.contains(odd)).then(|| name.to_owned())
}

pub const HIGHLIGHTS: [&str; 16] = [
    "black",
    "blue",
    "cyan",
    "darkBlue",
    "darkCyan",
    "darkGray",
    "darkGreen",
    "darkMagenta",
    "darkRed",
    "darkYellow",
    "green",
    "lightGray",
    "magenta",
    "red",
    "yellow",
    "white",
];

impl Mark {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "strong" => Self::Strong,
            "em" => Self::Em,
            "underline" => Self::Underline,
            "strike" => Self::Strike,
            "super" => Self::Super,
            "sub" => Self::Sub,
            "caps" => Self::Caps,
            "smallcaps" => Self::SmallCaps,
            "code" => Self::Code,
            _ => {
                if let Some(name) = name.strip_prefix("highlight:") {
                    let known = HIGHLIGHTS.contains(&name);
                    return known.then(|| Self::Highlight(name.to_owned()));
                }
                if let Some(color) = name.strip_prefix("color:") {
                    let hex = color.strip_prefix('#')?;
                    let digit = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
                    let whole = hex.len() == 6 && hex.bytes().all(digit);
                    return whole.then(|| Self::Color(color.to_owned()));
                }
                if let Some(size) = name.strip_prefix("size:") {
                    let size: u16 = size.parse().ok()?;
                    return (2..=400).contains(&size).then_some(Self::Size(size));
                }
                if let Some(name) = name.strip_prefix("font:") {
                    return font(name).map(Self::Font);
                }
                if let Some(name) = name.strip_prefix("para:") {
                    return Para::parse(name).map(Self::Para);
                }
                let to = name.strip_prefix("link:")?;
                // A link never runs anything and never reads a file.
                let safe = ["http://", "https://", "mailto:"].iter().any(|scheme| {
                    (to.get(..scheme.len())).is_some_and(|s| s.eq_ignore_ascii_case(scheme))
                });
                let odd = |c: char| c.is_control() || c.is_whitespace();
                if !safe || to.len() > 2000 || to.contains(odd) {
                    return None;
                }
                Self::Link(to.to_owned())
            }
        })
    }

    pub fn name(&self) -> String {
        match self {
            Self::Strong => "strong".into(),
            Self::Em => "em".into(),
            Self::Underline => "underline".into(),
            Self::Strike => "strike".into(),
            Self::Super => "super".into(),
            Self::Sub => "sub".into(),
            Self::Caps => "caps".into(),
            Self::SmallCaps => "smallcaps".into(),
            Self::Code => "code".into(),
            Self::Highlight(name) => format!("highlight:{name}"),
            Self::Color(color) => format!("color:{color}"),
            Self::Size(size) => format!("size:{size}"),
            Self::Font(name) => format!("font:{name}"),
            Self::Link(to) => format!("link:{to}"),
            Self::Para(para) => format!("para:{}", para.name()),
            Self::Remark(number) => format!("remark:{number}"),
        }
    }

    /// A character has at most one mark of each of these kinds.
    fn alone(&self) -> u8 {
        match self {
            Self::Super | Self::Sub => 1,
            Self::Highlight(_) => 2,
            Self::Color(_) => 3,
            Self::Size(_) => 4,
            Self::Link(_) => 5,
            Self::Font(_) => 6,
            Self::Caps | Self::SmallCaps => 7,
            Self::Para(_) => 8,
            _ => 0,
        }
    }
}

/// A paragraph of a list in a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Item {
    pub ordered: bool,
    /// Never [`Form::Decimal`].
    pub form: Form,
    /// From 1 to 4.
    pub level: u8,
}

impl Item {
    fn parse(name: &str) -> Option<Self> {
        let (kind, level) = name.split_at_checked(name.len().checked_sub(1)?)?;
        let level = level.parse().ok().filter(|n| (1..=4).contains(n))?;
        let (ordered, form) = match kind {
            "bullet" => (false, Form::Usual),
            "number" => (true, Form::Usual),
            "letter" => (true, Form::Letter),
            "roman" => (true, Form::Roman),
            _ => return None,
        };
        Some(Self {
            ordered,
            form,
            level,
        })
    }

    fn name(self) -> String {
        let kind = match (self.ordered, self.form) {
            (false, _) => "bullet",
            (true, Form::Letter) => "letter",
            (true, Form::Roman) => "roman",
            (true, _) => "number",
        };
        format!("{kind}{}", self.level)
    }
}

/// What a paragraph in a cell is, from the second one on. The cell says it of the first one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Para {
    pub item: Option<Item>,
    /// Where it is not that of the cell.
    pub align: Option<Align>,
}

impl Para {
    fn parse(name: &str) -> Option<Self> {
        let (item, align) = match name.split_once(':') {
            Some((item, align)) => (item, Some(align)),
            None => (name, None),
        };
        Some(Self {
            item: match item {
                "text" => None,
                item => Some(Item::parse(item)?),
            },
            align: match align {
                None => None,
                Some("start") => Some(Align::Start),
                Some("center") => Some(Align::Center),
                Some("end") => Some(Align::End),
                Some("justify") => Some(Align::Justify),
                Some(_) => return None,
            },
        })
    }

    fn name(self) -> String {
        let item = self.item.map_or("text".into(), Item::name);
        let align = match self.align {
            None => "",
            Some(Align::Start) => ":start",
            Some(Align::Center) => ":center",
            Some(Align::End) => ":end",
            Some(Align::Justify) => ":justify",
        };
        item + align
    }
}

/// One paragraph of a cell: its characters, and what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paragraph {
    pub from: usize,
    pub to: usize,
    pub item: Option<Item>,
    pub align: Align,
}

impl Paragraph {
    /// The block that it would be outside a cell, to number it.
    pub fn block(&self) -> Block {
        let style = self.item.map_or(Style::Paragraph, |item| Style::Item {
            level: item.level.into(),
            ordered: item.ordered,
        });
        let mut block = Block::new(String::new(), style, "");
        block.layout.form = self.item.map_or(Form::Usual, |item| item.form);
        block
    }
}

/// Where the words of a cell stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stand {
    #[default]
    Top,
    Middle,
    Bottom,
}

/// The sides of a cell, as they are written.
pub const SIDES: [(u8, char); 4] = [(TOP, 't'), (RIGHT, 'r'), (DOWN, 'b'), (LEFT, 'l')];
pub const TOP: u8 = 1;
pub const RIGHT: u8 = 2;
pub const DOWN: u8 = 4;
pub const LEFT: u8 = 8;
pub const AROUND: u8 = 15;

/// The colour behind the titles of a table with lines.
pub const TITLES: u32 = 0xf0f0f2;

const WHITE: u32 = 0xffffff;

/// Whether white letters are easier to read on this colour than black ones.
pub fn dark(color: u32) -> bool {
    let part = |at: u32| color >> at & 0xff;
    299 * part(16) + 587 * part(8) + 114 * part(0) < 128_000
}

/// More pictures than these in one cell are not read.
pub const CELL_PICTURES: usize = 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Object {
    pub kind: &'static str,
    /// Only filtered XML has an asset. Other objects carry their readable words alone.
    pub xml: Option<String>,
    pub bytes: crate::picture::Bytes,
}

impl Object {
    fn parse(from: &Value) -> Option<Self> {
        let kind = ["equation", "box", "drawing", "embedded"]
            .into_iter()
            .find(|k| from["object"] == *k)?;
        let xml = match &from["xml"] {
            Value::Null => None,
            value if kind != "embedded" => {
                Some(crate::store::Id::parse(value.as_str()?)?.to_string())
            }
            _ => return None,
        };
        Some(Self {
            kind,
            xml,
            bytes: Default::default(),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Style {
    Paragraph,
    Heading {
        level: u64,
        numbered: bool,
    },
    Item {
        level: u64,
        ordered: bool,
    },
    Quote,
    /// The table of contents. It has no text of its own: it follows the headings.
    Contents,
    /// A picture on a line of its own, without text.
    Image(Picture),
    Object(Object),
    Table,
    /// Only in a table.
    Cell {
        header: bool,
        /// They stand above the words.
        pictures: Vec<Picture>,
    },
    /// The body of a footnote, only beside its reference.
    Note,
}

impl Style {
    fn parse(from: &Value) -> Option<Self> {
        let flag = |key: &str| match &from[key] {
            Value::Null => Some(false),
            value => value.as_bool(),
        };
        let level = |most| from["level"].as_u64().filter(|n| (1..=most).contains(n));
        Some(match from["kind"].as_str()? {
            "paragraph" => Self::Paragraph,
            "heading" => Self::Heading {
                level: level(3)?,
                numbered: flag("numbered")?,
            },
            "item" => Self::Item {
                level: level(4)?,
                ordered: flag("ordered")?,
            },
            "quote" => Self::Quote,
            "contents" => Self::Contents,
            "object" => Self::Object(Object::parse(from)?),
            "image" => Self::Image(Picture::parse(from)?),
            "table" => Self::Table,
            "cell" => Self::Cell {
                header: flag("header")?,
                pictures: match &from["pictures"] {
                    Value::Null => Vec::new(),
                    all => {
                        let all = all.as_array().filter(|all| all.len() <= CELL_PICTURES)?;
                        all.iter().map(Picture::parse).collect::<Option<_>>()?
                    }
                },
            },
            "note" => Self::Note,
            _ => return None,
        })
    }

    pub fn cell(header: bool) -> Self {
        Self::Cell {
            header,
            pictures: Vec::new(),
        }
    }

    /// Whether it is a cell that holds a title.
    pub fn titled(&self) -> bool {
        matches!(self, Self::Cell { header: true, .. })
    }

    pub fn pictures(&self) -> &[Picture] {
        match self {
            Self::Image(picture) => std::slice::from_ref(picture),
            Self::Cell { pictures, .. } => pictures,
            _ => &[],
        }
    }

    pub fn pictures_mut(&mut self) -> &mut [Picture] {
        match self {
            Self::Image(picture) => std::slice::from_mut(picture),
            Self::Cell { pictures, .. } => pictures,
            _ => &mut [],
        }
    }

    /// Whether a block of this style can stand here. `inside` is the block that holds it.
    fn fits(&self, inside: Option<&Style>) -> bool {
        match self {
            Self::Cell { .. } => inside == Some(&Self::Table),
            Self::Note => inside.is_some_and(|s| !matches!(s, Self::Table | Self::Note)),
            _ => inside.is_none(),
        }
    }

    pub fn json(&self) -> Map<String, Value> {
        let (kind, level, flag) = match self {
            Self::Paragraph => ("paragraph", None, None),
            Self::Heading { level, numbered } => {
                ("heading", Some(*level), numbered.then_some("numbered"))
            }
            Self::Item { level, ordered } => ("item", Some(*level), ordered.then_some("ordered")),
            Self::Quote => ("quote", None, None),
            Self::Contents => ("contents", None, None),
            Self::Image(_) => ("image", None, None),
            Self::Object(_) => ("object", None, None),
            Self::Table => ("table", None, None),
            Self::Cell { header, .. } => ("cell", None, header.then_some("header")),
            Self::Note => ("note", None, None),
        };
        let mut out = Map::from_iter([("kind".to_owned(), json!(kind))]);
        out.extend(level.map(|n| ("level".into(), json!(n))));
        out.extend(flag.map(|name| (name.into(), json!(true))));
        if let Self::Object(object) = self {
            out.insert("object".into(), json!(object.kind));
            if let Some(xml) = &object.xml {
                out.insert("xml".into(), json!(xml));
            }
        }
        if let Self::Image(picture) = self {
            out.extend(picture.json());
        }
        if let Self::Cell { pictures, .. } = self
            && !pictures.is_empty()
        {
            let all = pictures.iter().map(|p| Value::Object(p.json()));
            out.insert("pictures".into(), all.collect());
        }
        out
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
    Justify,
}

/// How a numbered heading or item counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Form {
    /// `Article 1` for a heading, `1.` for an item.
    #[default]
    Usual,
    /// `1.1`, under the number of the heading above.
    Decimal,
    /// `a)`, only for an item.
    Letter,
    /// `i)`, only for an item.
    Roman,
}

/// The cell that this one is joined to. It has no text of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Join {
    #[default]
    Alone,
    Left,
    Up,
}

/// How a block stands on the page, whatever its style is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    pub align: Align,
    /// Whether it starts a new page.
    pub page: bool,
    /// From the margin, and for the first line from there. In twentieths of a point, as in Word.
    pub indent: u16,
    pub first: i16,
    /// The space above and below, where it is not that of the style.
    pub before: Option<u16>,
    pub after: Option<u16>,
    /// The distance between lines. 240 is the least, 480 twice as much.
    pub line: Option<u16>,
    pub form: Form,
    /// A table without lines.
    pub bare: bool,
    pub join: Join,
    /// Preferred column width in twentieths of a point.
    pub column: Option<u16>,
    /// The colour behind a cell.
    pub fill: Option<u32>,
    pub stand: Stand,
    /// The sides of a cell that have a line, where they are not those of its table.
    pub edges: Option<u8>,
    /// The first paragraph of a cell is in a list.
    pub item: Option<Item>,
}

impl Layout {
    fn parse(from: &Value) -> Option<Self> {
        let align = match &from["align"] {
            Value::Null => Align::Start,
            value => match value.as_str()? {
                "center" => Align::Center,
                "end" => Align::End,
                "justify" => Align::Justify,
                _ => return None,
            },
        };
        let page = match &from["page"] {
            Value::Null => false,
            value => value.as_bool()?,
        };
        let number = |key: &str, least: i64, most: i64| match &from[key] {
            Value::Null => Some(None),
            value => (value.as_i64())
                .filter(|n| (least..=most).contains(n))
                .map(Some),
        };
        let name = |key: &str| match &from[key] {
            Value::Null => Some(""),
            value => value.as_str(),
        };
        let out = Self {
            align,
            page,
            indent: number("indent", 0, 8000)?.unwrap_or(0) as u16,
            first: number("first", -4000, 4000)?.unwrap_or(0) as i16,
            before: number("before", 0, 2400)?.map(|n| n as u16),
            after: number("after", 0, 2400)?.map(|n| n as u16),
            line: number("line", 200, 960)?.map(|n| n as u16),
            form: match name("form")? {
                "" => Form::Usual,
                "decimal" => Form::Decimal,
                "letter" => Form::Letter,
                "roman" => Form::Roman,
                _ => return None,
            },
            bare: match &from["bare"] {
                Value::Null => false,
                value => value.as_bool()?,
            },
            column: number("column", 1, 65535)?.map(|w| w as u16),
            join: match name("join")? {
                "" => Join::Alone,
                "left" => Join::Left,
                "up" => Join::Up,
                _ => return None,
            },
            fill: match name("fill")? {
                "" => None,
                color => match Mark::parse(&format!("color:{color}"))? {
                    Mark::Color(hex) => u32::from_str_radix(&hex[1..], 16).ok(),
                    _ => return None,
                },
            },
            stand: match name("stand")? {
                "" => Stand::Top,
                "middle" => Stand::Middle,
                "bottom" => Stand::Bottom,
                _ => return None,
            },
            edges: match &from["edges"] {
                Value::Null => None,
                value => {
                    let mut all = 0;
                    for c in value.as_str()?.chars() {
                        let side = SIDES.iter().find(|s| s.1 == c)?.0;
                        // Each side once.
                        if all & side > 0 {
                            return None;
                        }
                        all |= side;
                    }
                    Some(all)
                }
            },
            item: match name("item")? {
                "" => None,
                name => Some(Item::parse(name)?),
            },
        };
        Some(out)
    }

    /// The part of it that means something for a block of this style.
    pub fn of(self, style: &Style) -> Self {
        let none = Self::default();
        let spaced = Self {
            form: Form::Usual,
            bare: false,
            join: Join::Alone,
            column: None,
            fill: None,
            stand: Stand::Top,
            edges: None,
            item: None,
            ..self
        };
        // A list and a quotation have an indentation of their own.
        let inner = Self {
            indent: 0,
            first: 0,
            ..spaced
        };
        match style {
            Style::Table => Self {
                bare: self.bare,
                ..none
            },
            Style::Note => none,
            Style::Cell { .. } => Self {
                align: self.align,
                join: self.join,
                column: self.column,
                fill: self.fill,
                stand: self.stand,
                edges: self.edges,
                item: self.item,
                ..none
            },
            Style::Contents | Style::Object(_) => Self {
                page: self.page,
                ..none
            },
            Style::Image(_) => Self {
                page: self.page,
                align: match self.align {
                    Align::Justify => Align::Start,
                    align => align,
                },
                ..none
            },
            Style::Heading { numbered, .. } => Self {
                form: match self.form {
                    Form::Decimal if *numbered => Form::Decimal,
                    _ => Form::Usual,
                },
                ..spaced
            },
            Style::Item { ordered, .. } => Self {
                form: if *ordered { self.form } else { Form::Usual },
                ..inner
            },
            Style::Quote => inner,
            Style::Paragraph => spaced,
        }
    }

    fn fits(self, style: &Style) -> bool {
        self == self.of(style) && i32::from(self.indent) + i32::from(self.first) >= 0
    }
}

/// What the first line of a block says of its style and its place on the page.
fn head(style: &Style, layout: Layout) -> Map<String, Value> {
    let mut out = style.json();
    let align = match layout.align {
        Align::Start => None,
        Align::Center => Some("center"),
        Align::End => Some("end"),
        Align::Justify => Some("justify"),
    };
    out.extend(align.map(|name| ("align".into(), json!(name))));
    out.extend(layout.page.then(|| ("page".into(), json!(true))));
    let mut put = |name: &str, value: Option<Value>| out.extend(value.map(|v| (name.into(), v)));
    put("indent", (layout.indent > 0).then(|| layout.indent.into()));
    put("first", (layout.first != 0).then(|| layout.first.into()));
    put("before", layout.before.map(Value::from));
    put("after", layout.after.map(Value::from));
    put("line", layout.line.map(Value::from));
    let form = match layout.form {
        Form::Usual => None,
        Form::Decimal => Some("decimal"),
        Form::Letter => Some("letter"),
        Form::Roman => Some("roman"),
    };
    put("column", layout.column.map(Value::from));
    put("form", form.map(Value::from));
    put("bare", layout.bare.then_some(Value::Bool(true)));
    let join = match layout.join {
        Join::Alone => None,
        Join::Left => Some("left"),
        Join::Up => Some("up"),
    };
    put("join", join.map(Value::from));
    put("fill", layout.fill.map(|n| format!("#{n:06x}").into()));
    let stand = match layout.stand {
        Stand::Top => None,
        Stand::Middle => Some("middle"),
        Stand::Bottom => Some("bottom"),
    };
    put("stand", stand.map(Value::from));
    let sides = |all: u8| -> String {
        let shown = SIDES.iter().filter(|side| all & side.0 > 0);
        shown.map(|side| side.1).collect()
    };
    put("edges", layout.edges.map(|all| sides(all).into()));
    put("item", layout.item.map(|item| item.name().into()));
    out
}

/// A mark on a stretch of text, counted in Unicode characters.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Span {
    from: usize,
    to: usize,
    mark: Mark,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub id: String,
    pub style: Style,
    pub layout: Layout,
    pub text: String,
    spans: Vec<Span>,
    /// One for each [`NOTE`] in the text, in order.
    pub notes: Vec<Block>,
    /// The cells of a table. Every row has as many.
    pub rows: Vec<Vec<Block>>,
}

/// The marks of each character. Most blocks have none.
pub type Marks = Vec<BTreeSet<Mark>>;

fn spans(marks: &Marks) -> Vec<Span> {
    let mut open: BTreeMap<&Mark, usize> = BTreeMap::new();
    let mut out = Vec::new();
    let none = BTreeSet::new();
    for (i, now) in marks.iter().chain([&none]).enumerate() {
        open.retain(|mark, from| {
            let stays = now.contains(*mark);
            if !stays {
                out.push(Span {
                    from: *from,
                    to: i,
                    mark: (*mark).clone(),
                });
            }
            stays
        });
        for mark in now {
            open.entry(mark).or_insert(i);
        }
    }
    out.sort();
    out
}

/// A line that one of two cells asks for is there for both, and none is inside a joined cell.
fn shared(owners: &[Vec<(usize, usize)>], mut lines: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    for r in 0..lines.len() {
        for c in 0..lines[r].len() {
            for (i, j, end, start) in [(r, c + 1, RIGHT, LEFT), (r + 1, c, DOWN, TOP)] {
                let Some(other) = owners.get(i).and_then(|row| row.get(j)) else {
                    continue;
                };
                let line =
                    *other != owners[r][c] && (lines[r][c] & end > 0 || lines[i][j] & start > 0);
                lines[r][c] = lines[r][c] & !end | if line { end } else { 0 };
                lines[i][j] = lines[i][j] & !start | if line { start } else { 0 };
            }
        }
    }
    lines
}

/// Only a break of a cell starts a paragraph.
fn settle(cell: bool, text: &str, marks: &mut Marks) {
    for (_, marks) in (text.chars().zip(marks)).filter(|(c, _)| !cell || *c != BREAK) {
        marks.retain(|m| !matches!(m, Mark::Para(_)));
    }
}

fn wrong<T>() -> Result<T> {
    Err(Error::InvalidName("doc".into()))
}

impl Block {
    pub fn new(id: String, style: Style, text: &str) -> Self {
        Self {
            id,
            style,
            layout: Layout::default(),
            text: text.replace(NOTE, "\u{fffd}"),
            spans: Vec::new(),
            notes: Vec::new(),
            rows: Vec::new(),
        }
    }

    /// A block read from a file. It gets its ID when it enters a document.
    /// `text` has a [`NOTE`] for each footnote, and `marks` one entry for each character.
    pub fn found(style: Style, text: String, marks: &Marks, notes: Vec<Block>) -> Self {
        Self {
            text,
            spans: spans(marks),
            notes,
            ..Self::new(String::new(), style, "")
        }
    }

    fn named(mut self, ids: &mut Ids) -> Self {
        self.id = ids.fresh();
        self.notes = self.notes.into_iter().map(|b| b.named(ids)).collect();
        let row = |row: Vec<Block>| row.into_iter().map(|b| b.named(ids)).collect();
        self.rows = self.rows.into_iter().map(row).collect();
        self
    }

    /// Without the IDs, as a block comes from a file.
    pub(crate) fn unnamed(mut self) -> Self {
        self.id.clear();
        self.notes = self.notes.into_iter().map(Self::unnamed).collect();
        for row in &mut self.rows {
            *row = std::mem::take(row).into_iter().map(Self::unnamed).collect();
        }
        self
    }

    /// The text without the places of its footnotes.
    pub fn bare(&self) -> String {
        self.text.replace(NOTE, "")
    }

    pub fn marks(&self) -> Marks {
        let mut marks = vec![BTreeSet::new(); self.text.chars().count()];
        for span in &self.spans {
            for at in &mut marks[span.from..span.to] {
                at.insert(span.mark.clone());
            }
        }
        marks
    }

    /// Take one mark away, here and in the cells and footnotes.
    pub fn unmark(&mut self, mark: &Mark) {
        self.spans.retain(|span| span.mark != *mark);
        let inner = self.notes.iter_mut().chain(self.rows.iter_mut().flatten());
        inner.for_each(|block| block.unmark(mark));
    }

    /// Take away the marks that do not pass, only here.
    pub(crate) fn only(&mut self, passes: impl Fn(&Mark) -> bool) {
        self.spans.retain(|span| passes(&span.mark));
    }

    /// Give this mark to the words that have none of its kind, here and in the cells.
    pub(crate) fn fill(&mut self, mark: &Mark, kind: &impl Fn(&Mark) -> bool) {
        let mut marks = self.marks();
        for own in marks.iter_mut().filter(|own| !own.iter().any(kind)) {
            own.insert(mark.clone());
        }
        self.spans = spans(&marks);
        let cells = self.rows.iter_mut().flatten();
        cells.for_each(|block| block.fill(mark, kind));
    }

    /// Forget what the comments of the file were about, once that is known.
    pub(crate) fn unremark(&mut self) {
        self.spans.retain(|s| !matches!(s.mark, Mark::Remark(_)));
        let inner = self.notes.iter_mut().chain(self.rows.iter_mut().flatten());
        inner.for_each(Block::unremark);
    }

    /// Whether nothing stands in it.
    pub fn vacant(&self) -> bool {
        self.text.is_empty()
            && self.style.pictures().is_empty()
            && !matches!(self.style, Style::Object(_))
    }

    /// Make the pictures fit in this room. In a table, each has the room of its cell.
    pub fn fit(&mut self, width: u16, height: u16) {
        const PAD: u32 = 200;
        let grid = self.grid();
        let first = self.rows.first().into_iter().flatten();
        let widths: Vec<u32> = first
            .map(|c| c.layout.column.unwrap_or(2000).into())
            .collect();
        let whole = widths.iter().sum::<u32>().max(1);
        for (row, places) in self.rows.iter_mut().zip(grid) {
            for (c, (cell, place)) in row.iter_mut().zip(places).enumerate() {
                let Some((wide, _)) = place else { continue };
                let own: u32 = widths[c..c + wide].iter().sum();
                let room = (u32::from(width) * own / whole).saturating_sub(PAD).max(1);
                // The words of the cell and the titles of the table need room too.
                let high = u32::from(height) * 3 / 4;
                for picture in cell.style.pictures_mut() {
                    (picture.width, picture.height) = picture.fitted(room as u16, high as u16);
                }
            }
        }
        if let Style::Image(picture) = &mut self.style {
            (picture.width, picture.height) = picture.fitted(width, height);
        }
    }

    /// Whether every row has as many cells, and at least one.
    fn even(&self) -> bool {
        let wide = self.rows.first().map_or(0, Vec::len);
        wide > 0 && self.rows.iter().all(|row| row.len() == wide)
    }

    /// How many columns and rows each cell takes. `None` for a cell that another one covers.
    /// Two branches can join cells in ways that do not fit together: those stand alone again, and
    /// so does a joined cell that has a text.
    pub fn grid(&self) -> Vec<Vec<Option<(usize, usize)>>> {
        let (high, wide) = (self.rows.len(), self.rows.first().map_or(0, Vec::len));
        let mut taken = vec![vec![false; wide]; high];
        let mut out = vec![vec![None; wide]; high];
        let free = |r: usize, c: usize, how: &[Join], taken: &Vec<Vec<bool>>| {
            let cell = &self.rows[r][c];
            !taken[r][c] && cell.vacant() && how.contains(&cell.layout.join)
        };
        for r in 0..high {
            for c in 0..wide {
                if taken[r][c] {
                    continue;
                }
                let (mut w, mut h) = (1, 1);
                while c + w < wide && free(r, c + w, &[Join::Left], &taken) {
                    w += 1;
                }
                let below = |r: usize| {
                    free(r, c, &[Join::Up], &taken)
                        && (c + 1..c + w).all(|c| free(r, c, &[Join::Left, Join::Up], &taken))
                };
                while r + h < high && below(r + h) {
                    h += 1;
                }
                for row in &mut taken[r..r + h] {
                    row[c..c + w].fill(true);
                }
                out[r][c] = Some((w, h));
            }
        }
        out
    }

    /// The same table with joined cells that fit together.
    pub fn tidy(&self) -> Self {
        let mut out = self.clone();
        for (r, row) in self.grid().into_iter().enumerate() {
            for (c, cell) in row.into_iter().enumerate() {
                if let Some((w, h)) = cell {
                    for (i, j) in (0..h).flat_map(|i| (0..w).map(move |j| (i, j))) {
                        out.rows[r + i][c + j].layout.join = match (i, j) {
                            (0, 0) => Join::Alone,
                            (_, 0) => Join::Up,
                            _ => Join::Left,
                        };
                        if (i, j) != (0, 0) {
                            // Nothing of a covered cell shows.
                            let layout = &mut out.rows[r + i][c + j].layout;
                            (layout.fill, layout.stand) = (None, Stand::Top);
                            (layout.edges, layout.item) = (None, None);
                        }
                    }
                }
            }
        }
        out
    }

    /// The paragraphs of a cell, in order. There is always one.
    pub fn paragraphs(&self) -> Vec<Paragraph> {
        let first = Paragraph {
            from: 0,
            to: 0,
            item: self.layout.item,
            align: self.layout.align,
        };
        let mut out = vec![first];
        let mut breaks: Vec<_> = (self.spans.iter())
            .filter_map(|span| match span.mark {
                Mark::Para(para) => Some((span.from, span.to, para)),
                _ => None,
            })
            .collect();
        breaks.sort_by_key(|b| b.0);
        for (at, para) in
            (breaks.into_iter()).flat_map(|(a, b, para)| (a..b).map(move |i| (i, para)))
        {
            out.last_mut().expect("one is there").to = at;
            out.push(Paragraph {
                from: at + 1,
                to: at + 1,
                item: para.item,
                align: para.align.unwrap_or(self.layout.align),
            });
        }
        out.last_mut().expect("one is there").to = self.text.chars().count();
        out
    }

    /// The cell that shows at each place of a table: its row and its column.
    pub fn owners(&self) -> Vec<Vec<(usize, usize)>> {
        let mut out: Vec<Vec<_>> = (self.rows.iter().enumerate())
            .map(|(r, row)| (0..row.len()).map(|c| (r, c)).collect())
            .collect();
        for (r, row) in self.grid().into_iter().enumerate() {
            for (c, cell) in row.into_iter().enumerate() {
                let Some((w, h)) = cell else { continue };
                for line in &mut out[r..r + h] {
                    line[c..c + w].fill((r, c));
                }
            }
        }
        out
    }

    /// The sides that have a line at each place of a table. Two cells that touch share one.
    pub fn lines(&self) -> Vec<Vec<u8>> {
        let owners = self.owners();
        let usual = if self.layout.bare { 0 } else { AROUND };
        let own = |(r, c): &(usize, usize)| self.rows[*r][*c].layout.edges.unwrap_or(usual);
        let all = owners.iter().map(|row| row.iter().map(own).collect());
        shared(&owners, all.collect())
    }

    /// Say as little as possible of these lines: a table with or without them, and the cells that
    /// are not like it.
    pub fn outlined(&mut self, lines: Vec<Vec<u8>>) {
        let owners = self.owners();
        let lines = shared(&owners, lines);
        let mut cells: BTreeMap<(usize, usize), u8> = BTreeMap::new();
        for (owners, lines) in owners.iter().zip(&lines) {
            for (owner, sides) in owners.iter().zip(lines) {
                *cells.entry(*owner).or_default() |= sides;
            }
        }
        let count: u32 = cells.values().map(|sides| sides.count_ones()).sum();
        self.layout.bare = count as usize * 2 < cells.len() * 4;
        let usual = if self.layout.bare { 0 } else { AROUND };
        for (r, row) in self.rows.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                let sides = cells.get(&(r, c)).copied();
                cell.layout.edges = sides.filter(|sides| *sides != usual);
                // Titles have this colour in a table with lines, without saying it. Elsewhere,
                // white says nothing.
                let gray = !self.layout.bare && cell.style.titled();
                let usual = if gray { TITLES } else { WHITE };
                cell.layout.fill = cell.layout.fill.filter(|fill| *fill != usual);
            }
        }
    }

    /// The same table, with its lines and colours said in the shortest way.
    pub fn trim(&mut self) {
        let was = self.layout.bare;
        let lines = self.lines();
        // The titles look the same when the table is no longer one with lines, or becomes one.
        let shown = if was { WHITE } else { TITLES };
        for cell in self.rows.iter_mut().flatten() {
            if cell.style.titled() && cell.layout.join == Join::Alone {
                cell.layout.fill.get_or_insert(shown);
            }
        }
        self.outlined(lines);
    }

    fn inner(&self) -> impl Iterator<Item = &Block> {
        self.notes.iter().chain(self.rows.iter().flatten())
    }

    fn file(&self) -> Vec<u8> {
        let ids = |blocks: &Vec<Block>| json!(blocks.iter().map(|b| &b.id).collect::<Vec<_>>());
        let mut head = head(&self.style, self.layout);
        if !self.spans.is_empty() {
            let mark = |s: &Span| json!([s.from, s.to, s.mark.name()]);
            head.insert("marks".into(), self.spans.iter().map(mark).collect());
        }
        if !self.notes.is_empty() {
            head.insert("notes".into(), ids(&self.notes));
        }
        if self.style == Style::Table {
            head.insert("rows".into(), self.rows.iter().map(ids).collect());
        }
        format!("{}\n{}\n", Value::Object(head), self.text).into_bytes()
    }

    /// What the page shows and edits.
    pub fn json(&self) -> Value {
        let mut out = head(&self.style, self.layout);
        out.insert("id".into(), json!(self.id));
        if self.style == Style::Table {
            let row = |row: &Vec<Block>| row.iter().map(Block::json).collect::<Value>();
            out.insert("rows".into(), self.tidy().rows.iter().map(row).collect());
            return Value::Object(out);
        }
        let mut runs = Vec::new();
        if self.spans.is_empty() && self.notes.is_empty() {
            runs.extend((!self.text.is_empty()).then(|| json!([self.text])));
        } else {
            let mut notes = self.notes.iter();
            let mut run = String::new();
            let mut with = BTreeSet::new();
            let end = |run: &mut String, with: &BTreeSet<Mark>, runs: &mut Vec<Value>| {
                if !run.is_empty() {
                    let names = with.iter().map(Mark::name);
                    let run = std::mem::take(run);
                    runs.push([run].into_iter().chain(names).collect());
                }
            };
            for (c, marks) in self.text.chars().zip(self.marks()) {
                if c == NOTE || marks != with {
                    end(&mut run, &with, &mut runs);
                    with = marks;
                }
                match c {
                    NOTE => runs.extend(notes.next().map(|n| json!({"note": n.json()}))),
                    c => run.push(c),
                }
            }
            end(&mut run, &with, &mut runs);
        }
        out.insert("runs".into(), json!(runs));
        Value::Object(out)
    }

    /// A block as the page wrote it. `inside` is the block that holds it.
    pub(crate) fn parse(from: &Value, inside: Option<&Style>) -> Option<Self> {
        let id = from["id"].as_str()?;
        let hex = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
        if id.len() != 16 || !id.bytes().all(hex) {
            return None;
        }
        let style = Style::parse(from)?;
        if !style.fits(inside) {
            return None;
        }
        let mut block = Self::new(id.to_owned(), style, "");
        block.layout = Layout::parse(from).filter(|l| l.fits(&block.style))?;
        if block.style == Style::Table {
            for row in from["rows"].as_array()? {
                let cells = row.as_array()?.iter();
                let cells = cells.map(|cell| Self::parse(cell, Some(&Style::Table)));
                block.rows.push(cells.collect::<Option<_>>()?);
            }
            return block.even().then_some(block);
        }
        let mut marks = Marks::new();
        for run in from["runs"].as_array()? {
            if let Some(note) = run.get("note") {
                block.notes.push(Self::parse(note, Some(&block.style))?);
                block.text.push(NOTE);
                marks.push(BTreeSet::new());
                continue;
            }
            let run = run.as_array()?;
            let text = run.first()?.as_str()?;
            if text.contains(['\n', '\r', '\0', NOTE]) {
                return None;
            }
            let with = run[1..].iter().map(|name| Mark::parse(name.as_str()?));
            let with: BTreeSet<_> = with.collect::<Option<_>>()?;
            let mut alone = BTreeSet::new();
            let once = |m: &Mark| m.alone() == 0 || alone.insert(m.alone());
            if !with.iter().all(once) {
                return None;
            }
            block.text.push_str(text);
            marks.extend(text.chars().map(|_| with.clone()));
        }
        settle(
            matches!(block.style, Style::Cell { .. }),
            &block.text,
            &mut marks,
        );
        block.spans = spans(&marks);
        if matches!(block.style, Style::Object(_))
            && (!block.notes.is_empty() || !block.spans.is_empty())
        {
            return None;
        }
        if matches!(block.style, Style::Contents | Style::Image(_)) && !block.text.is_empty() {
            return None;
        }
        Some(block)
    }

    fn read(
        files: &Files,
        id: &str,
        inside: Option<&Style>,
        seen: &mut BTreeSet<String>,
    ) -> Option<Self> {
        if id.len() < 2 || !id.is_ascii() || !seen.insert(id.to_owned()) {
            return None;
        }
        let file = std::str::from_utf8(files.get(&path(id))?).ok()?;
        let (head, text) = file.split_once('\n')?;
        let text = text.strip_suffix('\n').filter(|t| !t.contains('\n'))?;
        // The most common block needs no parsing.
        if head == "{\"kind\":\"paragraph\"}" && inside.is_none() && !text.contains(NOTE) {
            return Some(Self::new(id.to_owned(), Style::Paragraph, text));
        }
        let head: Value = serde_json::from_str(head).ok()?;
        let style = Style::parse(&head).filter(|s| s.fits(inside))?;
        let mut block = Self::new(id.to_owned(), style.clone(), "");
        block.text = text.to_owned();
        block.layout = Layout::parse(&head).filter(|l| l.fits(&style))?;
        let mut marks = block.marks();
        for mark in head["marks"].as_array().into_iter().flatten() {
            let at = |i: usize| usize::try_from(mark[i].as_u64()?).ok();
            let name = Mark::parse(mark[2].as_str()?)?;
            for marks in marks.get_mut(at(0)?..at(1)?)? {
                marks.insert(name.clone());
            }
        }
        block.spans = spans(&marks);
        let mut inner = |ids: &Value| -> Option<Vec<Block>> {
            let ids = ids.as_array().map_or(&[][..], Vec::as_slice);
            (ids.iter()
                .map(|id| Self::read(files, id.as_str()?, Some(&style), seen)))
            .collect()
        };
        block.notes = inner(&head["notes"])?;
        for row in head["rows"].as_array().into_iter().flatten() {
            block.rows.push(inner(row)?);
        }
        let whole = text.matches(NOTE).count() == block.notes.len()
            && (style != Style::Table || block.even());
        whole.then_some(block)
    }

    /// This block with another text. Marks and footnotes stay on the words that stay.
    pub fn carry(&self, line: &str) -> Self {
        let bare = self.bare();
        if bare == line {
            return self.clone();
        }
        // A different line in a returned file replaces the whole object. Never attach
        // new words to the old XML, which would restore the wrong content on export.
        if matches!(self.style, Style::Object(_)) {
            return Self::new(self.id.clone(), Style::Paragraph, line);
        }
        let mut old = self.text.chars().zip(self.marks()).peekable();
        let mut text = String::new();
        let mut marks = Marks::new();
        let mut left: Option<BTreeSet<Mark>> = None;
        let mut fresh = BTreeSet::new();
        for (kind, run) in compare(&bare, line) {
            if kind == "ins" {
                fresh.extend(marks.len()..marks.len() + run.chars().count());
                let right = old.peek().map(|(_, marks)| marks);
                let with: BTreeSet<_> = match (&left, right) {
                    (Some(left), Some(right)) => left & right,
                    // At either end, like the only neighbour. A link does not grow by itself.
                    (one, other) => (one.iter().chain(other).flatten())
                        .filter(|m| !matches!(m, Mark::Link(_)))
                        .cloned()
                        .collect(),
                };
                marks.extend(run.chars().map(|_| with.clone()));
                text.extend(run.chars().map(|c| if c == NOTE { '\u{fffd}' } else { c }));
                continue;
            }
            for _ in run.chars() {
                while let Some((_, with)) = old.next_if(|(c, _)| *c == NOTE) {
                    text.push(NOTE);
                    marks.push(with);
                }
                let Some((c, with)) = old.next() else { break };
                if kind == "same" {
                    text.push(c);
                    marks.push(with.clone());
                }
                left = Some(with);
            }
        }
        for (_, with) in old {
            text.push(NOTE);
            marks.push(with);
        }
        // Among paragraphs, one that is new here goes on with the list above it.
        let para = |marks: &BTreeSet<Mark>| {
            (marks.iter()).find_map(|m| match m {
                Mark::Para(para) => Some(*para),
                _ => None,
            })
        };
        let some = self.layout.item.is_some() || self.marks().iter().any(|m| para(m).is_some());
        let mut item = self.layout.item;
        for (i, (c, with)) in text.chars().zip(&mut marks).enumerate() {
            if fresh.contains(&i) {
                with.retain(|m| !matches!(m, Mark::Para(_)));
                if some && c == BREAK {
                    with.insert(Mark::Para(Para { item, align: None }));
                }
            }
            item = para(with).map_or(item, |para| para.item);
        }
        settle(matches!(self.style, Style::Cell { .. }), &text, &mut marks);
        Self {
            text,
            spans: spans(&marks),
            ..self.clone()
        }
    }
}

pub struct Document {
    pub title: String,
    pub page: Page,
    /// The section before the first heading. The others have the ID of their heading.
    opening: String,
    pub blocks: Vec<Block>,
}

/// A picture for each of the three places of a header or a footer.
pub type Places = [Option<Picture>; 3];

/// The paper that a document is written for, and what stands on every page of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub letter: bool,
    pub landscape: bool,
    /// Top, right, bottom and left, in twentieths of a point as in Word.
    pub margins: [u16; 4],
    /// At the left, in the middle and at the right. `{page}` and `{pages}` stand for the numbers.
    pub header: [String; 3],
    pub footer: [String; 3],
    /// Before the text at each of these places.
    pub header_pictures: Places,
    pub footer_pictures: Places,
    /// The first page has no header and no footer.
    pub cover: bool,
    /// The font of the text, or nothing for the one of DocGit.
    pub font: String,
    /// The size of the text, in half points.
    pub text: u16,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            letter: false,
            landscape: false,
            margins: [1417; 4],
            header: Default::default(),
            footer: Default::default(),
            header_pictures: Default::default(),
            footer_pictures: Default::default(),
            cover: false,
            font: String::new(),
            text: 22,
        }
    }
}

impl Page {
    /// Width and height, in twentieths of a point.
    pub fn size(&self) -> (u16, u16) {
        let (w, h) = match self.letter {
            true => (12240, 15840),
            false => (11906, 16838),
        };
        if self.landscape { (h, w) } else { (w, h) }
    }

    pub fn json(&self) -> Value {
        let mut out = json!({
            "paper": if self.letter { "letter" } else { "a4" },
            "landscape": self.landscape,
            "margins": self.margins,
            "header": self.header,
            "footer": self.footer,
            "cover": self.cover,
            "font": self.font,
            "text": self.text,
        });
        for (name, all) in [
            ("headerPictures", &self.header_pictures),
            ("footerPictures", &self.footer_pictures),
        ] {
            // Earlier versions do not know them.
            if all.iter().any(Option::is_some) {
                let one = |p: &Option<Picture>| p.as_ref().map(Picture::json);
                out[name] = all.iter().map(|p| json!(one(p))).collect();
            }
        }
        out
    }

    pub fn pictures(&self) -> impl Iterator<Item = &Picture> {
        let all = self.header_pictures.iter().chain(&self.footer_pictures);
        all.flatten()
    }

    pub fn pictures_mut(&mut self) -> impl Iterator<Item = &mut Picture> {
        let all = self.header_pictures.iter_mut();
        all.chain(&mut self.footer_pictures).flatten()
    }

    /// How far the header or the footer is from the edge of the paper, so that it stands in the
    /// middle of its margin.
    pub fn start(&self, footer: bool) -> u16 {
        let (all, margin) = match footer {
            false => (&self.header_pictures, self.margins[0]),
            true => (&self.footer_pictures, self.margins[2]),
        };
        let high = all.iter().flatten().map(|p| p.height).max();
        (margin / 2).saturating_sub(high.unwrap_or(0).div_ceil(2).max(90))
    }

    /// The same page with pictures that fit in its margins.
    pub fn fitted(&self) -> Self {
        let mut out = self.clone();
        let width = self.size().0 - self.margins[1] - self.margins[3];
        for (texts, all, margin) in [
            (&self.header, &mut out.header_pictures, self.margins[0]),
            (&self.footer, &mut out.footer_pictures, self.margins[2]),
        ] {
            let used = (0..3).filter(|&i| !texts[i].is_empty() || all[i].is_some());
            let share = if used.count() > 1 { width / 3 } else { width };
            // A little room stays above and below.
            let high = margin.saturating_sub(240).max(1);
            for picture in all.iter_mut().flatten() {
                (picture.width, picture.height) = picture.fitted(share, high);
            }
        }
        out
    }

    pub fn parse(from: &Value) -> Option<Self> {
        let texts = |name: &str| -> Option<[String; 3]> {
            let all: Option<Vec<_>> = (from[name].as_array()?.iter())
                .map(|text| {
                    let text = text.as_str()?.trim();
                    let fits = text.chars().count() <= 200 && !text.contains(char::is_control);
                    fits.then(|| text.to_owned())
                })
                .collect();
            all?.try_into().ok()
        };
        let pictures = |name: &str| -> Option<Places> {
            let Some(all) = from[name].as_array() else {
                return from[name].is_null().then(Places::default);
            };
            let one = |p: &Value| match p {
                Value::Null => Some(None),
                p => Picture::parse(p).map(Some),
            };
            let all: Option<Vec<_>> = all.iter().map(one).collect();
            all?.try_into().ok()
        };
        let margins: Option<Vec<u16>> = (from["margins"].as_array()?.iter())
            .map(|n| u16::try_from(n.as_u64()?).ok())
            .collect();
        let page = Self {
            letter: match from["paper"].as_str()? {
                "letter" => true,
                "a4" => false,
                _ => return None,
            },
            landscape: from["landscape"].as_bool()?,
            margins: margins?.try_into().ok()?,
            header: texts("header")?,
            footer: texts("footer")?,
            header_pictures: pictures("headerPictures")?,
            footer_pictures: pictures("footerPictures")?,
            cover: from["cover"].as_bool()?,
            // Older versions do not say these.
            font: match from["font"].as_str().unwrap_or_default() {
                "" => String::new(),
                name => font(name)?,
            },
            text: match &from["text"] {
                Value::Null => 22,
                size => u16::try_from(size.as_u64()?)
                    .ok()
                    .filter(|n| (12..=48).contains(n))?,
            },
        };
        page.fits().then_some(page)
    }

    /// Whether the margins leave room for text.
    pub fn fits(&self) -> bool {
        let (w, h) = self.size();
        let [top, right, bottom, left] = self.margins.map(u32::from);
        left + right + 2880 <= u32::from(w) && top + bottom + 2880 <= u32::from(h)
    }

    /// Both sides of a merge change it. Each part of it is taken from the side that changed it.
    /// Where both did, the first one stays, and the answer says so.
    pub fn merge(base: &Self, sides: &[&Self]) -> (Self, bool) {
        let mut out = base.json();
        let mut clash = false;
        let from = base.json();
        for name in [
            "paper",
            "landscape",
            "margins",
            "header",
            "footer",
            "headerPictures",
            "footerPictures",
            "cover",
            "font",
            "text",
        ] {
            let mut wanted: Vec<Value> = Vec::new();
            for side in sides {
                let value = side.json()[name].take();
                if value != from[name] && !wanted.contains(&value) {
                    wanted.push(value);
                }
            }
            clash |= wanted.len() > 1;
            if let Some(first) = wanted.into_iter().next() {
                out[name] = first;
            }
        }
        // Parts that fit alone may not fit together.
        match Self::parse(&out) {
            Some(page) => (page, clash),
            None => (sides[0].clone(), true),
        }
    }
}

/// New IDs from the host's random bytes. They never depend on the content.
pub struct Ids {
    seed: String,
    count: u32,
}

impl Ids {
    pub fn new(seed: &str) -> Result<Self> {
        if seed.len() < 32 {
            return Err(Error::InvalidName("seed".into()));
        }
        Ok(Self {
            seed: seed.to_owned(),
            count: 0,
        })
    }

    pub fn fresh(&mut self) -> String {
        self.count += 1;
        let hash = Sha256::digest(format!("{} {}", self.seed, self.count));
        hash[..8].iter().map(|b| format!("{b:02x}")).collect()
    }
}

fn path(id: &str) -> String {
    format!("blocks/{}/{id}", &id[..2])
}

impl Document {
    /// Plain text: each line is a paragraph.
    pub fn new(title: &str, text: &str, ids: &mut Ids) -> Self {
        let opening = ids.fresh();
        let line = |line| Block::new(ids.fresh(), Style::Paragraph, line);
        Self {
            title: title.to_owned(),
            page: Page::default(),
            opening,
            blocks: text.split('\n').map(line).collect(),
        }
    }

    /// A document read from a file.
    pub fn found(title: &str, blocks: &[Block], ids: &mut Ids) -> Self {
        Self {
            title: title.to_owned(),
            page: Page::default(),
            opening: ids.fresh(),
            blocks: blocks.iter().map(|b| b.clone().named(ids)).collect(),
        }
    }

    /// Blocks that only have to be laid out.
    pub(crate) fn draft(blocks: Vec<Block>, page: Page) -> Self {
        Self {
            title: String::new(),
            page,
            opening: String::new(),
            blocks,
        }
    }

    /// The same document with other content.
    pub(crate) fn with(&self, blocks: Vec<Block>) -> Self {
        Self {
            title: self.title.clone(),
            page: self.page.clone(),
            opening: self.opening.clone(),
            blocks,
        }
    }

    /// The document as the page now has it. A block that did not change comes as its ID alone.
    pub fn edited(&self, doc: &Value, limit: usize) -> Result<Self> {
        let known: HashMap<&str, &Block> = self.blocks.iter().map(|b| (b.id.as_str(), b)).collect();
        let mut blocks = Vec::new();
        for block in doc.as_array().into_iter().flatten() {
            let block = match block.as_str() {
                Some(id) => known.get(id).map(|b| (*b).clone()),
                None => Block::parse(block, None),
            };
            match block {
                Some(block) => {
                    if let Some(old) = known.get(block.id.as_str())
                        && (matches!(old.style, Style::Object(_))
                            || matches!(block.style, Style::Object(_)))
                        && (old.style != block.style
                            || old.text != block.text
                            || old.spans != block.spans)
                    {
                        return wrong();
                    }
                    blocks.push(block);
                }
                None => return wrong(),
            }
        }
        let next = self.with(blocks);
        let all = next.all();
        let mut seen = BTreeSet::new();
        if all.is_empty() || !all.iter().all(|p| seen.insert(&p.block.id)) {
            return wrong();
        }
        match all.iter().map(|p| p.block.text.len() + 1).sum::<usize>() > limit {
            true => Err(Error::TooLarge),
            false => Ok(next),
        }
    }

    pub fn json(&self) -> Value {
        self.blocks.iter().map(Block::json).collect()
    }

    /// Each paragraph, item or cell with its text, in reading order and without footnotes.
    /// This is how a document is read from a file.
    pub fn lines(&self) -> Vec<(&str, String)> {
        let lines = leaves(&self.blocks);
        lines.map(|b| (b.id.as_str(), b.bare())).collect()
    }

    /// This document as a file returned it. `ids` names each paragraph, item and cell of
    /// `blocks`. One that has the ID of a known block, here or in `other`, keeps its style, its
    /// marks, its footnotes and its table: only the text of a returned file is compared.
    pub fn arrange(
        &self,
        other: Option<&Document>,
        blocks: &[Block],
        ids: &[String],
        new: &mut Ids,
    ) -> Self {
        let mut known: HashMap<&str, (&Block, Option<&Block>)> = HashMap::new();
        for block in (other.into_iter().chain([self])).flat_map(|d| &d.blocks) {
            known.insert(&block.id, (block, None));
            for cell in block.rows.iter().flatten() {
                known.insert(&cell.id, (cell, Some(block)));
            }
        }
        let lines: HashMap<_, _> = (ids.iter().map(String::as_str))
            .zip(leaves(blocks).map(Block::bare))
            .collect();
        let mut tables = BTreeSet::new();
        let mut out = Vec::new();
        let mut ids = ids.iter();
        for block in blocks {
            let own: Vec<_> = ids.by_ref().take(leaves([block]).count()).collect();
            if own.iter().all(|id| !known.contains_key(id.as_str())) {
                let mut fresh = block.clone().named(new);
                match fresh.style {
                    Style::Table => {
                        let cells = fresh.rows.iter_mut().flatten();
                        cells.zip(own).for_each(|(cell, id)| cell.id = id.clone());
                    }
                    _ => fresh.id = own[0].clone(),
                }
                out.push(fresh);
                continue;
            }
            for id in own {
                let line = &lines[id.as_str()];
                match known.get(id.as_str()) {
                    Some((_, Some(table))) => {
                        if !tables.insert(&table.id) {
                            continue;
                        }
                        let mut table = (*table).clone();
                        // A cell cannot leave its table, so one that is gone is an empty one.
                        for cell in table.rows.iter_mut().flatten() {
                            let line = lines.get(cell.id.as_str());
                            *cell = cell.carry(line.map_or("", |line| line));
                        }
                        out.push(table);
                    }
                    Some((old, None))
                        if matches!(old.style, Style::Object(_))
                            && old.bare() != *line
                            && matches!(block.style, Style::Object(_)) =>
                    {
                        let mut replacement = block.clone();
                        replacement.id = id.clone();
                        out.push(replacement);
                    }
                    Some((block, None)) => out.push(block.carry(line)),
                    // In a table that is already known, but in none of its cells.
                    None => out.push(Block::new(id.clone(), Style::Paragraph, line)),
                }
            }
        }
        self.with(out)
    }

    pub fn files(&self) -> Files {
        let settings = json!({"format": 1, "title": self.title});
        let mut files = Files::from([("docgit.json".into(), format!("{settings}\n").into())]);
        // Most documents say nothing of it, and earlier versions of DocGit do not know it.
        if self.page != Page::default() {
            files.insert("page".into(), format!("{}\n", self.page.json()).into());
        }
        let mut outline = String::new();
        let mut section = (self.opening.as_str(), "", 0, Vec::new());
        let mut end = |section: (&str, &str, u64, Vec<&str>), files: &mut Files| {
            let (id, heading, level, blocks) = section;
            let content = json!({"blocks": blocks, "heading": heading, "level": level});
            outline += &format!("{id}\n");
            files.insert(format!("sections/{id}"), format!("{content}\n").into());
        };
        for block in &self.blocks {
            // Moving an article then changes the outline and nothing else.
            if let Style::Heading { level, .. } = block.style {
                let next = (block.id.as_str(), block.id.as_str(), level, Vec::new());
                end(std::mem::replace(&mut section, next), &mut files);
            } else {
                section.3.push(&block.id);
            }
        }
        end(section, &mut files);
        files.insert("outline".into(), outline.into());
        for place in self.all() {
            files.insert(path(&place.block.id), place.block.file());
        }
        for block in &self.blocks {
            if let Style::Object(object) = &block.style
                && let Some(name) = &object.xml
            {
                let data = object
                    .bytes
                    .0
                    .as_ref()
                    .map_or_else(|| name.as_bytes().to_vec(), |bytes| bytes.to_vec());
                files.insert(format!("assets/{name}"), data);
            }
        }
        for picture in self.pictures() {
            let name = picture.asset.clone();
            // Without its file, the name stands for a picture that the project has.
            let data = match &picture.bytes.0 {
                Some(bytes) => bytes.to_vec(),
                None => name.clone().into_bytes(),
            };
            files.insert(format!("assets/{name}"), data);
        }
        files
    }

    pub fn read(files: &Files) -> Result<Self> {
        Self::parse(files)
            // Anything else in the tree, or written another way, would be lost by editing here.
            .filter(|document| {
                let plain = document.files();
                files.iter().all(|(path, data)| {
                    crate::points::metadata(path) || plain.get(path) == Some(data)
                }) && plain.keys().all(|path| files.contains_key(path))
            })
            .ok_or(Error::Unsupported)
    }

    fn parse(files: &Files) -> Option<Self> {
        let get = |path: &str| std::str::from_utf8(files.get(path)?).ok();
        let parse = |text: &str| serde_json::from_str::<Value>(text).ok();
        let settings = parse(get("docgit.json")?)?;
        if settings["format"] != 1 {
            return None;
        }
        let page = match files.get("page") {
            Some(_) => Page::parse(&parse(get("page")?)?)?,
            None => Page::default(),
        };
        let mut sections = get("outline")?.lines();
        let opening = sections.next()?.to_owned();
        let mut blocks = Vec::new();
        let mut seen = BTreeSet::new();
        for (i, section) in [opening.as_str()].into_iter().chain(sections).enumerate() {
            let content = parse(get(&format!("sections/{section}"))?)?;
            if i > 0 {
                blocks.push(Block::read(files, section, None, &mut seen)?);
            }
            for id in content["blocks"].as_array()? {
                blocks.push(Block::read(files, id.as_str()?, None, &mut seen)?);
            }
        }
        if blocks.is_empty() {
            return None;
        }
        Some(Self {
            title: settings["title"].as_str()?.to_owned(),
            page,
            opening,
            blocks,
        })
    }

    /// The edits that turn `before` into this document.
    pub fn edits(&self, before: &Files) -> Edits {
        let after = self.files();
        let gone = before
            .keys()
            .filter(|path| !after.contains_key(*path) && !crate::points::metadata(path));
        let mut edits: Edits = gone.map(|path| (path.clone(), None)).collect();
        for (path, data) in after {
            if before.get(&path) != Some(&data) {
                edits.insert(path, Some(data));
            }
        }
        edits
    }

    pub(crate) fn by_id(&self) -> HashMap<&str, &Block> {
        let all = self.all().into_iter();
        all.map(|p| (p.block.id.as_str(), p.block)).collect()
    }
    pub(crate) fn order(&self) -> Vec<&str> {
        self.all().iter().map(|p| p.block.id.as_str()).collect()
    }

    /// Every picture, in the text, in cells and around the pages.
    pub fn pictures(&self) -> impl Iterator<Item = &Picture> {
        let own = leaves(&self.blocks).flat_map(|b| b.style.pictures());
        own.chain(self.page.pictures())
    }

    pub fn pictures_mut(&mut self) -> impl Iterator<Item = &mut Picture> {
        let own = self.blocks.iter_mut().flat_map(|b| {
            let cells = b.rows.iter_mut().flatten();
            let cells = cells.flat_map(|cell| cell.style.pictures_mut());
            b.style.pictures_mut().iter_mut().chain(cells)
        });
        own.chain(self.page.pictures_mut())
    }

    /// Every block, each followed by those it holds.
    fn all(&self) -> Vec<Place<'_>> {
        fn add<'a>(block: &'a Block, parent: &'a str, out: &mut Vec<Place<'a>>) {
            out.push(Place { block, parent });
            for inner in block.inner() {
                add(inner, &block.id, out);
            }
        }
        let mut out = Vec::with_capacity(self.blocks.len());
        for block in &self.blocks {
            add(block, "", &mut out);
        }
        out
    }
}

/// The blocks that hold text of their own, in reading order. Footnotes belong to theirs.
pub fn leaves<'a>(blocks: impl IntoIterator<Item = &'a Block>) -> impl Iterator<Item = &'a Block> {
    blocks.into_iter().flat_map(|block| {
        let own = (block.style != Style::Table).then_some(block);
        own.into_iter().chain(block.rows.iter().flatten())
    })
}

struct Place<'a> {
    block: &'a Block,
    /// The ID of the table or paragraph that holds it, or nothing.
    parent: &'a str,
}

/// What changed in one block. Consecutive blocks that moved together are one move.
pub struct Change {
    pub id: String,
    style: Style,
    layout: Layout,
    pub moved: bool,
    /// How many blocks this move has, on its first block only.
    pub count: usize,
    /// Part of a move that is already listed.
    inside: bool,
    /// Words kept, removed and added.
    pub runs: Vec<(&'static str, String)>,
    /// The previous style.
    was: Option<(Style, Layout)>,
    /// Marks added to or removed from words: which of the two, the mark, the words.
    marks: Vec<(&'static str, String, String)>,
    /// Rows and columns before and after.
    pub size: Option<[[usize; 2]; 2]>,
    /// For a block that is gone, the last one before it that is still there.
    after: Option<String>,
}

/// All that changed, as the page lists it.
pub fn differences(old: Option<&Document>, new: &Document) -> Vec<Value> {
    let mut out: Vec<_> = changes(old, new).iter().map(Change::json).collect();
    if let Some(old) = old.filter(|old| old.page != new.page) {
        let page = json!({"was": old.page.json(), "now": new.page.json()});
        out.push(json!({"id": "page", "moved": false, "runs": [], "page": page}));
    }
    out
}

impl Change {
    /// Whether more than its words and its place changed.
    pub fn reshaped(&self) -> bool {
        self.was.is_some() || self.size.is_some() || !self.marks.is_empty()
    }

    pub fn json(&self) -> Value {
        let mut out = json!({"id": self.id, "moved": self.moved, "runs": self.runs});
        if self.style != Style::Paragraph || self.layout != Layout::default() {
            out["style"] = head(&self.style, self.layout).into();
        }
        if self.count > 1 {
            out["count"] = self.count.into();
        }
        if self.inside {
            out["inside"] = true.into();
        }
        if let Some((style, layout)) = &self.was {
            out["was"] = head(style, *layout).into();
        }
        if !self.marks.is_empty() {
            out["marks"] = json!(self.marks);
        }
        if let Some(size) = self.size {
            out["size"] = json!(size);
        }
        if let Some(after) = &self.after {
            out["after"] = json!(after);
        }
        out
    }
}

/// Which of these numbers stay, when as many as possible are kept in rising order.
pub(crate) fn steady(order: &[usize]) -> Vec<bool> {
    // The smallest last number of a rising row of each length, and what came before it.
    let mut ends: Vec<usize> = Vec::new();
    let mut before = vec![None; order.len()];
    for (i, n) in order.iter().enumerate() {
        let at = ends.partition_point(|&j| order[j] < *n);
        before[i] = at.checked_sub(1).map(|at| ends[at]);
        match ends.get_mut(at) {
            Some(end) => *end = i,
            None => ends.push(i),
        }
    }
    let mut stays = vec![false; order.len()];
    let mut next = ends.last().copied();
    while let Some(i) = next {
        stays[i] = true;
        next = before[i];
    }
    stays
}

/// The marks that words gained or lost, in the order of the new text.
fn remarked(
    old: &Block,
    new: &Block,
    runs: &[(&str, String)],
) -> Vec<(&'static str, String, String)> {
    if old.spans.is_empty() && new.spans.is_empty() {
        return Vec::new();
    }
    let (was, now) = (old.marks(), new.marks());
    let (mut i, mut j) = (0, 0);
    // For each new character: its text, what it had, and what it has.
    let mut rows = Vec::new();
    for (kind, run) in runs {
        for c in run.chars() {
            match *kind {
                "del" => i += 1,
                "same" => {
                    rows.push((c, Some(&was[i]), &now[j]));
                    (i, j) = (i + 1, j + 1);
                }
                _ => {
                    rows.push((c, None, &now[j]));
                    j += 1;
                }
            }
        }
    }
    // An added word in a bold sentence is bold like the words around it. That is no change.
    let old_marks: Vec<_> = (0..rows.len())
        .map(|at| {
            rows[at].1.cloned().unwrap_or_else(|| {
                let kept = |r: &&(char, Option<&BTreeSet<Mark>>, &BTreeSet<Mark>)| r.1.is_some();
                let near = [
                    rows[..at].iter().rev().find(kept),
                    rows[at..].iter().find(kept),
                ];
                let near = near.into_iter().flatten().flat_map(|r| r.2);
                near.filter(|m| rows[at].2.contains(m)).cloned().collect()
            })
        })
        .collect();
    let mut out: Vec<(usize, &'static str, &Mark, String)> = Vec::new();
    let mut open: BTreeMap<(&'static str, &Mark), usize> = BTreeMap::new();
    for (at, (c, _, now)) in rows.iter().enumerate() {
        let added = now.difference(&old_marks[at]).map(|m| ("add", m));
        let gone = old_marks[at].difference(now).map(|m| ("drop", m));
        let here: BTreeSet<_> = added.chain(gone).collect();
        open.retain(|key, _| here.contains(key));
        for key in here {
            let row = *open.entry(key).or_insert_with(|| {
                out.push((at, key.0, key.1, String::new()));
                out.len() - 1
            });
            out[row].3.push(*c);
        }
    }
    out.sort();
    (out.into_iter())
        .map(|(_, what, mark, words)| (what, mark.name(), words))
        .collect()
}

/// Everything that turns `old` into `new`, in the order of the new text, then what is gone.
pub fn changes(old: Option<&Document>, new: &Document) -> Vec<Change> {
    let from = old.map(Document::all).unwrap_or_default();
    let to = new.all();
    let before: HashMap<&str, (usize, &Place)> = (from.iter().enumerate())
        .map(|(i, place)| (place.block.id.as_str(), (i, place)))
        .collect();

    // For a moved block, the block that starts its move and how many follow it.
    let mut moves: HashMap<&str, (&str, usize)> = HashMap::new();
    let mut groups: BTreeMap<&str, Vec<(usize, &str)>> = BTreeMap::new();
    for place in &to {
        let id = place.block.id.as_str();
        match before.get(id) {
            Some((i, was)) if was.parent == place.parent => {
                groups.entry(place.parent).or_default().push((*i, id));
            }
            Some(_) => drop(moves.insert(id, (id, 1))),
            None => {}
        }
    }
    for group in groups.values() {
        let order: Vec<_> = group.iter().map(|(i, _)| *i).collect();
        let stays = steady(&order);
        let mut sorted = order.clone();
        sorted.sort_unstable();
        let rank = |n: usize| sorted.binary_search(&n).unwrap_or_default();
        let mut first = 0;
        for at in 0..group.len() {
            if stays[at] {
                continue;
            }
            let follows = at > 0 && !stays[at - 1] && rank(order[at]) == rank(order[at - 1]) + 1;
            if !follows {
                first = at;
            }
            let start = group[first].1;
            moves.insert(group[at].1, (start, 1));
            moves.insert(start, (start, at - first + 1));
        }
    }

    let mut changes = Vec::new();
    for Place { block, parent } in &to {
        let size = |b: &Block| [b.rows.len(), b.rows.first().map_or(0, Vec::len)];
        let mut change = Change {
            id: block.id.clone(),
            style: block.style.clone(),
            layout: block.layout,
            moved: false,
            count: 1,
            inside: moves.contains_key(parent),
            runs: Vec::new(),
            was: None,
            marks: Vec::new(),
            size: None,
            after: None,
        };
        if let Some((start, count)) = moves.get(block.id.as_str()) {
            change.moved = *start == block.id;
            change.count = *count;
            change.inside |= !change.moved;
        }
        match before.get(block.id.as_str()) {
            None => {
                change.runs.push(("ins", block.text.clone()));
                if block.style == Style::Table {
                    change.size = Some([[0, 0], size(block)]);
                }
            }
            Some((_, Place { block: was, .. })) => {
                change.runs = match was.text == block.text {
                    true => vec![("same", block.text.clone())],
                    false => compare(&was.text, &block.text),
                };
                change.marks = remarked(was, block, &change.runs);
                let same = was.style == block.style && was.layout == block.layout;
                change.was = (!same).then(|| (was.style.clone(), was.layout));
                let sizes = [size(was), size(block)];
                change.size = (sizes[0] != sizes[1]).then_some(sizes);
                let same = was.text == block.text
                    && change.marks.is_empty()
                    && change.was.is_none()
                    && change.size.is_none();
                if same && !change.moved {
                    continue;
                }
            }
        }
        changes.push(change);
    }
    let kept: BTreeSet<_> = to.iter().map(|p| p.block.id.as_str()).collect();
    let mut after = None;
    for Place { block, .. } in &from {
        if kept.contains(block.id.as_str()) {
            after = Some(block.id.clone());
            continue;
        }
        changes.push(Change {
            id: block.id.clone(),
            style: block.style.clone(),
            layout: block.layout,
            moved: false,
            count: 1,
            inside: false,
            runs: vec![("del", block.text.clone())],
            was: None,
            marks: Vec::new(),
            size: None,
            after: after.clone(),
        });
    }
    changes
}
