//! Writer documents hold what Word copies hold. Set `DOCGIT_ODT` to a folder to write the files
//! that LibreOffice then opens and saves, as docs/DEVELOPMENT.md describes.
use docgit_core::{
    document::{Block, Document, Ids, Mark, Page},
    formats::{
        Error, Remark, Spot,
        docx::{self, Word},
        export, odt,
    },
    picture::Picture,
    store::Memory,
};
use serde_json::{Value, json};
mod common;

const SEED: &str = "0123456789abcdef0123456789abcdef";

fn block(kind: &str, runs: Value, more: Value) -> Value {
    let mut block = json!({"id": common::fresh(), "kind": kind, "runs": runs});
    for (key, value) in more.as_object().unwrap() {
        block[key] = value.clone();
    }
    block
}
fn p(text: &str, more: Value) -> Value {
    block("paragraph", json!([[text]]), more)
}
fn head(text: &str, level: u64, more: Value) -> Value {
    let mut out = block("heading", json!([[text]]), more);
    out["level"] = json!(level);
    out
}
fn item(text: &str, level: u64, more: Value) -> Value {
    let mut out = block("item", json!([[text]]), more);
    out["level"] = json!(level);
    out
}
fn cells(rows: Value, more: Value) -> Value {
    let row = |(at, row): (usize, &Value)| -> Value {
        let head = if at == 0 && more["head"] == true {
            json!({"header": true})
        } else {
            json!({})
        };
        let cell = |cell: &Value| {
            let mut own = head.clone();
            match cell.as_str() {
                Some("<") => own["join"] = json!("left"),
                Some("^") => own["join"] = json!("up"),
                _ => return block("cell", json!([[cell]]), own),
            }
            block("cell", json!([]), own)
        };
        row.as_array().unwrap().iter().map(cell).collect()
    };
    let rows: Value = rows
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(row)
        .collect();
    let mut out = json!({"id": common::fresh(), "kind": "table", "rows": rows});
    if more["bare"] == true {
        out["bare"] = json!(true);
    }
    out
}
fn picture(name: &str) -> Picture {
    let path = format!("{}/fixtures/pictures/{name}", env!("CARGO_MANIFEST_DIR"));
    Picture::new(
        std::fs::read(path).unwrap(),
        Some((3000, 2000)),
        "Le bac <rouge>",
    )
    .unwrap()
}
fn document(blocks: Value, page: Page) -> Document {
    let start = Document::new("Accord d’été", "", &mut Ids::new(SEED).unwrap());
    let mut doc = start.edited(&blocks, 10_000_000).unwrap();
    doc.page = page;
    for own in doc.pictures_mut() {
        for name in ["logo.png", "ferry.jpg"] {
            let known = picture(name);
            if known.asset == own.asset {
                own.bytes = known.bytes;
            }
        }
    }
    doc
}
fn image(name: &str, more: Value) -> Value {
    let own = picture(name);
    let mut out = block(
        "image",
        json!([]),
        json!({"asset": own.asset, "width": own.width, "height": own.height, "alt": own.alt}),
    );
    for (key, value) in more.as_object().unwrap() {
        out[key] = value.clone();
    }
    out
}

