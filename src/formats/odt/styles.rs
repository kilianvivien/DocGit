//! What the styles of a Writer document say, as far as DocGit keeps it.
use super::{
    super::{Error, docx},
    attr, length, tag,
};
use crate::document::{Align, HIGHLIGHTS, Mark};
use docx::{Level, Levels, Look, Space};
use roxmltree::Node;
use std::{collections::BTreeMap, rc::Rc};

/// The colours of the highlights, in the order of their names.
const PAINT: [u32; 16] = [
    0x000000, 0x0000ff, 0x00ffff, 0x00008b, 0x008b8b, 0xa9a9a9, 0x006400, 0x800080, 0x8b0000,
    0x808000, 0x00ff00, 0xd3d3d3, 0xff00ff, 0xff0000, 0xffff00, 0xffffff,
];

pub fn paint(name: &str) -> u32 {
    let at = HIGHLIGHTS.iter().position(|h| *h == name);
    PAINT[at.unwrap_or(14)]
}

/// The highlight of this colour, or the nearest one, and whether it is exactly that one.
fn highlight(color: u32) -> (&'static str, bool) {
    let far = |other: u32| -> i64 {
        let part = |n: u32, at: u32| i64::from(n >> at & 0xff);
        [16, 8, 0]
            .map(|at| (part(color, at) - part(other, at)).pow(2))
            .iter()
            .sum()
    };
    let near = (0..16).min_by_key(|i| far(PAINT[*i])).unwrap_or(14);
    (HIGHLIGHTS[near], PAINT[near] == color)
}

/// One style, as the file defines it.
#[derive(Clone, Default)]
pub struct Own {
    parent: Option<String>,
    /// Its name in lowercase, with spaces.
    pub called: String,
    pub look: Look,
    /// Its highlight has a colour that DocGit does not have.
    pub shade: bool,
    pub space: Space,
    pub fixed: bool,
    pub align: Option<Align>,
    pub before: bool,
    pub after: bool,
    pub master: Option<String>,
    pub hidden: bool,
    /// Whether a cell has lines around it.
    pub lines: Option<bool>,
    pub width: Option<u16>,
    /// A row that was added or removed as a whole.
    pub row: bool,
    /// Part of a picture is cut away.
    pub cut: bool,
}

impl Own {
    fn read(node: Node, fonts: &BTreeMap<String, String>) -> Self {
        let name = attr(node, "display-name").or(attr(node, "name"));
        let mut out = Self {
            parent: attr(node, "parent-style-name").map(str::to_owned),
            called: name.unwrap_or_default().replace("_20_", " ").to_lowercase(),
            master: attr(node, "master-page-name")
                .filter(|n| !n.is_empty())
                .map(str::to_owned),
            ..Self::default()
        };
        for part in node.children().filter(Node::is_element) {
            match tag(part).1 {
                "text-properties" => out.text(part, fonts),
                "paragraph-properties" => out.paragraph(part),
                "table-cell-properties" => {
                    let border = |a: &roxmltree::Attribute| {
                        a.name() == "border"
                            || matches!(
                                a.name(),
                                "border-left" | "border-right" | "border-top" | "border-bottom"
                            )
                    };
                    let mut all = part.attributes().filter(border).peekable();
                    out.lines = all.peek().is_some().then_some(false);
                    if all.any(|a| !a.value().contains("none") && !a.value().contains("hidden")) {
                        out.lines = Some(true);
                    }
                }
                "table-column-properties" => {
                    out.width = attr(part, "column-width")
                        .and_then(length)
                        .map(|n| n.round().clamp(0.0, 65535.0) as u16)
                        .filter(|n| *n > 0);
                }
                "table-row-properties" => {
                    out.row = attr(part, "text-changes-only") == Some("false");
                }
                "table-properties" => {
                    out.before = attr(part, "break-before") == Some("page");
                }
                "graphic-properties" => {
                    let clip = attr(part, "clip").unwrap_or("auto");
                    out.cut = clip.chars().any(|c| ('1'..='9').contains(&c));
                }
                "section-properties" => {}
                _ => {}
            }
        }
        out
    }

