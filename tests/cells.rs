//! Table cells with several paragraphs, lists, colours and lines of their own, and words in
//! capitals. Word, Writer and the pages hold the same.
use docgit_core::{
    document::{Block, Document, Ids, Page},
    formats::{
        docx::{self, Word},
        export::{self, Stamp},
        odt, text,
    },
    pages::{self, Item},
};
use serde_json::{Value, json};
mod common;

const SEED: &str = "0123456789abcdef0123456789abcdef";

fn document(blocks: Value) -> Document {
    let start = Document::new("Table", "", &mut Ids::new(SEED).unwrap());
    start.edited(&blocks, 10_000_000).unwrap()
}
fn cell(runs: Value, more: Value) -> Value {
    let mut own = json!({"id": common::fresh(), "kind": "cell", "runs": runs});
    for (key, value) in more.as_object().unwrap() {
        own[key] = value.clone();
    }
    own
}
fn table(rows: Value, more: Value) -> Value {
    let mut own = json!({"id": common::fresh(), "kind": "table", "rows": rows});
    for (key, value) in more.as_object().unwrap() {
        own[key] = value.clone();
    }
    own
}
fn plain(doc: &Document) -> Value {
    nameless(doc.blocks.iter().map(Block::json).collect())
}
fn nameless(mut value: Value) -> Value {
    if let Value::Object(map) = &mut value {
        map.remove("id");
        map.values_mut().for_each(|v| *v = nameless(v.take()));
    } else if let Value::Array(list) = &mut value {
        list.iter_mut().for_each(|v| *v = nameless(v.take()));
    }
    value
}
fn found(word: &Word) -> Value {
    nameless(word.blocks.iter().map(Block::json).collect())
}
const BREAK: &str = "\u{2028}";

/// A cell with everything that it can have.
fn full() -> Value {
    json!([
        table(
            json!([
                [
                    cell(json!([["Lot"]]), json!({"header": true})),
                    cell(
                        json!([["Obligations"]]),
                        json!({"header": true, "fill": "#1f3864", "align": "center"})
                    ),
                ],
                [
                    cell(
                        json!([["Un"]]),
                        json!({"fill": "#fff2cc", "stand": "middle", "edges": "tbl"})
                    ),
                    cell(
                        json!([
                            ["Le titulaire :"],
                            [BREAK, "para:bullet1"],
                            ["livre", "strong"],
                            [BREAK, "para:bullet2"],
                            ["à quai"],
                            [BREAK],
                            ["ou à bord"],
                            [BREAK, "para:number1:end"],
                            ["pose"],
                            [BREAK, "para:number1"],
                            ["contrôle"],
                            [BREAK, "para:letter2"],
                            ["seul"],
                            [BREAK, "para:text"],
                            [BREAK, "para:text:center"],
                            ["Fin."],
                        ]),
                        json!({"edges": "trb"})
                    ),
                ],
                [
                    cell(json!([["a"]]), json!({"item": "roman1", "stand": "bottom"})),
                    cell(json!([]), json!({"item": "bullet1"})),
                ],
            ]),
            json!({})
        ),
        json!({"id": common::fresh(), "kind": "paragraph", "runs": [
            ["Le "], ["Conseil", "smallcaps"], [" et la "], ["République", "caps", "strong"]
        ]}),
    ])
}

