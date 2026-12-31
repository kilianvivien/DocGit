//! The document cut into pages, and the PDF drawn from them.
use docgit_core::{
    document::{Document, Ids, Page},
    formats::{docx, export, markdown, pdf},
    pages::{Pages, layout},
    project::Project,
    store::Memory,
};
use serde_json::{Value, json};
mod common;

const SEED: &str = "0123456789abcdef0123456789abcdef";

fn document(blocks: Value, page: Page) -> Document {
    let start = Document::new("Accord d’été", "", &mut Ids::new(SEED).unwrap());
    let mut doc = start.edited(&blocks, 10_000_000).unwrap();
    doc.page = page;
    doc
}
fn block(kind: &str, runs: Value) -> Value {
    json!({"id": common::fresh(), "kind": kind, "runs": runs})
}
fn with(mut block: Value, more: Value) -> Value {
    for (key, value) in more.as_object().unwrap() {
        block[key] = value.clone();
    }
    block
}
fn p(text: &str) -> Value {
    block("paragraph", json!([[text]]))
}
/// The words of a page, item by item.
fn words(pages: &Pages, at: usize) -> Vec<String> {
    let pages = pages.json();
    let items = pages["pages"][at]["items"].as_array().unwrap();
    let texts = items.iter().filter_map(|i| i[5].as_str());
    texts.map(str::to_owned).collect()
}
/// Every kind of block, over several pages.
fn sample() -> Document {
    let long = "Les parties conviennent que le présent accord s’applique aux services décrits à l’annexe, sous réserve des conditions énoncées ci-après et de leurs modifications écrites. ".repeat(4);
    let cell = |text: &str, header: bool| {
        let cell = block("cell", json!([[text]]));
        if header {
            with(cell, json!({"header": true}))
        } else {
            cell
        }
    };
    let mut rows = vec![json!([
        cell("Lot", true),
        cell("Date", true),
        cell("Montant", true)
    ])];
    for i in 1..40 {
        rows.push(json!([
            cell(&format!("Lot {i}"), false),
            cell("12 mars 2027", false),
            with(cell("1 250 €", false), json!({"align": "end"}))
        ]));
    }
    let note = block(
        "note",
        json!([["Sauf en été, "], ["sur demande", "em"], ["."]]),
    );
    let mut blocks = vec![
        with(
            block("heading", json!([["Accord cadre"]])),
            json!({"level": 1, "align": "center"}),
        ),
        with(
            block("heading", json!([["Objet"]])),
            json!({"level": 2, "numbered": true}),
        ),
        with(p(&long), json!({"align": "justify"})),
        block(
            "paragraph",
            json!([["Voir "], ["le site", "link:https://example.org/a(b)"], [", en "], ["gras", "strong"], [", "], ["surligné", "highlight:yellow"], [", "], ["rouge", "color:#c00000"], [", m"], ["2", "super"], [", H"], ["2", "sub"], ["O, "], ["barré", "strike"], [" et "], ["grand", "size:40"], {"note": note}, ["."]]),
        ),
        with(
            block("item", json!([["Premier point"]])),
            json!({"level": 1}),
        ),
        with(block("item", json!([["Sous-point"]])), json!({"level": 2})),
        with(
            block("item", json!([["Un"]])),
            json!({"level": 1, "ordered": true}),
        ),
        with(
            block("item", json!([[long]])),
            json!({"level": 1, "ordered": true}),
        ),
        block("quote", json!([["Nul n’est censé ignorer la loi."]])),
        json!({"id": common::fresh(), "kind": "table", "rows": rows}),
        with(
            block("heading", json!([["Durée"]])),
            json!({"level": 2, "numbered": true}),
        ),
    ];
    blocks.extend((0..12).map(|_| p(&long)));
    let page = Page {
        header: ["Accord cadre".into(), String::new(), "Confidentiel".into()],
        footer: [String::new(), "Page {page} / {pages}".into(), String::new()],
        cover: true,
        ..Page::default()
    };
    document(json!(blocks), page)
}

