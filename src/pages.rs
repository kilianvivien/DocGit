//! The document cut into pages. The PDF and the pages on screen are drawn from this one layout,
//! so they are the same on every system. Lengths are in points, from the top left corner.
use crate::document::{Align, BREAK, Block, Document, Layout, Mark, NOTE, Page, Style};
use serde_json::{Value, json};
use std::{
    collections::{BTreeSet, HashMap, VecDeque},
    rc::Rc,
};
use ttf_parser::{Face, GlyphId};
use unicode_normalization::UnicodeNormalization;

pub(crate) static FONTS: [&[u8]; 4] = [
    include_bytes!("../fonts/Regular.ttf"),
    include_bytes!("../fonts/Bold.ttf"),
    include_bytes!("../fonts/Italic.ttf"),
    include_bytes!("../fonts/BoldItalic.ttf"),
];
/// Ordinary text, as in the Word copies.
const BODY: f32 = 11.0;
const SMALL: f32 = 9.0;
/// Between the text and the footnotes.
const RULE: f32 = 14.0;
const LINK: u32 = 0x255da0;

/// The widths of the characters, and those that the fonts do not have.
pub struct Fonts {
    pub(crate) faces: Vec<Face<'static>>,
    known: HashMap<(u8, char), (u16, f32)>,
    pub missing: BTreeSet<char>,
}

impl Fonts {
    pub fn new() -> Self {
        let face = |data: &&'static [u8]| Face::parse(data, 0).expect("our own font");
        Self {
            faces: FONTS.iter().map(face).collect(),
            known: HashMap::new(),
            missing: BTreeSet::new(),
        }
    }

    /// The glyph of a character, and its width for a size of one point.
    pub fn glyph(&mut self, font: u8, c: char) -> (u16, f32) {
        if let Some(known) = self.known.get(&(font, c)) {
            return *known;
        }
        let face = &self.faces[font as usize];
        let found = face.glyph_index(c).filter(|id| id.0 > 0).or_else(|| {
            if c.is_whitespace() {
                return face.glyph_index(' ');
            }
            self.missing.insert(c);
            face.glyph_index('\u{fffd}')
        });
        let id = found.unwrap_or(GlyphId(0));
        let width = f32::from(face.glyph_hor_advance(id).unwrap_or(0));
        let glyph = (id.0, width / f32::from(face.units_per_em()));
        self.known.insert((font, c), glyph);
        glyph
    }

    fn width(&mut self, font: u8, size: f32, text: &str) -> f32 {
        text.chars().map(|c| self.glyph(font, c).1 * size).sum()
    }
}

impl Default for Fonts {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug)]
pub enum Item {
    Text {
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
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        to: String,
    },
}

impl Item {
    fn shifted(&self, by_x: f32, by_y: f32) -> Self {
        let mut item = self.clone();
        let (Self::Text { x, y, .. } | Self::Rect { x, y, .. } | Self::Link { x, y, .. }) =
            &mut item;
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
            } => json!([r(*x), r(*y), r(*size), font, color, text, r(*width)]),
            Self::Rect { x, y, w, h, color } => json!([r(*x), r(*y), r(*w), r(*h), color]),
            Self::Link { .. } => return None,
        })
    }
}

/// A heading, for the outline of the PDF.
pub struct Entry {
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
        json!({"width": self.width, "height": self.height, "pages": sheets, "missing": missing})
    }
}

#[derive(Clone, Default, PartialEq)]
struct Look {
    font: u8,
    size: f32,
    rise: f32,
    color: u32,
    underline: bool,
    strike: bool,
    back: Option<u32>,
    link: Option<String>,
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
    turn: bool,
    /// The first rows of its table, which come again on each page.
    head: Option<Rc<Vec<Line>>>,
    block: String,
    heading: Option<(u8, String)>,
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

fn look(marks: &BTreeSet<Mark>, size: f32, bold: bool) -> Look {
    let mut look = Look {
        size,
        ..Look::default()
    };
    let (mut strong, mut em, mut raised) = (bold, false, None);
    let mut color = None;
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
        (_, Some(_)) => LINK,
        _ => 0,
    });
    if let Some(rise) = raised {
        look.rise = rise * look.size;
        look.size *= 0.65;
    }
    look.font = u8::from(strong) + 2 * u8::from(em);
    look
}