/// Every kind of block, mark, number and layout.
fn everything() -> Document {
    let clause = json!({"ordered": true, "form": "decimal"});
    let letter = json!({"ordered": true, "form": "letter"});
    let note = block(
        "note",
        json!([["Sauf  en été, "], ["sur demande", "em"], ["."]]),
        json!({}),
    );
    let mut wide = cells(
        json!([["Lot", "Prix"], ["Un", "12 €"]]),
        json!({"head": true}),
    );
    for row in wide["rows"].as_array_mut().unwrap() {
        row[0]["column"] = json!(3000);
        row[1]["column"] = json!(6000);
        row[1]["align"] = json!("end");
    }
    let mut logos = cells(
        json!([["Ville", "Port"], ["", "Un quai"]]),
        json!({"head": true}),
    );
    let small = |name: &str, width: u16| {
        let own = picture(name);
        json!({"asset": own.asset, "width": width, "height": width / 2, "alt": own.alt})
    };
    logos["rows"][0][1]["pictures"] = json!([small("logo.png", 1600)]);
    logos["rows"][1][0]["pictures"] = json!([small("ferry.jpg", 2000), small("logo.png", 800)]);
    logos["rows"][1][0]["align"] = json!("center");
    logos["rows"][1][1]["pictures"] = json!([small("logo.png", 1000)]);
    logos["rows"][1][1]["align"] = json!("justify");
    let around = |name: &str, width: u16| {
        let mut own = picture(name);
        (own.width, own.height) = (width, width / 2);
        Some(own)
    };
    let blocks = json!([
        head("Marché", 1, json!({"align": "center"})),
        json!({"id": common::fresh(), "kind": "contents", "runs": []}),
        head("Objet & portée", 2, json!({"numbered": true})),
        item("Le présent marché…", 1, clause.clone()),
        p("Un texte entre deux clauses.", json!({})),
        item("Il comprend :", 1, clause.clone()),
        item("la fourniture ;", 2, letter.clone()),
        item("la pose.", 2, letter),
        item("Il exclut le reste.", 1, clause.clone()),
        item("Sauf accord.", 2, clause.clone()),
        head("Durée", 2, json!({"numbered": true, "page": true})),
        item("Un an.", 1, clause),
        item("premier", 1, json!({"ordered": true})),
        item("second", 1, json!({"ordered": true})),
        p("Fin de la liste.", json!({})),
        item("de nouveau un", 1, json!({"ordered": true})),
        item("i", 2, json!({"ordered": true, "form": "roman"})),
        item("deux", 1, json!({"ordered": true})),
        item("Point", 1, json!({})),
        item("Sous-point", 2, json!({})),
        block(
            "quote",
            json!([["Nul n’est censé ignorer la loi."]]),
            json!({})
        ),
        p(
            "Un alinéa plus espacé, en retrait.",
            json!({"indent": 720, "first": 360, "before": 0, "after": 240, "line": 480})
        ),
        p(
            "Un retrait négatif",
            json!({"indent": 720, "first": -720, "align": "justify"})
        ),
        block(
            "paragraph",
            json!([
                ["  Voir "],
                ["le site", "link:https://example.org/a(b)?c=1&d=2"],
                [", en "],
                ["gras", "strong"],
                [" et  "],
                ["les deux", "em", "strong"],
                [", "],
                ["souligné", "underline"],
                [", "],
                ["surligné", "highlight:yellow"],
                [", "],
                ["sombre", "highlight:darkBlue"],
                [", "],
                ["rouge", "color:#c00000"],
                [", m"],
                ["2", "super"],
                [", H"],
                ["2", "sub"],
                ["O, "],
                ["barré", "strike"],
                ["\u{2028}à la ligne\tet "],
                ["grand", "size:41"],
                [", "],
                ["Arial", "font:Arial"],
                [" ou "],
                ["let  x", "code"],
                {"note": note},
                [" fin "]
            ]),
            json!({})
        ),
        image("logo.png", json!({"align": "center"})),
        image("ferry.jpg", json!({})),
        cells(
            json!([
                ["Lot", "Prix", "<"],
                ["Travaux", "HT", "TTC"],
                ["^", "<", "2"],
                ["^", "3", "4"]
            ]),
            json!({})
        ),
        p("Entre", json!({})),
        wide,
        p("Entre deux", json!({})),
        logos,
        cells(
            json!([["Pour la ville", "Pour l’entreprise"], ["Nom :", "Nom :"]]),
            json!({"bare": true})
        ),
        p("", json!({})),
        head("Annexe", 3, json!({})),
        p("Fin", json!({"page": true, "align": "end"})),
    ]);
    let page = Page {
        letter: true,
        landscape: true,
        margins: [1500, 1300, 1600, 1200],
        header: ["Accord  cadre".into(), String::new(), "Confidentiel".into()],
        footer: [String::new(), "Page {page} / {pages}".into(), String::new()],
        header_pictures: [around("logo.png", 1200), None, None],
        footer_pictures: [None, around("logo.png", 600), around("ferry.jpg", 1400)],
        cover: true,
        font: "Calibri".into(),
        text: 24,
    };
    document(blocks, page)
}

