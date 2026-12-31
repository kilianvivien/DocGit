//! The document cut into pages. The PDF and the pages on screen are drawn from this one layout,
//! so they are the same on every system. Lengths are in points, from the top left corner.
use crate::{
    document::{
        Align, BREAK, Block, DOWN, Document, Join, LEFT, Layout, Mark, NOTE, Page, RIGHT, Stand,
        Style, TITLES, TOP, dark,
    },
    fonts::Fonts,
    numbers::Numbers,
    picture::Picture,
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeSet, VecDeque},
    rc::Rc,
};
use unicode_normalization::UnicodeNormalization;

const SMALL: f32 = 9.0;
/// The usual distance between lines, as in the Word copies.
const LINE: f32 = 1.15;
/// Between the text and the footnotes.
const RULE: f32 = 14.0;
const LINK: u32 = 0x255da0;

/// What an item is a part of, for those who do not see the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tag {
    pub part: Part,
    /// Its place among the blocks of the document, or among the notes.
    pub block: usize,
    /// The cell of a table, or the line of the table of contents.
    pub row: usize,
    pub column: usize,
    /// The words of one link share a number, over lines and pages. Zero outside links.
    pub link: usize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// Seen on the page only: headers, footers, and the titles of a table that come again.
    #[default]
    Aside,
    Text,
    /// The number or the point before an item.
    Label,
    Note,
    /// A picture of a cell, by its place there.
    Figure(usize),
}

#[derive(Clone, Debug)]
pub enum Item {
    Text {
        tag: Tag,
        x: f32,
        /// Where the letters stand.
        y: f32,
        size: f32,
        font: u8,
        color: u32,
        text: String,
        width: f32,
    },
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        color: u32,
    },
    Link {
        tag: Tag,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        to: String,
    },
    Picture {
        tag: Tag,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        picture: Picture,
    },
    /// A line of the table of contents, which leads to a heading by its place in the outline.
    Entry {
        tag: Tag,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        to: usize,
    },
}

impl Item {
    fn tag(&mut self) -> Option<&mut Tag> {
        match self {
            Self::Text { tag, .. }
            | Self::Picture { tag, .. }
            | Self::Link { tag, .. }
            | Self::Entry { tag, .. } => Some(tag),
            Self::Rect { .. } => None,
        }
    }

    fn shifted(&self, by_x: f32, by_y: f32) -> Self {
        let mut item = self.clone();
        let (Self::Text { x, y, .. }
        | Self::Rect { x, y, .. }
        | Self::Link { x, y, .. }
        | Self::Picture { x, y, .. }
        | Self::Entry { x, y, .. }) = &mut item;
        *x += by_x;
        *y += by_y;
        item
    }

    fn json(&self) -> Option<Value> {
        let r = |n: f32| (f64::from(n) * 100.0).round() / 100.0;
        Some(match self {
            Self::Text {
                x,
                y,
                size,
                font,
                color,
                text,
                width,
                ..
            } => json!([r(*x), r(*y), r(*size), font, color, text, r(*width)]),
            Self::Rect { x, y, w, h, color } => json!([r(*x), r(*y), r(*w), r(*h), color]),
            Self::Picture {
                x,
                y,
                w,
                h,
                picture,
                ..
            } => json!([r(*x), r(*y), r(*w), r(*h), picture.asset, picture.alt]),
            Self::Link { .. } | Self::Entry { .. } => return None,
        })
    }
}

/// A heading, for the outline of the PDF.
pub struct Entry {
    pub id: String,
    pub level: u8,
    pub text: String,
    pub page: usize,
    pub y: f32,
}

#[derive(Default)]
pub struct Sheet {
    pub items: Vec<Item>,
    /// The blocks on this page, each with its place from top to bottom.
    blocks: Vec<(String, f32, f32)>,
}

pub struct Pages {
    pub width: f32,
    pub height: f32,
    pub sheets: Vec<Sheet>,
    pub outline: Vec<Entry>,
    /// The document, and the block that leads to each footnote.
    pub blocks: Vec<Block>,
    pub notes: Vec<usize>,
    pub(crate) note_texts: Vec<String>,
    pub fonts: Fonts,
}

impl Pages {
    /// What the screen draws.
    pub fn json(&self) -> Value {
        let sheets: Vec<_> = (self.sheets.iter())
            .map(|sheet| {
                let items: Vec<_> = sheet.items.iter().filter_map(Item::json).collect();
                json!({"items": items, "blocks": sheet.blocks})
            })
            .collect();
        let missing: String = self.fonts.missing.iter().take(40).collect();
        let fonts: Vec<_> = self.fonts.all.iter().map(|f| f.number).collect();
        json!({
            "width": self.width, "height": self.height, "pages": sheets,
            "fonts": fonts, "missing": missing, "absent": self.fonts.absent,
        })
    }
}

#[derive(Clone, Default, PartialEq)]
struct Look {
    font: u8,
    size: f32,
    /// Of the whole letter, also when it is raised.
    full: f32,
    /// Above and below the line that it stands on, and what a line of it takes.
    up: f32,
    down: f32,
    tall: f32,
    rise: f32,
    color: u32,
    underline: bool,
    strike: bool,
    back: Option<u32>,
    link: Option<String>,
    /// The number of that link in the document.
    place: usize,
    /// In capitals, and whether in small ones.
    caps: Option<bool>,
    /// A paragraph of a cell starts after it.
    para: bool,
}

struct Glyph {
    c: char,
    width: f32,
    look: Rc<Look>,
    /// The footnote that this number leads to.
    note: Option<usize>,
}