#[test]
fn both_formats_hold_all_of_a_cell() {
    let doc = document(full());
    let want = plain(&doc);
    let files = [
        export::clean(&doc.blocks, &doc.page).unwrap(),
        odt::write(&doc.blocks, &doc.page, &[], None)
            .unwrap()
            .unwrap(),
    ];
    for (file, read) in files.iter().zip([docx::read, odt::read]) {
        let word = read(file).unwrap();
        assert_eq!(found(&word), want);
        assert!(word.found.is_empty(), "{:?}", word.found);
    }
    // What Writer saved, when it was given this file. See docs/DEVELOPMENT.md.
    if let Some(folder) = std::env::var_os("DOCGIT_ODT").map(std::path::PathBuf::from) {
        std::fs::write(folder.join("cells.docx"), &files[0]).unwrap();
        std::fs::write(folder.join("cells.odt"), &files[1]).unwrap();
        if let Ok(file) = std::fs::read(folder.join("returned/cells.odt")) {
            let mut got = found(&odt::read(&file).unwrap());
            // It writes the width of every column.
            for row in got[0]["rows"].as_array_mut().unwrap() {
                for cell in row.as_array_mut().unwrap() {
                    cell.as_object_mut().unwrap().remove("column");
                }
            }
            assert_eq!(got, want);
        }
    }
    // Written again, a document says the same thing in the same way.
    assert_eq!(
        plain(&document(doc.blocks.iter().map(Block::json).collect())),
        want
    );
}

#[test]
fn what_no_cell_can_say_is_refused() {
    let start = Document::new("Table", "", &mut Ids::new(SEED).unwrap());
    for more in [
        json!({"fill": "red"}),
        json!({"stand": "left"}),
        json!({"edges": "tt"}),
        json!({"edges": "x"}),
        json!({"item": "bullet5"}),
        json!({"item": "é"}),
    ] {
        let blocks = json!([table(
            json!([[cell(json!([["a"]]), more.clone())]]),
            json!({})
        )]);
        assert!(start.edited(&blocks, 1000).is_err(), "{more}");
    }
    for mark in ["para:", "para:bullet0", "para:text:left", "para:decimal1"] {
        let runs = json!([["a"], [BREAK, mark], ["b"]]);
        let blocks = json!([table(json!([[cell(runs, json!({}))]]), json!({}))]);
        assert!(start.edited(&blocks, 1000).is_err(), "{mark}");
    }
    // Outside a cell, or on a letter, a break is only a break.
    let doc = document(json!([
        {"id": common::fresh(), "kind": "paragraph",
         "runs": [["a"], [BREAK, "para:text"], ["b"]]},
        table(json!([[cell(json!([["a", "para:text"]]), json!({}))]]), json!({})),
    ]));
    assert!(!plain(&doc).to_string().contains("para:"));
    let blocks =
        json!([{"id": common::fresh(), "kind": "paragraph", "fill": "#ff0000", "runs": []}]);
    assert!(start.edited(&blocks, 1000).is_err());
}

/// Paragraphs that come, go and change their list, in both kinds of copies.
#[test]
fn tracked_cells_go_back_and_forth() {
    let mut seed = 11u64;
    let mut random = move |n: usize| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    let kinds = [
        "",
        "para:text",
        "para:bullet1",
        "para:number1",
        "para:letter2",
        "para:text:end",
    ];
    let mut make = |part: &mut Vec<(usize, usize)>, edits: usize| {
        for _ in 0..edits {
            let at = random(part.len() + 1);
            match random(3) {
                0 if part.len() > at => drop(part.remove(at)),
                1 if part.len() > at => part[at] = (random(6), random(50)),
                _ => part.insert(at, (random(6), random(50))),
            }
        }
        part.clone()
    };
    let runs = |parts: &[(usize, usize)]| -> Value {
        let mut out = Vec::new();
        for (i, (kind, n)) in parts.iter().enumerate() {
            if i > 0 {
                out.push(match kinds[*kind] {
                    "" => json!([BREAK]),
                    kind => json!([BREAK, kind]),
                });
            }
            out.push(json!([format!("délai de {n} jours")]));
        }
        json!(out)
    };
    let stamp = || Stamp {
        who: "Zoé".into(),
        date: "2026-12-28T10:00:00Z".into(),
    };
    for round in 0..150 {
        let mut parts = Vec::new();
        let old = [make(&mut parts, 4), make(&mut parts, 1)];
        let new = [make(&mut parts, 2), make(&mut parts, 3)];
        let ids = [common::fresh(), common::fresh(), common::fresh()];
        let doc = |all: &[Vec<(usize, usize)>; 2]| {
            let mut row: Vec<_> = all.iter().map(|p| cell(runs(p), json!({}))).collect();
            for (cell, id) in row.iter_mut().zip(&ids) {
                cell["id"] = json!(id);
            }
            let mut own = table(json!([row]), json!({}));
            own["id"] = json!(ids[2]);
            document(json!([own]))
        };
        let (old, new) = (doc(&old), doc(&new));
        let page = Page::default();
        let word = export::tracked(&old.blocks, &new.blocks, &page, stamp(), &[]);
        let word = word.unwrap_or_else(|e| panic!("{round}: {e:?}"));
        let writer = odt::write(&new.blocks, &page, &[], Some((&old.blocks, &stamp())));
        let writer = writer.unwrap_or_else(|e| panic!("{round}: {e:?}"));
        assert_eq!(word.is_some(), writer.is_some());
        let read = [word.map(|f| docx::read(&f)), writer.map(|f| odt::read(&f))];
        for word in read.into_iter().flatten() {
            assert_eq!(found(&word.unwrap()), plain(&new), "{round}");
        }
    }
}