#[test]
fn a_document_becomes_pages() {
    let doc = sample();
    let mut pages = layout(&doc);
    let file = pdf::write(&mut pages, &doc.title).unwrap();
    assert!(String::from_utf8_lossy(&file).contains("/StructTreeRoot"));
    if let Some(to) = std::env::var_os("DOCGIT_PDF") {
        std::fs::write(&to, &file).unwrap();
        // The same document for Word and Writer.
        let word = export::clean(&doc.blocks, &doc.page).unwrap();
        std::fs::write(std::path::Path::new(&to).with_extension("docx"), word).unwrap();
    }
    let count = pages.sheets.len();
    assert!(words(&pages, 0).iter().all(|w| w != "Confidentiel"));
    for at in 1..count {
        let words = words(&pages, at);
        assert!(words.contains(&"Confidentiel".to_owned()));
        assert!(words.contains(&format!("Page {} / {count}", at + 1)));
    }
}

fn stamp(mut request: Value, time: i64) -> Value {
    request["who"] = json!("Zoé");
    request["time"] = json!(time);
    request["seed"] = json!(format!("{time:032x}"));
    request
}
/// A state names it only when it is not the usual one.
fn setup(state: &Value) -> Value {
    match &state["page"] {
        Value::Null => Page::default().json(),
        page => page.clone(),
    }
}
struct Desk(Project<Memory>, i64);
impl Desk {
    fn new() -> Self {
        let first = json!({"title": "Plan", "message": "First", "text": "One\nTwo"});
        Self(
            Project::create(Memory::default(), &stamp(first, 1_700_000_000)).unwrap(),
            1_700_000_000,
        )
    }
    fn ask(&mut self, request: Value) -> Value {
        self.1 += 60;
        self.0.run(&stamp(request, self.1))
    }
    fn run(&mut self, request: Value) -> Value {
        let answer = self.ask(request.clone());
        assert!(answer["error"].is_null(), "{request}: {answer}");
        answer
    }
    /// Change one part of the page setup.
    fn page(&mut self, branch: &str, part: &str, value: Value) -> Value {
        let state = self.run(json!({"do": "state", "branch": branch}));
        let page = with(setup(&state), json!({part: value}));
        self.run(json!({"do": "page", "branch": branch, "page": page}))
    }
    fn commit(&mut self, branch: &str) -> Value {
        self.run(json!({"do": "prepare", "branch": branch}));
        self.run(json!({"do": "commit", "branch": branch, "message": "Edit"}))
    }
    fn merge(&mut self) -> Value {
        let head = self.run(json!({"do": "state"}))["history"][0]["id"].clone();
        let request =
            json!({"do": "negotiate", "mode": "merge", "head": head, "sources": ["other"]});
        self.run(request)
    }
}

#[test]
fn the_page_setup_is_a_part_of_each_version() {
    let mut desk = Desk::new();
    let usual = setup(&desk.run(json!({"do": "state"})));
    assert_eq!(usual, Page::default().json());
    let state = desk.page("main", "footer", json!(["", "Page {page}", ""]));
    assert_eq!(state["uncommitted"], true);
    assert_eq!(state["changes"][0]["page"]["was"], usual);
    // Typing keeps it.
    let doc = json!([p("Another text")]);
    desk.run(json!({"do": "save", "doc": doc}));
    let first = desk.run(json!({"do": "state"}))["history"][0]["id"].clone();
    let state = desk.commit("main");
    assert_eq!(state["page"]["footer"][1], "Page {page}");
    let state = desk.run(json!({"do": "restore", "commit": first}));
    assert!(state["page"].is_null());
    for wrong in [
        json!({"margins": [9000, 1000, 9000, 1000]}),
        json!({"paper": "stone"}),
        json!({"header": ["a\nb", "", ""]}),
    ] {
        let page = with(usual.clone(), wrong);
        assert_eq!(
            desk.ask(json!({"do": "page", "page": page}))["error"],
            "unsupported"
        );
    }
}

#[test]
fn the_page_setup_can_be_left_out_of_a_commit() {
    let mut desk = Desk::new();
    let old = desk.run(json!({"do": "state"}));
    desk.page("main", "landscape", json!(true));
    let mut doc = old["doc"].clone();
    doc[0]["runs"] = json!([["One more"]]);
    desk.run(json!({"do": "save", "doc": doc}));
    let ready = desk.run(json!({"do": "prepare", "select": true}));
    let state = desk.run(
        json!({"do": "commit", "message": "Text", "head": ready["head"], "exclude": ["page"]}),
    );
    let head = state["history"][0]["id"].clone();
    let kept = desk.run(json!({"do": "pages", "commit": head}));
    assert_eq!(kept["page"]["landscape"], false);
    // It is still there to commit.
    assert_eq!(state["page"]["landscape"], true);
    assert_eq!(state["changes"].as_array().unwrap().len(), 1);
}