/// One line of text, or of a row of a table. It is never cut.
#[derive(Clone, Default)]
struct Line {
    height: f32,
    /// Above it, unless it comes first on its page.
    gap: f32,
    items: Vec<Item>,
    notes: Vec<usize>,
    /// It stays on the page of the next one.
    keep: bool,
    /// A picture goes on from this line to the next one, so no page ends here.
    glue: bool,
    turn: bool,
    /// The width of the table with lines that it is a part of. Where a page cuts the table, a line
    /// closes it, and another opens the rest.
    cut: f32,
    /// The first rows of its table, which come again on each page.
    head: Option<Rc<Vec<Line>>>,
    block: String,
    heading: Option<(u8, String)>,
    /// A heading whose page comes at the end of this line, and where its number stands.
    entry: Option<(usize, f32, Tag)>,
}

/// Say what the text of these lines is a part of.
fn tagged(lines: &mut [Line], change: impl Fn(&mut Tag)) {
    for line in lines {
        let tags = line.items.iter_mut().filter_map(Item::tag);
        tags.chain(line.entry.as_mut().map(|(_, _, tag)| tag))
            .filter(|tag| tag.part != Part::Aside)
            .for_each(&change);
    }
}

/// The colours of the page on screen, on white paper.
fn marker(name: &str) -> (u32, bool) {
    match name {
        "green" => (0xa9efb0, false),
        "cyan" => (0xa5ecf5, false),
        "magenta" => (0xffc0ee, false),
        "red" => (0xffb3ab, false),
        "lightGray" => (0xdcdce0, false),
        "white" => (0xffffff, false),
        "darkGray" => (0xa9a9ad, false),
        "darkYellow" => (0xcdb740, false),
        "black" => (0x1d1d1f, true),
        "blue" => (0x2454d6, true),
        "darkBlue" => (0x1b2f73, true),
        "darkCyan" => (0x0d6470, true),
        "darkGreen" => (0x1c6131, true),
        "darkMagenta" => (0x7a2073, true),
        "darkRed" => (0x8a1f1f, true),
        _ => (0xffe873, false),
    }
}

/// How a paragraph stands between its edges.
struct Shape {
    left: f32,
    width: f32,
    align: Align,
    /// The first line starts after or before the others.
    first: f32,
    /// How far lines are apart.
    line: f32,
    /// What a line without words is as tall as.
    none: Rc<Look>,
}

/// Small capitals beside the usual ones.
const SMALLER: f32 = 0.8;

struct Setter {
    fonts: Fonts,
    /// The colour of words that have none of their own.
    ink: u32,
    /// The font of the document, and the size of its text.
    family: String,
    body: f32,
    /// Between the margins.
    width: f32,
    /// Between the header and the footer.
    room: f32,
    notes: Vec<Vec<Line>>,
    note_texts: Vec<String>,
    /// How many links there are so far.
    links: usize,
}

impl Setter {
    fn look(&mut self, marks: &BTreeSet<Mark>, size: f32, bold: bool) -> Look {
        let mut look = Look {
            size,
            ..Look::default()
        };
        let (mut strong, mut em, mut raised) = (bold, false, None);
        let mut color = None;
        let mut family = self.family.clone();
        let mut code = false;
        for mark in marks {
            match mark {
                Mark::Strong => strong = true,
                Mark::Em => em = true,
                Mark::Underline => look.underline = true,
                Mark::Strike => look.strike = true,
                Mark::Super => raised = Some(0.35),
                Mark::Sub => raised = Some(-0.15),
                Mark::Highlight(name) => look.back = Some(marker(name).0),
                Mark::Color(hex) => color = u32::from_str_radix(&hex[1..], 16).ok(),
                Mark::Size(half) => look.size = f32::from(*half) / 2.0,
                Mark::Font(name) => family = name.clone(),
                Mark::Code => code = true,
                Mark::Caps => look.caps = Some(false),
                Mark::SmallCaps => look.caps = Some(true),
                Mark::Para(_) => look.para = true,
                Mark::Remark(_) => {}
                Mark::Link(to) => {
                    look.link = Some(to.clone());
                    look.underline = true;
                }
            }
        }
        let light = marks
            .iter()
            .any(|m| matches!(m, Mark::Highlight(name) if marker(name).1));
        look.color = color.unwrap_or(match (light, &look.link) {
            (true, _) => 0xffffff,
            (_, Some(_)) if self.ink == 0 => LINK,
            _ => self.ink,
        });
        look.full = look.size;
        if let Some(rise) = raised {
            look.rise = rise * look.size;
            look.size *= 0.65;
        }
        if code {
            family = "Courier New".into();
        }
        look.font = self.fonts.choose(&family, strong, em);
        self.measured(look)
    }

    fn measured(&self, mut look: Look) -> Look {
        let font = &self.fonts.all[look.font as usize];
        (look.up, look.down) = (font.up * look.full, font.down * look.full);
        look.tall = look.up + look.down + font.gap * look.full;
        look
    }

