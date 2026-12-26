//! Pictures: kept as they came, in the project, on the page, in the PDF and in Word.
use docgit_core::{
    document::{Document, Ids, Page},
    formats::{docx, export, pdf},
    pages::{Item, layout},
    picture::{Picture, look},
    project::Project,
    store::Memory,
};
use serde_json::{Value, json};
mod common;
use common::{fresh, paragraph};

const LOGO: &[u8] = include_bytes!("../fixtures/pictures/logo.png");
const FERRY: &[u8] = include_bytes!("../fixtures/pictures/ferry.jpg");
type P = Project<Memory>;

fn stamp(mut request: Value, time: i64) -> Value {
    request["who"] = json!("Chair");
    request["time"] = json!(1700000000 + time);
    request["seed"] = json!(format!("{time:032x}"));
    request
}
fn run(p: &mut P, request: Value, file: &[u8]) -> Value {
    use std::sync::atomic::{AtomicI64, Ordering::Relaxed};
    static TIME: AtomicI64 = AtomicI64::new(1);
    let answer = p.run_with(&stamp(request.clone(), TIME.fetch_add(1, Relaxed)), file);
    assert!(answer["error"].is_null(), "{request}: {answer}");
    answer
}
fn project() -> P {
    let first = json!({"title": "Ferry", "text": "One\nTwo", "message": "First"});
    Project::create(Memory::default(), &stamp(first, 0)).unwrap()
}
fn commit(p: &mut P, branch: &str) {
    run(p, json!({"do": "prepare", "branch": branch}), &[]);
    run(
        p,
        json!({"do": "commit", "branch": branch, "message": "Edit"}),
        &[],
    );
}
fn image(from: &Value, more: Value) -> Value {
    let mut block = from.clone();
    block["id"] = json!(fresh());
    block["kind"] = json!("image");
    block["runs"] = json!([]);
    for (key, value) in more.as_object().unwrap() {
        block[key] = value.clone();
    }
    block
}

#[test]
fn a_picture_says_what_it_is() {
    let logo = look(LOGO).unwrap();
    assert_eq!((logo.jpeg, logo.width, logo.height), (false, 240, 120));
    let ferry = look(FERRY).unwrap();
    assert_eq!(
        (ferry.jpeg, ferry.width, ferry.height, ferry.channels),
        (true, 160, 90, 3)
    );
    for cut in 0..FERRY.len() {
        let _ = look(&FERRY[..cut]);
    }
    assert_eq!(look(b"GIF89a"), None);
    // One that would need too much memory.
    let mut huge = LOGO.to_vec();
    huge[16..24].copy_from_slice(&[0, 1, 0, 0, 0, 1, 0, 0]);
    assert_eq!(look(&huge), None);
}

#[test]
fn a_picture_is_a_part_of_each_version() {
    let mut p = project();
    let refused = p.run_with(&stamp(json!({"do": "picture"}), 900), b"GIF89a");
    assert!(refused["error"].is_string());
    let logo = run(&mut p, json!({"do": "picture"}), LOGO);
    assert_eq!(logo["width"], 3600);
    let before = run(&mut p, json!({"do": "state"}), &[]);
    assert_eq!(before["uncommitted"], false);
    let mut doc = before["doc"].clone();
    let placed = image(&logo, json!({"alt": "The emblem", "align": "center"}));
    doc.as_array_mut().unwrap().insert(1, placed.clone());
    run(&mut p, json!({"do": "branch", "name": "other"}), &[]);
    run(
        &mut p,
        json!({"do": "save", "branch": "other", "doc": doc}),
        &[],
    );
    commit(&mut p, "other");
    let state = run(&mut p, json!({"do": "state", "branch": "other"}), &[]);
    assert_eq!(state["doc"][1], placed);
    assert_eq!(state["uncommitted"], false);
    let asset = &placed["asset"];
    let file = p.original(&json!({"asset": asset})).unwrap();
    assert_eq!(file, LOGO);

    // It is taken in with the branch, and goes with it.
    let head = run(&mut p, json!({"do": "points", "branch": "main"}), &[])["head"].clone();
    let taken = run(
        &mut p,
        json!({"do": "negotiate", "branch": "main", "head": head, "mode": "merge", "sources": ["other"]}),
        &[],
    );
    run(
        &mut p,
        json!({"do": "finish", "branch": "main", "token": taken["token"], "message": "Join"}),
        &[],
    );
    let main = run(&mut p, json!({"do": "state", "branch": "main"}), &[]);
    assert_eq!(main["doc"][1], placed);
    run(&mut p, json!({"do": "undo", "branch": "main"}), &[]);
    let main = run(&mut p, json!({"do": "state", "branch": "main"}), &[]);
    // Undoing a merge leaves the text as typed, with its picture.
    assert_eq!(
        (&main["doc"][1], &main["uncommitted"]),
        (&placed, &json!(true))
    );
    assert!(p.store().verify().unwrap().is_empty());

    // Another size and other words are a change of the picture.
    let mut doc = state["doc"].clone();
    doc[1]["width"] = json!(1800);
    let answer = run(
        &mut p,
        json!({"do": "save", "branch": "other", "doc": doc}),
        &[],
    );
    assert_eq!(answer["changes"].as_array().unwrap().len(), 1);

    // A picture that the project does not have is refused, and nothing is saved.
    doc[1]["asset"] = json!("0".repeat(64));
    let refused = p.run(&stamp(
        json!({"do": "save", "branch": "other", "doc": doc}),
        901,
    ));
    assert_eq!(refused["error"], "unknown");
}

