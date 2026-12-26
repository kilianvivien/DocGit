//! A PDF drawn from the same pages as the screen. Its fonts are inside, and its text can be
//! searched and copied. The same document always gives the same file.
use crate::pages::{Item, Pages};
use miniz_oxide::deflate::compress_to_vec_zlib;
use std::collections::BTreeMap;
use subsetter::GlyphRemapper;
use ttf_parser::{Tag, name_id};

#[derive(Default)]
struct File {
    data: Vec<u8>,
    /// Where each object starts. The first one has the number 1.
    places: Vec<usize>,
}

impl File {
    /// A number for an object that is written later.
    fn reserve(&mut self) -> usize {
        self.places.push(0);
        self.places.len()
    }

    fn put(&mut self, id: usize, body: &str) {
        self.places[id - 1] = self.data.len();
        self.data
            .extend(format!("{id} 0 obj\n{body}\nendobj\n").bytes());
    }

    fn add(&mut self, body: &str) -> usize {
        let id = self.reserve();
        self.put(id, body);
        id
    }

    fn stream(&mut self, more: &str, content: &[u8]) -> usize {
        let id = self.reserve();
        let packed = compress_to_vec_zlib(content, 8);
        self.places[id - 1] = self.data.len();
        let length = packed.len();
        let head = format!("{id} 0 obj\n<</Filter/FlateDecode/Length {length}{more}>>\nstream\n");
        self.data.extend(head.bytes());
        self.data.extend(packed);
        self.data.extend(b"\nendstream\nendobj\n");
        id
    }
}

/// Text outside the pages, such as a title.
fn words(text: &str) -> String {
    let units: String = text.encode_utf16().map(|n| format!("{n:04X}")).collect();
    format!("<FEFF{units}>")
}

fn paint(color: u32) -> String {
    let part = |shift: u32| f64::from(color >> shift & 0xff) / 255.0;
    format!("{:.3} {:.3} {:.3} rg", part(16), part(8), part(0))
}