#[test]
fn two_page_setups_are_joined_or_reported() {
    for (theirs, clash) in [
        (json!(["", "", "Draft"]), false),
        (json!(["Plan", "", ""]), true),
    ] {
        let mut desk = Desk::new();
        desk.run(json!({"do": "branch", "name": "other"}));
        let part = if clash { "footer" } else { "header" };
        desk.page("other", part, theirs.clone());
        desk.commit("other");
        desk.page("main", "footer", json!(["", "{page}", ""]));
        desk.commit("main");
        let preview = desk.merge();
        assert_eq!(preview["pageClash"] == true, clash);
        let token = preview["token"].clone();
        let state = desk.run(json!({"do": "finish", "token": token, "message": "Join"}));
        // Where both changed the same part, the branch that takes the other in keeps its own.
        assert_eq!(state["page"]["footer"], json!(["", "{page}", ""]));
        let header = if clash { json!(["", "", ""]) } else { theirs };
        assert_eq!(state["page"]["header"], header);
    }
}

#[test]
fn word_keeps_the_page_setup() {
    let mut page = sample().page;
    page.letter = true;
    page.landscape = true;
    page.margins = [900, 1000, 1100, 1200];
    page.header[0] = "A & B, {page} of {pages}, {pagex}".into();
    let file = export::clean(
        &[docgit_core::document::Block::new(
            String::new(),
            docgit_core::document::Style::Paragraph,
            "Text",
        )],
        &page,
    );
    let word = docx::read(&file.unwrap()).unwrap();
    assert_eq!(word.page, page);
    assert!(word.found.is_empty(), "{:?}", word.found);
}

#[test]
fn a_page_ends_where_it_should() {
    // A long footnote goes on with the next page, and a heading stays with its text.
    let long = "Une note qui prend beaucoup de place. ".repeat(260);
    let mut blocks: Vec<_> = (0..30).map(|i| p(&format!("Ligne {i}"))).collect();
    let note = block("note", json!([[long]]));
    blocks.push(block(
        "paragraph",
        json!([["Avec une note"], {"note": note}]),
    ));
    blocks.push(with(p("Ailleurs"), json!({"page": true})));
    let pages = layout(&document(json!(blocks), Page::default()));
    assert!(pages.sheets.len() >= 3);
    let last = words(&pages, pages.sheets.len() - 1).join(" ");
    assert!(
        last.contains("Ailleurs") || last.contains("place."),
        "{last}"
    );
    let all: String = (0..pages.sheets.len())
        .flat_map(|i| words(&pages, i))
        .collect();
    assert_eq!(all.matches("beaucoup").count(), 260);

    for count in 20..60 {
        let mut blocks: Vec<_> = (0..count).map(|i| p(&format!("Ligne {i}"))).collect();
        blocks.push(with(
            block("heading", json!([["Titre"]])),
            json!({"level": 1}),
        ));
        blocks.push(p("Suite"));
        let pages = layout(&document(json!(blocks), Page::default()));
        let place = |word: &str| {
            (0..pages.sheets.len()).find(|i| words(&pages, *i).contains(&word.to_owned()))
        };
        assert_eq!(place("Titre"), place("Suite"), "{count}");
    }
}

#[test]
fn hard_cases_still_make_pages() {
    let word = "x".repeat(4000);
    let row = json!([
        block("cell", json!([["mot ".repeat(3000)]])),
        block("cell", json!([[word]]))
    ]);
    let table = json!({"id": common::fresh(), "kind": "table", "rows": [row]});
    let doc = document(
        json!([p(""), p(&word), table, p("漢字 e\u{301}")]),
        Page::default(),
    );
    let mut pages = layout(&doc);
    let shown = pages.json();
    assert_eq!(shown["missing"], "字漢");
    let edge = pages.width - 70.0;
    for sheet in shown["pages"].as_array().unwrap() {
        for item in sheet["items"].as_array().unwrap() {
            let width = if item.as_array().unwrap().len() == 7 {
                &item[6]
            } else {
                &item[2]
            };
            assert!(item[0].as_f64().unwrap() + width.as_f64().unwrap() <= f64::from(edge) + 1.0);
        }
    }
    let first = pdf::write(&mut pages, "x").unwrap();
    assert_eq!(Some(first), pdf::write(&mut layout(&doc), "x"));
}