    fn glyphs(&mut self, block: &Block, size: f32, bold: bool, notes: bool) -> Vec<Glyph> {
        let marks = block.marks();
        let mut out = Vec::new();
        let mut bodies = block.notes.iter();
        let mut run: Option<(&BTreeSet<Mark>, String)> = None;
        let mut runs: Vec<(Rc<Look>, String, Option<usize>)> = Vec::new();
        macro_rules! end {
            () => {
                if let Some((marks, text)) = run.take() {
                    let mut look = self.look(marks, size, bold);
                    // A link goes on where only the look of its words changes.
                    if look.link.is_some() {
                        let before = runs.last().and_then(|(l, ..)| l.link.as_ref());
                        self.links += usize::from(look.link.as_ref() != before);
                        look.place = self.links;
                    }
                    runs.push((Rc::new(look), text, None));
                }
            };
        }
        for (c, own) in block.text.chars().zip(&marks) {
            if c == NOTE {
                end!();
                let Some(body) = bodies.next().filter(|_| notes) else {
                    continue;
                };
                let at = self.notes.len();
                self.notes.push(Vec::new());
                self.note_texts.push(body.text.clone());
                let number = (at + 1).to_string();
                let raised = self.look(&BTreeSet::from([Mark::Super]), size, false);
                runs.push((Rc::new(raised), number.clone(), Some(at)));
                self.notes[at] = self.note(body, &number);
                tagged(&mut self.notes[at], |tag| {
                    (tag.part, tag.block) = (Part::Note, at);
                });
                continue;
            }
            match &mut run {
                Some((marks, text)) if *marks == own => text.push(c),
                _ => {
                    end!();
                    run = Some((own, c.to_string()));
                }
            }
        }
        end!();
        for (own, text, mut note) in runs {
            let mut look = own.clone();
            // Whether each letter is shown as a small capital.
            let shown: Vec<_> = (text.nfc())
                .flat_map(|c| {
                    let small = own.caps == Some(true) && c.is_lowercase();
                    let all: Vec<_> = match own.caps {
                        Some(_) => c.to_uppercase().map(|c| (c, small)).collect(),
                        None => vec![(c, false)],
                    };
                    all
                })
                .collect();
            for (c, small) in shown {
                // These show nothing.
                if matches!(
                    c,
                    '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}'
                ) {
                    continue;
                }
                let font = self.fonts.pick(own.font, c);
                let size = own.size * if small { SMALLER } else { 1.0 };
                if font != look.font || size != look.size {
                    look = Rc::new(self.measured(Look {
                        font,
                        size,
                        ..(*own).clone()
                    }));
                }
                let width = match c {
                    BREAK => 0.0,
                    '\t' => self.fonts.glyph(look.font, ' ').1 * look.size * 4.0,
                    _ => self.fonts.glyph(look.font, c).1 * look.size,
                };
                out.push(Glyph {
                    c: if c == '\t' { ' ' } else { c },
                    width,
                    look: look.clone(),
                    note: note.take(),
                });
            }
        }
        out
    }

    fn note(&mut self, body: &Block, number: &str) -> Vec<Line> {
        let shape = Shape {
            left: 14.0,
            width: self.width - 14.0,
            align: Align::Start,
            first: 0.0,
            line: LINE,
            none: Rc::new(self.look(&BTreeSet::new(), SMALL, false)),
        };
        let glyphs = self.glyphs(body, SMALL, false, false);
        let mut lines = self.text(&glyphs, &shape);
        let look = self.look(&BTreeSet::from([Mark::Super]), SMALL, false);
        lines[0].items.push(Item::Text {
            tag: Tag {
                part: Part::Text,
                row: 1,
                ..Tag::default()
            },
            x: 0.0,
            y: base(shape.none.tall * LINE, look.up, look.down) - look.rise,
            size: look.size,
            font: look.font,
            color: 0,
            text: number.to_owned(),
            width: self.fonts.width(look.font, look.size, number),
        });
        lines
    }

    fn text(&mut self, glyphs: &[Glyph], shape: &Shape) -> Vec<Line> {
        let mut lines = Vec::new();
        let add = |from: usize, to: usize, last: bool, lines: &mut Vec<Line>| {
            let first = if lines.is_empty() { shape.first } else { 0.0 };
            lines.push(line(&glyphs[from..to], shape, first, last));
        };
        let (mut start, mut width, mut chance) = (0, shape.first, None);
        let mut i = 0;
        while i < glyphs.len() {
            let glyph = &glyphs[i];
            if glyph.c == BREAK {
                add(start, i, true, &mut lines);
                i += 1;
                (start, width, chance) = (i, 0.0, None);
                continue;
            }
            width += glyph.width;
            if width > shape.width + 0.01 && glyph.c != ' ' && i > start {
                let at = chance.unwrap_or(i);
                add(start, at, false, &mut lines);
                (start, width, chance, i) = (at, 0.0, None, at);
                continue;
            }
            let next = glyphs.get(i + 1).map(|g| g.c);
            let joint = matches!(glyph.c, '-' | '–' | '—' | '/')
                && i > start
                && glyphs[i - 1].c.is_alphanumeric()
                && next.is_some_and(char::is_alphanumeric);
            if (glyph.c == ' ' && next != Some(' ')) || joint {
                chance = Some(i + 1);
            }
            i += 1;
        }
        add(start, glyphs.len(), true, &mut lines);
        // No line of a paragraph stands alone at the end or at the start of a page.
        let count = lines.len();
        if count > 1 {
            lines[0].keep = true;
            lines[count - 2].keep = true;
        }
        lines
    }

    /// The paragraphs of a cell, with the numbers and points of its lists.
    fn paragraphs(
        &mut self,
        cell: &Block,
        glyphs: &[Glyph],
        shape: &Shape,
        size: f32,
    ) -> Vec<Line> {
        let mut out = Vec::new();
        let mut numbers = Numbers::default();
        let parts = glyphs.split(|g| g.c == BREAK && g.look.para);
        for (part, glyphs) in cell.paragraphs().into_iter().zip(parts) {
            let level = part.item.map_or(0, |item| usize::from(item.level));
            // In a narrow cell the words need the room more than the list does.
            let left = (16.0 * level as f32).min(shape.width / 2.0);
            let own = Shape {
                left: shape.left + left,
                width: shape.width - left,
                align: part.align,
                none: shape.none.clone(),
                ..*shape
            };
            let mut lines = self.text(glyphs, &own);
            let number = numbers.next(&part.block());
            if level > 0 {
                let label = number
                    .map(|n| n.label)
                    .unwrap_or_else(|| point(level).into());
                let label = self.label(&lines[0], &shape.none, size, label);
                let x = own.left - 5.0 - label.1;
                lines[0].items.push(label.0.shifted(x, 0.0));
            }
            out.append(&mut lines);
        }
        out
    }

