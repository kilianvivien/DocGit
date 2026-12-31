//! Word copies with tracked changes: refusing them gives the earlier text, accepting the new one.
use docgit_core::{
    formats::{docx, odt},
    project::Project,
    store::Memory,
};
use serde_json::{Value, json};
mod common;
use common::{fresh, paragraph, text};
type P = Project<Memory>;

fn stamp(mut request: Value, time: i64) -> Value {
    request["who"] = json!("Zoé & Co");
    request["time"] = json!(time);
    request["offset"] = json!(60);
    request["seed"] = json!(format!("{time:032x}"));
    request
}
fn run(p: &mut P, request: Value, time: i64) -> Value {
    let answer = p.run(&stamp(request.clone(), time));
    assert!(answer["error"].is_null(), "{request}: {answer}");
    answer
}
/// Two commits of one document, and their IDs.
fn versions(old: &Value, new: &Value) -> (P, String, String) {
    let first = json!({"title": "Plan", "message": "First", "text": "x"});
    let mut p = Project::create(Memory::default(), &stamp(first, 1_700_000_000)).unwrap();
    let mut ids = Vec::new();
    for (i, doc) in [old, new].into_iter().enumerate() {
        let time = 1_700_000_100 + 100 * i as i64;
        run(&mut p, json!({"do": "save", "doc": doc}), time);
        run(&mut p, json!({"do": "prepare"}), time);
        let state = run(&mut p, json!({"do": "commit", "message": "Edit"}), time);
        ids.push(state["history"][0]["id"].as_str().unwrap().to_owned());
    }
    let new = ids.pop().unwrap();
    (p, ids.pop().unwrap(), new)
}
fn copy(p: &mut P, from: &str, to: &str) -> Vec<u8> {
    save(p, from, to, "docx")
}
fn writer_copy(p: &mut P, from: &str, to: &str) -> Vec<u8> {
    save(p, from, to, "odt")
}
fn save(p: &mut P, from: &str, to: &str, format: &str) -> Vec<u8> {
    let request = json!({"do": "export", "commit": to, "since": from, "format": format});
    let file = p.export(&stamp(request, 1_700_001_000)).unwrap();
    // For the check in Writer, described in docs/DEVELOPMENT.md.
    if let Some(folder) = std::env::var_os("DOCGIT_TRACKED") {
        let name = format!("{}-{}", &from[..8], &to[..8]);
        let folder = std::path::Path::new(&folder);
        let word = match format {
            "odt" => odt::read(&file).unwrap(),
            _ => docx::read(&file).unwrap(),
        };
        let lines = json!({"accepted": word.lines, "rejected": word.rejected});
        std::fs::write(folder.join(format!("{name}.{format}")), &file).unwrap();
        std::fs::write(
            folder.join(format!("{name}.{format}.json")),
            lines.to_string(),
        )
        .unwrap();
    }
    file
}
fn lines(doc: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for block in doc.as_array().unwrap() {
        match block["rows"].as_array() {
            Some(rows) => {
                let cells = rows.iter().flat_map(|row| row.as_array().unwrap());
                out.extend(cells.map(common::line));
            }
            None => out.push(common::line(block)),
        }
    }
    out
}
fn check(old: Value, new: Value) -> (P, String, String, Vec<u8>) {
    let (mut p, from, to) = versions(&old, &new);
    let file = copy(&mut p, &from, &to);
    let word = docx::read(&file).unwrap();
    assert_eq!(word.lines, lines(&new));
    assert_eq!(word.rejected.unwrap(), lines(&old));
    // The copy for Writer says the same.
    let file_odt = writer_copy(&mut p, &from, &to);
    let word = odt::read(&file_odt).unwrap();
    assert_eq!(word.lines, lines(&new));
    assert_eq!(word.rejected.unwrap(), lines(&old));
    (p, from, to, file)
}
fn styled(id: &str, line: &str, style: Value) -> Value {
    let mut block = paragraph(id, line);
    let style = style.as_object().unwrap().clone();
    block.as_object_mut().unwrap().extend(style);
    block
}
fn table(id: &str, rows: &[&[(&str, &str)]]) -> Value {
    let cell = |(id, line): &(&str, &str)| styled(id, line, json!({"kind": "cell"}));
    let rows: Vec<Vec<Value>> = (rows.iter())
        .map(|row| row.iter().map(cell).collect())
        .collect();
    json!({"id": id, "kind": "table", "rows": rows})
}
const A: &str = "aaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccc";
const D: &str = "dddddddddddddddd";
const T: &str = "eeeeeeeeeeeeeeee";
const C1: &str = "1111111111111111";
const C2: &str = "2222222222222222";
const C3: &str = "3333333333333333";
const C4: &str = "4444444444444444";

