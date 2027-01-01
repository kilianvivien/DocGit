//! A Word file that comes back as it left: its styles, lists, headers and sections, and the XML
//! of what nobody touched. What nobody sees in it does not leave.
use docgit_core::{formats::docx::read, project::Project, store::Memory};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

mod common;

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const REL: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

fn request(mut request: Value) -> Value {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let count = COUNT.fetch_add(1, Relaxed);
    request["seed"] = json!(format!("{count:032x}"));
    request["who"] = json!("Chair");
    request["time"] = json!(1_790_000_000 + count);
    request
}

/// A file as Word writes them: every part leads to the next, and much of it is not text.
fn contract(body: &str) -> Vec<u8> {
    let part = |root: &str, inner: &str| {
        format!(
            r#"<w:{root} xmlns:w="{W}" xmlns:r="{R}" xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml">{inner}</w:{root}>"#
        )
    };
    let links = [
        ("s", "styles", "styles.xml", ""),
        ("n", "numbering", "numbering.xml", ""),
        ("g", "settings", "settings.xml", ""),
        ("t", "theme", "theme/theme1.xml", ""),
        ("h", "header", "header1.xml", ""),
        ("u", "header", "header2.xml", ""),
        ("f", "footer", "footer1.xml", ""),
        ("m", "footnotes", "footnotes.xml", ""),
        (
            "l",
            "hyperlink",
            "https://example.com/terms",
            r#" TargetMode="External""#,
        ),
        ("x", "customXml", "../customXml/item1.xml", ""),
    ]
    .map(|(id, kind, to, more)| {
        format!(r#"<Relationship Id="{id}" Type="{R}/{kind}" Target="{to}"{more}/>"#)
    })
    .concat();
    let theme = r#"<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="SECRET theme"><a:themeElements><a:clrScheme name="SECRET colours"><a:dk1><a:sysClr val="windowText" lastClr="000000"/></a:dk1></a:clrScheme><a:fontScheme name="SECRET fonts"><a:majorFont><a:latin typeface="Cambria"/></a:majorFont><a:minorFont><a:latin typeface="Calibri"/></a:minorFont></a:fontScheme></a:themeElements><a:objectDefaults/></a:theme>"#;
    let styles = r#"<w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:asciiTheme="minorHAnsi" w:hAnsiTheme="minorHAnsi"/><w:sz w:val="22"/><w:lang w:val="en-GB"/><w14:ligatures w14:val="SECRET"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="160" w:line="259" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults><w:latentStyles w:count="376"/>
<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:rsid w:val="00AB12CD"/></w:style>
<w:style w:type="table" w:default="1" w:styleId="TableauNormal"><w:name w:val="Normal Table"/><w:tblPr><w:tblInd w:w="0" w:type="dxa"/><w:tblCellMar><w:left w:w="108" w:type="dxa"/></w:tblCellMar></w:tblPr></w:style>
<w:style w:type="paragraph" w:styleId="Titre1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:next w:val="Clause"/><w:qFormat/><w:pPr><w:keepNext/><w:numPr><w:numId w:val="7"/></w:numPr><w:spacing w:before="480"/><w:outlineLvl w:val="0"/></w:pPr><w:rPr><w:rFonts w:asciiTheme="majorHAnsi"/><w:b/><w:color w:val="2E74B5" w:themeColor="accent1" w:themeShade="BF"/><w:sz w:val="32"/></w:rPr></w:style>
<w:style w:type="paragraph" w:customStyle="1" w:styleId="Clause"><w:name w:val="Contract clause"/><w:basedOn w:val="Normal"/><w:pPr><w:pBdr><w:left w:val="single" w:sz="12" w:space="8" w:color="2E74B5"/></w:pBdr><w:tabs><w:tab w:val="left" w:pos="1134"/></w:tabs><w:spacing w:line="280" w:lineRule="exact"/></w:pPr></w:style>
<w:style w:type="paragraph" w:customStyle="1" w:styleId="Unused"><w:name w:val="SECRET style"/></w:style>
<w:style w:type="table" w:customStyle="1" w:styleId="Prices"><w:name w:val="Price table"/><w:basedOn w:val="TableauNormal"/><w:tblPr><w:tblBorders><w:top w:val="single" w:sz="4" w:color="auto"/><w:bottom w:val="single" w:sz="4" w:color="auto"/><w:insideH w:val="single" w:sz="4" w:color="auto"/></w:tblBorders></w:tblPr></w:style>
<w:style w:type="paragraph" w:styleId="Notedebasdepage"><w:name w:val="footnote text"/><w:rPr><w:sz w:val="18"/></w:rPr></w:style>
<w:style w:type="character" w:styleId="Appelnotedebasdep"><w:name w:val="footnote reference"/><w:rPr><w:vertAlign w:val="superscript"/></w:rPr></w:style>"#;
    let numbering = r#"<w:abstractNum w:abstractNumId="3"><w:nsid w:val="5EC4E700"/><w:multiLevelType w:val="multilevel"/><w:tmpl w:val="5EC4E701"/><w:lvl w:ilvl="0" w:tplc="5EC4E702"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:pStyle w:val="Titre1"/><w:suff w:val="space"/><w:lvlText w:val="Article %1"/><w:lvlJc w:val="left"/><w:pPr><w:ind w:left="0" w:firstLine="0"/></w:pPr></w:lvl><w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1.%2"/><w:lvlJc w:val="left"/><w:pPr><w:ind w:left="720" w:hanging="720"/></w:pPr></w:lvl></w:abstractNum><w:abstractNum w:abstractNumId="4"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="bullet"/><w:lvlText w:val="SECRET"/></w:lvl></w:abstractNum><w:num w:numId="7"><w:abstractNumId w:val="3"/></w:num><w:num w:numId="9"><w:abstractNumId w:val="4"/></w:num>"#;
    let settings = r#"<w:zoom w:percent="120"/><w:attachedTemplate r:id="SECRET"/><w:defaultTabStop w:val="709"/><w:compat><w:compatSetting w:name="compatibilityMode" w:uri="http://schemas.microsoft.com/office/word" w:val="15"/></w:compat><w:rsids><w:rsid w:val="00AB12CD"/></w:rsids><w:docVars><w:docVar w:name="SECRET" w:val="SECRET"/></w:docVars>"#;
    let field = |name: &str| {
        format!(
            r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> {name} </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>1</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r>"#
        )
    };
    let all = [
        (
            "_rels/.rels",
            format!(
                r#"<Relationships xmlns="{REL}"><Relationship Id="a" Type="{R}/officeDocument" Target="word/document.xml"/><Relationship Id="b" Type="{R}/extended-properties" Target="docProps/app.xml"/></Relationships>"#
            ),
        ),
        (
            "docProps/app.xml",
            "<Properties><Company>SECRET</Company></Properties>".into(),
        ),
        ("customXml/item1.xml", "<x>SECRET</x>".into()),
        (
            "word/_rels/document.xml.rels",
            format!(r#"<Relationships xmlns="{REL}">{links}</Relationships>"#),
        ),
        (
            "word/document.xml",
            part(
                "document",
                &format!("<w:body>{body}{}</w:body>", section("")),
            ),
        ),
        ("word/styles.xml", part("styles", styles)),
        ("word/numbering.xml", part("numbering", numbering)),
        ("word/settings.xml", part("settings", settings)),
        ("word/theme/theme1.xml", theme.into()),
        (
            "word/header1.xml",
            part(
                "hdr",
                r#"<w:p><w:pPr><w:pBdr><w:bottom w:val="single" w:sz="6" w:space="1" w:color="2E74B5"/></w:pBdr></w:pPr><w:r><w:rPr><w:b/><w:color w:val="2E74B5"/></w:rPr><w:t>Ferry agreement</w:t></w:r></w:p>"#,
            ),
        ),
        (
            "word/header2.xml",
            part(
                "hdr",
                r#"<w:p><w:r><w:t>SECRET header of even pages</w:t></w:r></w:p>"#,
            ),
        ),
        (
            "word/footer1.xml",
            part(
                "ftr",
                &format!(
                    r#"<w:sdt><w:sdtPr><w:alias w:val="SECRET"/></w:sdtPr><w:sdtContent><w:p><w:pPr><w:jc w:val="center"/></w:pPr>{}</w:p></w:sdtContent></w:sdt>"#,
                    field(r"PAGE   \* MERGEFORMAT")
                ),
            ),
        ),
        (
            "word/footnotes.xml",
            part(
                "footnotes",
                r#"<w:footnote w:type="separator" w:id="-1"><w:p/></w:footnote><w:footnote w:id="1"><w:p><w:pPr><w:pStyle w:val="Notedebasdepage"/></w:pPr><w:r><w:rPr><w:rStyle w:val="Appelnotedebasdep"/></w:rPr><w:footnoteRef/></w:r><w:r><w:t xml:space="preserve"> Working days only.</w:t></w:r></w:p></w:footnote><w:footnote w:id="2"><w:p><w:r><w:t>SECRET note</w:t></w:r></w:p></w:footnote>"#,
            ),
        ),
    ];
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, data) in all {
        let how = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        zip.start_file(name, how).unwrap();
        zip.write_all(data.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}
fn section(more: &str) -> String {
    format!(
        r#"<w:sectPr w:rsidR="00AB12CD"><w:headerReference w:type="even" r:id="u"/><w:headerReference w:type="default" r:id="h"/><w:footerReference w:type="default" r:id="f"/>{more}<w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1417" w:right="1417" w:bottom="1417" w:left="1417" w:header="708" w:footer="708" w:gutter="0"/><w:cols w:space="708"/></w:sectPr>"#
    )
}

/// What the parts of a file say, by name.
fn unpacked(file: &[u8], name: &str) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(file)).unwrap();
    let mut out = String::new();
    zip.by_name(name).unwrap().read_to_string(&mut out).unwrap();
    out
}
fn names(file: &[u8]) -> Vec<String> {
    let zip = zip::ZipArchive::new(std::io::Cursor::new(file)).unwrap();
    (zip.file_names())
        .map(|name| name.unwrap().into_owned())
        .collect()
}
/// Every byte of every part, to search for what must not be there.
fn everything(file: &[u8]) -> String {
    names(file)
        .iter()
        .map(|name| name.clone() + &unpacked(file, name))
        .collect()
}

const HEADING: &str =
    r#"<w:p><w:pPr><w:pStyle w:val="Titre1"/></w:pPr><w:r><w:t>Scope</w:t></w:r></w:p>"#;
const CLAUSE: &str = r#"<w:p><w:pPr><w:pStyle w:val="Clause"/><w:keepLines/></w:pPr><w:r><w:rPr><w:spacing w:val="20"/><w:lang w:val="en-GB"/></w:rPr><w:t xml:space="preserve">The ferry sails </w:t></w:r><w:r><w:rPr><w:b/></w:rPr><w:t>daily</w:t></w:r><w:r><w:t>.</w:t></w:r></w:p>"#;
const TABLE: &str = r#"<w:tbl><w:tblPr><w:tblStyle w:val="Prices"/><w:tblW w:w="0" w:type="auto"/><w:tblLook w:val="04A0" w:firstRow="1" w:lastRow="0" w:firstColumn="1" w:lastColumn="0" w:noHBand="0" w:noVBand="1"/></w:tblPr><w:tblGrid><w:gridCol w:w="3000"/><w:gridCol w:w="6000"/></w:tblGrid><w:tr><w:tc><w:tcPr><w:tcW w:w="3000" w:type="dxa"/><w:shd w:val="clear" w:color="auto" w:fill="DEEAF6"/></w:tcPr><w:p><w:pPr><w:keepNext/></w:pPr><w:r><w:t>Adult</w:t></w:r></w:p></w:tc><w:tc><w:tcPr><w:tcW w:w="6000" w:type="dxa"/></w:tcPr><w:p><w:pPr><w:spacing w:after="0"/><w:jc w:val="right"/></w:pPr><w:r><w:t>12 euros</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#;

fn start(file: &[u8]) -> Project<Memory> {
    let first = json!({"title": "Draft", "file": "draft.docx", "message": "First version"});
    Project::from_document(Memory::default(), &request(first), file).unwrap()
}
fn copy(p: &mut Project<Memory>, more: Value) -> Vec<u8> {
    let mut ask = json!({"branch": "main", "format": "docx"});
    ask.as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    p.export(&request(ask)).unwrap()
}
fn commit(p: &mut Project<Memory>, change: impl Fn(&mut Vec<Value>)) {
    let mut doc = p.run(&json!({"do": "state", "branch": "main"}))["doc"].take();
    change(doc.as_array_mut().unwrap());
    for ask in [
        json!({"do": "save", "branch": "main", "doc": doc}),
        json!({"do": "prepare"}),
        json!({"do": "commit", "branch": "main", "message": "Next"}),
    ] {
        let done = p.run(&request(ask));
        assert!(done["error"].is_null(), "{done}");
    }
}
/// The block whose words are these.
fn find(doc: &mut [Value], words: &str) -> usize {
    (doc.iter())
        .position(|b| b["runs"].is_array() && common::line(b) == words)
        .unwrap_or_else(|| panic!("{words} in {doc:?}"))
}
fn plan(p: &mut Project<Memory>, more: Value) -> Value {
    let mut ask = json!({"do": "rehearse", "branch": "main"});
    ask.as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    p.run(&ask)
}

#[test]
fn an_untouched_file_keeps_its_xml_styles_lists_headers_and_settings() {
    let file = contract(&format!("{HEADING}{CLAUSE}{TABLE}{CLAUSE}"));
    let mut p = start(&file);
    let out = copy(&mut p, json!({}));
    let body = unpacked(&out, "word/document.xml");
    for own in [HEADING, CLAUSE, TABLE] {
        assert!(body.contains(own), "{body}");
    }
    let styles = unpacked(&out, "word/styles.xml");
    for own in [
        r#"<w:name w:val="Contract clause"/>"#,
        r#"<w:left w:val="single" w:sz="12" w:space="8" w:color="2E74B5"/>"#,
        r#"<w:spacing w:line="280" w:lineRule="exact"/>"#,
        r#"<w:name w:val="heading 1"/>"#,
        r#"w:themeColor="accent1""#,
        r#"<w:next w:val="Clause"/>"#,
        r#"<w:name w:val="Price table"/>"#,
    ] {
        assert!(styles.contains(own), "{own} in {styles}");
    }
    let lists = unpacked(&out, "word/numbering.xml");
    assert!(
        lists.contains(r#"<w:lvlText w:val="Article %1"/>"#),
        "{lists}"
    );
    assert!(unpacked(&out, "word/settings.xml").contains(r#"w:val="709""#));
    assert!(unpacked(&out, "word/theme/theme1.xml").contains("Cambria"));
    // The header and the footer are those of the file, with their look.
    let around: String = (names(&out)
        .iter()
        .filter(|n| n.starts_with("word/original")))
    .map(|n| unpacked(&out, n))
    .collect();
    assert!(
        around.contains("w:pBdr") && around.contains("MERGEFORMAT"),
        "{around}"
    );
    assert_eq!(plan(&mut p, json!({}))["kept"], 4);
    assert_eq!(read(&out).unwrap().blocks, read(&file).unwrap().blocks);
}

#[test]
fn nothing_unseen_leaves_with_a_copy() {
    let hidden = [
        // Words that Word does not show.
        r#"<w:p><w:r><w:t>Seen 1</w:t></w:r><w:r><w:rPr><w:vanish/></w:rPr><w:t>SHOWN</w:t></w:r></w:p>"#,
        // Deleted and moved words, names and dates.
        r#"<w:p w:rsidR="00AB12CD" w14:paraId="5EC4E700"><w:del w:id="1" w:author="SECRET" w:date="2026-01-01T00:00:00Z"><w:r><w:delText>SECRET</w:delText></w:r></w:del><w:ins w:id="2" w:author="SECRET"><w:r><w:t>Seen 2</w:t></w:r></w:ins></w:p>"#,
        r#"<w:p><w:pPr><w:pPrChange w:id="3" w:author="SECRET"><w:pPr><w:jc w:val="center"/></w:pPr></w:pPrChange></w:pPr><w:bookmarkStart w:id="4" w:name="SECRET"/><w:r><w:t>Seen 3</w:t></w:r><w:bookmarkEnd w:id="4"/><!-- SECRET --></w:p>"#,
        r#"<w:p><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText> INCLUDETEXT "SECRET.docx" </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>Seen 4</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#,
        r#"<w:sdt><w:sdtPr><w:tag w:val="SECRET"/></w:sdtPr><w:sdtContent><w:p><w:r><w:t>Seen 5</w:t></w:r></w:p></w:sdtContent></w:sdt>"#,
        r#"<w:p><w:hyperlink r:id="l" w:tooltip="SECRET"><w:r><w:t>Seen 6</w:t></w:r></w:hyperlink></w:p>"#,
        r#"<w:p><w:r><w:rPr><w:color w:val="SECRET"/></w:rPr><w:t>Seen 7</w:t></w:r></w:p>"#,
        r#"<w:tbl><w:tblPr><w:tblCaption w:val="SECRET"/><w:tblDescription w:val="SECRET"/></w:tblPr><w:tr><w:tc><w:p><w:r><w:t>Seen 8</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#,
        r#"<w:p><w:r><w:t>Seen 9</w:t></w:r><w:r><w:commentReference w:id="9"/></w:r></w:p>"#,
        r#"<w:p><w:pPr><w:pStyle w:val="Clause"/></w:pPr><w:r><w:t>Seen 10</w:t></w:r></w:p>"#,
    ];
    let mut p = start(&contract(&hidden.concat()));
    let out = copy(&mut p, json!({}));
    let all = everything(&out);
    for secret in [
        "SECRET",
        "5EC4E7",
        "00AB12CD",
        "2026-01-01",
        "docProps",
        "customXml",
    ] {
        assert!(!all.contains(secret), "{secret}");
    }
    let lines = read(&out).unwrap().lines;
    for i in 1..=10 {
        assert!(
            lines.iter().any(|l| l.starts_with(&format!("Seen {i}"))),
            "{lines:?}"
        );
    }
    // One passage with something odd does not cost the others theirs.
    assert!(all.contains(hidden[9]), "{all}");
}

#[test]
fn one_edit_stays_in_its_passage_and_keeps_its_properties() {
    let other = CLAUSE.replace("The ferry sails ", "Tickets are sold ");
    let mut p = start(&contract(&format!("{HEADING}{CLAUSE}{TABLE}{other}")));
    let from = p.run(&json!({"do": "state", "branch": "main"}))["history"][0]["id"].clone();
    commit(&mut p, |doc| {
        let at = find(doc, "The ferry sails daily.");
        doc[at]["runs"] = json!([["The ferry sails weekly."]]);
    });
    let shape = r#"<w:pPr><w:pStyle w:val="Clause"/><w:keepLines/></w:pPr>"#;
    for more in [json!({}), json!({"since": from})] {
        let out = copy(&mut p, more.clone());
        let body = unpacked(&out, "word/document.xml");
        for own in [HEADING, TABLE, &other] {
            assert!(body.contains(own), "{more} {body}");
        }
        assert_eq!(body.matches(shape).count(), 2, "{body}");
        assert_eq!(body.contains("<w:del "), more["since"].is_string());
        let seen = plan(&mut p, more);
        assert_eq!(
            (&seen["kept"], &seen["shaped"], &seen["made"]),
            (&json!(3), &json!(1), &json!(0))
        );
    }
}

#[test]
fn a_cell_changes_alone() {
    let mut p = start(&contract(&format!("{CLAUSE}{TABLE}{CLAUSE}")));
    let from = p.run(&json!({"do": "state", "branch": "main"}))["history"][0]["id"].clone();
    commit(&mut p, |doc| {
        let table = doc.iter_mut().find(|b| b["kind"] == "table").unwrap();
        table["rows"][0][1]["runs"] = json!([["14 euros"]]);
    });
    for more in [json!({}), json!({"since": from})] {
        let body = unpacked(&copy(&mut p, more), "word/document.xml");
        assert!(body.contains(r#"<w:tblStyle w:val="Prices"/>"#), "{body}");
        assert!(body.contains(r#"<w:pPr><w:keepNext/></w:pPr><w:r><w:t>Adult</w:t></w:r>"#));
        assert!(
            body.contains(r#"<w:pPr><w:spacing w:after="0"/><w:jc w:val="right"/></w:pPr>"#),
            "{body}"
        );
    }
}

#[test]
fn a_new_passage_goes_on_like_the_one_above() {
    let second = HEADING.replace("Scope", "Prices");
    let mut p = start(&contract(&format!("{HEADING}{CLAUSE}{second}{CLAUSE}")));
    commit(&mut p, |doc| {
        let at = find(doc, "Scope");
        let mut title = doc[at].clone();
        (title["id"], title["runs"]) = (json!(common::fresh()), json!([["Seats"]]));
        let mut clause = doc[1].clone();
        (clause["id"], clause["runs"]) = (json!(common::fresh()), json!([["Sixty seats."]]));
        doc.splice(2..2, [title, clause]);
    });
    let out = copy(&mut p, json!({}));
    let body = unpacked(&out, "word/document.xml");
    assert_eq!(
        body.matches(r#"<w:pStyle w:val="Titre1"/>"#).count(),
        3,
        "{body}"
    );
    assert_eq!(
        body.matches(r#"<w:pStyle w:val="Clause"/>"#).count(),
        3,
        "{body}"
    );
    // The titles still count by themselves: 1, 2 and 3.
    assert!(!read(&out).unwrap().found.contains("numbering"));
    let seen = plan(&mut p, json!({}));
    assert_eq!(
        (&seen["kept"], &seen["shaped"]),
        (&json!(4), &json!(2)),
        "{seen}"
    );
}

#[test]
fn notes_links_and_sections_are_kept_with_new_numbers() {
    let note = r#"<w:p><w:r><w:t>Notice of ten days</w:t></w:r><w:r><w:rPr><w:rStyle w:val="Appelnotedebasdep"/></w:rPr><w:footnoteReference w:id="1"/></w:r></w:p>"#;
    let link = r#"<w:p><w:hyperlink r:id="l"><w:r><w:rPr><w:u w:val="single"/></w:rPr><w:t>The terms</w:t></w:r></w:hyperlink></w:p>"#;
    let turned = format!(
        "<w:p><w:pPr>{}</w:pPr><w:r><w:t>A wide page</w:t></w:r></w:p>",
        section("").replace(
            r#"w:w="11906" w:h="16838""#,
            r#"w:w="16838" w:h="11906" w:orient="landscape""#
        )
    );
    let file = contract(&format!("{note}{link}{turned}{CLAUSE}"));
    let mut p = start(&file);
    let out = copy(&mut p, json!({}));
    let body = unpacked(&out, "word/document.xml");
    assert_eq!(body.matches("<w:sectPr>").count(), 2, "{body}");
    assert!(body.contains(r#"w:orient="landscape""#));
    let notes = unpacked(&out, "word/footnotes.xml");
    assert!(notes.contains(r#"<w:pStyle w:val="Notedebasdepage"/>"#) && !notes.contains("SECRET"));
    assert!(unpacked(&out, "word/_rels/document.xml.rels").contains("https://example.com/terms"));
    let (now, was) = (read(&out).unwrap(), read(&file).unwrap());
    assert_eq!(now.blocks, was.blocks);
    assert_eq!(plan(&mut p, json!({}))["lost"], json!([]));
    // Another setup of the pages is one for the whole document.
    let mut page = p.run(&json!({"do": "state", "branch": "main"}))["page"].clone();
    page["header"][0] = json!("Another header");
    let done = p.run(&request(
        json!({"do": "page", "branch": "main", "page": page}),
    ));
    assert!(done["error"].is_null(), "{done}");
    commit(&mut p, |_| {});
    let out = copy(&mut p, json!({}));
    let body = unpacked(&out, "word/document.xml");
    assert_eq!(body.matches("<w:sectPr>").count(), 1, "{body}");
    assert!(
        everything(&out).contains("Another header")
            && !everything(&out).contains("Ferry agreement")
    );
    assert!(body.contains(CLAUSE));
}

#[test]
fn a_file_with_odd_definitions_still_makes_a_copy() {
    // The strict form of the format, a list that borrows its levels, and a usual size that each
    // word names itself.
    let file = contract(&format!("{HEADING}{CLAUSE}"));
    let strict = common::edited(&file, "word/document.xml", |xml| {
        xml.replace(W, "http://purl.oclc.org/ooxml/wordprocessingml/main")
    });
    let borrowed = common::edited(&file, "word/numbering.xml", |xml| {
        xml.replace(
            r#"<w:multiLevelType w:val="multilevel"/>"#,
            r#"<w:numStyleLink w:val="X"/>"#,
        )
    });
    for file in [strict, borrowed] {
        let mut p = start(&file);
        let out = copy(&mut p, json!({}));
        assert_eq!(
            read(&out).unwrap().lines,
            ["Scope", "The ferry sails daily."]
        );
        assert_eq!(plan(&mut p, json!({}))["kept"], 0);
    }
    let large = |line: &str| {
        format!(r#"<w:p><w:r><w:rPr><w:sz w:val="26"/></w:rPr><w:t>{line}</w:t></w:r></w:p>"#)
    };
    let mut p = start(&contract(
        &(large("One line of text") + &large("Another line of text")),
    ));
    commit(&mut p, |doc| {
        let at = find(doc, "One line of text");
        doc[at]["runs"] = json!([["One new line of text"]]);
    });
    let seen = plan(&mut p, json!({}));
    let body = unpacked(&copy(&mut p, json!({})), "word/document.xml");
    assert!(
        body.contains(&large("Another line of text")),
        "{seen} {body}"
    );
    assert!(body.contains(&large("Another line of text")));
    assert_eq!(body.matches(r#"<w:sz w:val="26"/>"#).count(), 2, "{body}");
}

#[test]
fn a_style_that_would_change_new_words_is_overruled_for_them_alone() {
    let file = common::edited(
        &contract(&format!("{HEADING}{CLAUSE}")),
        "word/styles.xml",
        |xml| {
            xml.replace(
            "</w:styles>",
            r#"<w:style w:type="paragraph" w:styleId="Citation"><w:name w:val="Quote"/><w:pPr><w:ind w:left="900"/><w:jc w:val="center"/></w:pPr><w:rPr><w:i/><w:caps/></w:rPr></w:style></w:styles>"#,
        )
        },
    );
    let mut p = start(&file);
    commit(&mut p, |doc| {
        doc.push(json!({"id": common::fresh(), "kind": "quote", "runs": [["Plain words, "], ["slanted ones", "em"]]}));
    });
    let body = unpacked(&copy(&mut p, json!({})), "word/document.xml");
    assert!(body.contains(r#"<w:pStyle w:val="Citation"/>"#), "{body}");
    assert!(body.contains(r#"<w:jc w:val="left"/>"#) && body.contains(r#"<w:i w:val="0"/>"#));
    assert!(body.contains(CLAUSE));
    let seen = plan(&mut p, json!({}));
    assert_eq!(
        (&seen["kept"], &seen["made"]),
        (&json!(2), &json!(1)),
        "{seen}"
    );
}

#[test]
fn a_suggestion_and_an_ordinary_file_start_from_the_original_too() {
    let mut p = start(&contract(&format!("{HEADING}{CLAUSE}{TABLE}{HEADING}")));
    let mut doc = p.run(&json!({"do": "state", "branch": "main"}))["doc"].take();
    let doc = doc.as_array_mut().unwrap();
    let clause = find(doc, "The ferry sails daily.");
    let place = json!([{"block": doc[clause]["id"], "from": 4, "to": 9}]);
    let ask = json!({"do": "discuss", "act": "start", "places": place, "instead": "boat"});
    let talk = p.run(&request(ask));
    assert!(talk["error"].is_null(), "{talk}");
    commit(&mut p, |_| {});
    let suggested = copy(
        &mut p,
        json!({"suggestion": talk["comments"][0]["id"].clone()}),
    );
    let word = read(&suggested).unwrap();
    assert_eq!(word.lines[1], "The boat sails daily.");
    assert_eq!(word.rejected.unwrap()[1], "The ferry sails daily.");
    // What is saved over the file is in no commit yet.
    let ordinary = p.ordinary("main", "docx").unwrap();
    for out in [suggested, ordinary] {
        let body = unpacked(&out, "word/document.xml");
        assert_eq!(body.matches(HEADING).count(), 2, "{body}");
        assert!(body.contains(TABLE), "{body}");
        assert!(unpacked(&out, "word/styles.xml").contains("Contract clause"));
        assert!(!everything(&out).contains("SECRET"));
    }
}

/// Notes, headers and paper are not taken in from a returned file, so they are named.
#[test]
fn what_a_returned_file_changed_beside_the_words_is_named() {
    let note = r#"<w:p><w:r><w:t>Pay in 30 days</w:t></w:r><w:r><w:footnoteReference w:id="1"/></w:r><w:r><w:t>.</w:t></w:r></w:p>"#;
    let mut p = start(&contract(&format!(
        "{HEADING}{CLAUSE}{note}{TABLE}{CLAUSE}"
    )));
    let from = json!(p.store().branches().unwrap()["main"].to_string());
    let sent = copy(&mut p, json!({}));
    let mut look = |file: &[u8]| {
        let ask = json!({"do": "receive", "branch": "main", "file": "returned.docx"});
        let found = p.run_with(&ask, file);
        assert!(found["error"].is_null(), "{found}");
        let ask = json!({"do": "review", "from": from, "answers": []});
        let seen = p.run(&request(ask));
        assert_eq!(seen["changes"], json!([]), "{seen}");
        seen["beyond"].clone()
    };
    let change = |part: &str, from: &str, to: &str| {
        common::edited(&sent, part, |xml| {
            assert!(xml.contains(from), "{xml}");
            xml.replacen(from, to, 1)
        })
    };
    // The same words in another package, and the original that somebody sends back.
    assert_eq!(
        look(&change("word/document.xml", "<w:body>", "<w:body><!-- -->")),
        Value::Null
    );

    let rows = look(&change("word/footnotes.xml", "Working", "Calendar"));
    assert_eq!(rows.as_array().unwrap().len(), 1, "{rows}");
    assert_eq!(rows[0]["style"]["kind"], "note");
    let runs = json!([
        ["del", "Working"],
        ["ins", "Calendar"],
        ["same", " days only."]
    ]);
    assert_eq!(rows[0]["runs"], runs);

    let none = change(
        "word/document.xml",
        r#"<w:footnoteReference w:id="1"/>"#,
        "",
    );
    let rows = look(&none);
    assert_eq!(rows.as_array().unwrap().len(), 1, "{rows}");
    assert_eq!(rows[0]["runs"], json!([["del", "Working days only."]]));

    let header = names(&sent).into_iter();
    let header = header.filter(|name| name.ends_with(".xml"));
    let mut header = header.filter(|name| unpacked(&sent, name).contains("Ferry agreement"));
    let rows = look(&change(
        &header.next().unwrap(),
        "Ferry agreement",
        "Boat agreement",
    ));
    assert_eq!(
        rows[0]["page"]["now"]["header"],
        json!(["Boat agreement", "", ""]),
        "{rows}"
    );

    let rows = look(&change("word/document.xml", "DEEAF6", "FFFF00"));
    assert_eq!(rows.as_array().unwrap().len(), 1, "{rows}");
    assert_ne!(rows[0]["was"]["fill"], rows[0]["style"]["fill"]);
}

/// The parts of a live field with its result.
fn field(asks: &str, shows: &str) -> String {
    let edge = |kind: &str| format!(r#"<w:r><w:fldChar w:fldCharType="{kind}"/></w:r>"#);
    format!(
        r#"{}<w:r><w:instrText xml:space="preserve"> {asks} </w:instrText></w:r>{}<w:r><w:t>{shows}</w:t></w:r>{}"#,
        edge("begin"),
        edge("separate"),
        edge("end")
    )
}
fn paragraph(inner: &str) -> String {
    format!("<w:p>{inner}</w:p>")
}
fn run(words: &str) -> String {
    format!(r#"<w:r><w:t xml:space="preserve">{words}</w:t></w:r>"#)
}
fn bookmark(id: usize, name: &str, inner: &str) -> String {
    format!(r#"<w:bookmarkStart w:id="{id}" w:name="{name}"/>{inner}<w:bookmarkEnd w:id="{id}"/>"#)
}
/// The names that a text gives to places, and those that it asks for.
fn names_in(body: &str) -> (Vec<String>, Vec<String>) {
    let after = |sign: &str| -> Vec<String> {
        (body.split(sign).skip(1))
            .map(|s| s.split(['"', ' ']).next().unwrap().to_owned())
            .collect()
    };
    let mut asked = after(" REF ");
    for sign in [" PAGEREF ", " NOTEREF ", r#"w:anchor=""#] {
        asked.extend(after(sign));
    }
    let named = body.split("<w:bookmarkStart ").skip(1);
    let named = named
        .map(|s| s.split(r#"w:name=""#).nth(1).unwrap())
        .map(|s| s.split('"').next().unwrap().to_owned())
        .collect();
    (named, asked)
}

#[test]
fn references_go_on_working_while_their_place_is_there() {
    let title = HEADING.replace(
        "<w:r><w:t>Scope</w:t></w:r>",
        &bookmark(1, "_Ref5EC4E7", &run("Scope")),
    );
    let part =
        paragraph(&(run("Pay ") + &bookmark(2, "SECRET", &run("thirty euros")) + &run(" now.")));
    let away = paragraph(&bookmark(3, "_Ref777", &run("An annex")));
    let uses = paragraph(
        &[
            run("See Article "),
            field(r"REF _Ref5EC4E7 \r \h", "1"),
            run(", "),
            field(r"REF secret \h  \* MERGEFORMAT", "thirty euros"),
            run(" and "),
            format!(
                r#"<w:hyperlink w:anchor="_Ref777" w:tooltip="SECRET">{}</w:hyperlink>"#,
                run("the annex")
            ),
            run(" on page "),
            format!(
                r#"<w:fldSimple w:instr=" PAGEREF _Ref777 \h ">{}</w:fldSimple>"#,
                run("3")
            ),
            run("."),
        ]
        .concat(),
    );
    let figure = paragraph(&(run("Figure ") + &field(r"SEQ Figure \* ARABIC", "1")));
    let lost = paragraph(&(run("Nowhere: ") + &field(r"REF _RefGone \h", "12")));
    let file = contract(
        &[&title, CLAUSE, &part, &away, &uses, &figure, &lost]
            .map(|s| s as &str)
            .concat(),
    );
    let mut p = start(&file);
    let from = p.run(&json!({"do": "state", "branch": "main"}))["history"][0]["id"].clone();

    let out = copy(&mut p, json!({}));
    let body = unpacked(&out, "word/document.xml");
    let (named, asked) = names_in(&body);
    assert_eq!((named.len(), asked.len()), (3, 4), "{body}");
    assert!(asked.iter().all(|name| named.contains(name)), "{body}");
    assert!(
        body.contains(r"\r \h ") && body.contains(r"\h \* MERGEFORMAT"),
        "{body}"
    );
    assert!(body.contains(r" SEQ Figure \* ARABIC "));
    let all = everything(&out);
    for secret in ["SECRET", "secret", "5EC4E7", "RefGone"] {
        assert!(!all.contains(secret), "{secret}");
    }
    assert_eq!(read(&out).unwrap().blocks, read(&file).unwrap().blocks);
    let seen = plan(&mut p, json!({}));
    // One led nowhere already.
    assert_eq!(
        (&seen["kept"], &seen["lost"]),
        (&json!(7), &json!(["fields"]))
    );

    // The number of an edited title and the page of an edited passage are still theirs. A part of
    // edited words is not known any more.
    commit(&mut p, |doc| {
        for (was, now) in [
            ("Scope", "Extent"),
            ("An annex", "The annex"),
            ("Pay thirty euros now.", "Pay forty euros now."),
        ] {
            let at = find(doc, was);
            doc[at]["runs"] = json!([[now]]);
        }
    });
    for more in [json!({}), json!({"since": from})] {
        let out = copy(&mut p, more);
        let body = unpacked(&out, "word/document.xml");
        let (named, asked) = names_in(&body);
        assert_eq!((named.len(), asked.len()), (2, 3), "{body}");
        assert!(asked.iter().all(|name| named.contains(name)), "{body}");
        let lines = read(&out).unwrap().lines;
        assert!(
            lines.contains(&"See Article 1, thirty euros and the annex on page 3.".to_owned()),
            "{lines:?}"
        );
    }

    // Without their place, they are words.
    commit(&mut p, |doc| {
        let at = find(doc, "The annex");
        doc.remove(at);
    });
    let body = unpacked(&copy(&mut p, json!({})), "word/document.xml");
    let (named, asked) = names_in(&body);
    assert_eq!((named.len(), asked.len()), (1, 1), "{body}");
    assert!(
        !body.contains("w:hyperlink") && body.contains("the annex"),
        "{body}"
    );
    assert_eq!(
        plan(&mut p, json!({}))["lost"],
        json!(["bookmarks", "fields"])
    );
}

#[test]
fn odd_references_are_only_words() {
    let edge = |kind: &str| format!(r#"<w:r><w:fldChar w:fldCharType="{kind}"/></w:r>"#);
    let odd = [
        // It is not closed, it stands in another one, or it goes on in the next paragraph.
        edge("begin") + &run("Open 1"),
        field(
            r"REF one \h",
            &("</w:t></w:r>".to_owned() + &field("REF one", "Open 2") + "<w:r><w:t>"),
        ),
        edge("begin") + &run("Open 3") + "</w:p><w:p>" + &edge("end") + &run("Open 4"),
        // An address, an unknown switch, and the name of a file.
        field(r#"HYPERLINK "https://SECRET.example""#, "Open 5"),
        field(r#"REF one \d "SECRET""#, "Open 6"),
        field(r"SEQ SECRET \* ARABIC", "Open 7"),
        // Names that stand twice, end before they start, or hold several paragraphs.
        field(r"REF twice \h", "Open 8"),
        field(r"REF long \h", "Open 9"),
        bookmark(4, "twice", &run("Place 1")),
        bookmark(5, "twice", &run("Place 2")),
        r#"<w:bookmarkStart w:id="6" w:name="long"/>"#.to_owned() + &run("Place 3"),
        run("Place 4") + r#"<w:bookmarkEnd w:id="6"/>"#,
        bookmark(7, "one", &run("Place 5")),
    ];
    let mut p = start(&contract(&odd.map(|inner| paragraph(&inner)).concat()));
    let out = copy(&mut p, json!({}));
    let body = unpacked(&out, "word/document.xml");
    assert!(
        !body.contains("fldChar") && !body.contains("w:bookmarkStart"),
        "{body}"
    );
    assert!(!everything(&out).contains("SECRET"));
    let lines = read(&out).unwrap().lines.join("\n");
    for i in 1..=9 {
        assert!(lines.contains(&format!("Open {i}")), "{lines}");
    }
}

/// Word often puts an edge between two paragraphs, or at the start of the next one.
#[test]
fn a_place_in_a_table_and_one_with_loose_edges_are_found() {
    let table = TABLE.replace(
        "<w:r><w:t>12 euros</w:t></w:r>",
        &bookmark(1, "_Ref1", &run("12 euros")),
    );
    let title = format!(
        r#"<w:bookmarkStart w:id="2" w:name="_Ref2"/>{HEADING}<w:p><w:bookmarkEnd w:id="2"/>{}</w:p>"#,
        run("After it")
    );
    let uses = paragraph(&(field(r"REF _Ref1 \h", "12 euros") + &field(r"REF _Ref2 \h", "Scope")));
    let mut p = start(&contract(&[table, title, uses].concat()));
    let body = unpacked(&copy(&mut p, json!({})), "word/document.xml");
    let (named, asked) = names_in(&body);
    assert_eq!((named.len(), asked.len()), (2, 2), "{body}");
    assert_eq!(body.matches("<w:bookmarkEnd ").count(), 2, "{body}");
    assert_eq!(plan(&mut p, json!({}))["lost"], json!([]));
    // Other words in that cell, and the reference to them is plain.
    commit(&mut p, |doc| {
        let table = doc.iter_mut().find(|b| b["kind"] == "table").unwrap();
        table["rows"][0][1]["runs"] = json!([["14 euros"]]);
    });
    let body = unpacked(&copy(&mut p, json!({})), "word/document.xml");
    let (named, asked) = names_in(&body);
    assert_eq!((named.len(), asked.len()), (1, 1), "{body}");
}

/// A text that another program wrote, with a look of its own.
fn letter() -> Project<Memory> {
    let text = "# Scope\n\nPlain and **strong** words with [a link](https://example.com/a).\n\n1. First\n2. Second\n\n> Quoted\n\n## Details\n\n| Adult | 12 euros |\n| --- | --- |\n| Child | 6 euros |\n";
    let first = json!({"title": "Letter", "file": "letter.md", "message": "First version"});
    let mut p =
        Project::from_document(Memory::default(), &request(first), text.as_bytes()).unwrap();
    commit(&mut p, |doc| {
        let at = find(doc, "Plain and strong words with a link.");
        doc[at]["align"] = json!("center");
        doc[at]["before"] = json!(700);
        doc[at]["runs"][0] = json!(["Plain and ", "size:40", "font:Arial"]);
        doc.push(json!({"id": common::fresh(), "kind": "paragraph", "runs": [["Pay in 30 days"], {"note": {"id": common::fresh(), "kind": "note", "runs": [["Working days."]]}}]}));
    });
    p
}
fn dressed(p: &mut Project<Memory>, template: &[u8], more: Value) -> Result<Vec<u8>, String> {
    let mut ask = json!({"branch": "main", "format": "docx"});
    ask.as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    let copy = p.export_with(&request(ask), template);
    copy.map_err(|e| docgit_core::project::code(&e).to_owned())
}

#[test]
fn a_template_lends_its_look_and_none_of_its_words() {
    let private = paragraph(&bookmark(1, "SECRET", &run("SECRET sample text")));
    let template = contract(&format!("{HEADING}{private}{TABLE}{CLAUSE}"));
    let mut p = letter();
    let before = p.run(&json!({"do": "state", "branch": "main"}))["doc"].clone();
    let from = p.run(&json!({"do": "state", "branch": "main"}))["history"][1]["id"].clone();
    let out = dressed(&mut p, &template, json!({})).unwrap();
    let all = everything(&out);
    for gone in ["SECRET", "The ferry sails", "Arial"] {
        assert!(!all.contains(gone), "{gone}");
    }
    let body = unpacked(&out, "word/document.xml");
    assert!(body.contains(r#"<w:pStyle w:val="Titre1"/>"#), "{body}");
    assert!(!body.contains(r#"w:before="700""#) && !body.contains(r#"w:val="40""#));
    assert!(body.contains(r#"<w:jc w:val="center"/>"#) && body.contains("<w:b/>"));
    // Its headings count, and those of this text do not.
    assert!(
        body.contains(r#"<w:numPr><w:numId w:val="0"/></w:numPr>"#),
        "{body}"
    );
    assert!(all.contains("Ferry agreement") && all.contains("Cambria"));
    let word = read(&out).unwrap();
    assert_eq!(word.page.margins, read(&template).unwrap().page.margins);
    let lines = [
        "Scope",
        "Plain and strong words with a link.",
        "First",
        "Second",
        "Quoted",
        "Details",
    ];
    assert_eq!(word.lines[..6], lines);
    assert_eq!(
        p.run_with(&json!({"do": "rehearse", "branch": "main"}), &template),
        json!({"template": true, "lost": []})
    );
    // The project itself is as it was, and the template is not in it.
    assert_eq!(
        p.run(&json!({"do": "state", "branch": "main"}))["doc"],
        before
    );

    // A section takes over the header of the one before it, such as that of a cover page.
    let covered = common::edited(&template, "word/document.xml", |xml| {
        let (start, last) = xml.rsplit_once("<w:sectPr").unwrap();
        let last = last.replace("Reference", "Other");
        let first = section("");
        format!("{start}<w:p><w:pPr>{first}</w:pPr></w:p><w:sectPr{last}")
    });
    let below = dressed(&mut p, &covered, json!({})).unwrap();
    assert!(everything(&below).contains("Ferry agreement"));

    // Changes show in it too.
    let tracked = dressed(&mut p, &template, json!({"since": from})).unwrap();
    let word = read(&tracked).unwrap();
    assert!(word.rejected.is_some() && !everything(&tracked).contains("SECRET"));

    // When the copy comes back, its look is no change, and the words of a note are one.
    let head = json!(p.store().branches().unwrap()["main"].to_string());
    let mut look = |file: &[u8]| {
        let ask = json!({"do": "receive", "branch": "main", "file": "returned.docx"});
        let found = p.run_with(&ask, file);
        assert!(found["error"].is_null(), "{found}");
        let seen = p.run(&request(
            json!({"do": "review", "from": head, "answers": []}),
        ));
        assert_eq!(seen["changes"], json!([]), "{seen}");
        assert_eq!(seen["template"], json!(true));
        seen["beyond"].clone()
    };
    assert_eq!(look(&out), Value::Null);
    let note = common::edited(&out, "word/footnotes.xml", |xml| {
        xml.replace("Working", "Calendar")
    });
    assert_eq!(look(&note).as_array().unwrap().len(), 1);
}

#[test]
fn numbered_headings_count_with_the_template_or_as_before() {
    let mut p = letter();
    commit(&mut p, |doc| {
        for words in ["Scope", "Details"] {
            let at = find(doc, words);
            doc[at]["numbered"] = json!(true);
            doc[at]["level"] = json!(1);
        }
    });
    let template = contract(CLAUSE);
    let out = dressed(&mut p, &template, json!({})).unwrap();
    let body = unpacked(&out, "word/document.xml");
    assert_eq!(
        body.matches(r#"<w:pStyle w:val="Titre1"/></w:pPr>"#)
            .count(),
        2,
        "{body}"
    );
    assert!(unpacked(&out, "word/numbering.xml").contains("Article %1"));
    // One that starts at another number is not followed.
    let odd = common::edited(&template, "word/numbering.xml", |xml| {
        xml.replace(r#"<w:start w:val="1"/>"#, r#"<w:start w:val="5"/>"#)
    });
    let out = dressed(&mut p, &odd, json!({})).unwrap();
    let body = unpacked(&out, "word/document.xml");
    assert_eq!(body.matches("<w:numPr>").count(), 4, "{body}");
    let styles = unpacked(&out, "word/styles.xml");
    assert!(styles.contains(r#"w:styleId="Titre1""#) && !styles.contains("<w:numPr>"));
}

#[test]
fn a_file_that_cannot_be_a_template_makes_no_copy() {
    let mut p = letter();
    let strict = common::edited(&contract(CLAUSE), "word/document.xml", |xml| {
        xml.replace(W, "http://purl.oclc.org/ooxml/wordprocessingml/main")
    });
    for file in [b"not a file".to_vec(), strict] {
        assert_eq!(dressed(&mut p, &file, json!({})), Err("template".into()));
        let seen = p.run_with(&json!({"do": "rehearse", "branch": "main"}), &file);
        assert_eq!(seen["error"], "template");
    }
    // It is only for Word.
    for format in ["odt", "pdf", "md"] {
        let made = dressed(&mut p, &contract(CLAUSE), json!({"format": format}));
        assert_eq!(made, Err("unsupported".into()));
    }
    // Without a header of its own, the one of the project stays.
    let page = json!({"paper": "a4", "landscape": false, "margins": [1417, 1417, 1417, 1417], "header": ["Our header", "", ""], "footer": ["", "", ""], "cover": false, "font": "", "text": 22});
    let done = p.run(&request(
        json!({"do": "page", "branch": "main", "page": page}),
    ));
    assert!(done["error"].is_null(), "{done}");
    commit(&mut p, |_| {});
    let bare = common::edited(&contract(CLAUSE), "word/document.xml", |xml| {
        let start = xml.find("<w:sectPr").unwrap();
        xml[..start].to_owned() + "<w:sectPr/></w:body></w:document>"
    });
    let out = dressed(&mut p, &bare, json!({})).unwrap();
    assert!(everything(&out).contains("Our header"));
}

const PICTURES: &[u8] = include_bytes!("../fixtures/documents/en-pictures.docx");

#[test]
fn picture_paragraphs_keep_their_crop_and_place_without_their_private_names() {
    let mut p = start(PICTURES);
    let from = p.run(&json!({"do":"state","branch":"main"}))["history"][0]["id"].clone();
    commit(&mut p, |doc| {
        let at = find(doc, "The ferry sails daily.");
        doc[at]["runs"] = json!([["Weekly."]]);
    });
    for more in [json!({}), json!({"since":from})] {
        let out = copy(&mut p, more.clone());
        let body = unpacked(&out, "word/document.xml");
        assert_eq!(body.matches("<wp:anchor ").count(), 1, "{body}");
        assert_eq!(body.matches(r#"<a:srcRect l="1234"/>"#).count(), 3);
        assert!(body.contains("<wp:posOffset>-1270</wp:posOffset>"));
        assert!(body.contains("East</w:t></w:r><w:r><w:drawing>"));
        for id in 1..=3 {
            assert!(body.contains(&format!(
                r#"<wp:docPr id="{id}" name="Picture {id}" descr="Red boat""#
            )));
        }
        assert!(!body.contains("SECRET"));
        assert!(!unpacked(&out, "word/_rels/document.xml.rels").contains("SECRET"));
        assert_eq!(read(&out).unwrap().blocks.len(), 5);
        assert_eq!(plan(&mut p, more)["kept"], 4);
    }
}

#[test]
fn a_broken_picture_group_never_restores_the_original() {
    let change = |f: fn(&str) -> String| common::edited(PICTURES, "word/document.xml", f);
    let file = change(|xml| {
        let start = xml.find("<w:r>").unwrap();
        let last = xml.rfind("<w:drawing").unwrap();
        xml[..start].to_owned() + &run("East") + "<w:r>" + &xml[last..]
    });
    for action in 0..3 {
        let mut p = start(&file);
        commit(&mut p, |doc| match action {
            0 => doc[0]["runs"] = json!([["West"]]),
            1 => doc.swap(1, 2),
            _ => {
                doc.remove(1);
            }
        });
        let out = copy(&mut p, json!({}));
        let body = unpacked(&out, "word/document.xml");
        assert!(!body.contains("<wp:anchor"));
        assert_eq!(body.contains("<wp:inline"), action != 2);
        assert_eq!(body.contains("East"), action != 0);
        assert_eq!(body.contains("West"), action == 0);
    }
    for bad in [
        change(|xml| xml.replace("1234", "SECRET")),
        change(|xml| xml.replace("<a:srcRect", "<a:unknown/><a:srcRect")),
    ] {
        let mut p = start(&bad);
        let body = unpacked(&copy(&mut p, json!({})), "word/document.xml");
        assert!(body.contains("<wp:inline"));
        assert!(!body.contains("SECRET"));
    }
}

#[test]
fn one_kept_crop_does_not_hide_the_loss_of_another() {
    let mut p = start(PICTURES);
    assert_eq!(plan(&mut p, json!({}))["lost"], json!([]));
    commit(&mut p, |doc| {
        let at = find(doc, "Eastbound");
        doc[at]["runs"] = json!([["Westbound"]]);
    });
    let seen = plan(&mut p, json!({}));
    assert_eq!(seen["lost"], json!(["inline"]));
    assert_eq!(seen["kept"], 2);
    let body = unpacked(&copy(&mut p, json!({})), "word/document.xml");
    assert_eq!(body.matches("<a:srcRect").count(), 1);
    assert!(body.contains("Westbound"));
}

const OBJECTS: &[u8] = include_bytes!("../fixtures/documents/en-objects.docx");

#[test]
fn marked_objects_keep_only_checked_equations_and_visible_words() {
    let source = read(OBJECTS).unwrap();
    assert_eq!(
        source.lines,
        [
            "Ferry",
            "Price  euros",
            "(12)/(5)",
            "Cabin fare",
            "",
            "",
            "End"
        ]
    );
    let mut p = start(OBJECTS);
    let state = p.run(&json!({"do":"state","branch":"main"}));
    let blocks = state["doc"].as_array().unwrap();
    for (b, kind) in blocks[2..6]
        .iter()
        .zip(["equation", "box", "drawing", "embedded"])
    {
        assert_eq!(b["kind"], "object");
        assert_eq!(b["object"], kind);
        assert_eq!(b["xml"].is_string(), kind == "equation");
    }
    assert!(!state["doc"].to_string().contains("SECRET"));
    let file = copy(&mut p, json!({}));
    let xml = unpacked(&file, "word/document.xml");
    assert!(xml.contains("Price </w:t></w:r><m:oMath"), "{xml}");
    assert!(xml.contains("<m:f>"));
    assert!(xml.contains("Cabin fare"));
    assert!(!everything(&file).contains("SECRET"));
    assert_eq!(read(&file).unwrap().lines, source.lines);
    for format in ["txt", "md", "odt", "pdf"] {
        let out = copy(&mut p, json!({"format":format}));
        let words = match format {
            "odt" => unpacked(&out, "content.xml"),
            "pdf" => {
                assert!(out.starts_with(b"%PDF"));
                continue;
            }
            _ => String::from_utf8(out).unwrap(),
        };
        assert!(words.contains("Cabin fare"), "{format}");
        assert!(words.contains("12") && words.contains('5'));
        assert!(!words.contains("SECRET"));
    }
}

#[test]
fn marked_objects_move_and_go_whole() {
    let mut p = start(OBJECTS);
    let state = p.run(&json!({"do":"state","branch":"main"}));
    let from = state["history"][0]["id"].clone();
    for at in 2..6 {
        let mut bad = state["doc"].clone();
        bad[at]["runs"] = json!([["replaced"]]);
        let result = p.run(&request(json!({"do":"save","branch":"main","doc":bad})));
        assert!(result["error"].is_string(), "{result}");
    }
    commit(&mut p, |doc| {
        let equation = doc.remove(2);
        doc.insert(0, equation);
        doc.remove(3);
    });
    for more in [json!({}), json!({"since":from})] {
        let copy = copy(&mut p, more.clone());
        let again = read(&copy).unwrap();
        assert_eq!(again.lines[0], "(12)/(5)");
        assert!(!again.lines.contains(&"Cabin fare".to_owned()));
        if more["since"].is_string() {
            assert_eq!(again.rejected.unwrap(), read(OBJECTS).unwrap().lines);
        }
    }
    commit(&mut p, |doc| {
        doc.remove(0);
    });
    let out = copy(&mut p, json!({}));
    assert!(!unpacked(&out, "word/document.xml").contains("oMath"));
}

#[test]
fn simple_shapes_keep_their_geometry_and_receive_fresh_drawing_ids() {
    let a = "http://schemas.openxmlformats.org/drawingml/2006";
    let wps = "http://schemas.microsoft.com/office/word/2010/wordprocessingShape";
    let shape = |inside: &str| {
        format!(
            r#"<w:r><w:drawing xmlns:wp="{a}/wordprocessingDrawing" xmlns:a="{a}/main" xmlns:wps="{wps}"><wp:inline><wp:extent cx="700000" cy="500000"/><wp:docPr id="88" name="SECRET"/><a:graphic><a:graphicData uri="{wps}"><wps:wsp><wps:cNvSpPr/><wps:spPr><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="2277FF"/></a:solidFill></wps:spPr>{inside}<wps:bodyPr/></wps:wsp></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>"#
        )
    };
    let box_xml = shape(
        "<wps:txbx><w:txbxContent><w:p><w:r><w:t>Ferry &amp; port</w:t></w:r></w:p></w:txbxContent></wps:txbx>",
    );
    let file = contract(&format!("<w:p>{}{box_xml}</w:p>{CLAUSE}", shape("")));
    let mut p = start(&file);
    let state = p.run(&json!({"do":"state","branch":"main"}));
    assert!(state["doc"][0]["xml"].is_string());
    assert!(state["doc"][1]["xml"].is_string());
    for moved in [false, true] {
        if moved {
            commit(&mut p, |doc| doc.swap(0, 1));
        }
        let out = copy(&mut p, json!({}));
        let body = unpacked(&out, "word/document.xml");
        assert_eq!(body.matches("<wps:wsp>").count(), 2, "{body}");
        assert_eq!(body.matches("2277FF").count(), 2);
        for id in 1..=2 {
            assert!(body.contains(&format!(r#"<wp:docPr id="{id}""#)));
        }
        assert!(!body.contains("SECRET"));
        assert_eq!(
            read(&out).unwrap().lines[usize::from(!moved)],
            "Ferry & port"
        );
    }
    let hidden = box_xml.replace("<w:t>", "<w:rPr><w:vanish/></w:rPr><w:t>");
    let mut p = start(&contract(&format!("<w:p>{hidden}</w:p>{CLAUSE}")));
    let out = copy(&mut p, json!({}));
    let body = unpacked(&out, "word/document.xml");
    assert!(!body.contains("Ferry &amp; port"));
    assert!(!body.contains("wps:wsp"));
}

#[test]
fn equations_are_checked_again_before_writing() {
    use docgit_core::{document::Style, formats::export::commented};
    let mut doc = read(OBJECTS).unwrap();
    let Style::Object(object) = &mut doc.blocks[2].style else {
        panic!()
    };
    let data = object.bytes.0.as_ref().unwrap();
    let xml = std::str::from_utf8(data).unwrap();
    assert!(!xml.contains("SECRET"));
    let bad = xml.replace("<m:r>", r#"<m:r author="SECRET">"#);
    object.bytes.0 = Some(std::sync::Arc::new(bad.into_bytes()));
    assert!(commented(&doc.blocks, &doc.page, &[]).is_err());
    let mut doc = read(OBJECTS).unwrap();
    doc.blocks[2].text = "other words".into();
    assert!(commented(&doc.blocks, &doc.page, &[]).is_err());
}

#[test]
fn unsupported_equations_do_not_reveal_hidden_runs_or_foreign_data() {
    let m = "http://schemas.openxmlformats.org/officeDocument/2006/math";
    let file = contract(&format!(
        r#"<w:p><m:oMath xmlns:m="{m}"><m:r><m:t>5</m:t></m:r><m:r><w:rPr><w:vanish/></w:rPr><m:t>SECRET</m:t></m:r><w:customXml><m:r><m:t>SECRET</m:t></m:r></w:customXml></m:oMath></w:p>{CLAUSE}"#
    ));
    let word = read(&file).unwrap();
    assert!(word.found.contains("equations"));
    assert_eq!(word.lines[0], "5");
    let out = copy(&mut start(&file), json!({}));
    assert!(!everything(&out).contains("SECRET"));
    assert!(!unpacked(&out, "word/document.xml").contains("oMath"));
}