/// `None` when a font of this computer cannot be put in.
pub fn write(pages: &mut Pages, title: &str) -> Option<Vec<u8>> {
    let mut file = File::default();
    file.data
        .extend(b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n".iter().copied());
    let catalog = file.reserve();
    let tree = file.reserve();
    let shared = file.reserve();
    type Used = (GlyphRemapper, BTreeMap<u16, (char, f32)>);
    let mut used: Vec<Used> = (pages.fonts.all.iter())
        .map(|_| (GlyphRemapper::new(), BTreeMap::new()))
        .collect();
    // The pages have their numbers before they are written, so that a line can lead to a later one.
    let numbers: Vec<usize> = pages.sheets.iter().map(|_| file.reserve()).collect();
    let height = pages.height;
    let mut kids = Vec::new();

    for (sheet, number) in pages.sheets.iter().zip(&numbers) {
        let mut out = String::new();
        let mut links = Vec::new();
        for item in &sheet.items {
            match item {
                Item::Rect { x, y, w, h, color } => {
                    let bottom = height - y - h;
                    out += &format!("{}\n{x:.2} {bottom:.2} {w:.2} {h:.2} re f\n", paint(*color));
                }
                Item::Text {
                    x,
                    y,
                    size,
                    font,
                    color,
                    text,
                    ..
                } => {
                    let mut codes = String::new();
                    for c in text.chars() {
                        let (id, width) = pages.fonts.glyph(*font, c);
                        let (glyphs, widths) = &mut used[*font as usize];
                        let id = glyphs.remap(id);
                        widths.entry(id).or_insert((c, width));
                        codes += &format!("{id:04X}");
                    }
                    let up = height - y;
                    out += &format!(
                        "BT {} /F{font} {size:.2} Tf {x:.2} {up:.2} Td <{codes}> Tj ET\n",
                        paint(*color)
                    );
                }
                Item::Entry { x, y, w, h, to } => {
                    if let Some(entry) = pages.outline.get(*to) {
                        let (low, high, right) = (height - y - h, height - y, x + w);
                        let page = numbers[entry.page];
                        let top = height - entry.y + 6.0;
                        links.push(format!("<</Type/Annot/Subtype/Link/Border[0 0 0]/Rect[{x:.2} {low:.2} {right:.2} {high:.2}]/Dest[{page} 0 R/XYZ 0 {top:.2} null]>>"));
                    }
                }
                Item::Link { x, y, w, h, to } => {
                    let (low, high, right) = (height - y - h, height - y, x + w);
                    let to = to
                        .replace('\\', "%5C")
                        .replace('(', "%28")
                        .replace(')', "%29");
                    let to: String = (to.chars())
                        .map(|c| match c.is_ascii() {
                            true => c.to_string(),
                            false => c.to_string().bytes().map(|b| format!("%{b:02X}")).collect(),
                        })
                        .collect();
                    links.push(format!("<</Type/Annot/Subtype/Link/Border[0 0 0]/Rect[{x:.2} {low:.2} {right:.2} {high:.2}]/A<</S/URI/URI({to})>>>>"));
                }
            }
        }
        let content = file.stream("", out.as_bytes());
        kids.push(*number);
        file.put(*number, &format!(
            "<</Type/Page/Parent {tree} 0 R/MediaBox[0 0 {:.2} {height:.2}]/Resources {shared} 0 R/Contents {content} 0 R/Annots[{}]>>",
            pages.width,
            links.concat()
        ));
    }

    let mut fonts = String::new();
    for (i, (map, glyphs)) in used.iter().enumerate().filter(|(_, g)| !g.1.is_empty()) {
        let font = &pages.fonts.all[i];
        let face = &font.face;
        let unit = 1000.0 / f32::from(face.units_per_em());
        let name = (face.names().into_iter())
            .filter(|n| n.name_id == name_id::POST_SCRIPT_NAME)
            .find_map(|n| n.to_string())
            .unwrap_or_else(|| "Font".into());
        let plain = |c: &char| c.is_ascii_alphanumeric() || *c == '-';
        // Six letters say that only a part of the font is here.
        let tag = |n: u32| char::from(b'A' + (i as u32 >> n & 15) as u8);
        let name: String = ['D', 'O', 'C', 'G', tag(4), tag(0), '+']
            .into_iter()
            .chain(name.chars().filter(plain))
            .collect();
        let part = subsetter::subset(font.file.0, font.file.1, map).ok()?;
        let cff = (font.is_cff())
            .then(|| {
                ttf_parser::RawFace::parse(&part, 0)
                    .ok()?
                    .table(Tag::from_bytes(b"CFF "))
            })
            .flatten();
        let (data, key) = match cff {
            Some(cff) => (file.stream("/Subtype/CIDFontType0C", cff), "FontFile3"),
            None => (
                file.stream(&format!("/Length1 {}", part.len()), &part),
                "FontFile2",
            ),
        };
        let bounds = face.global_bounding_box();
        let flags = 4 | if face.is_italic() { 64 } else { 0 };
        let descriptor = file.add(&format!(
            "<</Type/FontDescriptor/FontName/{name}/Flags {flags}/FontBBox[{:.0} {:.0} {:.0} {:.0}]/ItalicAngle {:.0}/Ascent {:.0}/Descent {:.0}/CapHeight {:.0}/StemV {}/{key} {data} 0 R>>",
            f32::from(bounds.x_min) * unit,
            f32::from(bounds.y_min) * unit,
            f32::from(bounds.x_max) * unit,
            f32::from(bounds.y_max) * unit,
            face.italic_angle(),
            f32::from(face.ascender()) * unit,
            f32::from(face.descender()) * unit,
            f32::from(face.capital_height().unwrap_or(face.ascender())) * unit,
            if face.is_bold() { 140 } else { 80 },
        ));
        let kind = match cff {
            Some(_) => "CIDFontType0",
            None => "CIDFontType2/CIDToGIDMap/Identity",
        };
        let widths: String = glyphs
            .iter()
            .map(|(id, (_, width))| format!("{id}[{:.1}]", width * 1000.0))
            .collect();
        let inner = file.add(&format!(
            "<</Type/Font/Subtype/{kind}/BaseFont/{name}/CIDSystemInfo<</Registry(Adobe)/Ordering(Identity)/Supplement 0>>/FontDescriptor {descriptor} 0 R/W[{widths}]>>"
        ));
        let mut map = String::from(
            "/CIDInit /ProcSet findresource begin 12 dict begin begincmap /CMapName /DocGit def /CMapType 2 def\n1 begincodespacerange <0000> <FFFF> endcodespacerange\n",
        );
        let all: Vec<_> = glyphs.iter().collect();
        for part in all.chunks(100) {
            map += &format!("{} beginbfchar\n", part.len());
            for (id, (c, _)) in part {
                let mut units = [0; 2];
                let to: String = (c.encode_utf16(&mut units).iter())
                    .map(|n| format!("{n:04X}"))
                    .collect();
                map += &format!("<{id:04X}> <{to}>\n");
            }
            map += "endbfchar\n";
        }
        map += "endcmap CMapName currentdict /CMap defineresource pop end end\n";
        let map = file.stream("", map.as_bytes());
        let font = file.add(&format!(
            "<</Type/Font/Subtype/Type0/BaseFont/{name}/Encoding/Identity-H/DescendantFonts[{inner} 0 R]/ToUnicode {map} 0 R>>"
        ));
        fonts += &format!("/F{i} {font} 0 R");
    }
    file.put(shared, &format!("<</Font<<{fonts}>>>>"));
    let list: String = kids.iter().map(|id| format!("{id} 0 R ")).collect();
    file.put(
        tree,
        &format!("<</Type/Pages/Count {}/Kids[{list}]>>", kids.len()),
    );

    let outline = bookmarks(&mut file, pages, &kids);
    let outline = outline.map_or(String::new(), |id| {
        format!("/Outlines {id} 0 R/PageMode/UseOutlines")
    });
    file.put(
        catalog,
        &format!(
            "<</Type/Catalog/Pages {tree} 0 R/ViewerPreferences<</DisplayDocTitle true>>{outline}>>"
        ),
    );
    let info = file.add(&format!(
        "<</Title {}/Producer(DocGit)/Creator(DocGit)>>",
        words(title)
    ));

    let start = file.data.len();
    let count = file.places.len() + 1;
    let mut end = format!("xref\n0 {count}\n0000000000 65535 f \n");
    for place in &file.places {
        end += &format!("{place:010} 00000 n \n");
    }
    end += &format!(
        "trailer\n<</Size {count}/Root {catalog} 0 R/Info {info} 0 R>>\nstartxref\n{start}\n%%EOF\n"
    );
    file.data.extend(end.bytes());
    Some(file.data)
}

/// The headings, each inside the last one of a higher rank.
fn bookmarks(file: &mut File, pages: &Pages, kids: &[usize]) -> Option<usize> {
    let all = &pages.outline;
    if all.is_empty() {
        return None;
    }
    let root = file.reserve();
    let ids: Vec<_> = all.iter().map(|_| file.reserve()).collect();
    let parent = |i: usize| (0..i).rev().find(|j| all[*j].level < all[i].level);
    let parents: Vec<_> = (0..all.len()).map(parent).collect();
    let inside = |of: Option<usize>| -> Vec<usize> {
        (0..all.len()).filter(|i| parents[*i] == of).collect()
    };
    let ends = |own: &[usize]| match (own.first(), own.last()) {
        (Some(a), Some(b)) => format!("/First {} 0 R/Last {} 0 R", ids[*a], ids[*b]),
        _ => String::new(),
    };
    let top = inside(None);
    file.put(
        root,
        &format!("<</Type/Outlines{}/Count {}>>", ends(&top), top.len()),
    );
    let mut groups: BTreeMap<Option<usize>, Vec<usize>> = BTreeMap::new();
    for (i, parent) in parents.iter().enumerate() {
        groups.entry(*parent).or_default().push(i);
    }
    let none = Vec::new();
    for group in groups.values() {
        for (at, &i) in group.iter().enumerate() {
            let entry = &all[i];
            let own = groups.get(&Some(i)).unwrap_or(&none);
            let mut more = ends(own);
            if !own.is_empty() {
                // Closed at first.
                more += &format!("/Count -{}", own.len());
            }
            if at > 0 {
                more += &format!("/Prev {} 0 R", ids[group[at - 1]]);
            }
            if let Some(next) = group.get(at + 1) {
                more += &format!("/Next {} 0 R", ids[*next]);
            }
            let up = parents[i].map_or(root, |p| ids[p]);
            let body = format!(
                "<</Title {}/Parent {up} 0 R/Dest[{} 0 R/XYZ 0 {:.2} null]{more}>>",
                words(&entry.text),
                kids[entry.page],
                pages.height - entry.y + 6.0
            );
            file.put(ids[i], &body);
        }
    }
    Some(root)
}