fn sample(pictures: &[(&[u8], Value)]) -> Document {
    let mut blocks = vec![paragraph(&fresh(), "Before")];
    for (file, more) in pictures {
        let picture = Picture::new(file.to_vec(), None, "").unwrap();
        let json = json!({
            "asset": picture.asset, "width": picture.width, "height": picture.height,
        });
        blocks.push(image(&json, more.clone()));
    }
    blocks.push(paragraph(&fresh(), "After"));
    let mut ids = Ids::new("0123456789abcdef0123456789abcdef").unwrap();
    let start = Document::new("Ferry", "", &mut ids);
    let mut doc = start.edited(&json!(blocks), 10_000).unwrap();
    fill(&mut doc, pictures);
    doc
}
fn fill(doc: &mut Document, pictures: &[(&[u8], Value)]) {
    for picture in doc.pictures_mut() {
        for (file, _) in pictures {
            let found = Picture::new(file.to_vec(), None, "").unwrap();
            if found.asset == picture.asset {
                picture.bytes = found.bytes;
            }
        }
    }
}

/// A table with a logo beside words, and pages with a logo at their head.
fn letter(logo: &Value, words: &str) -> (Value, Value) {
    let small = json!({"asset": logo["asset"], "width": 2000, "height": 1000, "alt": "Emblem"});
    let cell = |text: &str| json!({"id": fresh(), "kind": "cell", "runs": [[text]]});
    let mut first = cell(words);
    first["pictures"] = json!([small]);
    let table = json!({"id": fresh(), "kind": "table", "rows": [
        [first, cell("One\u{2028}Two")], [cell("Three"), cell("Four")]
    ]});
    let mut page = Page::default().json();
    page["header"][1] = json!("Ferry {page}");
    page["headerPictures"] = json!([small, null, null]);
    (table, page)
}

#[test]
fn cells_and_headers_hold_pictures() {
    let mut p = project();
    let logo = run(&mut p, json!({"do": "picture"}), LOGO);
    let (table, page) = letter(&logo, "Caption");
    let state = run(&mut p, json!({"do": "state"}), &[]);
    assert!(state["page"]["headerPictures"].is_null());
    let mut doc = state["doc"].clone();
    doc.as_array_mut().unwrap().push(table.clone());
    run(
        &mut p,
        json!({"do": "save", "branch": "main", "doc": doc}),
        &[],
    );
    run(
        &mut p,
        json!({"do": "page", "branch": "main", "page": page}),
        &[],
    );
    commit(&mut p, "main");
    let state = run(&mut p, json!({"do": "state"}), &[]);
    assert_eq!((&state["doc"][2], &state["page"]), (&table, &page));
    assert!(p.store().verify().unwrap().is_empty());

    // A project keeps both when one branch changes the words and the other the picture.
    run(&mut p, json!({"do": "branch", "name": "other"}), &[]);
    let mut doc = state["doc"].clone();
    doc[2]["rows"][0][0]["runs"] = json!([["Our emblem"]]);
    run(
        &mut p,
        json!({"do": "save", "branch": "other", "doc": doc}),
        &[],
    );
    commit(&mut p, "other");
    let mut doc = state["doc"].clone();
    doc[2]["rows"][0][0]["pictures"][0]["width"] = json!(1000);
    let answer = run(
        &mut p,
        json!({"do": "save", "branch": "main", "doc": doc}),
        &[],
    );
    assert_eq!(answer["changes"].as_array().unwrap().len(), 1);
    commit(&mut p, "main");
    let head = run(&mut p, json!({"do": "points", "branch": "main"}), &[])["head"].clone();
    let taken = run(
        &mut p,
        json!({"do": "negotiate", "branch": "main", "head": head, "mode": "merge", "sources": ["other"]}),
        &[],
    );
    run(
        &mut p,
        json!({"do": "finish", "branch": "main", "token": taken["token"], "message": "Join"}),
        &[],
    );
    let cell = &run(&mut p, json!({"do": "state"}), &[])["doc"][2]["rows"][0][0];
    assert_eq!(cell["runs"], json!([["Our emblem"]]));
    assert_eq!(cell["pictures"][0]["width"], 1000);

    // A picture that the project does not have is refused in both places.
    let mut other = table.clone();
    other["rows"][0][0]["pictures"][0]["asset"] = json!("0".repeat(64));
    let mut wrong = page.clone();
    wrong["headerPictures"][0]["asset"] = json!("0".repeat(64));
    for request in [
        json!({"do": "save", "branch": "main", "doc": [other]}),
        json!({"do": "page", "branch": "main", "page": wrong}),
    ] {
        assert_eq!(p.run(&stamp(request, 903))["error"], "unknown");
    }
    let many = vec![table["rows"][0][0]["pictures"][0].clone(); 21];
    let mut other = table;
    other["rows"][0][0]["pictures"] = json!(many);
    let request = json!({"do": "save", "branch": "main", "doc": [other]});
    assert!(p.run(&stamp(request, 904))["error"].is_string());
}

