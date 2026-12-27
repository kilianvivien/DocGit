//! Fictional documents, saved by LibreOffice in the formats that only the reader knows.
use docgit_core::{formats::other, project::inspect};
use docgit_reader::{ENDINGS, read, reads};
use serde_json::{Value, json};

fn file(name: &str) -> Vec<u8> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/kinds/");
    std::fs::read(folder.to_owned() + name).unwrap()
}
/// What the page gets: read here, and checked by the core.
fn seen(name: &str, file: &[u8]) -> Value {
    let read = read(name, file);
    assert!(read["error"].is_null(), "{name}: {read}");
    let answer = inspect(&json!({"file": name, "read": read["read"]}), file);
    assert!(answer["error"].is_null(), "{name}: {answer}");
    answer
}
/// Each block as its kind and its words, with the cells of a row between bars.
fn lines(answer: &Value) -> Vec<String> {
    let words = |block: &Value| -> String {
        let runs = block["runs"].as_array().unwrap().iter();
        runs.map(|run| run[0].as_str().unwrap_or("*")).collect()
    };
    let mut out = Vec::new();
    for block in answer["doc"].as_array().unwrap() {
        let kind = block["kind"].as_str().unwrap();
        match block["rows"].as_array() {
            None => out.push(format!("{kind}: {}", words(block))),
            Some(rows) => out.extend(rows.iter().map(|row| {
                let row: Vec<_> = row.as_array().unwrap().iter().map(words).collect();
                row.join("|")
            })),
        }
    }
    out
}

#[test]
fn the_core_keeps_the_originals_of_all_kinds() {
    assert_eq!(ENDINGS, other::ENDINGS);
    assert!(reads("Old.DOC") && !reads("new.docx") && !reads("doc"));
    let page = include_str!("../../web/files.ts");
    let list = page.split("others = (").nth(1).unwrap();
    let list = list.split(").split").next().unwrap();
    let list: Vec<_> = (list.split(|c: char| !c.is_ascii_alphanumeric()))
        .filter(|end| !end.is_empty())
        .collect();
    assert_eq!(list, ENDINGS);
}

#[test]
fn a_text_keeps_its_titles_lists_and_tables() {
    let whole = seen("orchard.doc", &file("orchard.doc"));
    let expected = [
        "heading: Convention du verger de Valdor",
        "heading: Récolte",
        "paragraph: Chaque foyer cueille deux paniers par semaine.",
        "item: Pommes",
        "item: Poires",
        "item: Peser",
        "item: Noter",
        "Mois|Paniers|Prix",
        "Septembre|120|3,50 €",
        "Total||420 €",
    ];
    assert_eq!(lines(&whole), expected);
    assert_eq!(
        whole["doc"][2]["runs"][1],
        json!(["deux paniers", "strong"])
    );
    assert_eq!(whole["doc"][5]["ordered"], true);
    assert_eq!(whole["doc"][7]["rows"][2][1]["join"], "left");
    // Its titles are only bold in this file.
    let rich = lines(&seen("orchard.rtf", &file("orchard.rtf")));
    assert_eq!(rich[1], "paragraph: Récolte");
    assert_eq!(rich[2..], expected[2..]);
    // A file called .doc is often something else.
    let renamed = lines(&seen("orchard.doc", &file("orchard.rtf")));
    assert_eq!(renamed, rich);
    let book = lines(&seen("orchard.epub", &file("orchard.epub")));
    assert!(book.contains(&"Septembre|120|3,50 €".into()), "{book:?}");
}

#[test]
fn slides_sheets_and_pages_become_text() {
    let slides = seen("orchard.pptx", &file("orchard.pptx"));
    assert_eq!(
        lines(&slides),
        [
            "heading: Récolte de Valdor",
            "item: Pommes",
            "item: Poires",
            "quote: Parler des paniers"
        ]
    );
    let sheets = seen("orchard.xls", &file("orchard.xls"));
    assert_eq!(
        lines(&sheets),
        [
            "heading: Récolte",
            "Mois|Paniers|Prix",
            "Septembre|120|3.5",
            "Octobre|80|4",
            "Total|200|",
            "heading: Notes",
            "Peser avant midi"
        ]
    );
    assert_eq!(sheets["found"], json!(["converted", "formulas"]));
    let list = seen("orchard.csv", &file("orchard.csv"));
    assert_eq!(lines(&list)[1], "Septembre|120|3.5");
    let tabs = seen("list.tsv", "Mois\tPrix\nMai\t3,5\n".as_bytes());
    assert_eq!(lines(&tabs), ["Mois|Prix", "Mai|3,5"]);
    let pages = seen("orchard.pdf", &file("orchard.pdf"));
    let text = lines(&pages);
    assert_eq!(text[0], "heading: Convention du verger de Valdor");
    assert!(text.contains(&"item: Noter".into()), "{text:?}");
    assert_eq!(pages["found"], json!(["converted", "pdf"]));
}

#[test]
fn tracked_changes_that_cannot_be_told_apart_are_named() {
    for name in ["tracked.rtf", "tracked.doc"] {
        let answer = seen(name, &file(name));
        let last = lines(&answer).pop().unwrap();
        assert_eq!(last, "paragraph: Le préavis est de dixquinze jours.");
        assert_eq!(answer["found"], json!(["converted", "revisions"]), "{name}");
    }
    let clean = seen("orchard.rtf", &file("orchard.rtf"));
    assert_eq!(clean["found"], json!(["converted"]));
}

#[test]
fn what_cannot_be_read_says_why() {
    let error = |name: &str, file: &[u8]| read(name, file)["error"].clone();
    assert_eq!(error("a.doc", b"nothing of the kind"), "broken");
    assert_eq!(error("a.csv", b""), "document");
    assert_eq!(error("a.csv", b"\x00\x01\x02"), "document");
    assert_eq!(error("a.rtf", b"{\\rtf1 }"), "empty");
    // Cut short, a file is refused or read in part, but never stops the app.
    for name in [
        "orchard.doc",
        "orchard.pdf",
        "orchard.xls",
        "orchard.pptx",
        "orchard.rtf",
    ] {
        let whole = file(name);
        for part in 1..24 {
            let answer = read(name, &whole[..whole.len() * part / 24]);
            assert!(answer["error"].is_string() || answer["read"].is_object());
        }
    }
    // Without its reader the core takes nothing.
    let alone = inspect(&json!({"file": "orchard.doc"}), &file("orchard.doc"));
    assert_eq!(alone["error"], "document");
    let odd = json!({"blocks": [{"kind": "paragraph", "runs": [["a\nb"]]}], "found": []});
    let answer = inspect(&json!({"file": "a.doc", "read": odd}), b"a");
    assert_eq!(answer["error"], "broken");
}
