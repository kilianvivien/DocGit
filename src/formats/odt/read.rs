//! Read the text twice, with the tracked changes accepted and refused, as for Word.
use super::{
    super::{Error, Remark, docx, zip::Package},
    MIME, attr, length,
    styles::{Own, Styles, columns},
    tag,
};
use crate::{
    document::{BREAK, Block, Join, Mark, Marks, NOTE, Page, Places, Style},
    picture::Picture,
};
use docx::{Found, List, Look, Reader, Word};
use roxmltree::Node;
use std::collections::{BTreeMap, BTreeSet};

type Notes = BTreeMap<(&'static str, String), Block>;

/// What a tracked change does, and for one of our own whether the text has it.
struct Change<'a> {
    added: bool,
    settled: Option<bool>,
    node: Node<'a, 'a>,
}

/// Everything in the package that the text refers to.
struct Source<'a> {
    package: &'a Package<'a>,
    styles: Styles,
    changes: BTreeMap<&'a str, Change<'a>>,
    /// The comments with the place of each in the list, and the names of those with an end.
    remarks: BTreeMap<u32, usize>,
    names: BTreeMap<&'a str, usize>,
    ends: BTreeSet<&'a str>,
    /// Those of Word, of which only the numbers of the lists are used here.
    parts: &'a docx::Parts,
    none: &'a Notes,
}

/// A list, and how deep the text stands in it.
#[derive(Clone, Copy)]
struct Place<'a> {
    style: &'a str,
    /// Lists that go on from each other have the same number.
    chain: usize,
    level: usize,
}

struct Walk<'a> {
    from: &'a Source<'a>,
    to: Reader<'a>,
    accept: bool,
    /// The additions that are being read.
    adding: BTreeSet<&'a str>,
    /// The words that we only proposed. No reading has them.
    proposing: BTreeSet<&'a str>,
    /// A space here would come after another one, and the file does not mean it.
    spaced: bool,
    /// The last chain of each list style, and that of each list with a name.
    chains: BTreeMap<&'a str, usize>,
    known: BTreeMap<&'a str, usize>,
    count: usize,
    note: bool,
    master: Option<String>,
}

/// More comments than these at one place are read, but not placed.
const TOGETHER: usize = 50;

impl<'a> Walk<'a> {
    fn new(from: &'a Source<'a>, accept: bool) -> Self {
        Self {
            from,
            to: Reader::new(accept, None, from.parts, from.none),
            accept,
            adding: BTreeSet::new(),
            proposing: BTreeSet::new(),
            spaced: true,
            chains: BTreeMap::new(),
            known: BTreeMap::new(),
            count: 0,
            note: false,
            master: None,
        }
    }

    /// Whether what is read now was added, in the reading that refuses it.
    fn hides(&self) -> bool {
        !self.proposing.is_empty() || !self.accept && !self.adding.is_empty()
    }

    fn find(&mut self, what: &'static str) {
        self.to.found.insert(what);
    }

    fn write(&mut self, text: &str, look: &Look) {
        if !self.hides() {
            self.to.write(text, look.clone());
        }
    }

