//! What each part of a PDF is: headings, lists, tables with their titles, notes. A screen reader
//! follows this tree and not the places on the page.
use crate::{
    document::Style,
    pages::{Pages, Part, Tag},
};
use std::collections::BTreeMap;

/// The pieces of each part, in the order of reading: the page, and the number on that page.
pub type Marks = BTreeMap<Tag, Vec<(usize, usize)>>;
/// The areas of each link: the page, the object, and its number among all areas.
pub type Areas = BTreeMap<Tag, Vec<(usize, usize, usize)>>;

enum Kid {
    Area(usize, usize, usize),
    Node(usize),
    Mark(usize, usize),
}
pub struct Node {
    role: String,
    /// More keys of its dictionary.
    more: String,
    kids: Vec<Kid>,
}
pub struct Tree {
    /// The first one is the document.
    nodes: Vec<Node>,
}

/// The language of a passage by its small words, or nothing when that is not clear.
fn tongue(text: &str) -> Option<&'static str> {
    const EN: [&str; 14] = [
        "the", "of", "and", "to", "in", "is", "for", "that", "shall", "with", "by", "on", "are",
        "be",
    ];
    const FR: [&str; 18] = [
        "le", "la", "les", "des", "du", "et", "est", "une", "dans", "pour", "que", "au", "aux",
        "par", "de", "un", "sont", "qui",
    ];
    let (mut en, mut fr) = (0, 0);
    for word in text.split(|c: char| !c.is_alphabetic()).take(4000) {
        let word = word.to_lowercase();
        en += usize::from(EN.contains(&word.as_str()));
        fr += usize::from(FR.contains(&word.as_str()));
    }
    match (en, fr) {
        _ if en >= 3 && en > 2 * fr => Some("en"),
        _ if fr >= 3 && fr > 2 * en => Some("fr"),
        _ => None,
    }
}

impl Tree {
    fn add(&mut self, parent: usize, role: impl Into<String>, more: String) -> usize {
        let at = self.nodes.len();
        self.nodes.push(Node {
            role: role.into(),
            more,
            kids: Vec::new(),
        });
        self.nodes[parent].kids.push(Kid::Node(at));
        at
    }
    /// The words of a part, with its links where they stand among them.
    fn fill(&mut self, node: usize, (marks, areas): (&Marks, &Areas), tag: &Tag) {
        let last = Tag {
            link: usize::MAX,
            ..*tag
        };
        let mut own: Vec<_> = (marks.range(*tag..=last))
            .flat_map(|(tag, all)| all.iter().map(|(page, id)| (*page, *id, tag.link)))
            .collect();
        own.sort_unstable();
        let mut open: Option<(usize, usize)> = None;
        let mut met = Vec::new();
        for (page, id, link) in own {
            if link == 0 {
                open = None;
                self.nodes[node].kids.push(Kid::Mark(page, id));
                continue;
            }
            let at = match open {
                Some((same, at)) if same == link => at,
                _ => {
                    let at = self.add(node, "Link", String::new());
                    // Its areas belong to it once, also if other words stand in between.
                    if !met.contains(&link) {
                        met.push(link);
                        self.lead(at, areas, &Tag { link, ..*tag });
                    }
                    at
                }
            };
            open = Some((link, at));
            self.nodes[at].kids.push(Kid::Mark(page, id));
        }
    }
    fn lead(&mut self, node: usize, areas: &Areas, tag: &Tag) {
        let own = areas.get(tag).into_iter().flatten();
        let own = own.map(|(page, id, n)| Kid::Area(*page, *id, *n));
        self.nodes[node].kids.extend(own);
    }