fn head(text: &str, level: u64, more: Value) -> Value {
    with(
        with(block("heading", json!([[text]])), json!({"level": level})),
        more,
    )
}
fn item(text: &str, level: u64, more: Value) -> Value {
    with(
        with(block("item", json!([[text]])), json!({"level": level})),
        more,
    )
}
fn cells(rows: Value) -> Value {
    let row = |row: &Value| -> Value {
        let cell = |cell: &Value| match cell.as_str() {
            Some("<") => with(block("cell", json!([])), json!({"join": "left"})),
            Some("^") => with(block("cell", json!([])), json!({"join": "up"})),
            text => block("cell", json!([[text.unwrap()]])),
        };
        row.as_array().unwrap().iter().map(cell).collect()
    };
    let rows: Value = rows.as_array().unwrap().iter().map(row).collect();
    json!({"id": common::fresh(), "kind": "table", "rows": rows})
}
fn contents() -> Value {
    json!({"id": common::fresh(), "kind": "contents", "runs": []})
}

/// A Word file as someone else could write it, with these lists.
fn package(body: &str, lists: &str) -> Vec<u8> {
    use std::io::Write;
    let w = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main""#;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let link = |kind: &str, to: &str| {
        format!(
            r#"<Relationships><Relationship Id="a" Type="x/{kind}" Target="{to}"/></Relationships>"#
        )
    };
    for (name, text) in [
        ("_rels/.rels", link("officeDocument", "word/document.xml")),
        (
            "word/_rels/document.xml.rels",
            link("numbering", "numbering.xml"),
        ),
        (
            "word/numbering.xml",
            format!("<w:numbering {w}>{lists}</w:numbering>"),
        ),
        (
            "word/document.xml",
            format!("<w:document {w}><w:body>{body}</w:body></w:document>"),
        ),
    ] {
        let how = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        zip.start_file(name, how).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// What a contract needs, in one document.
fn contract() -> Document {
    let clause = json!({"ordered": true, "form": "decimal"});
    let letter = json!({"ordered": true, "form": "letter"});
    let blocks = json!([
        head("Marché", 1, json!({"align": "center"})),
        contents(),
        head("Objet", 2, json!({"numbered": true})),
        item("Le présent marché…", 1, clause.clone()),
        p("Un texte entre deux clauses."),
        item("Il comprend :", 1, clause.clone()),
        item("la fourniture ;", 2, letter.clone()),
        item("la pose.", 2, letter.clone()),
        item("Il exclut le reste.", 1, clause.clone()),
        item("Sauf accord.", 2, clause.clone()),
        head("Durée", 2, json!({"numbered": true, "page": true})),
        item("Un an.", 1, clause.clone()),
        item("premier", 1, json!({"ordered": true})),
        item("second", 1, json!({"ordered": true})),
        p("Fin de la liste."),
        item("de nouveau un", 1, json!({"ordered": true})),
        item("i", 2, json!({"ordered": true, "form": "roman"})),
        item("deux", 1, json!({"ordered": true})),
        with(
            p("Un alinéa plus espacé, en retrait."),
            json!({"indent": 720, "first": 360, "before": 0, "after": 240, "line": 480}),
        ),
        with(
            p("Un retrait négatif"),
            json!({"indent": 720, "first": -720})
        ),
        block(
            "paragraph",
            json!([
                ["En "],
                ["Arial", "font:Arial"],
                [" ou "],
                ["let x", "code"],
                [" ou "],
                ["Marianne", "font:Marianne", "strong"]
            ])
        ),
        cells(json!([
            ["Lot", "Prix", "<"],
            ["Travaux", "HT", "TTC"],
            ["^", "<", "2"],
            ["^", "3", "4"]
        ])),
        with(
            cells(json!([
                ["Pour la ville", "Pour l’entreprise"],
                ["Nom :", "Nom :"]
            ])),
            json!({"bare": true})
        ),
        p(""),
    ]);
    let page = Page {
        font: "Calibri".into(),
        text: 24,
        ..Page::default()
    };
    document(blocks, page)
}

#[test]
fn a_contract_has_its_numbers_and_contents() {
    let doc = contract();
    let mut pages = layout(&doc);
    let all: Vec<String> = (0..pages.sheets.len())
        .flat_map(|at| words(&pages, at))
        .collect();
    let text = all.join(" ");
    let mut from = 0;
    for part in [
        "Marché",
        "Article 1 · Objet",
        ". .",
        "Article 2 · Durée",
        "Article 1",
        "Objet",
        "1.1",
        "Un texte",
        "1.2",
        "a)",
        "b)",
        "1.3",
        "1.3.1",
        "Article 2",
        "Durée",
        "2.1",
        "1.",
        "2.",
        "1.",
        "i)",
        "2.",
    ] {
        let at = text[from..].find(part);
        from += at.unwrap_or_else(|| panic!("{part} after {}", &text[..from])) + part.len();
    }
    // Each entry has the page of its heading.
    assert_eq!(
        words(&pages, 0).iter().rev().take(3).collect::<Vec<_>>(),
        ["2", "1", "1"]
    );
    // Two fonts are not here, and the screen can say so.
    assert_eq!(pages.json()["absent"], json!(["Calibri", "Marianne"]));
    let file = pdf::write(&mut pages, "Marché").unwrap();
    if let Some(to) = std::env::var_os("DOCGIT_PDF") {
        let to = std::path::Path::new(&to).with_file_name("contract.pdf");
        std::fs::write(&to, &file).unwrap();
        let word = export::clean(&doc.blocks, &doc.page).unwrap();
        std::fs::write(to.with_extension("docx"), word).unwrap();
    }
}

#[test]
fn word_keeps_numbers_spacing_fonts_and_joined_cells() {
    let doc = contract();
    // Writing reads the copy again and refuses one that lost something.
    let file = export::clean(&doc.blocks, &doc.page).unwrap();
    let word = docx::read(&file).unwrap();
    assert!(word.found.is_empty(), "{:?}", word.found);
    assert_eq!(word.page, doc.page);

    // What Word itself writes, and what is told when it cannot be kept.
    let list = |levels: &str| {
        format!(
            r#"<w:abstractNum w:abstractNumId="4">{levels}</w:abstractNum><w:num w:numId="7"><w:abstractNumId w:val="4"/></w:num><w:num w:numId="8"><w:abstractNumId w:val="4"/><w:lvlOverride w:ilvl="0"><w:startOverride w:val="1"/></w:lvlOverride></w:num>"#
        )
    };
    let level = |i: u8, kind: &str, words: &str| {
        format!(
            r#"<w:lvl w:ilvl="{i}"><w:start w:val="1"/><w:numFmt w:val="{kind}"/><w:lvlText w:val="{words}"/></w:lvl>"#
        )
    };
    let at = |id: u8, i: u8| {
        format!(
            r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="{i}"/><w:numId w:val="{id}"/></w:numPr></w:pPr><w:r><w:t>x</w:t></w:r></w:p>"#
        )
    };
    let plain = "<w:p><w:r><w:t>y</w:t></w:r></w:p>";
    let read = |levels: String, body: String| {
        let file = package(&body, &list(&levels));
        let word = docx::read(&file).unwrap();
        let forms: Vec<_> = (word.blocks.iter())
            .map(|b| (b.json()["level"].clone(), b.json()["form"].clone()))
            .collect();
        (forms, word.found.contains("numbering"))
    };
    let clauses = || level(0, "decimal", "%1.") + &level(1, "decimal", "%1.%2");
    let (forms, told) = read(clauses(), at(7, 0) + &at(7, 1) + &at(7, 1));
    assert_eq!(forms[2], (json!(2), json!("decimal")));
    assert!(!told);
    // After another text, this is 1.1 in Word and 1 here.
    assert!(read(clauses(), at(7, 0) + plain + &at(7, 1)).1);
    // A list that goes on after another text cannot be kept, and one that starts again can.
    let simple = || level(0, "decimal", "%1.");
    assert!(read(simple(), at(7, 0) + plain + &at(7, 0)).1);
    assert!(!read(simple(), at(7, 0) + plain + &at(8, 0)).1);
    assert!(read(level(0, "upperLetter", "%1."), at(7, 0)).1);
    assert!(!read(level(0, "lowerLetter", "%1)"), at(7, 0)).1);
}

#[test]
fn joined_cells_that_do_not_fit_stand_alone() {
    // A cell joined to nothing, a square with a hole, and one that has a text.
    for rows in [
        json!([["<", "a"], ["b", "c"]]),
        json!([["^", "<"], ["^", "x"]]),
        json!([["a", "<", "<"], ["^", "b", "<"]]),
    ] {
        let doc = document(json!([cells(rows), p("")]), Page::default());
        let table = &doc.blocks[0];
        let covered: usize = (table.grid().iter().flatten().flatten())
            .map(|(w, h)| w * h)
            .sum();
        assert_eq!(covered, table.rows.len() * table.rows[0].len());
        assert_eq!(table.tidy().tidy(), table.tidy());
        assert!(export::clean(&doc.blocks, &doc.page).is_ok());
        layout(&doc);
    }
}

#[test]
fn a_cell_over_rows_keeps_all_its_lines() {
    let long = "mot ".repeat(120);
    let doc = document(
        json!([
            cells(json!([["a", long], ["b", "^"], ["c", "d"]])),
            p("fin")
        ]),
        Page::default(),
    );
    let all = words(&layout(&doc), 0).join(" ");
    assert_eq!(all.matches("mot").count(), 120);
}

#[test]
fn odd_layouts_are_refused() {
    let start = Document::new("x", "", &mut Ids::new(SEED).unwrap());
    for block in [
        with(p("x"), json!({"form": "letter"})),
        with(p("x"), json!({"indent": 100, "first": -200})),
        with(p("x"), json!({"line": 10})),
        with(p("x"), json!({"indent": -5})),
        with(item("x", 1, json!({})), json!({"form": "letter"})),
        with(contents(), json!({"runs": [["words"]]})),
        block("paragraph", json!([["x", "font:a\"b"]])),
        block("paragraph", json!([["x", "font:"]])),
        block("paragraph", json!([["x", "font:A", "font:B"]])),
    ] {
        assert!(start.edited(&json!([block]), 1000).is_err(), "{block}");
    }
}

#[test]
fn unequal_columns_survive_word_and_reopening() {
    let mut table = cells(json!([["one", "two"], ["a", "b"]]));
    for row in table["rows"].as_array_mut().unwrap() {
        row[0]["column"] = json!(1800);
        row[1]["column"] = json!(3600);
    }
    let doc = document(json!([table]), Page::default());
    let file = export::clean(&doc.blocks, &doc.page).unwrap();
    let word = docx::read(&file).unwrap();
    assert_eq!(word.blocks[0].rows[1][1].layout.column, Some(3600));
    assert_eq!(Document::read(&doc.files()).unwrap().json(), doc.json());
}

/// The parts of a PDF as a screen reader meets them, such as `Document(H1 P)`.
fn parts(file: &[u8]) -> String {
    let text = String::from_utf8_lossy(file);
    let mut all = std::collections::BTreeMap::new();
    for object in text
        .split(" 0 obj\n<</Type/StructElem/S/")
        .skip(1)
        .zip(text.split(" 0 obj\n<</Type/StructElem/S/"))
    {
        let id = object.1.rsplit('\n').next().unwrap().to_owned();
        let body = object.0.split("endobj").next().unwrap();
        let role = body.split('/').next().unwrap().to_owned();
        let kids = body.split("/K[").nth(1).unwrap().split(']').next().unwrap();
        // Pieces of the page and areas of links are in brackets of their own.
        let kids: Vec<_> = (kids.split("<<"))
            .map(|k| k.split_once(">>").map_or(k, |(_, after)| after))
            .flat_map(|k| k.split(" 0 R"))
            .map(|k| k.trim().to_owned())
            .filter(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()))
            .collect();
        all.insert(id, (role, kids));
    }
    fn show(all: &std::collections::BTreeMap<String, (String, Vec<String>)>, id: &str) -> String {
        let (role, kids) = &all[id];
        let kids: Vec<_> = kids.iter().map(|k| show(all, k)).collect();
        match kids.is_empty() {
            true => role.clone(),
            false => format!("{role}({})", kids.join(" ")),
        }
    }
    let root = all.iter().find(|(_, (role, _))| role == "Document");
    show(&all, root.unwrap().0)
}