    /// The number or the point before a line, at its left edge, and how wide it is.
    fn label(&mut self, line: &Line, none: &Look, size: f32, text: String) -> (Item, f32) {
        let width = self.fonts.width(none.font, size, &text);
        // On a line with larger words, it stands on the same line.
        let y = (line.items.iter())
            .find_map(|item| match item {
                Item::Text { y, .. } => Some(*y),
                _ => None,
            })
            .unwrap_or(base(line.height, none.up, none.down));
        let item = Item::Text {
            tag: Tag {
                part: Part::Label,
                ..Tag::default()
            },
            x: 0.0,
            y,
            size,
            font: none.font,
            color: self.ink,
            text,
            width,
        };
        (item, width)
    }

    fn table(&mut self, block: &Block, width: f32) -> Vec<Line> {
        const PAD: f32 = 5.0;
        let mut block = block.tidy();
        block.fit((width * 20.0) as u16, (self.room * 20.0) as u16);
        let block = &block;
        let (borders, owners) = (block.lines(), block.owners());
        let grid = block.grid();
        let widths = block
            .rows
            .first()
            .into_iter()
            .flatten()
            .map(|c| f32::from(c.layout.column.unwrap_or(2000)))
            .collect::<Vec<_>>();
        let total: f32 = widths.iter().sum();
        let mut edges = vec![0.0];
        for w in widths {
            edges.push(edges.last().unwrap() + width * w / total);
        }
        let bare = block.layout.bare;
        let size = self.body - 1.0;
        let titled = |row: &Vec<Block>| row.iter().all(|c| c.style.titled());
        let least = self.look(&BTreeSet::new(), size, false).tall * LINE;
        let mut cells: Vec<Vec<Vec<Line>>> = Vec::new();
        for (row, places) in block.rows.iter().zip(&grid) {
            let mut own = Vec::new();
            for (i, (cell, place)) in row.iter().zip(places).enumerate() {
                let Some((wide, _)) = place else {
                    own.push(Vec::new());
                    continue;
                };
                let bold = cell.style.titled();
                if cell.layout.fill.is_some_and(dark) {
                    self.ink = 0xffffff;
                }
                let glyphs = self.glyphs(cell, size, bold, true);
                let shape = Shape {
                    left: edges[i] + PAD,
                    width: (edges[i + wide] - edges[i] - 2.0 * PAD).max(1.0),
                    align: cell.layout.align,
                    first: 0.0,
                    line: LINE,
                    none: Rc::new(self.look(&BTreeSet::new(), size, bold)),
                };
                let pictures = cell.style.pictures();
                let mut lines = Vec::new();
                for (n, picture) in pictures.iter().enumerate() {
                    let words = !cell.text.is_empty() || n + 1 < pictures.len();
                    lines.extend(shown(picture, n, &shape, least, words));
                }
                if !cell.text.is_empty() || pictures.is_empty() {
                    lines.extend(self.paragraphs(cell, &glyphs, &shape, size));
                }
                self.ink = 0;
                tagged(&mut lines, |tag| {
                    (tag.row, tag.column) = (cells.len(), i);
                });
                own.push(lines);
            }
            cells.push(own);
        }
        // A cell over several rows fills their lines from the top. The last row takes the rest.
        let high = block.rows.len();
        let mut counts = vec![1usize; high];
        for spans in [false, true] {
            for (r, places) in grid.iter().enumerate() {
                for (c, place) in places.iter().enumerate() {
                    let Some((_, h)) = place.filter(|(_, h)| (*h > 1) == spans) else {
                        continue;
                    };
                    let above: usize = counts[r..r + h - 1].iter().sum();
                    let last = &mut counts[r + h - 1];
                    *last = (*last).max(cells[r][c].len().saturating_sub(above));
                }
            }
        }
        // How many lines are free above the words of a cell, and whether half of one is too.
        let above = |r: usize, c: usize, h: usize| {
            let free = counts[r..r + h].iter().sum::<usize>() - cells[r][c].len();
            match block.rows[r][c].layout.stand {
                Stand::Top => (0, false),
                Stand::Middle => (free / 2, !free.is_multiple_of(2)),
                Stand::Bottom => (free, false),
            }
        };
        let mut out: Vec<Line> = Vec::new();
        // The lines of the rows of titles at the top.
        let mut head = 0;
        let mut starts = Vec::new();
        for (r, &count) in counts.iter().enumerate() {
            starts.push(out.len());
            let titles = titled(&block.rows[r]) && head == out.len();
            // The rows that a cell joins stay together, and so do those of titles.
            let joined = (block.rows.get(r + 1))
                .is_some_and(|row| row.iter().any(|c| c.layout.join == Join::Up));
            for k in 0..count {
                let (first, last) = (k == 0, k + 1 == count);
                let inset = if first { PAD - 1.0 } else { 0.0 };
                let below = if last { PAD - 1.0 } else { 0.0 };
                let mut parts = Vec::new();
                for (from, places) in grid.iter().enumerate().take(r + 1) {
                    for (c, place) in places.iter().enumerate() {
                        let Some((_, h)) = place.filter(|(_, h)| from + h > r) else {
                            continue;
                        };
                        let (free, half) = above(from, c, h);
                        let at = (out.len() - starts[from]).checked_sub(free);
                        parts.extend(at.and_then(|at| Some((cells[from][c].get(at)?, half))));
                    }
                }
                let tall = parts.iter().map(|l| l.0.height).fold(0.0, f32::max);
                let tall = if parts.is_empty() { least } else { tall };
                let height = inset + tall + below;
                let mut line = Line {
                    height,
                    gap: if out.is_empty() { 8.0 } else { 0.0 },
                    keep: !last || joined || (titles && r + 1 < high),
                    glue: parts.iter().any(|l| l.0.glue),
                    cut: borders[r].iter().any(|l| *l > 0) as u8 as f32 * width,
                    block: block.id.clone(),
                    ..Line::default()
                };
                let mut rect =
                    |x, y, w, h, color| line.items.push(Item::Rect { x, y, w, h, color });
                let row = &block.rows[r];
                for (i, place) in row.iter().enumerate() {
                    let (r, c) = owners[r][i];
                    let gray = !bare && place.style.titled();
                    let fill = block.rows[r][c].layout.fill;
                    if let Some(color) = fill.or(gray.then_some(TITLES)) {
                        rect(edges[i], 0.0, edges[i + 1] - edges[i], height, color);
                    }
                }
                // Each line once: at the left and above, and around the table.
                for (i, sides) in borders[r].iter().enumerate() {
                    let (x, end) = (edges[i], edges[i + 1]);
                    let column = end - x;
                    if sides & LEFT > 0 {
                        rect(x - 0.25, 0.0, 0.5, height, BORDER);
                    }
                    if first && sides & TOP > 0 {
                        rect(x - 0.25, -0.25, column + 0.5, 0.5, BORDER);
                    }
                    if last && r + 1 == high && sides & DOWN > 0 {
                        rect(x - 0.25, height - 0.25, column + 0.5, 0.5, BORDER);
                    }
                    if i + 1 == row.len() && sides & RIGHT > 0 {
                        rect(end - 0.25, 0.0, 0.5, height, BORDER);
                    }
                }
                for (part, half) in parts {
                    let above = inset + if half { least / 2.0 } else { 0.0 };
                    for item in &part.items {
                        let Item::Picture { y: back, .. } = item else {
                            line.items.push(item.shifted(0.0, above));
                            continue;
                        };
                        // It comes with its last line, over what the others paint, and starts in
                        // its first one.
                        let first = out.len() - *back as usize;
                        let up: f32 = out[first..].iter().map(|l| l.height).sum();
                        let start = if starts.contains(&first) {
                            PAD - 1.0
                        } else {
                            0.0
                        };
                        let start = start + above - inset;
                        line.items.push(item.shifted(0.0, start - up - back));
                    }
                    line.notes.extend(&part.notes);
                }
                out.push(line);
            }
            if titles && !joined {
                head = out.len();
            }
        }
        // The rows of titles come again on each page, if they leave room for the others.
        let mut titles = out[..head].to_vec();
        titles.iter_mut().for_each(|line| line.notes.clear());
        tagged(&mut titles, |tag| tag.part = Part::Aside);
        if head < out.len() && titles.iter().map(|l| l.height).sum::<f32>() < 120.0 {
            let titles = Rc::new(titles);
            for line in out.iter_mut().skip(head + 1) {
                line.head = Some(titles.clone());
            }
        }
        out
    }
}

