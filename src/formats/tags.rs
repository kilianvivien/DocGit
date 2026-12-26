//! What each part of a PDF is: headings, lists, tables with their titles, notes. A screen reader
//! follows this tree and not the places on the page.
use crate::{
    document::Style,
    pages::{Pages, Part, Tag},
};
use std::collections::BTreeMap;

/// The pieces of each part, in the order of reading: the page, and the number on that page.
pub type Marks = BTreeMap<Tag, Vec<(usize, usize)>>;

enum Kid {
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
    fn fill(&mut self, node: usize, marks: &Marks, tag: &Tag) {
        let own = marks.get(tag).into_iter().flatten();
        let own = own.map(|(page, id)| Kid::Mark(*page, *id));
        self.nodes[node].kids.extend(own);
    }

    pub fn new(pages: &Pages, marks: &Marks, words: impl Fn(&str) -> String) -> Self {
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
            let holder = match &block.style {
                Style::Heading { level, .. } => {
                    let node =
                        tree.add(0, format!("H{}", (*level as u8).clamp(1, 6)), String::new());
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
                    let body = tree.add(item, "LBody", String::new());
                    list.2 = body;
                    tree.fill(body, marks, &tag);
                    body
                }
                Style::Quote => {
                    let quote = tree.add(0, "BlockQuote", String::new());
                    let node = tree.add(quote, "P", String::new());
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
                        tree.fill(entry, marks, &Tag { row, ..tag });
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
                            let cell = tree.add(row, role, more + ">>");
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
                Style::Paragraph | Style::Cell { .. } | Style::Note => {
                    let node = tree.add(0, "P", String::new());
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
                let note = tree.add(holder, "Note", format!("/ID(note{})", n + 1));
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
                Kid::Node(at) => self.full(*at),
            })
    }

    /// The dictionaries, for the numbers that `add` gives, and the element of each piece by page.
    pub fn write(
        &self,
        root: usize,
        numbers: &[usize],
        mut reserve: impl FnMut() -> usize,
        mut put: impl FnMut(usize, String),
    ) -> (usize, Vec<BTreeMap<usize, usize>>) {
        let ids: Vec<usize> = self.nodes.iter().map(|_| reserve()).collect();
        let mut parents = vec![0; self.nodes.len()];
        let mut places = vec![BTreeMap::new(); numbers.len()];
        for (at, node) in self.nodes.iter().enumerate() {
            let mut kids = String::new();
            for kid in &node.kids {
                match kid {
                    Kid::Node(kid) if !self.full(*kid) => parents[*kid] = usize::MAX,
                    Kid::Node(kid) => {
                        parents[*kid] = at;
                        kids += &format!("{} 0 R ", ids[*kid]);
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
        (ids[0], places)
    }
}