#[test]
fn a_pdf_says_what_each_part_is() {
    let source = "# Ferry\n\nOne line.\n\n- first\n    - inside\n- second\n\n1. alone\n\n> said\n\n| Port | Time |\n|---|---|\n| Marel | |\n\nEnd.\n";
    let word = markdown::read(source.as_bytes()).unwrap();
    let mut doc = document(json!([p("x")]), Page::default());
    doc.blocks = word.blocks;
    let note = block("note", json!([["A note"]]));
    let last = block("paragraph", json!([["With a note"], {"note": note}]));
    doc.blocks
        .extend(document(json!([last]), Page::default()).blocks);
    let file = pdf::write(&mut layout(&doc), "x").unwrap();
    if let Some(to) = std::env::var_os("DOCGIT_TAGS") {
        std::fs::write(to, &file).unwrap();
    }
    assert_eq!(
        parts(&file),
        "Document(H1 P \
         L(LI(Lbl LBody(L(LI(Lbl LBody)))) LI(Lbl LBody)) L(LI(Lbl LBody)) \
         BlockQuote(P) Table(TR(TH TH) TR(TD TD)) P P(Note(Lbl)))"
    );
}

#[test]
fn titles_that_come_again_are_read_once() {
    let mut source = String::from("| Port | Time |\n|---|---|\n");
    for i in 0..90 {
        source += &format!("| Marel {i} | Noon |\n");
    }
    let mut doc = document(json!([p("x")]), Page::default());
    doc.blocks = markdown::read(source.as_bytes()).unwrap().blocks;
    let pages = layout(&doc);
    assert!(pages.sheets.len() > 1);
    let shown = (0..pages.sheets.len()).filter(|i| words(&pages, *i).contains(&"Port".to_owned()));
    assert_eq!(shown.count(), pages.sheets.len());
    let read = (pages.sheets.iter().flat_map(|s| &s.items)).filter(|item| {
        matches!(item, docgit_core::pages::Item::Text { text, tag, .. }
            if text == "Port" && tag.part == docgit_core::pages::Part::Text)
    });
    assert_eq!(read.count(), 1);
}

