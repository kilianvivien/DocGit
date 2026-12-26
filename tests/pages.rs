//! The document cut into pages, and the PDF drawn from them.
use docgit_core::{
    document::{Document, Ids, Page},
    formats::{docx, export, pdf},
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
    let file = pdf::write(&mut pages, &doc.title);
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
    let first = pdf::write(&mut pages, "x");
    assert_eq!(first, pdf::write(&mut layout(&doc), "x"));
}