/// A picture of a cell. It takes as many lines as it needs, so that those of the other cells keep
/// their distance. Until the rows are known, its place is the number of its lines before the last.
fn shown(picture: &Picture, n: usize, shape: &Shape, least: f32, more: bool) -> Vec<Line> {
    let (w, h) = (
        f32::from(picture.width) / 20.0,
        f32::from(picture.height) / 20.0,
    );
    let gap = if more { 3.0 } else { 0.0 };
    let count = (((h + gap) / least).ceil() as usize).max(1);
    let mut lines = vec![
        Line {
            height: least,
            glue: true,
            ..Line::default()
        };
        count
    ];
    let free = shape.width - w;
    let last = &mut lines[count - 1];
    last.glue = false;
    last.items.push(Item::Picture {
        tag: Tag {
            part: Part::Figure(n),
            ..Tag::default()
        },
        x: shape.left
            + match shape.align {
                Align::Center => free / 2.0,
                Align::End => free,
                _ => 0.0,
            },
        y: (count - 1) as f32,
        w,
        h,
        picture: picture.clone(),
    });
    lines
}

/// The sign before an item without a number.
fn point(level: usize) -> &'static str {
    if level.is_multiple_of(2) {
        "◦"
    } else {
        "•"
    }
}

/// Where letters stand in a line of this height.
fn base(height: f32, up: f32, down: f32) -> f32 {
    (height - up - down) / 2.0 + up
}

/// Put the characters of one line in their places. `first` moves it to the right.
fn line(glyphs: &[Glyph], shape: &Shape, first: f32, last: bool) -> Line {
    let end = (glyphs.iter())
        .rposition(|g| g.c != ' ')
        .map_or(0, |i| i + 1);
    let glyphs = &glyphs[..end];
    let natural: f32 = glyphs.iter().map(|g| g.width).sum();
    let most = |of: fn(&Look) -> f32| {
        let all = glyphs.iter().map(|g| of(&g.look)).reduce(f32::max);
        all.unwrap_or_else(|| of(&shape.none))
    };
    let (up, down) = (most(|l| l.up), most(|l| l.down));
    let height = most(|l| l.tall) * shape.line;
    let base = base(height, up, down);
    let free = (shape.width - first - natural).max(0.0);
    let spaces = glyphs.iter().filter(|g| g.c == ' ').count();
    let (mut x, mut wide) = (shape.left + first, 0.0);
    match shape.align {
        Align::Start => {}
        Align::Center => x += free / 2.0,
        Align::End => x += free,
        Align::Justify if !last && spaces > 0 => wide = free / spaces as f32,
        Align::Justify => {}
    }
    let mut out = Line {
        height,
        ..Line::default()
    };
    let (mut backs, mut texts, mut rules) = (Vec::new(), Vec::new(), Vec::new());
    let mut i = 0;
    while i < glyphs.len() {
        let look = &glyphs[i].look;
        let from = i;
        let mut width = 0.0;
        while i < glyphs.len() && glyphs[i].look == *look {
            width += glyphs[i].width;
            out.notes.extend(glyphs[i].note);
            i += 1;
            // Each word of a justified line has its own place.
            if wide > 0.0 && glyphs[i - 1].c == ' ' {
                break;
            }
        }
        let gap = if wide > 0.0 && glyphs[i - 1].c == ' ' {
            wide
        } else {
            0.0
        };
        let text: String = glyphs[from..i].iter().map(|g| g.c).collect();
        let whole = width + gap;
        let tag = Tag {
            part: Part::Text,
            link: look.place,
            ..Tag::default()
        };
        let mut rule = |y: f32| {
            rules.push(Item::Rect {
                x,
                y,
                w: whole,
                h: (look.size * 0.05).max(0.5),
                color: look.color,
            });
        };
        if look.underline {
            rule(base - look.rise + look.size * 0.1);
        }
        if look.strike {
            rule(base - look.rise - look.size * 0.26);
        }
        if let Some(color) = look.back {
            backs.push(Item::Rect {
                x,
                y: base - look.up,
                w: whole,
                h: look.up + look.down,
                color,
            });
        }
        if let Some(to) = &look.link {
            // One area for each line of a link, whatever its words look like.
            let open = rules.iter_mut().rev().find_map(|item| match item {
                Item::Link { tag: own, w, x, .. } => Some((*own == tag, *x, w)),
                _ => None,
            });
            match open {
                Some((true, start, w)) => *w = x + whole - start,
                _ => rules.push(Item::Link {
                    tag,
                    x,
                    y: base - up,
                    w: whole,
                    h: up + down,
                    to: to.clone(),
                }),
            }
        }
        texts.push(Item::Text {
            tag,
            x,
            y: base - look.rise,
            size: look.size,
            font: look.font,
            color: look.color,
            text,
            width,
        });
        x += whole;
    }
    out.items = backs.into_iter().chain(texts).chain(rules).collect();
    out
}