    /// White space counts once. More of it has elements of its own.
    fn words(&mut self, text: &str, look: &Look) {
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            let space = matches!(c, ' ' | '\t' | '\n' | '\r');
            if !(space && self.spaced) {
                out.push(if space { ' ' } else { c });
            }
            self.spaced = space;
        }
        self.write(&out, look);
    }

    /// The edges of a tracked change. The removed words are kept apart from the text.
    fn change(&mut self, node: Node<'a, 'a>) -> Option<&'a Change<'a>> {
        let (id, change) = self.from.changes.get_key_value(attr(node, "change-id")?)?;
        match tag(node).1 {
            "change-end" => {
                self.adding.remove(id);
                self.proposing.remove(id);
                return None;
            }
            _ if change.settled == Some(true) => return None,
            "change-start" if change.added && change.settled.is_some() => {
                self.proposing.insert(id);
                return None;
            }
            // What we proposed to delete is still there.
            "change" if !change.added && change.settled.is_some() => return Some(change),
            "change-start" if change.added => {
                self.to.tracked = true;
                self.adding.insert(id);
                return None;
            }
            "change" if !change.added => self.to.tracked = true,
            _ => return None,
        }
        (!self.accept).then_some(change)
    }

    /// The paragraphs and tables that a change removed.
    fn removed(change: &Change<'a>) -> Vec<Node<'a, 'a>> {
        fn gather<'a>(parent: Node<'a, 'a>, out: &mut Vec<Node<'a, 'a>>) {
            for node in parent.children().filter(Node::is_element) {
                match tag(node) {
                    ("text", "p" | "h" | "table-of-content") | ("table", "table") => out.push(node),
                    ("text", _) => gather(node, out),
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        gather(change.node, &mut out);
        out
    }

    fn blocks(&mut self, parent: Node<'a, 'a>) {
        for node in parent.children().filter(Node::is_element) {
            match tag(node) {
                ("text", "p" | "h") => self.paragraph(node, None),
                ("text", "list") => self.list(node, None),
                ("text", "section") => {
                    let own = self.from.styles.get("section", attr(node, "style-name")).0;
                    if own.columns {
                        self.find("columns");
                    }
                    if attr(node, "display") == Some("none") {
                        self.find("hidden");
                    }
                    self.blocks(node);
                }
                ("text", "numbered-paragraph") => {
                    self.find("numbering");
                    self.blocks(node);
                }
                ("text", "table-of-content") => self.contents(node),
                (
                    "text",
                    "illustration-index" | "table-index" | "object-index" | "user-index"
                    | "alphabetical-index" | "bibliography",
                ) => {
                    self.find("fields");
                    self.blocks(node);
                }
                ("text", "index-body" | "index-title") => self.blocks(node),
                ("table", "table") => {
                    self.to.close();
                    self.table(node);
                }
                ("text", "change-start" | "change-end" | "change") => {
                    if let Some(change) = self.change(node) {
                        for node in Self::removed(change) {
                            match tag(node).1 {
                                "table" => self.table(node),
                                "table-of-content" => self.contents(node),
                                _ => self.paragraph(node, None),
                            }
                        }
                    }
                }
                ("draw", _) => self.drawing(node, true),
                _ => {}
            }
        }
    }

    fn contents(&mut self, node: Node<'a, 'a>) {
        if self.hides() {
            return;
        }
        self.to.close();
        let first = node
            .descendants()
            .find(|n| matches!(tag(*n), ("text", "p" | "h")));
        let first = first.and_then(|n| attr(n, "style-name"));
        self.to.style = Style::Contents;
        self.to.layout.page = self.from.styles.get("paragraph", first).0.before;
        self.to.end();
    }

    fn list(&mut self, node: Node<'a, 'a>, inside: Option<Place<'a>>) {
        let own = attr(node, "style-name");
        let place = match inside {
            Some(place) => Place {
                style: own.unwrap_or(place.style),
                level: place.level + 1,
                ..place
            },
            None => {
                let style = own.unwrap_or_default();
                let named = attr(node, "continue-list").and_then(|id| self.known.get(id));
                let last = || {
                    let goes = attr(node, "continue-numbering") == Some("true");
                    self.chains.get(style).filter(|_| goes)
                };
                let chain = named.or_else(last).copied().unwrap_or_else(|| {
                    self.count += 1;
                    self.count
                });
                Place {
                    style,
                    chain,
                    level: 0,
                }
            }
        };
        self.chains.insert(place.style, place.chain);
        if let Some(id) = attr(node, "id") {
            self.known.insert(id, place.chain);
        }
        for item in node.children().filter(Node::is_element) {
            // A header of a list has no number.
            let mut own = (tag(item).1 == "list-item").then_some(place);
            if let (Some(place), Some(start)) = (own, attr(item, "start-value"))
                && let Ok(start) = start.parse::<usize>()
                && place.level < 9
            {
                let counts = self.to.counts.entry(place.chain.to_string());
                counts.or_default()[place.level] = start.saturating_sub(1);
            }
            for part in item.children().filter(Node::is_element) {
                match tag(part) {
                    ("text", "p" | "h") => {
                        if own.is_none() && tag(item).1 == "list-item" {
                            self.find("numbering");
                        }
                        self.paragraph(part, own.take());
                    }
                    ("text", "list") => self.list(part, Some(place)),
                    _ => {}
                }
            }
        }
    }

    fn paragraph(&mut self, node: Node<'a, 'a>, place: Option<Place<'a>>) {
        let styles = &self.from.styles;
        let (own, named) = styles.get("paragraph", attr(node, "style-name"));
        self.around(&own, &named);
        let hidden = self.hides();
        let title = tag(node).1 == "h";
        let level = attr(node, "outline-level").and_then(|n| n.parse::<u64>().ok());
        let level = level.unwrap_or(1).clamp(1, 10) - 1;
        if title && level > 2 {
            self.find("levels");
        }
        let heading = match title {
            true => Some(level),
            false => (named.called == "title").then_some(0),
        };
        let quote = matches!(
            named.called.as_str(),
            "quote" | "quotations" | "quotation" | "intense quote"
        );
        let plain = attr(node, "is-list-header") == Some("true");
        let (list, at) = match place {
            Some(place) => {
                let levels = styles.lists.get(place.style).cloned().unwrap_or_default();
                (Some((place.chain.to_string(), levels)), place.level)
            }
            None => {
                let at = level as usize;
                let counts = title && !plain && styles.outline.get(&at).is_some_and(shown);
                let list = counts.then(|| ("outline".to_owned(), styles.outline.clone()));
                (list, at)
            }
        };
        let list = list.map(|(shape, levels)| {
            let list = List {
                shape: shape.clone(),
                levels,
                starts: BTreeMap::new(),
            };
            (shape, list)
        });
        if !hidden {
            self.to.entry = false;
            let (style, form) = self.to.listed(list, at, heading, quote);
            if own.fixed {
                self.find("spacing");
            }
            // What a style says of the space around its paragraphs is its own look.
            let mut space = own.space;
            space.indent = space.indent.or(named.space.indent);
            space.first = space.first.or(named.space.first);
            let align = own.align.or(named.align).unwrap_or_default();
            self.to.layout = space.layout(align, own.before, form);
            self.to.style = style;
            for (lost, kind) in [
                (own.framed || named.framed, "frames"),
                (named.custom, "styles"),
                (own.flow && heading.is_none(), "flow"),
                (own.odd || named.odd, "effects"),
            ] {
                if lost {
                    self.find(kind);
                }
            }
        }
        // A style of titles in a table says nothing of its words.
        let below = match named.called.as_str() {
            "table heading" => Look::default(),
            _ => named.look.plain(),
        };
        self.spaced = true;
        self.inline(node, &own.look.over(below));
        if (own.stops || named.stops) && self.to.text.contains('\t') {
            self.find("tabs");
        }
        match self.hides() {
            true => self.to.joined = true,
            false => {
                self.to.end();
                self.to.turned |= own.after;
            }
        }
    }

    /// A passage can ask for pages of another kind.
    fn around(&mut self, own: &Own, named: &Own) {
        let Some(master) = own.master.as_ref().or(named.master.as_ref()) else {
            return;
        };
        if self.to.blocks.is_empty() && self.master.is_none() && !self.to.deep {
            self.master = Some(master.clone());
        } else if !self.to.deep && !self.note {
            self.to.turned = true;
            if self.master.as_deref().unwrap_or("Standard") != master {
                self.find("paper");
            }
        }
    }

    fn inline(&mut self, parent: Node<'a, 'a>, look: &Look) {
        for node in parent.children() {
            if node.is_text() {
                self.words(node.text().unwrap_or_default(), look);
                continue;
            }
            match tag(node) {
                ("text", "s") => {
                    let count = attr(node, "c").and_then(|n| n.parse().ok()).unwrap_or(1);
                    if self.to.room(count) {
                        self.write(&" ".repeat(count), look);
                    }
                    self.spaced = false;
                }
                ("text", "tab") => {
                    self.write("\t", look);
                    self.spaced = false;
                }
                ("text", "line-break") => {
                    self.write(&BREAK.to_string(), &Look::default());
                    self.spaced = false;
                }
                ("text", "span") => {
                    let (own, hidden, shade, odd) =
                        self.from.styles.words(attr(node, "style-name"));
                    if hidden {
                        self.find("hidden");
                    }
                    if shade {
                        self.find("shades");
                    }
                    if odd {
                        self.find("effects");
                    }
                    self.inline(node, &own.over(look.clone()));
                }
                ("text", "a") => {
                    let to = attr(node, "href").unwrap_or_default();
                    let link = Mark::parse(&format!("link:{to}"));
                    if link.is_none() && !to.starts_with('#') {
                        self.find("unsafeLink");
                    }
                    let above = std::mem::replace(&mut self.to.link, link);
                    self.inline(node, look);
                    self.to.link = above;
                }
                ("text", "note") => self.footnote(node),
                ("text", "change-start" | "change-end" | "change") => {
                    if let Some(change) = self.change(node) {
                        self.back(change, look);
                    }
                }
                ("text", "ruby") => {
                    for base in node.children().filter(|n| tag(*n).1 == "ruby-base") {
                        self.inline(base, look);
                    }
                }
                ("text", "meta") => self.inline(node, look),
                ("text", "hidden-text" | "hidden-paragraph") => {
                    self.find("hidden");
                    self.inline(node, look);
                }
                ("office", "annotation" | "annotation-end") => self.remark(node),
                ("draw", _) => self.drawing(node, false),
                (
                    "text",
                    "bookmark" | "bookmark-start" | "reference-mark" | "reference-mark-start",
                ) => {
                    self.to.bookmark(node);
                }
                ("text", name)
                    if name.starts_with("bookmark") && !name.ends_with("ref")
                        || name.starts_with("reference-mark")
                        || matches!(name, "soft-page-break" | "toc-mark" | "toc-mark-start") => {}
                ("text" | "presentation", _) if !node.is_comment() && !node.is_pi() => {
                    self.find("fields");
                    self.inline(node, look);
                }
                _ => {}
            }
        }
    }

    /// Words that were removed come back where they stood. The first paragraph goes on from the
    /// text before them, and the last one goes on with the text after them.
    fn back(&mut self, change: &Change<'a>, look: &Look) {
        let spaced = self.spaced;
        let parts = Self::removed(change);
        let last = parts.len().saturating_sub(1);
        for (i, node) in parts.into_iter().enumerate() {
            if tag(node).1 == "table" {
                self.table(node);
                continue;
            }
            self.spaced = true;
            self.inline(node, look);
            if i < last {
                self.to.end();
            }
        }
        self.spaced = spaced;
    }

    /// The edges of the words that a comment is about.
    fn remark(&mut self, node: Node<'a, 'a>) {
        if self.note || self.hides() {
            return;
        }
        let name = attr(node, "name");
        let number = match tag(node).1 {
            "annotation" => self.from.remarks.get(&node.id().get()),
            _ => name.and_then(|n| self.from.names.get(n)),
        };
        let Some(&number) = number else { return };
        let ends = name.is_some_and(|n| self.from.ends.contains(n));
        if tag(node).1 == "annotation" && ends {
            if self.to.open.len() < TOGETHER {
                self.to.open.insert(number);
            }
            return;
        }
        self.to.open.remove(&number);
        if self.to.bare.len() < TOGETHER {
            self.to.bare.insert(number);
        }
    }

    fn footnote(&mut self, node: Node<'a, 'a>) {
        if attr(node, "note-class") == Some("endnote") {
            self.find("notes");
        }
        if self.hides() {
            return;
        }
        let Some(body) = node.children().find(|n| tag(*n).1 == "note-body") else {
            self.find("lost");
            return;
        };
        let mut inner = Walk::new(self.from, self.accept);
        inner.note = true;
        if !self.note {
            inner.blocks(body);
        }
        inner.to.close();
        let blocks = std::mem::take(&mut inner.to.blocks);
        let whole = inner.to.cell(Style::Note, &blocks);
        self.to.tracked |= inner.to.tracked;
        self.to.found.append(&mut inner.to.found);
        let blank = |c: &char| *c == ' ' || *c == '\t';
        let skipped = whole.text.chars().take_while(blank).count();
        let text: String = whole.text.chars().skip(skipped).collect();
        if self.note || !self.to.room(inner.to.repeated.saturating_add(text.len())) {
            return;
        }
        let marks = whole.marks()[skipped..].to_vec();
        let whole = Block::found(Style::Note, text, &marks, Vec::new());
        self.to.held.push(whole);
        self.to.text.push(NOTE);
        self.to.marks.push(BTreeSet::new());
    }

    fn drawing(&mut self, node: Node<'a, 'a>, apart: bool) {
        if tag(node).1 == "a" {
            for inner in node.children().filter(Node::is_element) {
                self.drawing(inner, apart);
            }
            return;
        }
        if self.hides() {
            return;
        }
        let has = |name: &str| node.descendants().any(|n| tag(n) == ("draw", name));
        if tag(node).1 == "frame" && !has("text-box") {
            if has("object") || has("object-ole") || has("plugin") {
                self.find("objects");
                return;
            }
            if let Some(picture) = self.picture(node) {
                let own = self.from.styles.get("graphic", attr(node, "style-name")).0;
                let turned = attr(node, "transform").is_some();
                if apart || own.cut || turned || attr(node, "anchor-type") != Some("as-char") {
                    self.find("inline");
                }
                self.to.drawn.push((self.to.text.len(), picture));
                return;
            }
            self.find("images");
            return;
        }
        let words = node.descendants().any(|n| tag(n) == ("text", "p"));
        self.find(if words { "boxes" } else { "images" });
    }

    fn picture(&self, node: Node) -> Option<Picture> {
        picture(node, self.from.package)
    }
    fn table(&mut self, node: Node<'a, 'a>) {
        let whole = self.hides();
        let own = self.from.styles.get("table", attr(node, "style-name")).0;
        self.around(&own, &Own::default());
        if std::mem::take(&mut self.to.turned) || own.before {
            self.find("breaks");
        }
        /// The columns and rows, in order, without those of a table inside.
        fn gather<'a>(parent: Node<'a, 'a>, wanted: &str, head: bool, out: &mut Vec<Row<'a>>) {
            for node in parent.children().filter(|n| tag(*n).0 == "table") {
                match tag(node).1 {
                    name if name == wanted => out.push((node, head)),
                    "table-header-rows" => gather(node, wanted, true, out),
                    "table-rows"
                    | "table-row-group"
                    | "table-columns"
                    | "table-header-columns"
                    | "table-column-group" => gather(node, wanted, head, out),
                    _ => {}
                }
            }
        }
        type Row<'a> = (Node<'a, 'a>, bool);
        let (mut columns, mut rows) = (Vec::new(), Vec::new());
        gather(node, "table-column", false, &mut columns);
        gather(node, "table-row", false, &mut rows);
        let mut widths = Vec::new();
        for (column, _) in columns {
            let name = attr(column, "style-name");
            let own = self.from.styles.get("table-column", name).0;
            let count = attr(column, "number-columns-repeated").and_then(|n| n.parse().ok());
            // Writer itself has fewer columns than this.
            let count = count.unwrap_or(1usize).min(1000);
            widths.extend(std::iter::repeat_n(own.width, count));
        }
        let mut table = Block::found(Style::Table, String::new(), &Marks::new(), Vec::new());
        // The cells that go on over others: the first row and column, and the ends.
        let mut spans: Vec<[usize; 4]> = Vec::new();
        let mut lines: Vec<Vec<u8>> = Vec::new();
        if own.fancy {
            self.find("cells");
        }
        for (r, (row, header)) in rows.into_iter().enumerate() {
            let style = Style::cell(header);
            let mut cells = Vec::new();
            let mut sides = Vec::new();
            for cell in row.children().filter(|n| tag(*n).0 == "table") {
                let covered = tag(cell).1 == "covered-table-cell";
                if !covered && tag(cell).1 != "table-cell" {
                    continue;
                }
                let own = self
                    .from
                    .styles
                    .get("table-cell", attr(cell, "style-name"))
                    .0;
                sides.push(own.lines.unwrap_or_default());
                if own.fancy {
                    self.find("cells");
                }
                let c = cells.len();
                let above = std::mem::take(&mut self.to.blocks);
                let numbers = std::mem::take(&mut self.to.numbers);
                let deep = std::mem::replace(&mut self.to.deep, true);
                self.blocks(cell);
                self.to.close();
                self.to.deep = deep;
                // A list starts again in each cell.
                self.to.recount();
                self.to.numbers = numbers;
                let inner = std::mem::replace(&mut self.to.blocks, above);
                let mut found = self.to.cell(style.clone(), &inner);
                (found.layout.fill, found.layout.stand) = (own.fill, own.stand);
                if covered {
                    let over = { spans.iter() }
                        .find(|s| (s[0]..s[1]).contains(&r) && c >= s[2] && c < s[3]);
                    found.layout.join = match over {
                        Some(span) if span[2] == c => Join::Up,
                        Some(_) => Join::Left,
                        None => Join::Alone,
                    };
                    if !found.vacant() {
                        self.find("merged");
                    }
                } else {
                    let get = |key| attr(cell, key).and_then(|n| n.parse::<usize>().ok());
                    let wide = get("number-columns-spanned").unwrap_or(1).clamp(1, 1000);
                    let high = get("number-rows-spanned").unwrap_or(1).clamp(1, 100_000);
                    if wide > 1 || high > 1 {
                        spans.push([r, r + high, c, c + wide]);
                    }
                }
                cells.push(found);
            }
            // A row that was added or removed keeps its cells, and the style of the row says so.
            let own = self.from.styles.get("table-row", attr(row, "style-name")).0;
            if own.fancy {
                self.find("cells");
            }
            if own.row && cells.iter().all(|c| c.text.is_empty()) {
                let marks = row.descendants().filter(|n| tag(*n).0 == "text");
                let gone = { marks }.any(|n| {
                    let change = attr(n, "change-id").and_then(|id| self.from.changes.get(id));
                    let wanted = if self.accept {
                        "change"
                    } else {
                        "change-start"
                    };
                    change.is_some_and(|c| {
                        (tag(n).1 == wanted && c.settled.is_none())
                            || (tag(n).1 == "change" && !c.added && c.settled == Some(true))
                    })
                });
                if gone {
                    continue;
                }
            }
            if !cells.is_empty() {
                table.rows.push(cells);
                lines.push(sides);
            }
        }
        // What was added as a whole is not in this reading.
        if whole && self.hides() {
            return;
        }
        let wide = table.rows.iter().map(Vec::len).max().unwrap_or_default();
        let blanks: usize = table.rows.iter().map(|row| wide - row.len()).sum();
        if !self.to.room(blanks.saturating_mul(64)) {
            return;
        }
        for row in &mut table.rows {
            let last = Block::found(
                Style::cell(row[0].style.titled()),
                String::new(),
                &Marks::new(),
                Vec::new(),
            );
            row.resize(wide, last);
            // Columns that are all as wide use the page. Writer rounds their widths.
            let uneven =
                |w: &[Option<u16>]| w[0].unwrap_or_default().abs_diff(w[1].unwrap_or_default()) > 2;
            if widths.windows(2).any(uneven) {
                for (cell, width) in row.iter_mut().zip(&widths) {
                    cell.layout.column = *width;
                }
            }
        }
        if !table.rows.is_empty() {
            let mut table = table.tidy();
            // A cell that goes over others says what is around all of them.
            let own = |(r, c): &(usize, usize)| lines[*r].get(*c).copied().unwrap_or_default();
            let all = table
                .owners()
                .iter()
                .map(|row| row.iter().map(own).collect())
                .collect();
            table.outlined(all);
            self.to.blocks.push(table);
        }
    }
}