fn talk() -> Vec<Remark> {
    let remark = |who: &str, text: &str, parent, done, places: Vec<Spot>| Remark {
        who: who.into(),
        date: "2026-12-26T12:10:00".into(),
        text: text.into(),
        parent,
        done,
        places,
        quote: String::new(),
    };
    let spot = |line, from, to| Spot { line, from, to };
    vec![
        remark(
            "Ana",
            "Quel marché ?\nVoir",
            None,
            false,
            vec![spot(0, 0, 4)],
        ),
        remark("Zoé & Co", "Le nôtre", Some(0), false, vec![]),
        remark(
            "Ana",
            "Sur deux passages",
            None,
            true,
            vec![spot(3, 3, 18), spot(4, 0, 8)],
        ),
    ]
}

/// The blocks without their IDs, and with the widths that a program may round.
fn plain(blocks: &[Block]) -> Value {
    fn strip(value: &mut Value) {
        match value {
            Value::Object(map) => {
                map.remove("id");
                map.values_mut().for_each(strip);
            }
            Value::Array(all) => all.iter_mut().for_each(strip),
            _ => {}
        }
    }
    let mut out: Value = blocks.iter().map(Block::json).collect();
    strip(&mut out);
    out
}

fn folder() -> Option<std::path::PathBuf> {
    std::env::var_os("DOCGIT_ODT").map(Into::into)
}

/// The file, and the same once Writer saved it.
fn saved(name: &str, file: &[u8]) -> Vec<Word> {
    let mut out = vec![odt::read(file).unwrap()];
    if let Some(folder) = folder() {
        std::fs::write(folder.join(name), file).unwrap();
        if let Ok(file) = std::fs::read(folder.join("returned").join(name)) {
            out.push(odt::read(&file).unwrap());
        }
    }
    out
}

fn compare(got: &Value, want: &Value) {
    let (got, want) = (got.as_array().unwrap(), want.as_array().unwrap());
    for (got, want) in got.iter().zip(want) {
        assert_eq!(got, want);
    }
    assert_eq!(got.len(), want.len());
}

#[test]
fn a_writer_copy_keeps_everything() {
    let doc = everything();
    let talk = talk();
    let file = odt::write(&doc.blocks, &doc.page, &talk, None);
    let file = file.unwrap().unwrap();
    for word in saved("everything.odt", &file) {
        compare(&plain(&word.blocks), &plain(&doc.blocks));
        assert_eq!(word.page, doc.page);
        assert!(word.found.is_empty(), "{:?}", word.found);
        assert!(word.rejected.is_none());
        assert_eq!(word.remarks.len(), 3);
        let find = |text: &str| word.remarks.iter().find(|r| r.text.starts_with(text));
        let first = find("Quel").unwrap();
        assert_eq!(first.text, "Quel marché ?\nVoir");
        assert_eq!((first.quote.as_str(), first.done), ("Marc", false));
        assert_eq!(first.places, talk[0].places);
        let last = find("Sur").unwrap();
        assert_eq!(last.places, talk[2].places);
        assert!(last.done);
        let answer = find("Le").unwrap();
        assert_eq!(
            (answer.who.as_str(), answer.date.as_str()),
            ("Zoé & Co", "2026-12-26T12:10:00")
        );
        assert_eq!(
            answer.parent.map(|i| word.remarks[i].who.as_str()),
            Some("Ana")
        );
    }
}