/// The document as lines, one below the other.
fn lines(setter: &mut Setter, blocks: &[Block]) -> Vec<Line> {
    let width = setter.width;
    let point = |n: u16| f32::from(n) / 20.0;
    let mut out: Vec<Line> = Vec::new();
    let mut numbers = Numbers::default();
    let named = names(blocks);
    // What the block before asks for below it.
    let mut under = 0.0;
    for (at, block) in blocks.iter().enumerate() {
        let Layout { align, page, .. } = block.layout;
        let number = numbers.next(block);
        let (mut left, mut size, mut bold, mut gap) = (0.0, setter.body, false, 6.0);
        // A marker stands before the text: at the left of its place, or near the text.
        let mut marker: Option<(String, bool)> = None;
        let mut heading = None;
        match &block.style {
            Style::Table => {
                let mut rows = setter.table(block, width);
                tagged(&mut rows, |tag| tag.block = at);
                if let Some(first) = rows.first_mut() {
                    first.turn = page;
                    first.gap += std::mem::take(&mut under);
                }
                out.extend(rows);
                continue;
            }
            Style::Contents => {
                let mut rows = contents(setter, &named, &block.id);
                tagged(&mut rows, |tag| tag.block = at);
                if let Some(first) = rows.first_mut() {
                    first.turn = page;
                    first.gap += std::mem::take(&mut under);
                }
                out.extend(rows);
                continue;
            }
            Style::Image(picture) => {
                // One that is too large for the page is made to fit.
                let side = |n: f32| (n * 20.0) as u16;
                let (w, h) = picture.fitted(side(width), side(setter.room));
                let (w, h) = (point(w), point(h));
                let x = match align {
                    Align::Center => (width - w) / 2.0,
                    Align::End => width - w,
                    _ => 0.0,
                };
                out.push(Line {
                    height: h,
                    gap: gap + std::mem::take(&mut under),
                    // Its caption, if there is one, comes below.
                    keep: true,
                    turn: page,
                    block: block.id.clone(),
                    items: vec![Item::Picture {
                        tag: Tag {
                            part: Part::Text,
                            block: at,
                            ..Tag::default()
                        },
                        x,
                        y: 0.0,
                        w,
                        h,
                        picture: picture.clone(),
                    }],
                    ..Line::default()
                });
                continue;
            }
            Style::Heading { level, .. } => {
                let level = *level as u8;
                size += 9.0 - 2.0 * f32::from(level);
                bold = true;
                gap = 18.0 - 2.0 * f32::from(level);
                heading = Some(level);
            }
            Style::Item { level, .. } => {
                let level = *level as usize;
                gap = 3.0;
                left = 20.0 * level as f32;
                marker = Some(match &number {
                    Some(number) if number.form.is_none() => {
                        left = 36.0 * level as f32;
                        gap = 6.0;
                        (number.label.clone(), true)
                    }
                    Some(number) => (number.label.clone(), false),
                    None => (self::point(level).into(), false),
                });
            }
            Style::Quote => left = 28.0,
            _ => {}
        }
        let right = if block.style == Style::Quote {
            28.0
        } else {
            0.0
        };
        left += point(block.layout.indent).min(width - 72.0).max(0.0);
        let mut glyphs = setter.glyphs(block, size, bold, true);
        if let (Some(_), Some(number)) = (heading, &number) {
            // The number is a part of the first line.
            let prefix = format!("{}\u{2002}", number.label);
            let mut start = setter.glyphs(
                &Block::new(String::new(), Style::Paragraph, &prefix),
                size,
                bold,
                false,
            );
            start.append(&mut glyphs);
            glyphs = start;
        }
        let none = Rc::new(setter.look(&BTreeSet::new(), size, bold));
        let room = width - left - right;
        let shape = Shape {
            left,
            width: room,
            align,
            first: (f32::from(block.layout.first) / 20.0).clamp(-left, room - 72.0),
            line: block.layout.line.map_or(LINE, |n| f32::from(n) / 240.0),
            none: none.clone(),
        };
        let mut own = setter.text(&glyphs, &shape);
        if heading.is_some() {
            own.iter_mut().for_each(|line| line.keep = true);
        } else if let Some((text, far)) = marker {
            let (label, w) = setter.label(&own[0], &none, size, text);
            let x = if far { left - 36.0 } else { left - 6.0 - w };
            own[0].items.push(label.shifted(x, 0.0));
        }
        tagged(&mut own, |tag| tag.block = at);
        for (i, line) in own.iter_mut().enumerate() {
            line.block = block.id.clone();
            if i == 0 {
                line.gap = under + block.layout.before.map_or(gap, point);
                line.turn = page;
                line.heading = heading.map(|level| {
                    let name = named.iter().find(|n| n.0 == block.id);
                    (level, name.map_or_else(String::new, |n| n.2.clone()))
                });
            }
        }
        under = block.layout.after.map_or(0.0, point);
        out.append(&mut own);
    }
    out
}