#[test]
fn pictures_of_cells_and_headers_are_on_the_page() {
    let picture = Picture::new(LOGO.to_vec(), None, "").unwrap();
    let logo = json!({"asset": picture.asset});
    for (words, lines) in [("Caption", 3), ("", 2)] {
        let (table, page) = letter(&logo, words);
        let mut doc = sample(&[]);
        doc = doc.edited(&json!([table]), 10_000).unwrap();
        doc.page = Page::parse(&page).unwrap();
        fill(&mut doc, &[(LOGO, json!({}))]);
        let mut pages = layout(&doc);
        let items = &pages.sheets[0].items;
        let place = |item: &Item| match item {
            Item::Picture { x, y, w, h, .. } => Some((*x, *y, *w, *h)),
            _ => None,
        };
        let all: Vec<_> = items.iter().filter_map(place).collect();
        let [cell, head] = all[..] else {
            panic!("{all:?}")
        };
        // The margin at the top has 70.85 points, and the picture stands in its middle.
        assert_eq!((head.2, head.3), (100.0, 50.0));
        assert!((head.1 + 25.0 - 35.4).abs() < 0.1, "{head:?}");
        assert!((cell.1 - 74.85).abs() < 0.1, "{cell:?}");
        let text = |wanted: &str| {
            let y = items.iter().find_map(|item| match item {
                Item::Text { text, y, .. } if text == wanted => Some(*y),
                _ => None,
            });
            y.unwrap_or_else(|| panic!("{wanted}"))
        };
        // Words come below the picture, and the other cell keeps the distance of its lines.
        assert!(text("Two") - text("One") < 14.0);
        assert!(text("Three") > cell.1 + cell.3);
        if lines == 3 {
            assert!(text("Caption") > cell.1 + cell.3);
            assert!(text("Three") - text("Caption") > 14.0);
        }
        let file = pdf::write(&mut pages, "Ferry").unwrap();
        let count = |what: &[u8]| file.windows(what.len()).filter(|w| *w == what).count();
        // That of the header is decoration, as its words are.
        assert_eq!(count(b"/S/Figure"), 1);
        if let Some(to) = std::env::var_os("DOCGIT_PDF") {
            let name = format!("cells{lines}.pdf");
            let to = std::path::Path::new(&to).with_file_name(name);
            std::fs::write(&to, &file).unwrap();
            let word = export::clean(&doc.blocks, &doc.page).unwrap();
            std::fs::write(to.with_extension("docx"), word).unwrap();
        }
    }
}

#[test]
fn a_page_never_ends_in_a_picture_of_a_cell() {
    let picture = Picture::new(LOGO.to_vec(), None, "").unwrap();
    let logo = json!({"asset": picture.asset});
    let (mut table, _) = letter(&logo, "Caption");
    let tall = json!({"asset": picture.asset, "width": 4000, "height": 9000});
    table["rows"][0][0]["pictures"] = json!([tall, tall, tall]);
    table["rows"][0][0]["header"] = json!(true);
    let mut doc = sample(&[]);
    doc = doc.edited(&json!([table]), 10_000).unwrap();
    let pages = layout(&doc);
    let mut count = 0;
    for sheet in &pages.sheets {
        let mut below = 0.0;
        for item in &sheet.items {
            if let Item::Picture { y, h, .. } = item {
                assert!(*y >= below && *y >= 70.0 && y + h < 842.0 - 70.0);
                (below, count) = (y + h, count + 1);
            }
        }
    }
    assert_eq!((count, pages.sheets.len()), (3, 3));
}