/// Small random documents, and what turns one into the other.
#[test]
fn random_edits_go_back_and_forth() {
    let mut seed = 7u64;
    let mut random = move |n: usize| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    let make = |random: &mut dyn FnMut(usize) -> usize| match random(9) {
        0 => cells(json!([["a", "b"], ["c", "d d"]]), json!({})),
        1 => image("logo.png", json!({})),
        2 => head(
            "Titre",
            1 + random(3) as u64,
            json!({"numbered": random(2) == 0}),
        ),
        3 => item(
            "Un point",
            1 + random(2) as u64,
            json!({"ordered": random(2) == 0}),
        ),
        4 => p("", json!({})),
        n => p(
            &format!("Le délai {n} est de {} jours", random(90)),
            json!({}),
        ),
    };
    for round in 0..300 {
        let old: Vec<Value> = (0..1 + random(5)).map(|_| make(&mut random)).collect();
        let mut new = old.clone();
        for _ in 0..1 + random(4) {
            let at = random(new.len().max(1));
            match random(4) {
                0 if new.len() > 1 => drop(new.remove(at)),
                1 | 2 => new.insert(at.min(new.len()), make(&mut random)),
                _ => {
                    if new[at]["kind"] == "paragraph" {
                        new[at]["runs"] = json!([[format!("Le délai est de {} mois", random(9))]]);
                    } else if new[at]["kind"] == "table" {
                        let row = new[at]["rows"][0].clone();
                        let mut row = row.as_array().unwrap().clone();
                        row.iter_mut()
                            .for_each(|c| c["id"] = json!(common::fresh()));
                        let to = random(3);
                        new[at]["rows"]
                            .as_array_mut()
                            .unwrap()
                            .insert(to, json!(row));
                    }
                }
            }
        }
        let (old, new) = (
            document(json!(old), Page::default()),
            document(json!(new), Page::default()),
        );
        let stamp = docgit_core::formats::export::Stamp {
            who: "Zoé".into(),
            date: "2026-12-26T12:10:00".into(),
        };
        // Writing reads the copy again in both ways, and refuses one that is not exact.
        let file = odt::write(&new.blocks, &new.page, &[], Some((&old.blocks, &stamp)));
        let file = file.unwrap_or_else(|e| {
            panic!(
                "{round}: {e:?}\n{}\n{}",
                plain(&old.blocks),
                plain(&new.blocks)
            )
        });
        let Some(file) = file else { continue };
        // Our own changes are no changes of the person who sends the file back.
        let own = odt::read_after(
            &file,
            Some(docgit_core::formats::docx::Ours {
                stamps: std::slice::from_ref(&stamp),
                taken: true,
            }),
        )
        .unwrap();
        assert!(own.rejected.is_none(), "{round}");
        assert_eq!(own.lines, odt::read(&file).unwrap().lines);
        if let Some(folder) = folder().filter(|_| round < 60) {
            let word = odt::read(&file).unwrap();
            let lines = json!({"accepted": word.lines, "rejected": word.rejected});
            let name = format!("random-{round}.odt");
            std::fs::create_dir_all(folder.join("tracked")).unwrap();
            std::fs::write(folder.join("tracked").join(&name), &file).unwrap();
            std::fs::write(
                folder.join("tracked").join(name + ".json"),
                lines.to_string(),
            )
            .unwrap();
        }
    }
}