fn picture(node: Node, package: &Package) -> Option<Picture> {
    let side = |key: &str| {
        let n = length(attr(node, key)?)?.round();
        (n > 0.0).then_some(n.min(65535.0) as u16)
    };
    let about = |key: &str| {
        let found = node.children().find(|n| tag(*n) == ("svg", key))?;
        found.text().filter(|t| !t.trim().is_empty())
    };
    let alt = about("desc").or(about("title")).unwrap_or_default();
    // Writer can keep a second one, for programs that cannot show the first.
    let all = node.children().filter(|n| tag(*n) == ("draw", "image"));
    { all }.find_map(|n| {
        let path = attr(n, "href")?;
        let path = path.strip_prefix("./").unwrap_or(path);
        if path.contains(':') || path.contains("..") {
            return None;
        }
        let file = package.get(path).ok()??;
        Picture::new(file, side("width").zip(side("height")), alt)
    })
}

fn shown(level: &docx::Level) -> bool {
    level.kind != "none" && level.kind != "bullet"
}

/// The words of a comment, or of a line of a header.
fn plain(node: Node) -> String {
    let mut text = String::new();
    for part in node.descendants() {
        match tag(part).1 {
            _ if part.is_text() => {
                text += &part
                    .text()
                    .unwrap_or_default()
                    .replace(['\n', '\r', '\t'], " ");
            }
            "s" => {
                let count = attr(part, "c").and_then(|n| n.parse().ok()).unwrap_or(1);
                text.extend(std::iter::repeat_n(' ', count.min(1000)));
            }
            "tab" => text.push('\t'),
            "line-break" => text.push('\n'),
            _ => {}
        }
    }
    text
}