    fn text(&mut self, node: Node, fonts: &BTreeMap<String, String>) {
        let get = |key: &str| attr(node, key);
        let line = |style: &str, kind: &str| {
            get(style)
                .map(|v| v != "none")
                .or(get(kind).map(|v| v != "none"))
        };
        self.hidden = get("display") == Some("none");
        let font = get("font-name").map(|n| fonts.get(n).map_or(n, String::as_str));
        let font = font.or(get("font-family")).map(plain);
        let color = |text: &str| u32::from_str_radix(text.strip_prefix('#')?, 16).ok();
        let shade = get("background-color").map(|to| color(to).map(highlight));
        self.shade = shade.flatten().is_some_and(|(_, exact)| !exact);
        self.look = Look {
            on: [
                get("font-weight").map(|w| match w.parse::<u16>() {
                    Ok(n) => n >= 600,
                    Err(_) => w == "bold",
                }),
                get("font-style").map(|s| s != "normal"),
                line("text-underline-style", "text-underline-type"),
                line("text-line-through-style", "text-line-through-type"),
            ],
            // Black is the colour of any text, whether it is said or not.
            color: match get("use-window-font-color") {
                Some("true") => Some(None),
                _ => get("color").map(|c| color(c).filter(|n| *n > 0)),
            },
            highlight: shade.map(|found| found.map(|(name, _)| name)),
            raised: get("text-position").map(|to| match to.split_whitespace().next() {
                Some("super") => Some(true),
                Some("sub") => Some(false),
                Some(n) => match n.trim_end_matches('%').parse::<f64>() {
                    Ok(n) if n != 0.0 => Some(n > 0.0),
                    _ => None,
                },
                None => None,
            }),
            size: get("font-size")
                .and_then(length)
                .map(|n| (n / 10.0).round() as u16)
                .filter(|n| (2..=400).contains(n)),
            font: font.filter(|n| Mark::parse(&format!("font:{n}")).is_some()),
            code: None,
        };
    }

    fn paragraph(&mut self, node: Node) {
        let get = |key: &str| attr(node, key);
        let twips = |key: &str| get(key).and_then(length);
        self.align = get("text-align").map(|to| match to {
            "center" => Align::Center,
            "end" | "right" => Align::End,
            "justify" => Align::Justify,
            _ => Align::Start,
        });
        self.before = get("break-before") == Some("page");
        self.after = get("break-after") == Some("page");
        let above = |key: &str| twips(key).map(|n| n.round().clamp(0.0, 2400.0) as u16);
        let side = |key: &str| twips(key).map(|n| n.round().clamp(-4000.0, 8000.0) as i32);
        let line = get("line-height").filter(|n| *n != "normal");
        let share = line.and_then(|n| n.strip_suffix('%')?.parse::<f64>().ok());
        let set = |key: &str| twips(key).is_some_and(|n| n > 0.0);
        // Only a multiple of the usual distance can follow the size of the text.
        self.fixed = (line.is_some() && share.is_none())
            || set("line-height-at-least")
            || set("line-spacing");
        self.space = Space {
            indent: side("margin-left"),
            first: side("text-indent"),
            before: above("margin-top"),
            after: above("margin-bottom"),
            line: share.map(|n| (n * 2.4).round().clamp(200.0, 960.0) as u16),
        };
    }

    /// This style, then what the one below says.
    fn over(self, below: Self) -> Self {
        Self {
            parent: below.parent,
            called: self.called,
            shade: self.shade || (self.look.highlight.is_none() && below.shade),
            look: self.look.over(below.look),
            space: self.space.over(below.space),
            fixed: self.fixed || below.fixed,
            align: self.align.or(below.align),
            before: self.before || below.before,
            after: self.after || below.after,
            master: self.master.or(below.master),
            hidden: self.hidden || below.hidden,
            lines: self.lines.or(below.lines),
            width: self.width.or(below.width),
            row: self.row || below.row,
            cut: self.cut || below.cut,
        }
    }
}

/// `'Liberation Serif', serif` names one font and what stands for it.
fn plain(name: &str) -> String {
    let first = name.split(',').next().unwrap_or_default();
    first.trim().trim_matches(['\'', '"']).to_owned()
}

type Key = (String, String);

#[derive(Default)]
pub struct Styles {
    /// Those that a person can choose, and those that Writer made for one passage.
    named: BTreeMap<Key, Own>,
    made: BTreeMap<Key, Own>,
    pub lists: BTreeMap<String, Rc<Levels>>,
    /// The numbers of the headings.
    pub outline: Rc<Levels>,
    pub size: Option<u16>,
    pub font: Option<String>,
}