#[test]
fn an_edited_line_goes_on_with_its_list() {
    let doc = document(json!([table(
        json!([[cell(
            json!([["one"], [BREAK, "para:number1"], ["two"]]),
            json!({"item": "number1"})
        )]]),
        json!({})
    )]));
    let own: &Block = &doc.blocks[0].rows[0][0];
    let new = own.carry("one\u{2028}two\u{2028}three");
    assert_eq!(new.paragraphs().len(), 3);
    assert_eq!(new.paragraphs()[2].item, own.layout.item);
    // A cell without paragraphs keeps simple lines.
    let bare = Block::new(
        String::new(),
        docgit_core::document::Style::cell(false),
        "a",
    );
    assert_eq!(bare.carry("a\u{2028}b").paragraphs().len(), 1);
}

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

fn word(content: &str) -> Word {
    let doc = document(json!([{"id": common::fresh(), "kind": "paragraph", "runs": []}]));
    let file = export::clean(&doc.blocks, &doc.page).unwrap();
    let file = common::edited(&file, "word/document.xml", |_| {
        format!(r#"<w:document xmlns:w="{W}"><w:body>{content}</w:body></w:document>"#)
    });
    docx::read(&file).unwrap()
}

#[test]
fn the_lines_of_a_word_table_are_those_of_its_cells() {
    let tc = |look: &str| format!("<w:tc><w:tcPr>{look}</w:tcPr><w:p/></w:tc>");
    let side = |name: &str, val: &str| format!(r#"<w:{name} w:val="{val}"/>"#);
    let own = |all: &str| format!("<w:tcBorders>{all}</w:tcBorders>");
    let read = |table: &str, a: &str, b: &str| {
        let xml = format!(
            "<w:tbl><w:tblPr>{table}</w:tblPr><w:tr>{}{}</w:tr></w:tbl>",
            tc(a),
            tc(b)
        );
        let all = found(&word(&xml));
        let row = &all[0]["rows"][0];
        json!([all[0]["bare"], row[0]["edges"], row[1]["edges"]])
    };
    // Two cells that touch share a line, whichever of them has it.
    let right = own(&side("right", "single"));
    assert_eq!(read("", &right, ""), json!([true, "r", "l"]));
    let left = own(&side("start", "single"));
    assert_eq!(read("", "", &left), json!([true, "r", "l"]));
    // A table with lines around it only.
    let sides = ["top", "left", "bottom", "right"].map(|n| side(n, "single"));
    let around = format!("<w:tblBorders>{}</w:tblBorders>", sides.concat());
    assert_eq!(read(&around, "", ""), json!([null, "tbl", "trb"]));
    // A cell that takes one away.
    let grid = r#"<w:tblStyle w:val="Grid"/>"#;
    assert_eq!(read(grid, "", ""), json!([null, null, null]));
    assert_eq!(
        read(grid, &own(&side("top", "nil")), ""),
        json!([null, "rbl", null])
    );
}

#[test]
fn the_pages_show_colours_lines_and_places() {
    let row = |stand: &str| {
        json!([
            cell(
                json!([["Bas"]]),
                json!({"stand": stand, "fill": "#1f3864", "edges": "t"})
            ),
            cell(
                json!([
                    ["un"],
                    [BREAK, "para:number1"],
                    ["deux"],
                    [BREAK, "para:text"],
                    ["trois"]
                ]),
                json!({"item": "number1"})
            ),
        ])
    };
    let place = |stand: &str| {
        let doc = document(json!([table(json!([row(stand)]), json!({}))]));
        let pages = pages::layout(&doc);
        let items = &pages.sheets[0].items;
        let y = items.iter().find_map(|i| match i {
            Item::Text { text, y, color, .. } if text == "Bas" => Some((*y, *color)),
            _ => None,
        });
        let labels: Vec<_> = (items.iter())
            .filter_map(|i| match i {
                Item::Text { text, .. } if text.ends_with('.') => Some(text.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(labels, ["1.", "2."]);
        assert!(items.iter().any(|i| matches!(
            i,
            Item::Rect {
                color: 0x1f3864,
                ..
            }
        )));
        y.unwrap()
    };
    let (top, middle, bottom) = (place(""), place("middle"), place("bottom"));
    assert!(top.0 < middle.0 && middle.0 < bottom.0);
    assert!((middle.0 * 2.0 - top.0 - bottom.0).abs() < 1.0);
    // Dark cells have white words, unless they have a colour.
    assert_eq!(top.1, 0xffffff);
    // Capitals are shown, and only shown.
    let doc = document(full());
    let shown: String = (pages::layout(&doc).sheets[0].items.iter())
        .filter_map(|i| match i {
            Item::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(
        shown.contains("CONSEIL") && shown.contains("RÉPUBLIQUE"),
        "{shown}"
    );
    assert!(doc.blocks[1].text.contains("Conseil"));
}

#[test]
fn simple_formats_keep_the_numbers_of_a_cell() {
    let doc = document(json!([table(
        json!([[cell(
            json!([["un"], [BREAK, "para:number1"], ["deux"]]),
            json!({"item": "number1"})
        )]]),
        json!({})
    )]));
    let (file, _) = text::copy(&doc.blocks, &doc.page, false).unwrap();
    assert_eq!(String::from_utf8(file).unwrap(), "1. un 2. deux\n");
    text::copy(&doc.blocks, &doc.page, true).unwrap();
}

#[test]
fn what_a_word_document_loses_is_named() {
    let run = |look: &str| format!("<w:p><w:r><w:rPr>{look}</w:rPr><w:t>a</w:t></w:r></w:p>");
    let line =
        |look: &str| format!("<w:p><w:pPr>{look}</w:pPr><w:r><w:t>a</w:t><w:tab/></w:r></w:p>");
    let inside = |look: &str, more: &str| {
        format!("<w:tbl><w:tr><w:tc><w:tcPr>{look}</w:tcPr>{more}</w:tc></w:tr></w:tbl>")
    };
    for (xml, what) in [
        (run(r#"<w:spacing w:val="20"/>"#), "effects"),
        (run(r#"<w:u w:val="double"/>"#), "effects"),
        (run(r#"<w:shd w:val="clear" w:fill="FFEEDD"/>"#), "effects"),
        (run("<w:emboss/>"), "effects"),
        (
            line(r#"<w:pBdr><w:top w:val="single"/></w:pBdr>"#),
            "frames",
        ),
        (line(r#"<w:shd w:val="clear" w:fill="FFEEDD"/>"#), "frames"),
        (
            line(r#"<w:tabs><w:tab w:val="right" w:pos="9000"/></w:tabs>"#),
            "tabs",
        ),
        (line("<w:keepNext/>"), "flow"),
        (line("<w:keepLines/>"), "flow"),
        (
            r#"<w:bookmarkStart w:name="annexe"/>"#.to_owned() + &line(""),
            "bookmarks",
        ),
        (
            line("") + r#"<w:sectPr><w:cols w:num="2"/></w:sectPr>"#,
            "columns",
        ),
        (
            inside(
                r#"<w:tcBorders><w:top w:val="double"/></w:tcBorders>"#,
                &line(""),
            ),
            "cells",
        ),
        (inside("", &line(r#"<w:ind w:left="400"/>"#)), "cells"),
    ] {
        let read = word(&xml);
        assert!(read.found.contains(what), "{what}: {:?} {xml}", read.found);
    }
    // What says nothing more than usual is not a loss.
    for xml in [
        run(r#"<w:spacing w:val="0"/><w:u w:val="none"/><w:shd w:val="clear" w:fill="auto"/>"#),
        line(r#"<w:keepNext w:val="0"/><w:shd w:val="clear" w:fill="auto"/>"#),
        r#"<w:bookmarkStart w:name="_GoBack"/>"#.to_owned() + &line(""),
        "<w:p><w:pPr><w:tabs><w:tab w:val=\"left\" w:pos=\"400\"/></w:tabs></w:pPr><w:r><w:t>a</w:t></w:r></w:p>".into(),
    ] {
        let read = word(&xml);
        assert!(read.found.is_empty(), "{:?} {xml}", read.found);
    }
}

#[test]
fn what_a_writer_document_loses_is_named() {
    let doc = document(json!([
        {"id": common::fresh(), "kind": "paragraph", "align": "center", "runs": [["a\tb"]]},
        {"id": common::fresh(), "kind": "paragraph", "runs": [["b", "strong"]]},
        table(json!([[cell(json!([["c"]]), json!({}))]]), json!({})),
    ]));
    let file = odt::write(&doc.blocks, &doc.page, &[], None)
        .unwrap()
        .unwrap();
    assert!(odt::read(&file).unwrap().found.is_empty());
    let (para, words, cell) = (
        r#"<style:paragraph-properties fo:text-align="center""#,
        r#"<style:text-properties fo:font-weight="bold""#,
        r#"<style:table-cell-properties"#,
    );
    for (at, more, what) in [
        (para, r#" fo:border="0.5pt solid #000000""#, "frames"),
        (para, r##" fo:background-color="#ffeedd""##, "frames"),
        (para, r#" fo:keep-with-next="always""#, "flow"),
        (words, r#" fo:letter-spacing="1pt""#, "effects"),
        (words, r#" fo:text-shadow="1pt 1pt""#, "effects"),
        (words, r#" style:text-underline-style="wave""#, "effects"),
        (
            cell,
            r#" style:diagonal-tl-br="0.5pt solid #000000""#,
            "cells",
        ),
        (cell, r#" style:writing-mode="tb-rl""#, "cells"),
    ] {
        let file = common::edited(&file, "content.xml", |xml| {
            assert!(xml.contains(at), "{at}");
            xml.replace(at, &format!("{at}{more}"))
        });
        let read = odt::read(&file).unwrap();
        assert!(read.found.contains(what), "{what}: {:?}", read.found);
    }
    let bookmark = common::edited(&file, "content.xml", |xml| {
        xml.replace(
            "<text:tab/>",
            r#"<text:tab/><text:bookmark text:name="annexe"/>"#,
        )
    });
    assert!(odt::read(&bookmark).unwrap().found.contains("bookmarks"));
    let columns = common::edited(&file, "styles.xml", |xml| {
        let to = r#"<style:columns fo:column-count="2"/></style:page-layout-properties>"#;
        let at = xml.find("<style:page-layout-properties").unwrap();
        let end = at + xml[at..].find("/>").unwrap();
        format!("{}>{to}{}", &xml[..end], &xml[end + 2..])
    });
    assert!(odt::read(&columns).unwrap().found.contains("columns"));
}