/// Writer adds parts of a second. Ours are known by the second.
fn date(text: &str) -> &str {
    text.split('.').next().unwrap_or_default()
}

fn said(node: Node, name: &str) -> String {
    let found = node.children().find(|n| tag(*n) == ("dc", name));
    let text = found.and_then(|n| n.text()).unwrap_or_default();
    text.replace(char::is_control, " ").trim().to_owned()
}

fn remark(node: Node) -> Remark {
    let lines: Vec<_> = node
        .descendants()
        .filter(|n| tag(*n) == ("text", "p"))
        .map(plain)
        .collect();
    Remark {
        who: said(node, "creator").chars().take(200).collect(),
        date: date(&said(node, "date")).to_owned(),
        text: lines.join("\n").replace('\0', "").trim().to_owned(),
        done: attr(node, "resolved") == Some("true"),
        ..Remark::default()
    }
}

/// The words and the pictures of a header or a footer, in its three places.
type Around = ([String; 3], Places);

/// What cannot be kept is reported.
fn around(node: Node, styles: &Styles, package: &Package, found: &mut Found) -> Around {
    struct Words<'a> {
        at: usize,
        texts: [String; 3],
        drawn: Places,
        package: &'a Package<'a>,
        styles: &'a Styles,
        found: &'a mut Found,
    }
    impl Words<'_> {
        fn read(&mut self, parent: Node) {
            for node in parent.children() {
                if node.is_text() {
                    let text = node.text().unwrap_or_default();
                    self.texts[self.at].extend(text.chars().filter(|c| !c.is_control()));
                    continue;
                }
                match tag(node) {
                    ("text", "s") => {
                        let count = attr(node, "c").and_then(|n| n.parse().ok()).unwrap_or(1);
                        self.texts[self.at].extend(std::iter::repeat_n(' ', count.min(200)));
                    }
                    ("text", "tab") => match self.at {
                        2 => drop(self.found.insert("headers")),
                        _ => self.at += 1,
                    },
                    ("text", "page-number") => self.texts[self.at] += "{page}",
                    ("text", "page-count") => self.texts[self.at] += "{pages}",
                    ("text", "span") => {
                        let look = self.styles.words(attr(node, "style-name")).0;
                        let marked = look.on.contains(&Some(true))
                            || look.highlight.flatten().is_some()
                            || look.raised.flatten().is_some();
                        if marked {
                            self.found.insert("headers");
                        }
                        self.read(node);
                    }
                    ("text", "soft-page-break") => {}
                    ("draw", "frame") => {
                        let own = picture(node, self.package);
                        let place = &mut self.drawn[self.at];
                        // What floats, or stands after the words, is moved before them.
                        let moved = attr(node, "anchor-type") != Some("as-char")
                            || !self.texts[self.at].trim().is_empty();
                        if moved || own.is_none() || place.is_some() {
                            self.found.insert("headers");
                        }
                        if place.is_none() {
                            *place = own;
                        }
                    }
                    _ => {
                        self.found.insert("headers");
                        self.read(node);
                    }
                }
            }
        }
    }
    let mut out = <[String; 3]>::default();
    let mut drawn = Places::default();
    for paragraph in node.children().filter(Node::is_element) {
        if !matches!(tag(paragraph), ("text", "p" | "h")) {
            found.insert("headers");
            continue;
        }
        let (own, named) = styles.get("paragraph", attr(paragraph, "style-name"));
        let at = match own.align.or(named.align) {
            Some(crate::document::Align::Center) => 1,
            Some(crate::document::Align::End) => 2,
            _ => 0,
        };
        let mut words = Words {
            at,
            texts: Default::default(),
            drawn: Default::default(),
            package,
            styles,
            found,
        };
        words.read(paragraph);
        for (old, new) in drawn.iter_mut().zip(words.drawn) {
            if old.is_none() {
                *old = new;
            } else if new.is_some() {
                words.found.insert("headers");
            }
        }
        // More lines than one do not fit. Those that use another place can stay.
        for (old, new) in out.iter_mut().zip(words.texts) {
            let new: String = new.trim().chars().take(200).collect();
            if old.is_empty() {
                *old = new;
            } else if !new.is_empty() {
                found.insert("headers");
            }
        }
    }
    (out, drawn)
}