/// How each level of a list counts, in the words of Word.
fn levels(node: Node) -> Rc<Levels> {
    let mut out = Levels::new();
    for level in node.children().filter(Node::is_element) {
        let Some(at) = attr(level, "level").and_then(|n| n.parse::<usize>().ok()) else {
            continue;
        };
        let at = at.saturating_sub(1);
        let kind = match tag(level).1 {
            "list-level-style-number" | "outline-level-style" => {
                match attr(level, "num-format").unwrap_or_default() {
                    "" => "none",
                    "1" => "decimal",
                    "a" => "lowerLetter",
                    "A" => "upperLetter",
                    "i" => "lowerRoman",
                    "I" => "upperRoman",
                    _ => "other",
                }
            }
            _ => "bullet",
        };
        let words = match attr(level, "num-list-format") {
            // `%1%.%2%` here is `%1.%2` there.
            Some(words) => {
                let mut parts = words.split('%');
                let mut out = parts.next().unwrap_or_default().to_owned();
                while let (Some(n), Some(rest)) = (parts.next(), parts.next()) {
                    out += &format!("%{n}{rest}");
                }
                out
            }
            None => {
                let shown = attr(level, "display-levels").and_then(|n| n.parse().ok());
                let shown = shown.unwrap_or(1usize).clamp(1, at + 1);
                let all: Vec<_> = (at + 2 - shown..=at + 1).map(|n| format!("%{n}")).collect();
                attr(level, "num-prefix").unwrap_or_default().to_owned()
                    + &all.join(".")
                    + attr(level, "num-suffix").unwrap_or_default()
            }
        };
        let start = attr(level, "start-value").and_then(|n| n.parse().ok());
        out.insert(
            at,
            Level {
                kind: kind.to_owned(),
                words: if kind == "none" { String::new() } else { words },
                start: start.unwrap_or(1),
            },
        );
    }
    Rc::new(out)
}

impl Styles {
    /// Read the styles of one part of the package. The ones of the text come last.
    pub fn add(&mut self, root: Node, text: bool) -> Result<(), Error> {
        let mut fonts = BTreeMap::new();
        for face in root.descendants().filter(|n| tag(*n).1 == "font-face") {
            if let (Some(name), Some(family)) = (attr(face, "name"), attr(face, "font-family")) {
                fonts.insert(name.to_owned(), plain(family));
            }
        }
        for group in root.children().filter(Node::is_element) {
            let made = match tag(group).1 {
                "styles" => false,
                // Those of the headers are not those of the text.
                "automatic-styles" if text => true,
                _ => continue,
            };
            for node in group.children().filter(Node::is_element) {
                let name = attr(node, "name").unwrap_or_default().to_owned();
                let family = attr(node, "family").unwrap_or_default().to_owned();
                match tag(node).1 {
                    "default-style" if family == "paragraph" => {
                        let own = Own::read(node, &fonts);
                        (self.size, self.font) = (own.look.size, own.look.font);
                    }
                    "style" => {
                        let own = Own::read(node, &fonts);
                        let all = if made {
                            &mut self.made
                        } else {
                            &mut self.named
                        };
                        all.insert((family, name), own);
                    }
                    "list-style" => {
                        self.lists.insert(name, levels(node));
                    }
                    "outline-style" => self.outline = levels(node),
                    _ => {}
                }
            }
        }
        if !text {
            let usual = self.named("paragraph", Some("Standard".into()));
            self.size = usual.look.size.or(self.size);
            self.font = usual.look.font.or(self.font.take());
        }
        Ok(())
    }

    fn named(&self, family: &str, name: Option<String>) -> Own {
        self.chain(&self.named, family, name)
    }

    fn chain(&self, from: &BTreeMap<Key, Own>, family: &str, name: Option<String>) -> Own {
        let mut out = Own::default();
        let mut next = name;
        // Real chains are short. The limit also stops a circle.
        for i in 0..12 {
            let Some(own) = next.and_then(|name| from.get(&(family.to_owned(), name))) else {
                break;
            };
            next = own.parent.clone();
            out = match i {
                0 => own.clone(),
                _ => out.over(own.clone()),
            };
        }
        out
    }

    /// What was set on this passage, and what its named style says.
    pub fn get(&self, family: &str, name: Option<&str>) -> (Own, Own) {
        let Some(name) = name else {
            return (Own::default(), self.named(family, Some("Standard".into())));
        };
        let own = self.chain(&self.made, family, Some(name.to_owned()));
        let made = self
            .made
            .contains_key(&(family.to_owned(), name.to_owned()));
        let below = match made {
            true => own.parent.clone(),
            false => Some(name.to_owned()),
        };
        (own, self.named(family, below))
    }

    /// The look of words with this style.
    pub fn words(&self, name: Option<&str>) -> (Look, bool, bool) {
        let Some(name) = name else {
            return (Look::default(), false, false);
        };
        let (own, mut below) = self.get("text", Some(name));
        match below.called.as_str() {
            // A link says so already.
            "internet link" | "visited internet link" => below = Own::default(),
            "code" | "source text" | "html code" => {
                below = Own {
                    look: Look {
                        code: Some(true),
                        ..Look::default()
                    },
                    ..Own::default()
                }
            }
            _ => {}
        }
        let all = own.over(below);
        (all.look, all.hidden, all.shade)
    }
}