#[test]
fn a_table_is_closed_where_a_page_cuts_it() {
    let table = |rows: usize, more: Value| {
        let rows: Vec<_> = (0..rows).map(|n| json!([n.to_string(), "Row"])).collect();
        with(cells(json!(rows)), more)
    };
    // Lines over the whole width, by page.
    let across = |table: Value| -> Vec<Vec<f64>> {
        let pages = layout(&document(json!([table, p("End")]), Page::default())).json();
        let all = pages["pages"].as_array().unwrap().iter();
        all.map(|page| {
            let items = page["items"].as_array().unwrap().iter();
            items
                .filter(|i| i.as_array().unwrap().len() == 5 && i[2].as_f64().unwrap() > 400.0)
                .map(|i| i[1].as_f64().unwrap())
                .collect()
        })
        .collect()
    };
    let found = across(table(60, json!({})));
    assert_eq!(found.len(), 2);
    // One under the first part, one over the rest, at the top margin.
    assert!(found[0].len() == 1 && found[0][0] > 700.0, "{found:?}");
    assert!(found[1].len() == 1 && found[1][0] < 72.0, "{found:?}");
    assert_eq!(across(table(5, json!({}))), [vec![0.0; 0]]);
    let bare = across(table(60, json!({"bare": true})));
    assert!(bare.iter().all(Vec::is_empty), "{bare:?}");
}