/// The headings with their number: ID, level and text.
fn names(blocks: &[Block]) -> Vec<(String, u8, String)> {
    let mut numbers = Numbers::default();
    let mut out = Vec::new();
    for block in blocks {
        let number = numbers.next(block);
        if let Style::Heading { level, .. } = block.style {
            let own = block.bare().replace(BREAK, " ");
            let name = match number {
                Some(number) if number.form.is_none() && number.label.starts_with('A') => {
                    format!("{} · {own}", number.label)
                }
                Some(number) => format!("{} {own}", number.label),
                None => own,
            };
            out.push((block.id.clone(), level as u8, name));
        }
    }
    out
}

/// The table of contents. The numbers of the pages come once they are known.
fn contents(setter: &mut Setter, named: &[(String, u8, String)], id: &str) -> Vec<Line> {
    const NUMBER: f32 = 30.0;
    let size = setter.body;
    let none = Rc::new(setter.look(&BTreeSet::new(), size, false));
    let least = named.iter().map(|n| n.1).min().unwrap_or(1);
    let mut out = Vec::new();
    for (i, (_, level, text)) in named.iter().enumerate() {
        let left = 14.0 * f32::from(level - least);
        let shape = Shape {
            left,
            width: setter.width - left - NUMBER,
            align: Align::Start,
            first: 0.0,
            line: LINE,
            none: none.clone(),
        };
        let entry = Block::new(String::new(), Style::Paragraph, text);
        let glyphs = setter.glyphs(&entry, size, false, false);
        let mut lines = setter.text(&glyphs, &shape);
        lines[0].gap = if i == 0 { 6.0 } else { 3.0 };
        for line in &mut lines {
            line.block = id.to_owned();
            line.items.push(Item::Entry {
                tag: Tag {
                    part: Part::Text,
                    ..Tag::default()
                },
                x: 0.0,
                y: 0.0,
                w: setter.width,
                h: line.height,
                to: i,
            });
        }
        let last = lines.last_mut().expect("a text has a line");
        let (mut end, mut y) = (left, base(last.height, none.up, none.down));
        for item in &last.items {
            if let Item::Text {
                x, y: own, width, ..
            } = item
            {
                (end, y) = (x + width, *own);
            }
        }
        let dot = setter.fonts.width(none.font, size, ".") * 2.0;
        let count = ((setter.width - NUMBER - end) / dot).floor().max(0.0) as usize;
        last.items.push(Item::Text {
            tag: Tag::default(),
            x: setter.width - NUMBER - count as f32 * dot,
            y,
            size,
            font: none.font,
            color: 0x9a9a9f,
            text: " .".repeat(count),
            width: setter.fonts.width(none.font, size, &" .".repeat(count)),
        });
        let tag = Tag {
            part: Part::Text,
            ..Tag::default()
        };
        last.entry = Some((i, y, tag));
        tagged(&mut lines, |tag| tag.row = i);
        out.append(&mut lines);
    }
    out
}

/// Replace the numbers in a header or a footer.
fn filled(text: &str, page: usize, pages: usize) -> String {
    text.replace("{pages}", &pages.to_string())
        .replace("{page}", &page.to_string())
}

/// The lines of a table.
const BORDER: u32 = 0x9a9a9f;

