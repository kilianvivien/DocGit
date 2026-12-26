//! The fonts that pages are measured with. Nine come with DocGit. A desktop app adds those of the
//! computer, and a font that is not there is replaced by one that is, and named.
use std::{
    collections::{BTreeSet, HashMap},
    sync::{Mutex, OnceLock},
};
use ttf_parser::{Face, GlyphId, Permissions, Tag};

static OWN: [&[u8]; 9] = [
    include_bytes!("../fonts/Serif-Regular.ttf"),
    include_bytes!("../fonts/Serif-Bold.ttf"),
    include_bytes!("../fonts/Serif-Italic.ttf"),
    include_bytes!("../fonts/Serif-BoldItalic.ttf"),
    include_bytes!("../fonts/Sans-Regular.ttf"),
    include_bytes!("../fonts/Sans-Bold.ttf"),
    include_bytes!("../fonts/Sans-Italic.ttf"),
    include_bytes!("../fonts/Sans-BoldItalic.ttf"),
    include_bytes!("../fonts/Mono-Regular.ttf"),
];
/// A computer can have thousands of fonts, but a document names few.
const MOST: usize = 200;

/// A font file of this computer, with the place of the font in it.
pub type File = (&'static [u8], u32);

/// The fonts of this computer. The browser has none that it shows.
pub struct System {
    pub names: fn() -> Vec<String>,
    /// The font of this family that is the nearest to what is asked, bold or italic.
    pub find: fn(&str, bool, bool) -> Option<File>,
    /// Any font that has this character.
    pub covering: fn(char, bool, bool) -> Option<File>,
}
pub static SYSTEM: OnceLock<System> = OnceLock::new();
/// Those that pages were drawn with, for the screen.
static USED: Mutex<Vec<File>> = Mutex::new(Vec::new());

/// The families that any document can name, on every system.
pub const USUAL: [&str; 3] = ["Times New Roman", "Arial", "Courier New"];

/// The names to choose from.
pub fn names() -> Vec<String> {
    let mut all: BTreeSet<String> = USUAL.map(str::to_owned).into();
    if let Some(system) = SYSTEM.get() {
        // Names that begin with a dot are for the system alone.
        all.extend((system.names)().into_iter().filter(|n| !n.starts_with('.')));
    }
    all.into_iter().collect()
}

/// One font for the screen, by the number that the pages give it.
pub fn file(number: usize) -> Option<Vec<u8>> {
    if let Some(own) = OWN.get(number) {
        return Some(own.to_vec());
    }
    let (data, index) = *USED.lock().ok()?.get(number.checked_sub(OWN.len())?)?;
    alone(data, index)
}

/// A file can hold several fonts, and a browser reads only the first of them.
fn alone(data: &[u8], index: u32) -> Option<Vec<u8>> {
    let wide = |at: usize| Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?));
    if data.get(..4)? != b"ttcf" {
        return Some(data.to_vec());
    }
    let start = wide(12 + 4 * index as usize)? as usize;
    let count = u16::from_be_bytes(data.get(start + 4..start + 6)?.try_into().ok()?) as usize;
    let mut head = data.get(start..start + 12 + 16 * count)?.to_vec();
    let mut body = Vec::new();
    for i in 0..count {
        let record = start + 12 + 16 * i;
        let (from, length) = (wide(record + 8)? as usize, wide(record + 12)? as usize);
        let place = (head.len() + body.len()) as u32;
        head[12 + 16 * i + 8..][..4].copy_from_slice(&place.to_be_bytes());
        body.extend(data.get(from..from.checked_add(length)?)?);
        body.resize(body.len().next_multiple_of(4), 0);
    }
    head.append(&mut body);
    Some(head)
}

pub struct Font {
    pub face: Face<'static>,
    pub file: File,
    /// For the screen: see [`file`].
    pub number: usize,
    /// Above and below the line that letters stand on, and between lines, for one point.
    pub up: f32,
    pub down: f32,
    pub gap: f32,
}

impl Font {
    fn new(file: File, number: usize) -> Option<Self> {
        let face = Face::parse(file.0, file.1).ok()?;
        let unit = 1.0 / f32::from(face.units_per_em());
        let up = f32::from(face.ascender()) * unit;
        let down = -f32::from(face.descender()) * unit;
        // A font that says something absurd must not break the pages.
        let (up, down) = if (0.4..2.5).contains(&up) && (0.0..1.5).contains(&down) {
            (up, down)
        } else {
            (0.9, 0.25)
        };
        Some(Self {
            gap: (f32::from(face.line_gap()) * unit).clamp(0.0, 0.5),
            face,
            file,
            number,
            up,
            down,
        })
    }

    /// Whether a PDF may have this font inside, as its maker says.
    fn free(&self) -> bool {
        self.face.permissions() != Some(Permissions::Restricted)
            && self.face.is_subsetting_allowed()
            && (self.face.tables().glyf.is_some() || self.face.tables().cff.is_some())
    }

    pub fn is_cff(&self) -> bool {
        self.face
            .raw_face()
            .table(Tag::from_bytes(b"CFF "))
            .is_some()
    }
}

/// The widths of the characters, and what is not in the fonts.
pub struct Fonts {
    pub(crate) all: Vec<Font>,
    chosen: HashMap<(String, bool, bool), u8>,
    known: HashMap<(u8, char), (u16, f32)>,
    /// Another font for a character that the one of the text does not have.
    other: HashMap<(u8, char), u8>,
    pub missing: BTreeSet<char>,
    /// The families that were replaced.
    pub absent: BTreeSet<String>,
}