#[test]
fn pdf_language_uses_only_the_chosen_values() {
    for language in ["fr", "en", "untrusted"] {
        let file = pdf::write_language(&mut layout(&contract()), "Test", language).unwrap();
        let data = String::from_utf8_lossy(&file);
        assert_eq!(
            data.contains(&format!("/Lang({language})")),
            language != "untrusted"
        );
    }
}

#[test]
fn a_link_is_read_with_its_words() {
    let to = |words: &str| json!([words, "link:https://example.com/a"]);
    let long = "a long link that goes on over more than one line of the page ".repeat(4);
    let note = block("note", json!([["See "], to("the site")]));
    let mut doc = document(
        json!([
            block(
                "paragraph",
                json!([
                    ["Read "],
                    to("the "),
                    ["terms", "link:https://example.com/a", "strong"],
                    [" or "],
                    to("ask"),
                    ["."]
                ])
            ),
            with(
                block("paragraph", json!([to(&long)])),
                json!({"align": "justify"})
            ),
            cells(json!([["Port", "Time"]])),
            block("paragraph", json!([["With a note"], {"note": note}])),
        ]),
        Page {
            header: ["https://example.com".into(), String::new(), String::new()],
            ..Page::default()
        },
    );
    let mut heading = document(
        json!([head("Ferry", 1, json!({})), contents()]),
        Page::default(),
    );
    doc.blocks.append(&mut heading.blocks);
    let file = pdf::write(&mut layout(&doc), "x").unwrap();
    if let Some(to) = std::env::var_os("DOCGIT_LINKS") {
        std::fs::write(to, &file).unwrap();
    }
    // Two words in two looks are one link, and so are the lines of a long one.
    assert_eq!(
        parts(&file),
        "Document(P(Link Link) P(Link) Table(TR(TD TD)) P(Note(Lbl Link)) H1 TOC(TOCI(Link)))"
    );
    // Each area leads to its part, and that part names the area.
    let text = String::from_utf8_lossy(&file);
    let objects: std::collections::BTreeMap<&str, &str> = (text.split("endobj\n"))
        .filter_map(|o| o.split_once(" 0 obj\n"))
        .map(|(id, body)| (id.rsplit('\n').next().unwrap(), body))
        .collect();
    let numbers = text.split("/ParentTree<</Nums[").nth(1).unwrap();
    let mut areas = 0;
    for (id, body) in &objects {
        let Some((_, key)) = body.split_once("/StructParent ") else {
            continue;
        };
        areas += 1;
        let key = key.split('/').next().unwrap();
        let lead = numbers.split_once(&format!(" {key} ")).unwrap().1;
        let part = objects[lead.split(' ').next().unwrap()];
        assert!(part.contains("/StructElem/S/Link"), "{part}");
        assert!(part.contains(&format!("/Obj {id} 0 R")), "{id} {part}");
    }
    // One for each line of a link, not for each word of a justified one.
    let words = long.split(' ').count();
    assert!(areas > 5 && areas < words / 3, "{areas}");
}