#[test]
fn copies_keep_pictures_of_cells_and_headers() {
    use docgit_core::formats::odt;
    let picture = Picture::new(LOGO.to_vec(), None, "").unwrap();
    let logo = json!({"asset": picture.asset});
    let (table, page) = letter(&logo, "");
    let mut doc = sample(&[]);
    doc = doc.edited(&json!([table]), 10_000).unwrap();
    doc.page = Page::parse(&page).unwrap();
    fill(&mut doc, &[(LOGO, json!({}))]);
    let word = export::clean(&doc.blocks, &doc.page).unwrap();
    let writer = odt::write(&doc.blocks, &doc.page, &[], None);
    let writer = writer.unwrap().unwrap();
    for (name, file, read) in [
        ("a.docx", &word, docx::read(&word).unwrap()),
        ("a.odt", &writer, odt::read(&writer).unwrap()),
    ] {
        assert!(read.found.is_empty(), "{name}: {:?}", read.found);
        assert_eq!(read.page, doc.page, "{name}");
        assert_eq!(read.blocks[0].rows[0][0].style.pictures().len(), 1);
        let first = json!({"file": name, "title": "Ferry", "message": "First"});
        let mut p = Project::from_document(Memory::default(), &stamp(first, 0), file).unwrap();
        let state = run(&mut p, json!({"do": "state"}), &[]);
        assert_eq!(state["page"]["headerPictures"], page["headerPictures"]);
        assert_eq!(p.original(&json!({"asset": picture.asset})).unwrap(), LOGO);
    }
    // A row that comes or goes takes its pictures along.
    let stamp = || export::Stamp {
        who: "Chair".into(),
        date: "2026-01-01T00:00:00Z".into(),
    };
    let mut less = doc.blocks.clone();
    less[0].rows.remove(0);
    for (old, new, rows) in [(&less, &doc.blocks, 2), (&doc.blocks, &less, 1)] {
        let copy = export::tracked(old, new, &doc.page, stamp(), &[]);
        let read = docx::read(&copy.unwrap().unwrap()).unwrap();
        assert_eq!(read.blocks[0].rows.len(), rows);
        let copy = odt::write(new, &doc.page, &[], Some((old, &stamp())));
        let read = odt::read(&copy.unwrap().unwrap()).unwrap();
        assert_eq!(read.blocks[0].rows.len(), rows);
    }
}

