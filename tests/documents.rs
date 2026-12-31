//! Word documents become history: reading, the version they started from, and their commit.
use docgit_core::{
    formats::{
        Error,
        docx::{Word, read},
    },
    project::{Project, inspect},
    store::{Memory, Sqlite},
};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

fn fixture(name: &str) -> Vec<u8> {
    let root = env!("CARGO_MANIFEST_DIR");
    std::fs::read(format!("{root}/fixtures/documents/{name}")).unwrap()
}
fn expected() -> Value {
    serde_json::from_slice(&fixture("expected.json")).unwrap()
}

// ---- documents made here ----

fn crc(data: &[u8]) -> u32 {
    !data.iter().fold(!0, |c: u32, b| {
        (0..8).fold(c ^ u32::from(*b), |c, _| (c >> 1) ^ (0xedb8_8320 * (c & 1)))
    })
}

/// A package without compression.
fn package(parts: &[(&str, &[u8])]) -> Vec<u8> {
    let (mut out, mut index) = (Vec::new(), Vec::new());
    for (name, data) in parts {
        let at = out.len() as u32;
        let size = (data.len() as u32).to_le_bytes();
        let mut about = vec![20, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        about.extend([&crc(data).to_le_bytes()[..], &size, &size].concat());
        about.extend((name.len() as u16).to_le_bytes());
        about.extend([0, 0]);
        out.extend([b"PK\x03\x04", &about[..], name.as_bytes(), data].concat());
        index.extend([b"PK\x01\x02\x14\0", &about[..], &[0; 10], &at.to_le_bytes()].concat());
        index.extend(name.as_bytes());
    }
    let count = (parts.len() as u16).to_le_bytes();
    let (size, at) = (index.len() as u32, out.len() as u32);
    out.extend(index);
    out.extend([b"PK\x05\x06\0\0\0\0", &count[..], &count].concat());
    out.extend([&size.to_le_bytes()[..], &at.to_le_bytes(), &[0, 0]].concat());
    out
}

const LINKS: &str = r#"<Relationships><Relationship Type="x/officeDocument" Target="word/document.xml"/></Relationships>"#;

fn document(xml: &str) -> Vec<u8> {
    package(&[
        ("_rels/.rels", LINKS.as_bytes()),
        ("word/document.xml", xml.as_bytes()),
    ])
}
fn body(content: &str) -> Vec<u8> {
    let w = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    document(&format!(
        r#"<w:document xmlns:w="{w}" xmlns:mc="mc" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><w:body>{content}</w:body></w:document>"#
    ))
}
fn word(lines: &str) -> Vec<u8> {
    let line = |l| format!(r#"<w:p><w:r><w:t xml:space="preserve">{l}</w:t></w:r></w:p>"#);
    body(&lines.split('\n').map(line).collect::<String>())
}
fn text(file: &[u8]) -> Word {
    read(file).unwrap_or_else(|e| panic!("{e:?}"))
}

mod common;
use common::write;

// ---- reading ----

#[test]
fn a_document_is_read_with_its_changes_accepted_and_rejected() {
    let expected = &expected()["mixed"];
    let found = text(&fixture("en-mixed.docx"));
    assert_eq!(json!(found.lines), expected["accepted"]);
    assert_eq!(json!(found.rejected), expected["rejected"]);
    assert_eq!(json!(found.found), expected["found"]);
}

/// A document without its IDs, which are random.
fn nameless(mut value: Value) -> Value {
    if let Value::Object(map) = &mut value {
        map.remove("id");
        map.values_mut().for_each(|v| *v = nameless(v.take()));
    } else if let Value::Array(list) = &mut value {
        list.iter_mut().for_each(|v| *v = nameless(v.take()));
    }
    value
}

#[test]
fn the_structure_of_a_document_is_kept() {
    let expected = &expected()["styled"];
    let file = fixture("fr-styled.docx");
    let ask = json!({"do": "inspect", "file": "fr-styled.docx"});
    let seen = inspect(&ask, &file);
    assert_eq!(seen["found"], expected["found"]);
    assert_eq!(nameless(seen["doc"].clone()), expected["doc"]);
    let mut p = start(&file);
    let state = p.run(&json!({"do": "state"}));
    assert_eq!(nameless(state["doc"].clone()), expected["doc"]);
    // The same file, saved again with another text: only that text changes, and it keeps its marks.
    let from = head(&p, "main");
    let found = receive(&mut p, &fixture("fr-styled-returned.docx"));
    assert_eq!(found["from"], from);
    let changes = review(&mut p, &from, None, json!([]))["changes"].clone();
    let runs = |i: usize| changes[i]["runs"].clone();
    assert_eq!(changes.as_array().unwrap().len(), 3, "{changes}");
    assert_eq!(runs(0)[1], json!(["del", "7"]));
    assert_eq!(runs(1), json!([["del", "12"], ["ins", "14"]]));
    assert_eq!(runs(2), json!([["ins", "Horaires d’hiver"]]));
    let done = import(&mut p, "council");
    let read = p.run(&json!({"do": "read", "commit": done["imported"]}));
    let mut wanted = expected["doc"].clone();
    wanted[3]["runs"][1][0] = json!("8 heures");
    wanted[11]["rows"][1][1]["runs"][0][0] = json!("14");
    let new = json!({"kind": "heading", "level": 1, "runs": [["Horaires d’hiver"]]});
    wanted.as_array_mut().unwrap().insert(12, new);
    assert_eq!(nameless(read["doc"].clone()), wanted);
}

#[test]
fn less_common_content_is_read_or_named() {
    for (content, line, found) in [
        // Word drops spaces that do not ask to be kept.
        ("<w:p><w:r><w:t> a </w:t></w:r></w:p>", "a", None),
        ("<w:p><w:r><w:t>a\nb</w:t></w:r></w:p>", "a b", None),
        (
            r#"<w:p><w:r><w:t>co</w:t><w:noBreakHyphen/><w:t>op</w:t></w:r></w:p>"#,
            "co\u{2011}op",
            None,
        ),
        (
            r#"<w:p><w:r><w:t>a</w:t><w:br w:type="page"/></w:r></w:p>"#,
            "a",
            None,
        ),
        (
            r#"<w:p><w:r><w:sym w:char="F0FC"/></w:r></w:p>"#,
            "\u{fffd}",
            Some("symbols"),
        ),
        (r#"<w:p><w:r><w:sym w:char="2192"/></w:r></w:p>"#, "→", None),
        (
            "<w:p><w:hyperlink><w:r><w:t>link</w:t></w:r></w:hyperlink></w:p>",
            "link",
            None,
        ),
        (
            "<w:sdt><w:sdtContent><w:p><w:r><w:t>in</w:t></w:r></w:p></w:sdtContent></w:sdt>",
            "in",
            None,
        ),
        // One text in two forms, for new and old versions of Word.
        (
            "<w:p><mc:AlternateContent><mc:Choice><w:r><w:t>new</w:t></w:r></mc:Choice><mc:Fallback><w:r><w:t>old</w:t></w:r></mc:Fallback></mc:AlternateContent></w:p>",
            "new",
            None,
        ),
        (
            "<w:p><w:r><w:t>x</w:t><w:pict><w:txbxContent><w:p><w:r><w:t>box</w:t></w:r></w:p></w:txbxContent></w:pict></w:r></w:p>",
            "x\nbox",
            Some("boxes"),
        ),
        (
            "<w:p><m:oMath><m:r><m:t>1+1</m:t></m:r></m:oMath></w:p>",
            "1+1",
            Some("math"),
        ),
        (
            "<w:p><w:r><w:rPr><w:rPrChange/></w:rPr><w:t>b</w:t></w:r></w:p>",
            "b",
            Some("format"),
        ),
        (
            r#"<w:p><w:r><w:rPr><w:vanish w:val="0"/></w:rPr><w:t>b</w:t></w:r></w:p>"#,
            "b",
            None,
        ),
        (
            r#"<w:p><w:r><w:commentReference w:id="1"/></w:r></w:p>"#,
            "",
            Some("comments"),
        ),
        ("", "", None),
    ] {
        let read = text(&body(content));
        assert_eq!(
            read.lines,
            line.split('\n').collect::<Vec<_>>(),
            "{content}"
        );
        assert_eq!(read.found.into_iter().next(), found, "{content}");
        assert!(read.rejected.is_none(), "{content}");
    }
}

#[test]
fn tracked_moves_and_deleted_cells_follow_the_reading() {
    let mark = |kind: &str| format!("<w:pPr><w:rPr><w:{kind}/></w:rPr></w:pPr>");
    let moved = |kind: &str| {
        let run = "<w:r><w:t>Clause</w:t></w:r>";
        format!("<w:p>{}<w:{kind}>{run}</w:{kind}></w:p>", mark(kind))
    };
    let stay = "<w:p><w:r><w:t>Stay</w:t></w:r></w:p>";
    let both = text(&body(
        &[&moved("moveFrom"), stay, &moved("moveTo"), stay].concat(),
    ));
    assert_eq!(both.lines, ["Stay", "Clause", "Stay"]);
    assert_eq!(both.rejected.unwrap(), ["Clause", "Stay", "Stay"]);

    let cell = |p: &str, t: &str| {
        format!("<w:tc><w:tcPr>{p}</w:tcPr><w:p><w:r><w:t>{t}</w:t></w:r></w:p></w:tc>")
    };
    let row = [
        cell("", "a"),
        cell("<w:cellDel/>", "b"),
        cell("<w:cellIns/>", "c"),
    ]
    .concat();
    let table = text(&body(&format!("<w:tbl><w:tr>{row}</w:tr></w:tbl>")));
    assert_eq!(table.lines, ["a", "c"]);
    assert_eq!(table.blocks[0].rows[0].len(), 2);
    assert_eq!(table.rejected.unwrap(), ["a", "b"]);
}

#[test]
fn hostile_and_foreign_files_are_refused() {
    let plain = word("Hello");
    let deep = |n| {
        let (open, close) = ("<w:smartTag>".repeat(n), "</w:smartTag>".repeat(n));
        body(&format!("<w:p>{open}<w:r><w:t>x</w:t></w:r>{close}</w:p>"))
    };
    assert_eq!(text(&deep(100)).lines, ["x"]);
    let mut wrong = plain.clone();
    let at = wrong.windows(5).position(|w| w == b"Hello").unwrap();
    wrong[at] = b'J';
    let mut locked = plain.clone();
    let at = locked.windows(4).position(|w| w == b"PK\x01\x02").unwrap();
    locked[at + 8] = 1;
    let mut huge = plain.clone();
    let at = huge.windows(4).rposition(|w| w == b"PK\x01\x02").unwrap();
    huge[at + 24..at + 28].copy_from_slice(&u32::MAX.to_le_bytes());
    let links = ("_rels/.rels", LINKS.as_bytes());
    let part = ("word/document.xml", &b"<a/>"[..]);
    let again = ("WORD/document.xml", &b"<b/>"[..]);
    let entity = r#"<!DOCTYPE d [<!ENTITY a "aaaa"><!ENTITY b "&a;&a;&a;">]><d>&b;</d>"#;
    let outside = LINKS.replace("Target=", r#"TargetMode="External" Target="#);
    for (file, error) in [
        (b"".to_vec(), Error::NotADocument),
        (b"Hello".to_vec(), Error::NotADocument),
        (
            b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1".to_vec(),
            Error::Protected,
        ),
        (locked, Error::Protected),
        (plain[..plain.len() / 2].to_vec(), Error::Unreadable),
        (wrong, Error::Unreadable),
        (huge, Error::TooLarge),
        (vec![0; (20 << 20) + 1], Error::TooLarge),
        (package(&[links]), Error::Unreadable),
        (package(&[part]), Error::NotADocument),
        (package(&[links, part]), Error::NotADocument),
        (package(&[links, part, again]), Error::Unreadable),
        (
            package(&[("_rels/.rels", outside.as_bytes()), part]),
            Error::NotADocument,
        ),
        (document(entity), Error::Unreadable),
        (document("<unfinished"), Error::Unreadable),
        (deep(300), Error::Unreadable),
        (deep(200_000), Error::Unreadable),
    ] {
        assert_eq!(read(&file).err(), Some(error), "{} bytes", file.len());
    }
    // No cut and no changed byte makes the reader stop halfway.
    let whole = fixture("en-mixed.docx");
    for i in 0..whole.len() {
        let _ = read(&whole[..i]);
        let mut changed = whole.clone();
        changed[i] ^= 0xff;
        let _ = read(&changed);
    }
}

// ---- importing ----

fn request(mut request: Value) -> Value {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let count = COUNT.fetch_add(1, Relaxed);
    request["seed"] = json!(format!("{count:032x}"));
    request["who"] = json!("Chair");
    request["time"] = json!(1_790_000_000 + count);
    request
}
fn start(file: &[u8]) -> Project<Memory> {
    let first = json!({"title": "Draft", "file": "draft.docx", "message": "First version"});
    Project::from_document(Memory::default(), &request(first), file).unwrap()
}
fn receive(p: &mut Project<Memory>, file: &[u8]) -> Value {
    let ask = json!({"do": "receive", "branch": "main", "file": "returned.docx"});
    let answer = p.run_with(&ask, file);
    assert!(answer["error"].is_null(), "{answer}");
    answer
}
fn review(p: &mut Project<Memory>, from: &Value, onto: Option<&str>, answers: Value) -> Value {
    let ask = json!({"do": "review", "from": from, "onto": onto, "answers": answers});
    p.run(&request(ask))
}
fn import(p: &mut Project<Memory>, onto: &str) -> Value {
    p.run(&request(
        json!({"do": "import", "source": "Council", "onto": onto, "message": "Position"}),
    ))
}
/// Receive a file and commit it, without answering anything.
fn bring(p: &mut Project<Memory>, file: &[u8], onto: &str, known: bool) -> Value {
    let from = receive(p, file)["from"].clone();
    let seen = review(p, &from, known.then_some(onto), json!([]));
    assert!(seen["error"].is_null(), "{seen}");
    let done = import(p, onto);
    assert!(done["error"].is_null(), "{done}");
    done
}
fn head(p: &Project<Memory>, branch: &str) -> Value {
    json!(p.store().branches().unwrap()[branch].to_string())
}
fn commit(p: &mut Project<Memory>, text: &str) {
    write(p, "main", text);
    p.run(&json!({"do": "prepare"}));
    let done = p.run(&request(json!({"do": "commit", "message": "Next"})));
    assert!(done["error"].is_null(), "{done}");
}
fn runs(changes: &Value) -> Vec<Value> {
    let all = changes["changes"].as_array().unwrap();
    all.iter().map(|c| c["runs"].clone()).collect()
}

#[test]
fn fictional_documents_match_expected_passages_and_edits() {
    let expected = expected();
    for (name, edits) in expected["changes"].as_object().unwrap() {
        let returned = fixture(&format!("{name}-returned.docx"));
        let mut p = start(&fixture(&format!("{name}-original.docx")));
        let first = head(&p, "main");
        let found = receive(&mut p, &returned);
        // Half of the lines were edited or renumbered, so nothing is certain.
        let asks = expected["needsReview"]
            .as_array()
            .unwrap()
            .contains(&json!(name));
        let mut seen = review(&mut p, &first, None, json!([]));
        assert_eq!(seen["open"], u8::from(asks), "{name}: {seen}");
        if asks {
            seen = review(&mut p, &first, None, json!([[7, null]]));
            assert_eq!(seen["open"], 0);
        }
        let changes = seen["changes"].as_array().unwrap();
        for edit in edits.as_array().unwrap() {
            let change = changes.iter().find(|c| {
                c["runs"][1] == json!(["del", edit[0]]) && c["runs"][2] == json!(["ins", edit[1]])
            });
            let change = change.unwrap_or_else(|| panic!("{name}: {edit} in {seen}"));
            // Only the French library has tracked changes, and one edit is not among them.
            let silent = name == "fr-library" && edit[1] == "1 150 000";
            assert_eq!(change["unmarked"] == true, silent, "{name}: {change}");
        }
        let gone = seen["left"].as_array().unwrap();
        assert_eq!(gone.len(), 1);
        assert_eq!(gone[0]["line"], expected["omitted"]);
        assert_eq!(found["tracked"], name == "fr-library");
        // Every passage is the same one, or a new one, as the hand-written pairs say.
        assert!(import(&mut p, "reader")["error"].is_null());
        let ids = |p: &Project<Memory>, branch: &str| -> Vec<String> {
            let files = p.store().current(branch).unwrap();
            let section = files.iter().find(|f| f.0.starts_with("sections/")).unwrap();
            let section: Value = serde_json::from_slice(section.1).unwrap();
            serde_json::from_value(section["blocks"].clone()).unwrap()
        };
        let (old, new) = (ids(&p, "main"), ids(&p, "reader"));
        for (i, pair) in expected["pairs"].as_array().unwrap().iter().enumerate() {
            match pair.as_u64() {
                Some(j) => assert_eq!(new[i], old[j as usize], "{name}, line {i}"),
                None => assert!(!old.contains(&new[i])),
            }
        }
    }
}

const V1: &str = "Agreement\nPayment is due in 30 days.\nThe Parties meet every spring.\nDisputes go to arbitration.\nSignature\nSignature";

#[test]
fn an_import_changes_one_branch_and_can_be_undone() {
    let original = word(V1);
    let returned = word(&V1.replace("30", "45"));
    let mut p = start(&original);
    write(&mut p, "main", &V1.replace("Agreement", "Accord"));
    let before = p.run(&json!({"do": "state"}));
    let working = p.store().current("main").unwrap();

    let found = receive(&mut p, &returned);
    assert_eq!(
        (&found["from"], &found["reason"]),
        (&head(&p, "main"), &json!("close"))
    );
    let seen = review(&mut p, &found["from"], None, json!([]));
    let line = json!([
        ["same", "Payment is due in "],
        ["del", "30"],
        ["ins", "45"],
        ["same", " days."]
    ]);
    assert_eq!(runs(&seen), [line]);
    // Nothing is written before the commit.
    assert_eq!(p.run(&json!({"do": "state"})), before);
    assert_eq!(import(&mut p, "two words"), json!({"error": "name"}));
    assert_eq!(import(&mut p, "main"), json!({"error": "exists"}));
    // A refused name can be corrected.
    let done = import(&mut p, "council");
    assert_eq!(done["branches"], json!(["council", "main"]));
    assert_eq!(done["undo"], json!({"kind": "import", "name": "council"}));
    for key in ["branch", "doc", "uncommitted", "history"] {
        assert_eq!(done[key], before[key], "{key}");
    }
    assert_eq!(p.store().current("main").unwrap(), working);

    // The file, its author and the version it came from are all in the history.
    let id = json!({"commit": done["imported"]});
    assert_eq!(p.original(&id).unwrap(), returned);
    let map = p.run(&json!({"do": "map"}));
    let station = map["stations"].as_array().unwrap().last().unwrap();
    assert_eq!(station["id"], done["imported"]);
    assert_eq!(station["file"], "returned.docx");
    assert_eq!(station["from"], found["from"]);
    assert_eq!(station["author"], "Council");
    assert_eq!(station["who"], "Chair");
    assert_eq!(map["lines"][1]["name"], "council");
    let first = json!({"commit": found["from"]});
    assert_eq!(p.original(&first).unwrap(), original);

    // The same file again adds nothing.
    assert_eq!(
        receive(&mut p, &returned),
        json!({"already": done["imported"]})
    );
    assert_eq!(import(&mut p, "council"), json!({"error": "moved"}));

    let undone = p.run(&request(json!({"do": "undo"})));
    assert_eq!(undone["branches"], json!(["main"]));
    assert_eq!(undone["doc"], before["doc"]);
    assert!(receive(&mut p, &returned)["already"].is_null());
    assert_eq!(p.run(&json!({"do": "verify"})), json!({"damaged": 0}));
}

#[test]
fn an_unchanged_file_reports_no_change() {
    // Saved by another program: other bytes, the same text.
    for text in [V1, "", "\n\n", "Same\nSame\nSame"] {
        let mut p = start(&word(text));
        let again = body(
            &(text.split('\n'))
                .map(|l| format!("<w:p><w:r/><w:r><w:t>{l}</w:t></w:r></w:p>"))
                .collect::<String>(),
        );
        let found = receive(&mut p, &again);
        assert_eq!(found["reason"], "same");
        let seen = review(&mut p, &found["from"], None, json!([]));
        assert_eq!(seen, json!({"changes": [], "left": [], "open": 0}));
        assert!(import(&mut p, "council")["error"].is_null());
    }
}

/// LibreOffice Writer opened the ferry agreement and saved it, without an edit.
#[test]
fn a_file_saved_again_by_writer_reports_no_change() {
    let mut p = start(&fixture("en-ferry-original.docx"));
    let found = receive(&mut p, &fixture("en-ferry-writer.docx"));
    assert_eq!(found["reason"], "same");
    let seen = review(&mut p, &found["from"], None, json!([]));
    assert_eq!(seen["changes"], json!([]));
    // The original says nothing of its paper, and Writer chose one. Nothing else is named.
    let beyond = seen["beyond"].as_array().unwrap();
    assert_eq!((beyond.len(), &beyond[0]["id"]), (1, &json!("page")));
}

#[test]
fn the_starting_version_is_found_or_asked_for() {
    let mut p = start(&word(V1));
    let first = head(&p, "main");
    let v2 = V1.replace("spring", "autumn");
    commit(&mut p, &v2);
    let second = head(&p, "main");
    let cases = [
        // An older version than the current one.
        (V1.replace("30", "45"), Some(&first), "close"),
        (v2.replace("30", "45"), Some(&second), "close"),
        (v2.clone(), Some(&second), "same"),
        (V1.to_owned(), Some(&first), "same"),
        // The line that tells the versions apart was itself rewritten.
        (V1.replace("spring", "winter"), None, "tie"),
        ("Another text\naltogether".to_owned(), None, "far"),
    ];
    for (i, (text, from, reason)) in cases.into_iter().enumerate() {
        // An empty run makes each file a new one.
        let file = body(
            &(text.split('\n'))
                .map(|l| format!("<w:p><w:r/><w:r><w:t>{l}</w:t></w:r></w:p>"))
                .collect::<String>(),
        );
        let found = receive(&mut p, &file);
        assert_eq!(found["from"], json!(from), "case {i}");
        assert_eq!(found["reason"], reason, "case {i}");
    }
    // Tracked changes, once rejected, give the text that was sent.
    let tracked = body(
        r#"<w:p><w:r><w:t>Agreement</w:t></w:r></w:p>
        <w:p><w:r><w:t xml:space="preserve">Payment is due in </w:t></w:r><w:del><w:r><w:delText>30</w:delText></w:r></w:del><w:ins><w:r><w:t>45</w:t></w:r></w:ins><w:r><w:t xml:space="preserve"> days.</w:t></w:r></w:p>
        <w:p><w:r><w:t>The Parties meet every spring.</w:t></w:r></w:p>
        <w:p><w:r><w:t>Disputes go to arbitration.</w:t></w:r></w:p>
        <w:p><w:r><w:t>Signature</w:t></w:r></w:p><w:p><w:r><w:t>Signature</w:t></w:r></w:p>"#,
    );
    let found = receive(&mut p, &tracked);
    assert_eq!((&found["from"], &found["reason"]), (&first, &json!("same")));
    let seen = review(&mut p, &first, None, json!([]));
    assert_eq!(seen["changes"].as_array().unwrap().len(), 1);
    assert!(seen["changes"][0]["unmarked"].is_null());
}

#[test]
fn a_second_file_follows_the_first_on_its_branch() {
    let mut p = start(&word(V1));
    let first = head(&p, "main");
    let added = format!(
        "{}\nNew: interest runs at five percent.",
        V1.replace("30", "45")
    );
    let one = bring(&mut p, &word(&added), "council", false)["imported"].clone();
    commit(&mut p, &V1.replace("spring", "autumn"));
    let second = head(&p, "main");

    // The Council now starts from the second version and keeps its own clause.
    let next = format!(
        "{}\nNew: interest runs at five percent.",
        V1.replace("spring", "autumn")
    );
    let found = receive(&mut p, &word(&next));
    assert_eq!(
        found["sources"],
        json!([{"branch": "council", "source": "Council"}])
    );
    review(&mut p, &second, Some("council"), json!([]));
    let two = import(&mut p, "council")["imported"].clone();
    let parents = |p: &mut Project<Memory>, id: &Value| {
        let map = p.run(&json!({"do": "map"}));
        let all = map["stations"].as_array().unwrap().clone();
        all.into_iter().find(|s| s["id"] == *id).unwrap()["parents"].clone()
    };
    assert_eq!(parents(&mut p, &one), json!([first]));
    // The second parent shows what the author had in front of them.
    assert_eq!(parents(&mut p, &two), json!([one, second]));
    // The clause it had already added is the same clause, so it is not new again.
    let ask = json!({"do": "compare", "from": {"commit": one}, "to": {"commit": two}});
    let changes = p.run(&ask);
    assert_eq!(changes["changes"].as_array().unwrap().len(), 2, "{changes}");

    // A third file based on the same version needs no second parent.
    let third = bring(&mut p, &word(&next.replace("five", "six")), "council", true);
    assert_eq!(parents(&mut p, &third["imported"]), json!([two]));
    p.run(&request(json!({"do": "undo"})));
    assert_eq!(head(&p, "council"), two);
    let state = p.run(&json!({"do": "state", "branch": "council"}));
    assert_eq!(
        (common::text(&state), &state["uncommitted"]),
        (next, &json!(false))
    );
    assert_eq!(p.run(&json!({"do": "verify"})), json!({"damaged": 0}));
}

#[test]
fn the_received_file_stays_with_its_own_commit() {
    let mut p = start(&word(V1));
    let first = head(&p, "main");
    // Typing, returning to the committed text, committing and undoing never see the file.
    let save = |p: &mut Project<Memory>, text: &str| write(p, "main", text)["uncommitted"].clone();
    let doc = p.run(&json!({"do": "state"}))["doc"].clone();
    let back = |p: &mut Project<Memory>| {
        p.run(&json!({"do": "save", "branch": "main", "doc": doc}))["uncommitted"].clone()
    };
    assert_eq!(save(&mut p, "Other"), true);
    assert_eq!(back(&mut p), false);
    assert_eq!(
        p.run(&json!({"do": "prepare"})),
        json!({"error": "nothing"})
    );
    commit(&mut p, "Other");
    let second = json!({"commit": head(&p, "main")});
    assert!(p.original(&second).is_err());
    let undone = p.run(&request(json!({"do": "undo"})));
    assert_eq!(undone["uncommitted"], true);
    assert_eq!(back(&mut p), false);
    commit(&mut p, "Other");
    // A restored text is not a received document.
    let back = p.run(&request(json!({"do": "restore", "commit": first})));
    assert_eq!(common::text(&back), V1);
    assert!(p.original(&json!({"commit": head(&p, "main")})).is_err());
    let again = p.run(&request(json!({"do": "restore", "commit": first})));
    assert_eq!(again["error"], "nothing");
}

#[test]
fn answers_are_used_once_and_can_be_changed() {
    let root = env!("CARGO_MANIFEST_DIR");
    let case = std::fs::read(format!("{root}/fixtures/review.json")).unwrap();
    let case: Value = serde_json::from_slice(&case).unwrap();
    let lines = |key: &str| {
        let lines: Vec<String> = serde_json::from_value(case[key].clone()).unwrap();
        word(&lines.join("\n"))
    };
    let mut p = start(&lines("before"));
    let first = head(&p, "main");
    receive(&mut p, &lines("after"));
    let open = review(&mut p, &first, None, json!([]));
    assert_eq!(open["open"], 2);
    assert_eq!(open["left"].as_array().unwrap().len(), 2);
    let seen = review(&mut p, &first, None, case["answers"].clone());
    assert_eq!(seen["open"], 0);
    let all = runs(&seen);
    assert_eq!(all[0][1], json!(["del", case["removed"]]));
    assert_eq!(all[0][2], json!(["ins", case["inserted"]]));
    assert_eq!(all[1], json!([["ins", case["after"][1]]]));
    assert_eq!(seen["left"][0]["line"], 0);
    for wrong in [json!([[0, 1], [1, 1]]), json!([[0, 9]]), json!([[9, 0]])] {
        let refused = review(&mut p, &first, None, wrong);
        assert_eq!(refused, json!({"error": "unknown"}));
        // What was reviewed before must not be committed in its place.
        assert_eq!(import(&mut p, "council"), json!({"error": "moved"}));
    }
    let again = review(&mut p, &first, None, json!([]));
    assert_eq!(nameless(again), nameless(open));
}

/// A match that was found by itself can be wrong. The person can undo it.
#[test]
fn an_automatic_match_can_be_corrected() {
    let old = "Fees are due on Monday.\nThe school yard opens at noon.\nEnd.";
    let new = "Fees are due on Friday.\nThe school yard opens at ten.\nEnd.";
    let mut p = start(&word(old));
    let first = head(&p, "main");
    receive(&mut p, &word(new));
    let auto = review(&mut p, &first, None, json!([]));
    assert_eq!((&auto["open"], &auto["left"]), (&json!(0), &json!([])));

    // Not the same passage: the old one is gone and this one is new.
    let seen = review(&mut p, &first, None, json!([[0, null]]));
    let row = &seen["changes"][0];
    assert_eq!(row["runs"], json!([["ins", "Fees are due on Friday."]]));
    assert_eq!(
        (&row["answer"], &row["corrected"]),
        (&json!(-1), &json!(true))
    );
    assert_eq!(seen["left"][0]["text"], "Fees are due on Monday.");

    // Both the other way round.
    let seen = review(&mut p, &first, None, json!([[0, 1], [1, 0]]));
    assert_eq!((&seen["open"], &seen["left"]), (&json!(0), &json!([])));
    assert_eq!(seen["changes"].as_array().unwrap().len(), 2, "{seen}");

    // The line that loses its original becomes a question. Nothing is guessed.
    let seen = review(&mut p, &first, None, json!([[0, 1]]));
    assert_eq!(seen["open"], 1);
    let other = (seen["changes"].as_array().unwrap().iter()).find(|c| c["line"] == 1);
    assert_eq!(other.unwrap()["ask"], true);

    // Without the answer, all is as before.
    assert_eq!(
        nameless(review(&mut p, &first, None, json!([]))),
        nameless(auto)
    );
    review(&mut p, &first, None, json!([[0, null]]));
    assert!(import(&mut p, "council")["error"].is_null());
    let state = p.run(&json!({"do": "state", "branch": "council"}));
    assert_eq!(common::text(&state), new);
}

/// The words are compared and taken in. What else the file changed is named.
#[test]
fn formatting_and_tables_of_a_returned_file_are_named() {
    let old = "# Rules\n\nPay in **30** days.\n\nKeep the *receipt*.\n\n| A | B |\n| - | - |\n| 1 | 2 |\n";
    let first = json!({"title": "Draft", "file": "draft.md", "message": "First version"});
    let mut p = Project::from_document(Memory::default(), &request(first), old.as_bytes()).unwrap();
    let first = head(&p, "main");
    let ask = json!({"branch": "main", "format": "docx"});
    let sent = p.export(&request(ask)).unwrap();
    let mut look = |file: &[u8], name: &str| {
        let ask = json!({"do": "receive", "branch": "main", "file": name});
        assert!(p.run_with(&ask, file)["error"].is_null());
        let seen = review(&mut p, &first, None, json!([]));
        p.run(&json!({"do": "forget"}));
        seen
    };
    let touch = |from: &str, to: &str| {
        common::edited(&sent, "word/document.xml", |xml| {
            assert!(xml.contains(from), "{xml}");
            xml.replacen(from, to, 1)
        })
    };
    // Another file with the same content has nothing to name.
    let same = look(&touch("<w:body>", "<w:body><!-- saved again -->"), "a.docx");
    assert_eq!(same, json!({"changes": [], "left": [], "open": 0}));

    let seen = look(
        &touch(
            "Keep the ",
            r#"Keep</w:t></w:r><w:r><w:rPr><w:b/></w:rPr><w:t xml:space="preserve"> the "#,
        ),
        "a.docx",
    );
    assert_eq!(seen["changes"], json!([]));
    let rows = seen["beyond"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "{seen}");
    assert_eq!(rows[0]["marks"], json!([["add", "strong", " the "]]));
    assert_eq!(rows[0]["runs"], json!([["same", "Keep the receipt."]]));

    // Markdown: a row more, another kind of paragraph, and edited words beside it.
    let new = "# Rules\n\nPay in **45** days.\n\n- Keep the *receipt*.\n\n| A | B |\n| - | - |\n| 1 | 2 |\n| 3 | 4 |\n";
    let seen = look(new.as_bytes(), "a.md");
    let rows = seen["beyond"].as_array().unwrap();
    assert_eq!(rows.len(), 3, "{seen}");
    // The new number is bold in the file, and will not be here.
    assert_eq!(rows[1]["marks"], json!([["add", "strong", "45"]]));
    assert_eq!(rows[0]["size"], json!([[2, 2], [3, 2]]));
    assert_eq!(
        (&rows[2]["was"]["kind"], &rows[2]["style"]["kind"]),
        (&json!("paragraph"), &json!("item"))
    );
    // Plain text has no formatting to compare.
    let seen = look(
        b"Rules\nPay in 30 days.\nKeep the receipt.\nA\nB\n1\n2",
        "a.txt",
    );
    assert!(seen["beyond"].is_null(), "{seen}");
}

#[test]
fn a_silent_move_is_told_from_a_tracked_edit() {
    let line = |t: &str| format!("<w:p><w:r><w:t>{t}</w:t></w:r></w:p>");
    let (a, b, c) = (
        "Boats leave at noon.",
        "Dogs travel free.",
        "Tickets are sold on board.",
    );
    let mut p = start(&word(&[a, b, c].join("\n")));
    let first = head(&p, "main");
    let edited = r#"<w:p><w:r><w:t xml:space="preserve">Dogs travel </w:t></w:r><w:del><w:r><w:delText>free</w:delText></w:r></w:del><w:ins><w:r><w:t>leashed</w:t></w:r></w:ins><w:r><w:t>.</w:t></w:r></w:p>"#;
    receive(&mut p, &body(&[&line(c), &line(a), edited].concat()));
    let seen = review(&mut p, &first, None, json!([]));
    let changes = seen["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 2, "{seen}");
    assert_eq!(
        (&changes[0]["moved"], &changes[0]["unmarked"]),
        (&json!(true), &json!(true))
    );
    assert_eq!(changes[1]["runs"][1], json!(["del", "free"]));
    assert!(changes[1]["unmarked"].is_null());
}

#[test]
fn a_refused_file_changes_nothing() {
    let mut p = start(&word(V1));
    let before = p.run(&json!({"do": "state"}));
    let ask = |name: &str| json!({"do": "receive", "branch": "main", "file": name});
    let long = "x".repeat((2 << 20) + 1);
    for (name, file, error) in [
        ("a.docx", b"Hello".to_vec(), "document"),
        ("a.docx", b"\xd0\xcf\x11\xe0".to_vec(), "protected"),
        // Its reader has to see it first.
        ("a.doc", b"\xd0\xcf\x11\xe0".to_vec(), "document"),
        ("a.docx", document("<a"), "broken"),
        ("a.docx", vec![0; (20 << 20) + 1], "file"),
        ("a.docx", word(&long), "limit"),
        ("", word("a"), "name"),
    ] {
        assert_eq!(p.run_with(&ask(name), &file), json!({"error": error}));
        assert_eq!(inspect(&ask(name), &file), json!({"error": error}));
        let first = json!({"title": "T", "file": name, "message": "m"});
        assert!(Project::from_document(Memory::default(), &request(first), &file).is_err());
    }
    assert_eq!(import(&mut p, "council"), json!({"error": "moved"}));
    let forgotten = receive(&mut p, &word("Agreement"));
    assert_eq!(forgotten["reason"], "far");
    p.run(&json!({"do": "forget"}));
    let first = head(&p, "main");
    assert_eq!(
        review(&mut p, &first, None, json!([])),
        json!({"error": "unknown"})
    );
    assert_eq!(p.run(&json!({"do": "state"})), before);
}

#[test]
fn text_waiting_on_the_source_branch_is_not_overwritten() {
    let mut p = start(&word(V1));
    let first = head(&p, "main");
    bring(&mut p, &word(&V1.replace("30", "45")), "council", false);
    write(&mut p, "council", "Mine");
    receive(&mut p, &word(&V1.replace("30", "60")));
    review(&mut p, &first, Some("council"), json!([]));
    assert_eq!(import(&mut p, "council"), json!({"error": "uncommitted"}));
    let state = p.run(&json!({"do": "state", "branch": "council"}));
    assert_eq!(common::text(&state), "Mine");
}

/// `fixtures/import.json` lists requests and answers. The browser must give the same ones.
#[test]
fn the_import_scenario_gets_the_expected_answers() {
    let root = env!("CARGO_MANIFEST_DIR");
    let steps = std::fs::read(format!("{root}/fixtures/import.json")).unwrap();
    let steps: Vec<[Value; 2]> = serde_json::from_slice(&steps).unwrap();
    let path = std::env::temp_dir().join(format!("docgit-import-{}", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let name = |request: &Value| request["file"].as_str().map(fixture).unwrap_or_default();
    let create = &steps[0][0];
    let mut memory = Project::from_document(Memory::default(), create, &name(create)).unwrap();
    let file = Sqlite::create(&path).unwrap();
    let mut file = Project::from_document(file, create, &name(create)).unwrap();
    for (i, [request, expected]) in steps.iter().enumerate() {
        let state = json!({"do": "state"});
        let request = if i == 0 { &state } else { request };
        let bytes = if i == 0 { Vec::new() } else { name(request) };
        let answer = match request["do"] == "inspect" {
            true => inspect(request, &bytes),
            false => file.run_with(request, &bytes),
        };
        if request["do"] != "inspect" {
            assert_eq!(answer, memory.run_with(request, &bytes), "step {i}");
        }
        assert_eq!(answer, *expected, "step {i}: {request}");
    }
    drop(file);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn markdown_and_verified_word_copy() {
    let source = fixture("terms.md");
    let ask = request(json!({"title":"Draft","file":"terms.MD","message":"Start"}));
    let mut p = Project::from_document(Memory::default(), &ask, &source).unwrap();
    let at = head(&p, "main");
    assert_eq!(p.original(&json!({"commit":at})).unwrap(), source);
    let bytes = p.export(&request(json!({"branch":"main"}))).unwrap();
    let raw = String::from_utf8_lossy(&bytes);
    for private in [
        "Private Metadata",
        "Chair",
        "docProps",
        "<w:del",
        "<w:ins ",
        "comments.xml",
    ] {
        assert!(!raw.contains(private));
    }
    let parsed = read(&bytes).unwrap();
    assert_eq!(
        parsed.blocks,
        docgit_core::formats::markdown::read(&source)
            .unwrap()
            .blocks
    );
    let mut p = Project::open(p.into_store().into_backend()).unwrap();
    let next = common::paragraph(&common::fresh(), "Another version");
    p.run(&json!({"do":"save","doc":[next]}));
    p.run(&json!({"do":"prepare"}));
    let saved = p.run(&request(json!({"do":"commit","message":"Next"})));
    assert!(saved["error"].is_null(), "{saved}");
    let back = receive(&mut p, &bytes);
    assert_eq!(back["from"], at);
    assert_eq!(back["reason"], "receipt");
    write(&mut p, "main", "Not committed");
    assert!(matches!(
        p.export(&request(json!({"branch":"main"}))),
        Err(docgit_core::store::Error::Uncommitted(_))
    ));
    assert_eq!(p.export(&request(json!({"commit":at}))).unwrap(), bytes);
}

#[test]
fn markdown_limits_and_inert_content() {
    use docgit_core::formats::markdown::read;
    for data in [
        &b"\xff"[..],
        b"bad\0file",
        b"   ",
        &vec![b'a'; (2 << 20) + 1],
    ] {
        assert!(read(data).is_err());
    }
    let doc=read(b"![label](https://example.com/image.png) [click](javascript:alert)\n\n<script>evil()</script>\n\n~~~\nx<y\n~~~").unwrap();
    assert!(
        doc.found
            .is_superset(&["images", "html", "unsafeLink", "code"].into())
    );
    assert_eq!(doc.lines[0], "label click");
    assert!(doc.blocks[0].marks().iter().all(|m| m.is_empty()));
    assert!(!doc.lines.join("").contains("evil"));
}

#[test]
fn clean_copy_keeps_styled_blocks_and_notes() {
    let source = read(&fixture("fr-styled.docx")).unwrap();
    let bytes = docgit_core::formats::export::clean(&source.blocks, &source.page).unwrap();
    assert_eq!(read(&bytes).unwrap().blocks, source.blocks);
}

#[test]
fn receipts_distinguish_tracked_edits_and_ask_on_ties() {
    let mut p = start(&word("First"));
    let first = head(&p, "main");
    let export = |p: &mut Project<Memory>| p.export(&request(json!({"branch":"main"}))).unwrap();
    let bytes = export(&mut p);
    commit(&mut p, "Second");
    let tracked = body(
        r#"<w:p><w:del w:author="Private Author"><w:r><w:delText>First</w:delText></w:r></w:del><w:ins><w:r><w:t>Proposal</w:t></w:r></w:ins></w:p>"#,
    );
    let back = receive(&mut p, &tracked);
    assert_eq!(back["from"], first);
    assert_eq!(back["reason"], "sent");
    let clean = export(&mut start(&tracked));
    let xml = String::from_utf8_lossy(&clean);
    assert!(xml.contains("Proposal"));
    assert!(!xml.contains("Private Author") && !xml.contains("First"));
    commit(&mut p, "First");
    assert_eq!(export(&mut p), bytes);
    let back = receive(&mut p, &bytes);
    assert_eq!(back["reason"], "tie");
    assert!(back["from"].is_null());
    assert!(p.store().verify().unwrap().is_empty());
}

#[test]
fn separate_chapter_is_atomic_and_reversible() {
    let source = b"# Energy\n\nAlready here\n\n# Transport\n\nRail";
    let first = request(json!({"title":"Plan","file":"plan.md","message":"Start"}));
    let mut p = Project::from_document(Memory::default(), &first, source).unwrap();
    let from = head(&p, "main");
    let file = b"# Energy\n\nAlready here\n\n**Solar** panels\n\nWind";
    p.run_with(&json!({"do":"receive","file":"energy.md"}), file);
    let review = p.run(&json!({"do":"outline","from":from}));
    assert_eq!(review["rows"][0]["duplicate"], true);
    assert_eq!(review["rows"][1]["duplicate"], true);
    assert_eq!(review["rows"][2]["slot"], 2);
    let mut submit = request(
        json!({"do":"contribute","from":from,"onto":"energy","source":"Energy","message":"Placed","receivedMessage":"Original"}),
    );
    for invalid in [
        json!([null]),
        json!([null, null, 1, 2]),
        json!([null, null, null, null]),
    ] {
        submit["placements"] = invalid;
        assert!(p.run(&submit)["error"].is_string());
        assert_eq!(p.store().branches().unwrap().len(), 1);
    }
    submit["placements"] = json!([null, null, 2, 2]);
    submit["onto"] = json!("bad name");
    assert_eq!(p.run(&submit)["error"], "name");
    assert_eq!(p.store().operations().unwrap().len(), 1);
    submit["onto"] = json!("energy");
    let result = p.run(&submit);
    assert_eq!(result["branch"], "main", "{result}");
    let assembled = p.run(&json!({"do":"state","branch":"energy"}));
    assert_eq!(
        common::text(&assembled),
        "Energy\nAlready here\nSolar panels\nWind\nTransport\nRail"
    );
    assert_eq!(assembled["history"].as_array().unwrap().len(), 3);
    let raw = &assembled["history"][1]["id"];
    assert_eq!(p.original(&json!({"commit":raw})).unwrap(), file);
    let received = p.run(&json!({"do":"read","commit":raw}));
    assert_eq!(assembled["doc"][2], received["doc"][2]);
    assert_eq!(p.store().operations().unwrap().len(), 2);
    assert_eq!(
        p.run(&request(json!({"do":"undo"})))["branches"],
        json!(["main"])
    );
    let mut reopened = Project::open(p.into_store().into_backend()).unwrap();
    let back = reopened.run(&request(json!({"do":"redo"})));
    assert_eq!(back["branches"], json!(["energy", "main"]));
    assert_eq!(head(&reopened, "energy"), result["imported"]);
    assert_eq!(head(&reopened, "main"), from);
    assert!(reopened.store().verify().unwrap().is_empty());
}

#[test]
fn unchanged_plain_xml_survives_without_private_attributes_or_hidden_runs() {
    let safe = "<w:p><w:pPr><w:keepNext/></w:pPr><w:r><w:t>Pub</w:t><w:t>lic</w:t></w:r></w:p>";
    let tagged = safe.replace("<w:p>", r#"<w:p w:rsidR="DEADC0DE">"#);
    let extra = "<w:p><w:r><w:t>Keep</w:t></w:r><!--private-marker--></w:p>";
    let mut p = start(&body(&format!("{tagged}{extra}")));
    let bytes = p
        .export(&request(json!({"branch":"main","format":"docx"})))
        .unwrap();
    assert_eq!(text(&bytes).lines, ["Public", "Keep"]);
    let xml = String::from_utf8_lossy(&bytes);
    assert!(xml.contains(safe));
    assert!(!xml.contains("private-marker"));
    assert!(!xml.contains("DEADC0DE"));
}