impl Fonts {
    pub fn new() -> Self {
        let own = OWN.iter().enumerate();
        Self {
            all: own
                .filter_map(|(i, data)| Font::new((data, 0), i))
                .collect(),
            chosen: HashMap::new(),
            known: HashMap::new(),
            other: HashMap::new(),
            missing: BTreeSet::new(),
            absent: BTreeSet::new(),
        }
    }

    fn add(&mut self, file: File) -> Option<u8> {
        let same = |a: &File| std::ptr::eq(a.0, file.0) && a.1 == file.1;
        if let Some(at) = self.all.iter().position(|f| same(&f.file)) {
            return Some(at as u8);
        }
        if self.all.len() >= MOST {
            return None;
        }
        let mut used = USED.lock().ok()?;
        let at = used.iter().position(same).unwrap_or(used.len());
        let font = Font::new(file, OWN.len() + at).filter(Font::free)?;
        if at == used.len() {
            used.push(file);
        }
        self.all.push(font);
        Some((self.all.len() - 1) as u8)
    }

    /// The font for words of this family. Without a name, it is that of DocGit.
    pub fn choose(&mut self, family: &str, bold: bool, italic: bool) -> u8 {
        let key = (family.to_owned(), bold, italic);
        if let Some(known) = self.chosen.get(&key) {
            return *known;
        }
        let style = u8::from(bold) + 2 * u8::from(italic);
        let name = family.to_lowercase();
        let font = match name.as_str() {
            "" | "times new roman" | "times" | "liberation serif" => style,
            _ => {
                let found = SYSTEM.get().and_then(|s| (s.find)(family, bold, italic));
                found.and_then(|file| self.add(file)).unwrap_or_else(|| {
                    let has = |parts: &[&str]| parts.iter().any(|part| name.contains(part));
                    match name.as_str() {
                        // As wide as these, letter by letter.
                        "arial" | "helvetica" | "liberation sans" => 4 + style,
                        "courier new" | "courier" | "liberation mono" => 8,
                        _ => {
                            self.absent.insert(family.to_owned());
                            if has(&["mono", "consol", "courier", "code", "menlo"]) {
                                8
                            } else if has(&[
                                "sans",
                                "calibri",
                                "aptos",
                                "segoe",
                                "verdana",
                                "tahoma",
                                "trebuchet",
                                "arial",
                                "helvetica",
                                "marianne",
                                "roboto",
                                "gothic",
                                "futura",
                                "gill",
                                "lato",
                                "inter",
                                "montserrat",
                                "avenir",
                                "franklin",
                                "corbel",
                                "candara",
                                "geneva",
                            ]) {
                                4 + style
                            } else {
                                style
                            }
                        }
                    }
                })
            }
        };
        self.chosen.insert(key, font);
        font
    }

    fn has(&self, font: u8, c: char) -> bool {
        let id = self.all[font as usize].face.glyph_index(c);
        id.is_some_and(|id| id.0 > 0)
    }

    /// The font that has this character: the one of the text, or else another.
    pub fn pick(&mut self, font: u8, c: char) -> u8 {
        if c.is_ascii() || c.is_whitespace() || self.has(font, c) {
            return font;
        }
        if let Some(other) = self.other.get(&(font, c)) {
            return *other;
        }
        let face = &self.all[font as usize].face;
        let (bold, italic) = (face.is_bold(), face.is_italic());
        let serif = u8::from(bold) + 2 * u8::from(italic);
        let other = if self.has(serif, c) {
            serif
        } else {
            let found = SYSTEM.get().and_then(|s| (s.covering)(c, bold, italic));
            let found = found.and_then(|file| self.add(file));
            found.filter(|f| self.has(*f, c)).unwrap_or(font)
        };
        self.other.insert((font, c), other);
        other
    }

    /// The glyph of a character, and its width for a size of one point.
    pub fn glyph(&mut self, font: u8, c: char) -> (u16, f32) {
        if let Some(known) = self.known.get(&(font, c)) {
            return *known;
        }
        let face = &self.all[font as usize].face;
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

    pub fn width(&mut self, font: u8, size: f32, text: &str) -> f32 {
        text.chars().map(|c| self.glyph(font, c).1 * size).sum()
    }
}

impl Default for Fonts {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_font_leaves_its_collection() {
        // Two fonts in one file, as on a Mac.
        let mut file = b"ttcf\0\x01\0\0\0\0\0\x02".to_vec();
        let start = 12 + 8;
        for at in [start, start + OWN[0].len()] {
            file.extend((at as u32).to_be_bytes());
        }
        for font in [OWN[0], OWN[8]] {
            let at = file.len() as u32;
            let count = u16::from_be_bytes([font[4], font[5]]) as usize;
            let mut font = font.to_vec();
            for i in 0..count {
                let place = 12 + 16 * i + 8;
                let old = u32::from_be_bytes(font[place..place + 4].try_into().unwrap());
                font[place..place + 4].copy_from_slice(&(old + at).to_be_bytes());
            }
            file.extend(font);
        }
        let second = alone(&file, 1).unwrap();
        let face = Face::parse(&second, 0).unwrap();
        assert!(face.is_monospaced());
        assert!(face.glyph_index('é').is_some());
    }
}