#[test]
fn words_paragraphs_and_both_ends_go_back_and_forth() {
    let old = json!([
        styled(A, "Objet", json!({"kind": "heading", "level": 1})),
        paragraph(B, "Le délai est de 30 jours, à compter de la réception."),
        paragraph(C, "Clause retirée <ici> & là"),
        paragraph(D, "Fin"),
    ]);
    let new = json!([
        paragraph(&fresh(), "Préambule"),
        styled(A, "Objet et durée", json!({"kind": "heading", "level": 1})),
        paragraph(B, "Le délai est de 45 jours, à compter de la réception."),
        paragraph(&fresh(), "Clause ajoutée"),
        paragraph(D, "Fin"),
        paragraph(&fresh(), "Annexe"),
        styled(&fresh(), "Pièce", json!({"kind": "item", "level": 1})),
    ]);
    check(old.clone(), new.clone());
    check(new, old);
}

#[test]
fn a_text_replaced_as_a_whole_and_empty_paragraphs() {
    check(
        json!([paragraph(A, "One"), paragraph(B, "")]),
        json!([paragraph(C, ""), paragraph(D, "Two")]),
    );
    check(
        json!([paragraph(A, "One"), paragraph(B, "Two")]),
        json!([paragraph(A, "One"), paragraph(C, "Three")]),
    );
    check(json!([paragraph(A, "One")]), json!([paragraph(A, "")]));
}

#[test]
fn a_moved_passage_leaves_and_comes_back_and_is_announced() {
    let moved = [
        paragraph(A, "One"),
        paragraph(B, "Two"),
        paragraph(C, "Three"),
    ];
    let [a, b, c] = moved.clone();
    let (mut p, from, to, _) = check(json!([a, b, c]), json!([c, a, b]));
    let told = run(
        &mut p,
        json!({"do": "tracking", "commit": to, "since": from}),
        1_700_002_000,
    );
    assert_eq!(told["untracked"][0]["what"], "moved", "{told}");
    assert_eq!(told["untracked"][0]["text"], "Three");
}

#[test]
fn formatting_is_announced_and_a_copy_without_changes_is_refused() {
    let mut bold = paragraph(A, "One");
    bold["runs"] = json!([["One", "strong"]]);
    let old = json!([paragraph(A, "One"), paragraph(B, "Two")]);
    let new = json!([bold, styled(B, "Two", json!({"kind": "quote"}))]);
    let (mut p, from, to) = versions(&old, &new);
    let request = json!({"do": "tracking", "commit": to, "since": from});
    let told = run(&mut p, request, 1_700_002_000);
    assert_eq!(told["tracked"], 0);
    let what: Vec<_> = told["untracked"].as_array().unwrap().iter().collect();
    assert_eq!(what[0]["what"], "marks");
    assert_eq!(what[1]["what"], "style");
    let request = json!({"do": "export", "commit": to, "since": from});
    assert!(p.export(&stamp(request, 1_700_002_000)).is_err());
}

#[test]
fn tables_track_cells_rows_and_replaced_columns() {
    let old = table(
        T,
        &[&[(C1, "Loyer"), (C2, "10")], &[(C3, "Eau"), (C4, "2")]],
    );
    let changed = table(
        T,
        &[&[(C1, "Loyer"), (C2, "12")], &[(C3, "Eau"), (C4, "2")]],
    );
    let more = table(
        T,
        &[
            &[(C1, "Loyer"), (C2, "10")],
            &[("5555555555555555", "Gaz"), ("6666666666666666", "3")],
        ],
    );
    let wide = table(
        T,
        &[&[(C1, "Loyer"), (C2, "10"), ("7777777777777777", "€")]],
    );
    let around = |t: &Value| json!([paragraph(A, "Avant"), t, paragraph(B, "Après")]);
    for new in [&changed, &more, &wide] {
        check(around(&old), around(new));
        check(around(new), around(&old));
    }
    let without = json!([paragraph(A, "Avant"), paragraph(B, "Après")]);
    check(around(&old), without.clone());
    check(without, around(&old));
    check(
        json!([paragraph(A, "Avant")]),
        json!([paragraph(A, "Avant"), old]),
    );
}

#[test]
fn footnotes_and_links_are_tracked() {
    let with = |note: &str, link: &str| {
        let note = styled("9999999999999999", note, json!({"kind": "note"}));
        json!([{"id": A, "kind": "paragraph", "runs": [
            ["Voir "], ["le site", format!("link:https://{link}.org")], {"note": note}, [" ici"]]}])
    };
    let (.., file) = check(with("Ancienne note", "a"), with("Nouvelle note", "b"));
    assert_eq!(
        docx::read(&file).unwrap().blocks[0].notes[0].text,
        "Nouvelle note"
    );
    let plain = json!([paragraph(A, "Voir le site ici")]);
    check(plain.clone(), with("Note", "a"));
    check(with("Note", "a"), plain);
}