#[test]
fn what_is_not_kept_is_named() {
    let doc = document(
        json!([p("One", json!({})), p("Two", json!({}))]),
        Page::default(),
    );
    let file = odt::write(&doc.blocks, &doc.page, &[], None)
        .unwrap()
        .unwrap();
    let with = |inner: &str| {
        let file = common::edited(&file, "content.xml", |xml| {
            xml.replace("One</text:p>", &format!("One{inner}</text:p>"))
        });
        odt::read(&file).unwrap()
    };
    for (inner, what) in [
        (
            r#"<draw:frame text:anchor-type="as-char"><draw:text-box><text:p>In a box</text:p></draw:text-box></draw:frame>"#,
            "boxes",
        ),
        (
            r#"<draw:frame><draw:object xlink:href="./Object 1"/></draw:frame>"#,
            "objects",
        ),
        (
            r#"<draw:frame><draw:image xlink:href="Pictures/none.svg"/></draw:frame>"#,
            "images",
        ),
        (r#"<draw:custom-shape/>"#, "images"),
        (r#"<text:date>26/12/2026</text:date>"#, "fields"),
        (
            r#"<text:a xlink:href="file:///etc/passwd">here</text:a>"#,
            "unsafeLink",
        ),
        (
            r#"<text:note text:note-class="endnote"><text:note-body><text:p>End</text:p></text:note-body></text:note>"#,
            "notes",
        ),
        (r#"<text:hidden-text>secret</text:hidden-text>"#, "hidden"),
    ] {
        let word = with(inner);
        assert!(word.found.contains(what), "{what}: {:?}", word.found);
        assert!(word.lines[0].starts_with("One"));
    }
    // White space counts once, and what has an element of its own always counts.
    let word = with(" \n  a<text:s text:c=\"2\"/> b<text:tab/>c");
    assert_eq!(word.lines[0], "One a   b\tc");
    // Encrypted files say so in their list of parts.
    let locked = common::edited(&file, "META-INF/manifest.xml", |xml| {
        xml.replace(
            "</manifest:manifest>",
            "<manifest:encryption-data/></manifest:manifest>",
        )
    });
    assert!(matches!(odt::read(&locked), Err(Error::Protected)));
    for part in ["content.xml", "styles.xml"] {
        let broken = common::edited(&file, part, |xml| xml[..xml.len() / 2].to_owned());
        assert!(matches!(odt::read(&broken), Err(Error::Unreadable)));
        let entity = common::edited(&file, part, |xml| {
            format!("<!DOCTYPE a [<!ENTITY b 'c'>]>{xml}")
        });
        assert!(matches!(odt::read(&entity), Err(Error::Unreadable)));
    }
    // A short file cannot ask for a text without end.
    let repeated = common::edited(&file, "content.xml", |xml| {
        xml.replace("One", r#"One<text:s text:c="99999999"/>"#)
    });
    assert!(matches!(odt::read(&repeated), Err(Error::TooLarge)));
}

#[test]
fn a_project_starts_from_a_writer_document() {
    let doc = everything();
    let file = odt::write(&doc.blocks, &doc.page, &talk(), None)
        .unwrap()
        .unwrap();
    let start = json!({"file": "marché.odt", "title": "Marché", "message": "Writer", "seed": SEED, "who": "Ana", "time": 1_700_000_000, "offset": 60});
    let mut p =
        docgit_core::project::Project::from_document(Memory::default(), &start, &file).unwrap();
    let state = p.run(&json!({"do": "state"}));
    let mut got = state["doc"].clone();
    fn strip(value: &mut Value) {
        match value {
            Value::Object(map) => {
                map.remove("id");
                map.values_mut().for_each(strip);
            }
            Value::Array(all) => all.iter_mut().for_each(strip),
            _ => {}
        }
    }
    strip(&mut got);
    compare(&got, &plain(&doc.blocks));
    // The file that comes back unchanged changes nothing.
    let again = p.ordinary_odt("main").unwrap();
    compare(
        &plain(&odt::read(&again).unwrap().blocks),
        &plain(&doc.blocks),
    );
}

/// Someone selects everything and picks one size or one font.
#[test]
fn a_copy_keeps_a_size_or_a_font_given_to_all() {
    let words = "Every word of this text was given the same look at once.";
    let cases = [
        json!([[words, "size:30"]]),
        json!([[words, "size:90"]]),
        json!([[words, "font:Georgia"]]),
        json!([[words, "font:Georgia", "size:18"], [" no"]]),
        json!([[words, "size:30"], [" no", "size:22"]]),
    ];
    for runs in cases {
        for font in ["", "Arial"] {
            let paragraph = json!({"id": common::fresh(), "kind": "paragraph", "runs": runs});
            let heading = json!({"id": common::fresh(), "kind": "heading", "level": 1, "runs": [["Title", "size:30"]]});
            let start = Document::new("x", "", &mut Ids::new(SEED).unwrap());
            let mut doc = start
                .edited(&json!([heading, paragraph]), 1_000_000)
                .unwrap();
            doc.page.font = font.into();
            let word = export::clean(&doc.blocks, &doc.page).unwrap();
            let writer = odt::write(&doc.blocks, &doc.page, &[], None).unwrap();
            for read in [docx::read(&word), odt::read(&writer.unwrap())] {
                let read = read.unwrap();
                // Each word looks the same, whether the page or the word says it.
                let look = |blocks: &[docgit_core::document::Block], page: &Page| {
                    let marks = blocks[1].marks().into_iter();
                    marks
                        .map(|own| {
                            let (mut size, mut font) = (page.text, page.font.clone());
                            for mark in own {
                                match mark {
                                    Mark::Size(n) => size = n,
                                    Mark::Font(name) => font = name,
                                    _ => {}
                                }
                            }
                            (size, font.replace("Times New Roman", ""))
                        })
                        .collect::<Vec<_>>()
                };
                assert_eq!(look(&read.blocks, &read.page), look(&doc.blocks, &doc.page));
                assert_eq!(read.blocks[0].marks(), doc.blocks[0].marks());
            }
        }
    }
}