    /// `language` is the one of the document. A paragraph in another one says so.
    pub fn new(
        pages: &Pages,
        marks: &Marks,
        areas: &Areas,
        words: impl Fn(&str) -> String,
        language: &str,
    ) -> Self {
        let marks = (marks, areas);
        let mut tree = Self {
            nodes: vec![Node {
                role: "Document".into(),
                more: String::new(),
                kids: Vec::new(),
            }],
        };
        // The lists that are open, the last one inside the others: its level and kind,
        // itself, and its last body.
        let mut lists: Vec<((u8, bool), usize, usize)> = Vec::new();
        let lang = |text: &str, parent: &str| {
            tongue(text)
                .filter(|own| *own != parent)
                .map_or(String::new(), |own| format!("/Lang({own})"))
        };
        for (i, block) in pages.blocks.iter().enumerate() {
            let tag = Tag {
                part: Part::Text,
                block: i,
                ..Tag::default()
            };
            let label = Tag {
                part: Part::Label,
                ..tag
            };
            if !matches!(block.style, Style::Item { .. }) {
                lists.clear();
            }
            let speaks = lang(&block.text, language);
            let holder = match &block.style {
                Style::Heading { level, .. } => {
                    let node = tree.add(0, format!("H{}", (*level as u8).clamp(1, 6)), speaks);
                    tree.fill(node, marks, &tag);
                    node
                }
                Style::Item { level, ordered } => {
                    let own = (*level as u8, *ordered);
                    while lists.last().is_some_and(|list| {
                        list.0.0 > own.0 || (list.0.0 == own.0 && list.0 != own)
                    }) {
                        lists.pop();
                    }
                    if lists.last().is_none_or(|list| list.0.0 < own.0) {
                        let parent = lists.last().map_or(0, |list| list.2);
                        let list = tree.add(parent, "L", String::new());
                        lists.push((own, list, 0));
                    }
                    let list = lists.last_mut().expect("a list is open");
                    let item = tree.add(list.1, "LI", String::new());
                    let name = tree.add(item, "Lbl", String::new());
                    tree.fill(name, marks, &label);
                    let body = tree.add(item, "LBody", speaks);
                    list.2 = body;
                    tree.fill(body, marks, &tag);
                    body
                }
                Style::Quote => {
                    let quote = tree.add(0, "BlockQuote", String::new());
                    let node = tree.add(quote, "P", speaks);
                    tree.fill(node, marks, &tag);
                    node
                }
                Style::Image(picture) => {
                    let alt = format!("/Alt {}", words(&picture.alt));
                    let node = tree.add(0, "Figure", alt);
                    tree.fill(node, marks, &tag);
                    node
                }
                Style::Contents => {
                    let node = tree.add(0, "TOC", String::new());
                    for row in 0..pages.outline.len() {
                        let entry = tree.add(node, "TOCI", String::new());
                        let link = tree.add(entry, "Link", String::new());
                        tree.lead(link, areas, &Tag { row, ..tag });
                        tree.fill(link, marks, &Tag { row, ..tag });
                    }
                    0
                }
                Style::Table => {
                    let node = tree.add(0, "Table", String::new());
                    let block = block.tidy();
                    for (r, places) in block.grid().iter().enumerate() {
                        let row = tree.add(node, "TR", String::new());
                        let title = |c: usize| block.rows[r][c].style.titled();
                        let titles = (0..places.len()).all(title);
                        for (c, place) in places.iter().enumerate() {
                            let Some((wide, high)) = place else { continue };
                            let mut more = String::from("/A<</O/Table");
                            if *wide > 1 {
                                more += &format!("/ColSpan {wide}");
                            }
                            if *high > 1 {
                                more += &format!("/RowSpan {high}");
                            }
                            let role = if title(c) { "TH" } else { "TD" };
                            if title(c) {
                                more += if titles {
                                    "/Scope/Column"
                                } else {
                                    "/Scope/Row"
                                };
                            }
                            let cell = tree.add(
                                row,
                                role,
                                more + ">>" + &lang(&block.rows[r][c].text, language),
                            );
                            let (row, column) = (r, c);
                            for (i, picture) in block.rows[r][c].style.pictures().iter().enumerate()
                            {
                                let alt = format!("/Alt {}", words(&picture.alt));
                                let node = tree.add(cell, "Figure", alt);
                                let part = Part::Figure(i);
                                let own = Tag {
                                    part,
                                    row,
                                    column,
                                    ..tag
                                };
                                tree.fill(node, marks, &own);
                            }
                            tree.fill(cell, marks, &Tag { row, column, ..tag });
                        }
                    }
                    0
                }
                Style::Object(_) | Style::Paragraph | Style::Cell { .. } | Style::Note => {
                    let node = tree.add(0, "P", speaks);
                    tree.fill(node, marks, &tag);
                    node
                }
            };
            // A note belongs to the paragraph that leads to it. After a table, it comes next.
            for (n, _) in (pages.notes.iter().enumerate()).filter(|(_, owner)| **owner == i) {
                let tag = Tag {
                    part: Part::Note,
                    block: n,
                    ..Tag::default()
                };
                // A note inherits the language of its enclosing paragraph.
                let parent = if holder == 0 {
                    language
                } else {
                    tongue(&block.text).unwrap_or(language)
                };
                let own = lang(&pages.note_texts[n], parent);
                let note = tree.add(holder, "Note", format!("/ID(note{}){own}", n + 1));
                let name = tree.add(note, "Lbl", String::new());
                tree.fill(name, marks, &Tag { row: 1, ..tag });
                tree.fill(note, marks, &tag);
            }
        }
        tree
    }