/// The setup of the pages. DocGit has one for the whole document.
fn setup(
    root: Node,
    styles: &Styles,
    package: &Package,
    first: Option<&str>,
    found: &mut Found,
) -> Page {
    let masters: BTreeMap<&str, Node> = (root.descendants())
        .filter(|n| tag(*n) == ("style", "master-page"))
        .filter_map(|n| Some((attr(n, "name")?, n)))
        .collect();
    let start = masters.get(first.unwrap_or("Standard"));
    let Some(&start) = start.or(masters.get("Standard")) else {
        return Page::default();
    };
    let part = |master: Node, name: &str| {
        let all = master.children().filter(|n| tag(*n) == ("style", name));
        { all }
            .find(|n| attr(*n, "display") != Some("false"))
            .map(|n| n.id())
    };
    let next = attr(start, "next-style-name").and_then(|n| masters.get(n));
    let (mut master, mut cover) = (start, false);
    if let Some(&next) = next.filter(|n| n.id() != start.id()) {
        // The first page has pages of another kind after it.
        cover = part(start, "header").is_none() && part(start, "footer").is_none();
        if !cover {
            found.insert("headers");
        }
        master = next;
    }
    let mut page = Page::default();
    for (name, texts, pictures) in [
        ("header", &mut page.header, &mut page.header_pictures),
        ("footer", &mut page.footer, &mut page.footer_pictures),
    ] {
        let read = |name: &str, found: &mut Found| {
            let node = root.document().get_node(part(master, name)?)?;
            Some(around(node, styles, package, found))
        };
        let to = &read(name, found).unwrap_or_default();
        (*texts, *pictures) = to.clone();
        let empty = |all: &Around| *all == Around::default();
        if let Some(own) = read(&format!("{name}-first"), found) {
            match empty(&own) {
                true => cover |= !empty(to),
                false => drop(found.insert("headers")),
            }
        }
        if let Some(own) = read(&format!("{name}-left"), found)
            && own != *to
        {
            found.insert("headers");
        }
    }
    page.cover = cover;
    let name = attr(master, "page-layout-name");
    let layout = root
        .descendants()
        .find(|n| tag(*n) == ("style", "page-layout") && attr(*n, "name") == name);
    let Some(layout) = layout else { return page };
    let child = |node: Node, name: &str| {
        let found = node.children().find(|n| tag(*n) == ("style", name));
        found.map(|n| n.id())
    };
    let node = |id| root.document().get_node(id);
    let Some(own) = child(layout, "page-layout-properties").and_then(node) else {
        return page;
    };
    let get = |key: &str| attr(own, key).and_then(length);
    let side = |n: f64| n.round().clamp(0.0, 65535.0) as u16;
    if let (Some(w), Some(h)) = (get("page-width"), get("page-height")) {
        let (w, h) = (side(w), side(h));
        page.landscape = w > h;
        let near = |letter| {
            let (a, b) = Page {
                letter,
                ..page.clone()
            }
            .size();
            a.abs_diff(w) <= 30 && b.abs_diff(h) <= 30
        };
        let (letter, a4) = (near(true), near(false));
        page.letter = letter;
        if !letter && !a4 {
            found.insert("paper");
        }
    }
    // A header takes its place between the margin and the text.
    let more = |name: &str, style: &str, gap: &str| -> f64 {
        let all = part(master, name).and(child(layout, style)).and_then(node);
        let own = all.and_then(|n| child(n, "header-footer-properties").and_then(node));
        let Some(own) = own else { return 0.0 };
        let get = |key: &str| attr(own, key).and_then(length);
        get("min-height").or(get("height")).unwrap_or(0.0) + get(gap).unwrap_or(0.0)
    };
    let more = [
        more("header", "header-style", "margin-bottom"),
        0.0,
        more("footer", "footer-style", "margin-top"),
        0.0,
    ];
    let all = get("margin");
    let usual = Page::default().margins;
    for (i, key) in ["margin-top", "margin-right", "margin-bottom", "margin-left"]
        .into_iter()
        .enumerate()
    {
        page.margins[i] = get(key).or(all).map_or(usual[i], |n| side(n + more[i]));
    }
    if !page.fits() {
        page.margins = usual;
        found.insert("paper");
    }
    // A picture that is higher than its margin is made smaller.
    if columns(own) {
        found.insert("columns");
    }
    if page.fitted() != page {
        found.insert("headers");
    }
    page
}

