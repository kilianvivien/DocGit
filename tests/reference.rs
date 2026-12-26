//! The approved pages. A person has looked at them, so a change of any line has to be looked at
//! again. Only the fonts of DocGit are there, so the pages are the same on every computer.
//!
//! `DOCGIT_APPROVE=1 cargo test --test reference` writes them anew. It needs `pdftoppm`.
use docgit_core::{project::Project, store::Memory};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path, process::Command};

const PICTURES: [&str; 2] = ["logo.png", "ferry.jpg"];

fn stamp(mut request: Value) -> Value {
    request["who"] = json!("Chair");
    request["time"] = json!(1_790_000_000);
    request["seed"] = json!("0".repeat(32));
    request
}

/// The pages and the PDF, by the same requests as those of the app.
fn made(folder: &Path, source: &Value) -> (Value, Vec<u8>) {
    let first = json!({"title": source["title"], "text": "", "message": "First"});
    let mut p = Project::create(Memory::default(), &stamp(first)).unwrap();
    let mut run = |request: Value, file: &[u8]| {
        let answer = p.run_with(&stamp(request.clone()), file);
        assert!(answer["error"].is_null(), "{}: {answer}", request["do"]);
        answer
    };
    for name in PICTURES {
        let file = fs::read(folder.join("../pictures").join(name)).unwrap();
        run(json!({"do": "picture"}), &file);
    }
    run(json!({"do": "save", "doc": source["blocks"]}), &[]);
    run(json!({"do": "page", "page": source["page"]}), &[]);
    let pages = run(json!({"do": "pages"}), &[]);
    let ask = json!({"do": "export", "format": "pdf", "draft": true, "branch": "main"});
    (pages, p.export(&stamp(ask)).unwrap())
}

/// One item on a line, so that a difference can be read.
fn listed(pages: &Value) -> String {
    let mut out = String::from("{\n");
    for (key, value) in pages.as_object().unwrap() {
        if key != "pages" {
            out += &format!("\"{key}\": {value},\n");
        }
    }
    let sheets = pages["pages"].as_array().unwrap().iter().map(|sheet| {
        let items = sheet["items"].as_array().unwrap().iter();
        let items: Vec<_> = items.map(Value::to_string).collect();
        let blocks = &sheet["blocks"];
        format!(
            "{{\"blocks\": {blocks}, \"items\": [\n{}\n]}}",
            items.join(",\n")
        )
    });
    out += &format!(
        "\"pages\": [\n{}\n]\n}}\n",
        sheets.collect::<Vec<_>>().join(",\n")
    );
    assert!(serde_json::from_str::<Value>(&out).is_ok());
    out
}

fn sources(folder: &Path) -> BTreeMap<String, Value> {
    let files = fs::read_dir(folder).unwrap().map(|f| f.unwrap().path());
    files
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .map(|path| {
            let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
            let source = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            (name, source)
        })
        .collect()
}

#[test]
fn the_pages_are_those_that_were_approved() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/pages");
    let approved = folder.join("approved");
    let all = sources(&folder);
    assert_eq!(all.len(), 3);
    let renew = std::env::var_os("DOCGIT_APPROVE").is_some();
    if renew {
        let _ = fs::remove_dir_all(&approved);
        fs::create_dir_all(&approved).unwrap();
    }
    let mut wrong = Vec::new();
    for (name, source) in &all {
        let (pages, pdf) = made(&folder, source);
        let list = listed(&pages);
        let [text, file] = ["json", "pdf"].map(|e| approved.join(format!("{name}.{e}")));
        if renew {
            fs::write(&text, &list).unwrap();
            fs::write(&file, &pdf).unwrap();
            // A picture of each page, one pixel for a point, for the browser and for people.
            let drawn = Command::new("pdftoppm")
                .args(["-r", "72", "-png"])
                .args([&file, &approved.join(name)])
                .status();
            assert!(drawn.expect("pdftoppm is not installed").success());
            continue;
        }
        let before = fs::read_to_string(&text).unwrap().replace("\r\n", "\n");
        let line = (list.lines().zip(before.lines())).position(|(now, was)| now != was);
        if let Some(at) = line {
            let (now, was) = (list.lines().nth(at), before.lines().nth(at));
            wrong.push(format!(
                "{name}, line {}:\n  was {was:?}\n  now {now:?}",
                at + 1
            ));
        } else if list != before {
            wrong.push(format!("{name}: not as many lines"));
        } else if fs::read(&file).unwrap() != pdf {
            wrong.push(format!("{name}: the pages are the same, but not the PDF"));
        } else {
            continue;
        }
        let to = Path::new(env!("CARGO_TARGET_TMPDIR"));
        fs::write(to.join(format!("{name}.json")), &list).unwrap();
        fs::write(to.join(format!("{name}.pdf")), &pdf).unwrap();
        wrong.push(format!("  The new pages are in {}", to.display()));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn what_is_missing_is_named_and_drawn_with_a_font_of_docgit() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/pages");
    let source = &sources(&folder)["fonts"];
    let (pages, pdf) = made(&folder, source);
    assert_eq!(pages["absent"], json!(["DocGit Nowhere"]));
    assert_eq!(pages["missing"], json!("漢"));
    let fonts = pages["fonts"].as_array().unwrap();
    assert!(fonts.iter().all(|n| n.as_u64().unwrap() < 9), "{fonts:?}");
    assert!(!String::from_utf8_lossy(&pdf).contains("Nowhere"));
}