/// How a paragraph stands between its edges.
struct Shape {
    left: f32,
    width: f32,
    align: Align,
    size: f32,
    bold: bool,
}

struct Setter {
    fonts: Fonts,
    /// Between the margins.
    width: f32,
    notes: Vec<Vec<Line>>,
}

impl Setter {
    fn glyphs(&mut self, block: &Block, size: f32, bold: bool, notes: bool) -> Vec<Glyph> {
        let marks = block.marks();
        let mut out = Vec::new();
        let mut bodies = block.notes.iter();
        let mut run: Option<(&BTreeSet<Mark>, String)> = None;
        let mut runs: Vec<(Rc<Look>, String, Option<usize>)> = Vec::new();
        let end = |run: Option<(&BTreeSet<Mark>, String)>, runs: &mut Vec<_>| {
            if let Some((marks, text)) = run {
                runs.push((Rc::new(look(marks, size, bold)), text, None));
            }
        };
        for (c, own) in block.text.chars().zip(&marks) {
            if c == NOTE {
                end(run.take(), &mut runs);
                let Some(body) = bodies.next().filter(|_| notes) else {
                    continue;
                };
                let at = self.notes.len();
                self.notes.push(Vec::new());
                let number = (at + 1).to_string();
                let raised = look(&BTreeSet::from([Mark::Super]), size, false);
                runs.push((Rc::new(raised), number.clone(), Some(at)));
                self.notes[at] = self.note(body, &number);
                continue;
            }
            match &mut run {
                Some((marks, text)) if *marks == own => text.push(c),
                _ => {
                    end(run.take(), &mut runs);
                    run = Some((own, c.to_string()));
                }
            }
        }
        end(run.take(), &mut runs);
        for (look, text, mut note) in runs {
            for c in text.nfc() {
                // These show nothing.
                if matches!(
                    c,
                    '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}'
                ) {
                    continue;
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
            size: SMALL,
            bold: false,
        };
        let glyphs = self.glyphs(body, SMALL, false, false);
        let mut lines = self.text(&glyphs, &shape);
        let look = look(&BTreeSet::from([Mark::Super]), SMALL, false);
        lines[0].items.push(Item::Text {
            x: 0.0,
            y: SMALL * 1.32 / 2.0 + SMALL * 0.3375 - look.rise,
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
            lines.push(line(&glyphs[from..to], shape, last));
        };
        let (mut start, mut width, mut chance) = (0, 0.0, None);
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

    fn table(&mut self, block: &Block, width: f32) -> Vec<Line> {
        const PAD: f32 = 5.0;
        const BORDER: u32 = 0x9a9a9f;
        let columns = block.rows.first().map_or(1, Vec::len).max(1);
        let column = width / columns as f32;
        let mut out: Vec<Line> = Vec::new();
        // The lines of the rows of titles at the top.
        let mut head = 0;
        for (r, row) in block.rows.iter().enumerate() {
            let titles =
                row.iter().all(|c| c.style == Style::Cell { header: true }) && head == out.len();
            let cells: Vec<Vec<Line>> = (row.iter().enumerate())
                .map(|(i, cell)| {
                    let bold = cell.style == Style::Cell { header: true };
                    let glyphs = self.glyphs(cell, BODY - 1.0, bold, true);
                    let shape = Shape {
                        left: i as f32 * column + PAD,
                        width: column - 2.0 * PAD,
                        align: cell.layout.align,
                        size: BODY - 1.0,
                        bold,
                    };
                    self.text(&glyphs, &shape)
                })
                .collect();
            let count = cells.iter().map(Vec::len).max().unwrap_or(1);
            for k in 0..count {
                let (above, below) = (
                    if k == 0 { PAD - 1.0 } else { 0.0 },
                    if k + 1 == count { PAD - 1.0 } else { 0.0 },
                );
                let parts = || cells.iter().filter_map(|c| c.get(k));
                let tall = parts().map(|l| l.height).fold(0.0, f32::max);
                let height = above + tall + below;
                let mut line = Line {
                    height,
                    gap: if out.is_empty() { 8.0 } else { 0.0 },
                    keep: k + 1 < count || (titles && r + 1 < block.rows.len()),
                    block: block.id.clone(),
                    ..Line::default()
                };
                let mut rect =
                    |x, y, w, h, color| line.items.push(Item::Rect { x, y, w, h, color });
                for (i, cell) in row.iter().enumerate() {
                    if cell.style == (Style::Cell { header: true }) {
                        rect(i as f32 * column, 0.0, column, height, 0xf0f0f2);
                    }
                }
                for i in 0..=columns {
                    rect(i as f32 * column - 0.25, 0.0, 0.5, height, BORDER);
                }
                if k == 0 {
                    rect(-0.25, -0.25, width + 0.5, 0.5, BORDER);
                }
                if k + 1 == count {
                    rect(-0.25, height - 0.25, width + 0.5, 0.5, BORDER);
                }
                for part in parts() {
                    let items = part.items.iter().map(|item| item.shifted(0.0, above));
                    line.items.extend(items);
                    line.notes.extend(&part.notes);
                }
                out.push(line);
            }
            if titles {
                head = out.len();
            }
        }
        // The rows of titles come again on each page, if they leave room for the others.
        let mut titles = out[..head].to_vec();
        titles.iter_mut().for_each(|line| line.notes.clear());
        if head < out.len() && titles.iter().map(|l| l.height).sum::<f32>() < 120.0 {
            let titles = Rc::new(titles);
            for line in out.iter_mut().skip(head + 1) {
                line.head = Some(titles.clone());
            }
        }
        out
    }
}

/// Put the characters of one line in their places.
fn line(glyphs: &[Glyph], shape: &Shape, last: bool) -> Line {
    let end = (glyphs.iter())
        .rposition(|g| g.c != ' ')
        .map_or(0, |i| i + 1);
    let glyphs = &glyphs[..end];
    let natural: f32 = glyphs.iter().map(|g| g.width).sum();
    let size = |g: &Glyph| {
        if g.look.rise == 0.0 {
            g.look.size
        } else {
            g.look.size / 0.65
        }
    };
    let tall = glyphs
        .iter()
        .map(size)
        .reduce(f32::max)
        .unwrap_or(shape.size);
    let height = tall * 1.32;
    let base = (height - tall * 1.107) / 2.0 + tall * 0.891;
    let free = (shape.width - natural).max(0.0);
    let spaces = glyphs.iter().filter(|g| g.c == ' ').count();
    let (mut x, mut wide) = (shape.left, 0.0);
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
                y: base - size(&glyphs[from]) * 0.891,
                w: whole,
                h: size(&glyphs[from]) * 1.107,
                color,
            });
        }
        if let Some(to) = &look.link {
            let (y, h) = (base - tall * 0.891, tall * 1.107);
            let to = to.clone();
            rules.push(Item::Link {
                x,
                y,
                w: whole,
                h,
                to,
            });
        }
        texts.push(Item::Text {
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
    let mut out: Vec<Line> = Vec::new();
    let mut articles = 0;
    let mut lists = [0usize; 4];
    for block in blocks {
        let Layout { align, page } = block.layout;
        if !matches!(block.style, Style::Item { .. }) {
            lists = [0; 4];
        }
        let (mut left, mut size, mut bold, mut gap) = (0.0, BODY, false, 6.0);
        let mut marker = None;
        let mut heading = None;
        match &block.style {
            Style::Table => {
                let mut rows = setter.table(block, width);
                if let Some(first) = rows.first_mut() {
                    first.turn = page;
                }
                out.extend(rows);
                continue;
            }
            Style::Heading { level, numbered } => {
                let level = *level as u8;
                size = 20.0 - 2.0 * f32::from(level);
                bold = true;
                gap = 18.0 - 2.0 * f32::from(level);
                let own = block.bare().replace([BREAK, NOTE], " ");
                let name = if *numbered {
                    articles += 1;
                    marker = Some(format!("Article {articles}\u{2002}"));
                    format!("Article {articles} · {own}")
                } else {
                    own
                };
                heading = Some((level, name));
            }
            Style::Item { level, ordered } => {
                let level = *level as usize;
                lists[if *ordered { level } else { level - 1 }..].fill(0);
                left = 20.0 * level as f32;
                gap = 3.0;
                marker = Some(if *ordered {
                    lists[level - 1] += 1;
                    format!("{}.", lists[level - 1])
                } else if level.is_multiple_of(2) {
                    "◦".into()
                } else {
                    "•".into()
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
        let mut glyphs = setter.glyphs(block, size, bold, true);
        if let (Some(_), Some(prefix)) = (&heading, &marker) {
            // The number of an article is a part of its first line.
            let mut start = setter.glyphs(
                &Block::new(String::new(), Style::Paragraph, prefix),
                size,
                bold,
                false,
            );
            start.append(&mut glyphs);
            glyphs = start;
        }
        let shape = Shape {
            left,
            width: width - left - right,
            align,
            size,
            bold,
        };
        let mut own = setter.text(&glyphs, &shape);
        if heading.is_some() {
            own.iter_mut().for_each(|line| line.keep = true);
        } else if let Some(marker) = &marker {
            let font = u8::from(shape.bold);
            let w = setter.fonts.width(font, size, marker);
            let base = size * 1.32 / 2.0 - size * 1.107 / 2.0 + size * 0.891;
            // On a line with larger words, the marker stands on the same line.
            let y = (own[0].items.iter())
                .find_map(|item| match item {
                    Item::Text { y, .. } => Some(*y),
                    _ => None,
                })
                .unwrap_or(base);
            own[0].items.push(Item::Text {
                x: left - 6.0 - w,
                y,
                size,
                font,
                color: 0,
                text: marker.clone(),
                width: w,
            });
        }
        for (i, line) in own.iter_mut().enumerate() {
            line.block = block.id.clone();
            if i == 0 {
                line.gap = gap;
                line.turn = page;
                line.heading = heading.take();
            }
        }
        out.append(&mut own);
    }
    out
}

/// Replace the numbers in a header or a footer.
fn filled(text: &str, page: usize, pages: usize) -> String {
    text.replace("{pages}", &pages.to_string())
        .replace("{page}", &page.to_string())
}

pub fn layout(doc: &Document) -> Pages {
    let page: &Page = &doc.page;
    let point = |n: u16| f32::from(n) / 20.0;
    let (w, h) = page.size();
    let (w, h) = (point(w), point(h));
    let [top, right, bottom, left] = page.margins.map(point);
    let (width, room) = (w - left - right, h - top - bottom);

    let mut setter = Setter {
        fonts: Fonts::new(),
        width,
        notes: Vec::new(),
    };
    let lines = lines(&mut setter, &doc.blocks);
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
        for line in head.iter().flat_map(|h| h.iter()) {
            put(line, y, &mut sheet);
            y += line.height;
        }
        for (i, line) in lines.iter().enumerate().take(end).skip(start) {
            y += gap(i);
            put(line, y, &mut sheet);
            if let Some((level, text)) = &line.heading {
                outline.push(Entry {
                    level: *level,
                    text: text.clone(),
                    page: sheets.len(),
                    y,
                });
            }
            match sheet.blocks.last_mut().filter(|b| b.0 == line.block) {
                Some(block) => block.2 = y + line.height,
                None => (sheet.blocks).push((line.block.clone(), y, y + line.height)),
            }
            y += line.height;
            waiting.extend(line.notes.iter().flat_map(|n| notes[*n].iter().cloned()));
        }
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

    let count = sheets.len();
    for (i, sheet) in sheets.iter_mut().enumerate() {
        if i == 0 && page.cover {
            continue;
        }
        for (texts, y) in [
            (&page.header, top / 2.0 + 3.0),
            (&page.footer, h - bottom / 2.0 + 3.0),
        ] {
            for (at, text) in texts.iter().enumerate() {
                let text: String = filled(text, i + 1, count).nfc().collect();
                if text.is_empty() {
                    continue;
                }
                let size = fonts.width(0, SMALL, &text);
                sheet.items.push(Item::Text {
                    x: left + (width - size) * at as f32 / 2.0,
                    y,
                    size: SMALL,
                    font: 0,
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
        fonts,
    }
}