#[test]
fn a_paragraph_in_the_other_language_says_so() {
    let p = |text: &str| block("paragraph", json!([[text]]));
    let english = "The text of the note is in the annex, and that is all.";
    let french = "La suite est dans le texte de la note, et dans les annexes.";
    let doc = document(
        json!([p(english), p(french), p("Annexe 2")]),
        Page::default(),
    );
    for (language, french, english) in [("en", 1, 1), ("fr", 1, 1), ("", 1, 1)] {
        let file = pdf::write_language(&mut layout(&doc), "Test", language).unwrap();
        let file = String::from_utf8_lossy(&file).into_owned();
        // The document says its language once. Then only what differs from it says its own.
        assert_eq!(file.matches("/Lang(fr)").count(), french, "{language}");
        assert_eq!(file.matches("/Lang(en)").count(), english, "{language}");
    }
}

#[test]
fn cells_and_notes_can_switch_language() {
    let en = "The words of the note are in the annex.";
    let fr = "Le texte de la note est dans les annexes.";
    for (language, main, other, code) in [("en", en, fr, "fr"), ("fr", fr, en, "en")] {
        let note = block("note", json!([[main]]));
        let doc = document(
            json!([
                cells(json!([[main, other]])),
                block("paragraph", json!([[other],{"note":note}]))
            ]),
            Page::default(),
        );
        let file = pdf::write_language(&mut layout(&doc), "Test", language).unwrap();
        let data = String::from_utf8_lossy(&file);
        assert_eq!(data.matches(&format!("/Lang({code})")).count(), 2);
        assert!(data.contains(&format!("/ID(note1)/Lang({language})")));
    }
}