pub fn layout(doc: &Document) -> Pages {
    let page: &Page = &doc.page.fitted();
    let point = |n: u16| f32::from(n) / 20.0;
    let (w, h) = page.size();
    let (w, h) = (point(w), point(h));
    let [top, right, bottom, left] = page.margins.map(point);
    let (width, room) = (w - left - right, h - top - bottom);

    let mut setter = Setter {
        ink: 0,
        fonts: Fonts::new(),
        family: page.font.clone(),
        body: f32::from(page.text) / 2.0,
        width,
        room,
        notes: Vec::new(),
        note_texts: Vec::new(),
        links: 0,
    };
    let lines = lines(&mut setter, &doc.blocks);
    let plain = setter.look(&BTreeSet::new(), setter.body, false);
    let mut entries = Vec::new();
    let mut owners = vec![0; setter.notes.len()];
    for (line, note) in (lines.iter()).flat_map(|l| l.notes.iter().map(move |n| (l, *n))) {
        let own = doc.blocks.iter().position(|b| b.id == line.block);
        owners[note] = own.unwrap_or(0);
    }
    let Setter {
        mut fonts, notes, ..
    } = setter;

    let mut sheets: Vec<Sheet> = Vec::new();
    let mut outline = Vec::new();
    let mut waiting: VecDeque<Line> = VecDeque::new();
    let mut start = 0;
    while start < lines.len() || !waiting.is_empty() {
        // The rest of a long footnote comes first, and leaves room for the text.
        let mut below: Vec<Line> = Vec::new();
        let mut foot = 0.0;
        let most = if start < lines.len() {
            room * 0.6
        } else {
            room - RULE
        };
        while let Some(line) = waiting.front() {
            if !below.is_empty() && foot + line.height > most {
                break;
            }
            foot += line.height;
            below.extend(waiting.pop_front());
        }
        let stuck = !waiting.is_empty();
        let head = lines.get(start).and_then(|line| line.head.clone());
        let head = head.filter(|_| start < lines.len());
        let above: f32 = head.iter().flat_map(|h| h.iter()).map(|l| l.height).sum();
        let gap = |i: usize| if i == start { 0.0 } else { lines[i].gap };
        let own = |i: usize| -> f32 {
            let bodies = lines[i].notes.iter().flat_map(|n| &notes[*n]);
            bodies.map(|l| l.height).sum()
        };
        let rule = |foot: f32| if foot > 0.0 { RULE } else { 0.0 };
        let (mut y, mut bodies, mut end) = (above, foot, start);
        while end < lines.len() {
            let line = &lines[end];
            if end > start && line.turn {
                break;
            }
            let next = y + gap(end) + line.height;
            // A footnote never overtakes the one that is not finished.
            let blocked = stuck && !line.notes.is_empty() && end > start;
            if blocked || next + bodies + own(end) + rule(bodies + own(end)) > room {
                end += usize::from(end == start);
                break;
            }
            y = next;
            bodies += own(end);
            end += 1;
        }
        if end < lines.len() && !lines[end].turn {
            let mut back = end;
            while back > start && lines[back - 1].keep {
                back -= 1;
            }
            if back == start {
                // What is too tall for a page is cut, but not in a picture.
                back = end;
                while back > start && lines[back - 1].glue {
                    back -= 1;
                }
            }
            if back > start {
                end = back;
            }
        }

        let mut sheet = Sheet::default();
        let mut y = top;
        let put = |line: &Line, y: f32, sheet: &mut Sheet| {
            let items = line.items.iter().map(|item| item.shifted(left, y));
            sheet.items.extend(items);
        };
        // The line between two parts of a table, where the first one ends a page.
        let cut = |at: usize, y: f32, sheet: &mut Sheet| {
            let before = at.checked_sub(1).and_then(|at| lines.get(at));
            let Some((before, after)) = before.zip(lines.get(at)) else {
                return;
            };
            if before.cut > 0.0 && before.block == after.block {
                sheet.items.push(Item::Rect {
                    x: left - 0.25,
                    y: y - 0.25,
                    w: before.cut + 0.5,
                    h: 0.5,
                    color: BORDER,
                });
            }
        };
        for line in head.iter().flat_map(|h| h.iter()) {
            put(line, y, &mut sheet);
            y += line.height;
        }
        cut(start, y, &mut sheet);
        for (i, line) in lines.iter().enumerate().take(end).skip(start) {
            y += gap(i);
            put(line, y, &mut sheet);
            if let Some((level, text)) = &line.heading {
                outline.push(Entry {
                    id: line.block.clone(),
                    level: *level,
                    text: text.clone(),
                    page: sheets.len(),
                    y,
                });
            }
            entries.extend((line.entry).map(|(to, down, tag)| (sheets.len(), to, y + down, tag)));
            match sheet.blocks.last_mut().filter(|b| b.0 == line.block) {
                Some(block) => block.2 = y + line.height,
                None => (sheet.blocks).push((line.block.clone(), y, y + line.height)),
            }
            y += line.height;
            waiting.extend(line.notes.iter().flat_map(|n| notes[*n].iter().cloned()));
        }
        cut(end, y, &mut sheet);
        // What does not fit under the text goes on with the next page.
        while let Some(line) = waiting.front().filter(|_| !stuck) {
            if foot + line.height + RULE > top + room - y {
                break;
            }
            foot += line.height;
            below.extend(waiting.pop_front());
        }
        if !below.is_empty() {
            let mut y = top + room - foot;
            sheet.items.push(Item::Rect {
                x: left,
                y: y - RULE / 2.0,
                w: 120.0_f32.min(width),
                h: 0.5,
                color: 0x77777c,
            });
            for line in &below {
                put(line, y, &mut sheet);
                y += line.height;
            }
        }
        start = end;
        sheets.push(sheet);
    }

    for (sheet, to, y, tag) in entries {
        let text = (outline.get(to)).map_or(String::new(), |e: &Entry| (e.page + 1).to_string());
        let size = plain.size;
        let own = fonts.width(plain.font, size, &text);
        sheets[sheet].items.push(Item::Text {
            tag,
            x: left + width - own,
            y,
            size,
            font: plain.font,
            color: 0,
            text,
            width: own,
        });
    }

    let count = sheets.len();
    for (i, sheet) in sheets.iter_mut().enumerate() {
        if i == 0 && page.cover {
            continue;
        }
        for (texts, pictures, middle) in [
            (&page.header, &page.header_pictures, top / 2.0),
            (&page.footer, &page.footer_pictures, h - bottom / 2.0),
        ] {
            for (at, (text, picture)) in texts.iter().zip(pictures).enumerate() {
                let text: String = filled(text, i + 1, count).nfc().collect();
                let size = fonts.width(plain.font, SMALL, &text);
                let space = fonts.width(plain.font, SMALL, " ");
                let wide = (picture.as_ref()).map_or(0.0, |p| {
                    point(p.width) + if text.is_empty() { 0.0 } else { space }
                });
                let x = left + (width - size - wide) * at as f32 / 2.0;
                if let Some(picture) = picture {
                    let (w, h) = (point(picture.width), point(picture.height));
                    sheet.items.push(Item::Picture {
                        tag: Tag::default(),
                        x,
                        y: middle - h / 2.0,
                        w,
                        h,
                        picture: picture.clone(),
                    });
                }
                if text.is_empty() {
                    continue;
                }
                sheet.items.push(Item::Text {
                    tag: Tag::default(),
                    x: x + wide,
                    y: middle + 3.0,
                    size: SMALL,
                    font: plain.font,
                    color: 0x55555a,
                    text,
                    width: size,
                });
            }
        }
    }
    Pages {
        width: w,
        height: h,
        sheets,
        outline,
        blocks: doc.blocks.clone(),
        notes: owners,
        note_texts: setter.note_texts,
        fonts,
    }
}
