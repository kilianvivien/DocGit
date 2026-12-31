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