    /// Without parts that show nothing, such as an empty line.
    fn full(&self, at: usize) -> bool {
        let node = &self.nodes[at];
        // A table keeps its empty cells, or the others would be read in the wrong column.
        matches!(node.role.as_str(), "Document" | "TR" | "TH" | "TD")
            || node.kids.iter().any(|kid| match kid {
                Kid::Mark(..) => true,
                // An area without words says nothing.
                Kid::Area(..) => false,
                Kid::Node(at) => self.full(*at),
            })
    }

    /// The dictionaries, for the numbers that `add` gives, and the element of each piece by page
    /// and of each area by its number.
    pub fn write(
        &self,
        root: usize,
        numbers: &[usize],
        mut reserve: impl FnMut() -> usize,
        mut put: impl FnMut(usize, String),
    ) -> (usize, Vec<BTreeMap<usize, usize>>, BTreeMap<usize, usize>) {
        let ids: Vec<usize> = self.nodes.iter().map(|_| reserve()).collect();
        let mut parents = vec![0; self.nodes.len()];
        let mut places = vec![BTreeMap::new(); numbers.len()];
        let mut led = BTreeMap::new();
        for (at, node) in self.nodes.iter().enumerate() {
            let mut kids = String::new();
            for kid in &node.kids {
                match kid {
                    Kid::Node(kid) if !self.full(*kid) => parents[*kid] = usize::MAX,
                    Kid::Node(kid) => {
                        parents[*kid] = at;
                        kids += &format!("{} 0 R ", ids[*kid]);
                    }
                    Kid::Area(page, id, n) => {
                        led.insert(*n, ids[at]);
                        let page = numbers[*page];
                        kids += &format!("<</Type/OBJR/Pg {page} 0 R/Obj {id} 0 R>>");
                    }
                    Kid::Mark(page, id) => {
                        places[*page].insert(*id, ids[at]);
                        let page = numbers[*page];
                        kids += &format!("<</Type/MCR/Pg {page} 0 R/MCID {id}>>");
                    }
                }
            }
            let parent = match (at, parents[at]) {
                (0, _) => root,
                (_, usize::MAX) => {
                    put(ids[at], "null".into());
                    for kid in &node.kids {
                        if let Kid::Node(kid) = kid {
                            parents[*kid] = usize::MAX;
                        }
                    }
                    continue;
                }
                (_, parent) => ids[parent],
            };
            let (role, more) = (&node.role, &node.more);
            put(
                ids[at],
                format!("<</Type/StructElem/S/{role}/P {parent} 0 R/K[{kids}]{more}>>"),
            );
        }
        (ids[0], places, led)
    }
}