#[test]
fn a_header_that_is_not_kept_whole_says_so() {
    let picture = Picture::new(LOGO.to_vec(), None, "").unwrap();
    let (_, page) = letter(&json!({"asset": picture.asset}), "");
    let mut doc = sample(&[]);
    doc.page = Page::parse(&page).unwrap();
    fill(&mut doc, &[(LOGO, json!({}))]);
    let file = export::clean(&doc.blocks, &doc.page).unwrap();
    let other = |change: &dyn Fn(String) -> String| {
        let file = common::edited(&file, "word/header1.xml", |xml| change(xml.to_owned()));
        docx::read(&file).unwrap()
    };
    // One that floats goes to the side it stands at.
    let word = other(&|xml| {
        xml.replace(
            r#"<wp:inline distT="0" distB="0" distL="0" distR="0">"#,
            "<wp:anchor><wp:positionH><wp:align>right</wp:align></wp:positionH>",
        )
        .replace("</wp:inline>", "</wp:anchor>")
    });
    assert!(word.found.contains("headers"));
    assert!(word.page.header_pictures[0].is_none());
    assert!(word.page.header_pictures[2].is_some());
    // One that is higher than the margin gets smaller on the page.
    let word = other(&|xml| xml.replace(r#"cy="635000""#, r#"cy="6350000""#));
    assert!(word.found.contains("headers"));
    // One whose file is not there is left out.
    let word = other(&|xml| xml.replace("r:embed=\"p", "r:embed=\"q"));
    assert!(word.found.contains("headers"));
    assert!(word.page.pictures().next().is_none());
    // A table is not read.
    let word = other(&|xml| xml.replace("<w:p>", "<w:tbl/><w:p>"));
    assert!(word.found.contains("headers"));
}

#[test]
fn a_picture_fits_the_page_and_goes_into_the_pdf() {
    let doc = sample(&[
        (LOGO, json!({"align": "center", "alt": "Emblem (blue)"})),
        (FERRY, json!({"width": 40000, "height": 20000})),
        (LOGO, json!({"align": "end"})),
    ]);
    let mut pages = layout(&doc);
    let mut found = Vec::new();
    for sheet in &pages.sheets {
        for item in &sheet.items {
            if let Item::Picture { x, w, h, .. } = item {
                found.push((x.round(), w.round(), h.round()));
            }
        }
    }
    // A4 with margins of 2.5 cm leaves 453.6 points.
    assert_eq!(
        found,
        [
            (208.0, 180.0, 90.0),
            (71.0, 454.0, 227.0),
            (344.0, 180.0, 90.0)
        ]
    );
    let file = pdf::write(&mut pages, "Ferry").unwrap();
    let count = |what: &[u8]| file.windows(what.len()).filter(|w| *w == what).count();
    // The logo is there once, with its mask. The photograph is the same file.
    assert_eq!(count(b"/Subtype/Image"), 3);
    assert_eq!(count(b"/SMask"), 1);
    assert_eq!(count(&FERRY[..200]), 1);
    if let Some(to) = std::env::var_os("DOCGIT_PDF") {
        let to = std::path::Path::new(&to).with_file_name("pictures.pdf");
        std::fs::write(&to, &file).unwrap();
        let word = export::clean(&doc.blocks, &doc.page).unwrap();
        std::fs::write(to.with_extension("docx"), word).unwrap();
    }
}

#[test]
fn word_keeps_a_picture() {
    let doc = sample(&[
        (LOGO, json!({"align": "center", "alt": "Emblem & \"name\""})),
        (FERRY, json!({"page": true})),
    ]);
    // Writing reads the copy again and refuses one that lost something.
    let file = export::clean(&doc.blocks, &doc.page).unwrap();
    let word = docx::read(&file).unwrap();
    assert!(word.found.is_empty(), "{:?}", word.found);

    // A project that starts with it has the picture.
    let first = stamp(
        json!({"file": "ferry.docx", "title": "Ferry", "message": "First"}),
        0,
    );
    let mut p = Project::from_document(Memory::default(), &first, &file).unwrap();
    let state = run(&mut p, json!({"do": "state"}), &[]);
    let asset = &state["doc"][1]["asset"];
    assert_eq!(state["doc"][1]["alt"], "Emblem & \"name\"");
    assert_eq!(p.original(&json!({"asset": asset})).unwrap(), LOGO);
    let head = &state["history"][0]["id"];
    let copy = p
        .export(&stamp(json!({"do": "export", "commit": head}), 950))
        .unwrap();
    assert_eq!(
        docx::read(&copy).unwrap().blocks[1].style,
        word.blocks[1].style
    );

    // Pictures that come or go are tracked.
    let who = || export::Stamp {
        who: "Chair".into(),
        date: "2026-01-01T00:00:00Z".into(),
    };
    let bare = doc.blocks[..1].iter().chain(&doc.blocks[3..]);
    let bare: Vec<_> = bare.cloned().collect();
    for (old, new, lines) in [(&bare, &doc.blocks, 2), (&doc.blocks, &bare, 4)] {
        let copy = export::tracked(old, new, &Page::default(), who(), &[]);
        let read = docx::read(&copy.unwrap().unwrap()).unwrap();
        assert_eq!(read.rejected.unwrap().len(), lines);
        assert_eq!(read.blocks.len(), 6 - lines);
    }
}

#[test]
fn a_returned_copy_says_that_it_has_another_picture() {
    let doc = sample(&[(LOGO, json!({}))]);
    let sent = export::clean(&doc.blocks, &doc.page).unwrap();
    let first = stamp(
        json!({"file": "a.docx", "title": "Ferry", "message": "First"}),
        0,
    );
    let mut p = Project::from_document(Memory::default(), &first, &sent).unwrap();
    for (pictures, said) in [
        (&[LOGO][..], false),
        (&[FERRY][..], true),
        (&[LOGO, FERRY][..], true),
    ] {
        let all: Vec<_> = pictures.iter().map(|p| (*p, json!({}))).collect();
        let mut back = sample(&all);
        back.blocks.push(doc.blocks[0].clone());
        let file = export::clean(&back.blocks, &back.page).unwrap();
        let found = run(&mut p, json!({"do": "receive", "file": "b.docx"}), &file);
        let review = run(
            &mut p,
            json!({"do": "review", "from": found["from"], "onto": "main"}),
            &[],
        );
        assert_eq!(review["pictures"] == true, said, "{review}");
    }
}