pub fn read(file: &[u8]) -> Result<Word, Error> {
    read_after(file, None)
}

/// Read a file that came with tracked changes of our own. They are not changes of its author.
pub fn read_after(file: &[u8], settled: Option<docx::Ours>) -> Result<Word, Error> {
    if file.len() > docx::LIMIT {
        return Err(Error::TooLarge);
    }
    let package = Package::open(file)?;
    if package.get("mimetype")?.as_deref() != Some(MIME.as_bytes()) {
        return Err(Error::NotADocument);
    }
    if let Some(list) = package.get("META-INF/manifest.xml")?
        && String::from_utf8_lossy(&list).contains("encryption-data")
    {
        return Err(Error::Protected);
    }
    let part = |name: &str| -> Result<Option<String>, Error> {
        let Some(bytes) = package.get(name)? else {
            return Ok(None);
        };
        let text = String::from_utf8(bytes).map_err(|_| Error::Unreadable)?;
        Ok(Some(text.trim_start_matches('\u{feff}').to_owned()))
    };
    let xml = part("content.xml")?.ok_or(Error::Unreadable)?;
    let document = docx::parse(&xml)?;
    let looks = part("styles.xml")?;
    let looks = looks.as_deref().map(docx::parse).transpose()?;
    let root = document.root_element();
    let body = root.descendants().find(|n| tag(*n) == ("office", "text"));
    let body = body.ok_or(Error::NotADocument)?;
    // Cells that are repeated have no identity of their own, and Writer does not write any.
    for cell in body
        .descendants()
        .filter(|n| matches!(tag(*n), ("table", "table-cell" | "table-row")))
    {
        let repeated = |key| !matches!(attr(cell, key), None | Some("1"));
        if repeated("number-columns-repeated") || repeated("number-rows-repeated") {
            return Err(Error::Unreadable);
        }
    }

    let mut styles = Styles::default();
    if let Some(looks) = &looks {
        styles.add(looks.root_element(), false)?;
    }
    styles.add(root, true)?;
    let mut found = Found::new();
    let mut changes = BTreeMap::new();
    for region in body
        .descendants()
        .filter(|n| tag(*n) == ("text", "changed-region"))
    {
        let Some(id) = attr(region, "id") else {
            return Err(Error::Unreadable);
        };
        for node in region.children().filter(Node::is_element) {
            let added = match tag(node).1 {
                "insertion" => true,
                "deletion" => false,
                _ => {
                    found.insert("format");
                    continue;
                }
            };
            let about = node.children().find(|n| tag(*n).1 == "change-info");
            let own = |name| about.map_or(String::new(), |n| said(n, name));
            let (who, when) = (own("creator"), own("date"));
            let when = date(&when);
            let settled = settled
                .filter(|ours| (ours.stamps.iter()).any(|s| who == s.who && when == s.date))
                .map(|ours| ours.taken);
            changes.insert(
                id,
                Change {
                    added,
                    settled,
                    node,
                },
            );
        }
    }
    let kept = |n: &Node| !n.ancestors().any(|a| tag(a) == ("text", "tracked-changes"));
    let notes = body
        .descendants()
        .filter(|n| tag(*n) == ("office", "annotation"));
    // Those about removed words come last. An answer comes after what it answers.
    let (here, gone): (Vec<Node>, Vec<Node>) = notes.partition(kept);
    let (mut remarks, mut ids, mut names) = (Vec::new(), BTreeMap::new(), BTreeMap::new());
    // Writer can store an answer before its question.
    let mut waiting: Vec<Node> = here.into_iter().chain(gone).collect();
    while !waiting.is_empty() {
        let count = waiting.len();
        let mut late = Vec::new();
        for node in std::mem::take(&mut waiting) {
            let question = attr(node, "parent-name");
            let parent = question.and_then(|n| names.get(n)).copied();
            if question.is_some() && parent.is_none() {
                late.push(node);
                continue;
            }
            let number = remarks.len();
            ids.insert(node.id().get(), number);
            remarks.push(Remark {
                parent,
                ..remark(node)
            });
            if let Some(name) = attr(node, "name") {
                names.insert(name, number);
            }
        }
        // The question of these is not in the file, or they go in a circle.
        if late.len() == count {
            for node in std::mem::take(&mut late) {
                ids.insert(node.id().get(), remarks.len());
                remarks.push(remark(node));
            }
        }
        waiting = late;
    }
    let ends = body
        .descendants()
        .filter(|n| tag(*n) == ("office", "annotation-end"))
        .filter_map(|n| attr(n, "name"));
    let (size, font) = (styles.size, styles.font.clone());
    let (parts, none) = (docx::Parts::default(), Notes::new());
    let source = Source {
        package: &package,
        styles,
        changes,
        remarks: ids,
        names,
        ends: ends.collect(),
        parts: &parts,
        none: &none,
    };
    let mut master = None;
    let mut reading = |accept| {
        let mut walk = Walk::new(&source, accept);
        walk.blocks(body);
        if !walk.adding.is_empty() || !walk.proposing.is_empty() {
            return Err(Error::Unreadable);
        }
        if accept {
            master = walk.master.take();
        }
        walk.to.conclude()
    };
    let (accepted, refused) = (reading(true)?, reading(false)?);
    let mut word = docx::settle(accepted, refused, remarks, size, font);
    word.found.append(&mut found);
    if let Some(looks) = &looks {
        // The styles of the headers are apart from those of the text.
        let mut own = Styles::default();
        own.add(looks.root_element(), true)?;
        let page = setup(
            looks.root_element(),
            &own,
            &package,
            master.as_deref(),
            &mut word.found,
        );
        word.page = Page {
            text: word.page.text,
            font: std::mem::take(&mut word.page.font),
            ..page
        };
    }
    Ok(word)
}