#[test]
fn a_returned_copy_does_not_give_our_changes_to_its_author() {
    let old = json!([paragraph(A, "Pay in 30 days"), paragraph(B, "Keep")]);
    let new = json!([paragraph(A, "Pay in 45 days"), paragraph(B, "Keep")]);
    let (mut p, _, to, file) = check(old, new);
    let answer = p.run_with(&json!({"do": "receive", "file": "back.docx"}), &file);
    assert_eq!(answer["from"], json!(to), "{answer}");
    assert_eq!(answer["reason"], "receipt");
    let review = json!({"do": "review", "from": to, "answers": []});
    let review = run(&mut p, review, 1_700_003_000);
    assert_eq!(review["changes"], json!([]));

    // Another person adds a change of their own to the copy.
    let theirs = edited(&file, |xml| {
        let mark = r#"<w:ins w:id="99" w:author="Ana" w:date="2026-01-01T00:00:00Z">"#;
        let run = "<w:r><w:t xml:space=\"preserve\"> this</w:t></w:r></w:ins>";
        let at = xml.rfind("</w:p>").unwrap();
        format!("{}{mark}{run}{}", &xml[..at], &xml[at..])
    });
    let answer = p.run_with(&json!({"do": "receive", "file": "ana.docx"}), &theirs);
    assert_eq!(answer["from"], json!(to), "{answer}");
    let review = json!({"do": "review", "from": to, "answers": []});
    let review = run(&mut p, review, 1_700_004_000);
    let changes = review["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 1, "{review}");
    assert_eq!(
        changes[0]["runs"],
        json!([["same", "Keep"], ["ins", " this"]])
    );
    let state = run(&mut p, json!({"do": "state"}), 1_700_005_000);
    assert_eq!(text(&state), "Pay in 45 days\nKeep");
}

#[test]
fn looks_and_places_survive_a_word_copy() {
    let mut a = styled(
        A,
        "x",
        json!({"kind": "heading", "level": 1, "align": "center"}),
    );
    a["runs"] = json!([["Titre", "color:#b3261e"]]);
    let mut b = styled(B, "x", json!({"align": "justify", "page": true}));
    b["runs"] = json!([
        ["H"],
        ["2", "sub"],
        ["O le 1"],
        ["er", "super"],
        [" grand", "size:36"],
        [" jaune", "strong", "highlight:yellow"],
        [" lien", "color:#176b3a", "link:https://a.org/"],
        [" bleu", "link:https://a.org/"],
    ]);
    let c = styled(C, "Fin", json!({"kind": "quote", "align": "end"}));
    let mut cells = table(T, &[&[(C1, "Loyer"), (C2, "10")]]);
    cells["rows"][0][1]["align"] = json!("end");
    let doc = json!([a, b, c, cells]);
    let (mut p, _, to) = versions(&json!([paragraph(A, "Titre")]), &doc);
    let file = p
        .export(&stamp(json!({"do": "export", "commit": to}), 1_700_001_000))
        .unwrap();
    let mut back: Value = (docx::read(&file).unwrap().blocks.iter())
        .map(|b| b.json())
        .collect();
    // The same marks, in the order of the document.
    let ids = |doc: &mut Value| {
        for block in doc.as_array_mut().unwrap() {
            block["id"] = json!("");
            for cell in block["rows"].as_array_mut().into_iter().flatten() {
                cell.as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .for_each(|c| c["id"] = json!(""));
            }
        }
    };
    let mut kept = run(&mut p, json!({"do": "state"}), 1_700_002_000)["doc"].clone();
    ids(&mut back);
    ids(&mut kept);
    assert_eq!(back, kept);
    assert_eq!(kept[1]["page"], true);
    assert_eq!(
        kept[1]["runs"][5],
        json!([" jaune", "strong", "highlight:yellow"])
    );

    // An unknown value is refused, and nothing is saved.
    for wrong in ["color:red", "highlight:pink", "size:1", "size:900"] {
        let mut bad = paragraph(A, "x");
        bad["runs"] = json!([["x", wrong]]);
        let answer = p.run(&stamp(json!({"do": "save", "doc": [bad]}), 1_700_003_000));
        assert!(answer["error"].is_string(), "{wrong}");
    }
    let mut both = paragraph(A, "x");
    both["runs"] = json!([["x", "super", "sub"]]);
    let answer = p.run(&stamp(json!({"do": "save", "doc": [both]}), 1_700_003_000));
    assert!(answer["error"].is_string());
}

#[test]
fn page_breaks_and_a_size_that_says_nothing_are_read() {
    let doc = json!([
        paragraph(A, "One"),
        paragraph(B, "Two"),
        paragraph(C, "Three")
    ]);
    let (mut p, _, to) = versions(&json!([paragraph(A, "One")]), &doc);
    let request = json!({"do": "export", "commit": to});
    let file = p.export(&stamp(request, 1_700_001_000)).unwrap();
    let broken = edited(&file, |xml| {
        let xml = xml.replace("<w:rPr></w:rPr>", r#"<w:rPr><w:sz w:val="24"/></w:rPr>"#);
        let at = xml.find("One</w:t></w:r>").unwrap() + "One</w:t></w:r>".len();
        let page = r#"<w:r><w:br w:type="page"/></w:r>"#;
        format!("{}{page}{}", &xml[..at], &xml[at..])
    });
    let word = docx::read(&broken).unwrap();
    let pages: Vec<_> = word.blocks.iter().map(|b| b.layout.page).collect();
    assert_eq!(pages, [false, true, false]);
    assert!(!word.found.contains("breaks"));
    assert_eq!(word.blocks[1].json()["runs"], json!([["Two"]]));
}

/// The same package with another main part.
fn edited(file: &[u8], change: impl Fn(&str) -> String) -> Vec<u8> {
    use std::io::{Cursor, Read, Write};
    let mut from = zip::ZipArchive::new(Cursor::new(file)).unwrap();
    let mut to = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for i in 0..from.len() {
        let mut part = from.by_index(i).unwrap();
        let mut data = String::new();
        part.read_to_string(&mut data).unwrap();
        let name = part.name().unwrap().into_owned();
        if matches!(&*name, "word/document.xml" | "content.xml") {
            data = change(&data);
        }
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        to.start_file(name, options).unwrap();
        to.write_all(data.as_bytes()).unwrap();
    }
    to.finish().unwrap().into_inner()
}

#[test]
fn writer_exchange() {
    let (mut p, from, to) = versions(
        &json!([
            paragraph(A, "Délai : 30 jours"),
            paragraph(B, "Time & cost")
        ]),
        &json!([
            paragraph(A, "Délai : 45 jours"),
            paragraph(B, "Time & cost")
        ]),
    );
    let req = stamp(
        json!({"do":"export","format":"odt","commit":to,"since":from}),
        1_700_001_000,
    );
    let bytes = p.export(&req).unwrap();
    let word = odt::read(&bytes).unwrap();
    assert_eq!(word.lines, ["Délai : 45 jours", "Time & cost"]);
    assert_eq!(word.rejected.unwrap(), ["Délai : 30 jours", "Time & cost"]);
    assert!(odt::read(&bytes[..bytes.len() / 2]).is_err());
    let formatting = edited(&bytes, |s| {
        s.replace("text:insertion", "text:format-change")
    });
    let before = odt::read(&formatting).unwrap().rejected.unwrap();
    assert!(before[0].contains("45"));
    let repeated = edited(&bytes, |s| {
        s.replace("</office:text>", r#"<table:table><table:table-row table:number-rows-repeated="2"><table:table-cell><text:p>Test</text:p></table:table-cell></table:table-row></table:table></office:text>"#)
    });
    assert!(odt::read(&repeated).is_err());
    if let Some(folder) = std::env::var_os("DOCGIT_ODT") {
        let path = std::path::Path::new(&folder);
        std::fs::write(path.join("review.odt"), &bytes).unwrap();
        if let Ok(saved) = std::fs::read(path.join("returned/review.odt")) {
            let returned = odt::read(&saved).unwrap();
            assert_eq!(returned.lines, word.lines);
            assert_eq!(
                returned.rejected.unwrap(),
                ["Délai : 30 jours", "Time & cost"]
            );
        }
    }
    let req = stamp(
        json!({"file":"réponse.odt","title":"Test","message":"Writer"}),
        1_700_001_001,
    );
    let q = Project::from_document(Memory::default(), &req, &bytes).unwrap();
    let id = q.store().branches().unwrap()["main"];
    assert_eq!(
        q.original(&json!({"commit":id.to_string()})).unwrap(),
        bytes
    );
}

#[test]
fn footnote_links_have_their_own_relationships() {
    use docgit_core::document::Mark;
    let linked = |text: &str| {
        json!([{"id":A,"kind":"paragraph","runs":[["Body","link:https://body.example"],{"note":{
        "id":"9999999999999999","kind":"note","runs":[[text,"link:https://notes.example/a?b=1&c=2"]]}}]}])
    };
    let (_, _, _, file) = check(linked("Before"), linked("After"));
    let word = docx::read(&file).unwrap();
    let body = &word.blocks[0];
    assert!(body.marks()[0].contains(&Mark::Link("https://body.example".into())));
    assert!(
        body.notes[0].marks()[0].contains(&Mark::Link("https://notes.example/a?b=1&c=2".into()))
    );
}
