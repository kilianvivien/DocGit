//! An original paragraph is untrusted even after a successful import. Keep only
//! a small grammar with no references, private attributes or invisible text.
use super::{docx, zip::Package};
use crate::document::{Block, Style};
use std::collections::BTreeMap;

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

fn property(tag: &str, key: &str, value: &str) -> bool {
    let number = || value.len() <= 6 && value.parse::<i32>().is_ok();
    match (tag, key) {
        ("spacing", "after" | "before" | "line")
        | ("ind", "left" | "right" | "firstLine" | "hanging")
        | ("sz" | "szCs", "val") => number(),
        ("spacing", "lineRule") => matches!(value, "auto" | "exact" | "atLeast"),
        ("jc", "val") => matches!(value, "left" | "right" | "center" | "both"),
        ("rFonts", "ascii" | "hAnsi" | "cs" | "eastAsia") => matches!(
            value,
            "Arial" | "Calibri" | "Times New Roman" | "Cambria" | "Aptos"
        ),
        ("u", "val") => matches!(value, "none" | "single" | "double"),
        ("vertAlign", "val") => matches!(value, "superscript" | "subscript" | "baseline"),
        (
            "b" | "bCs" | "i" | "iCs" | "keepNext" | "keepLines" | "pageBreakBefore"
            | "widowControl" | "strike",
            "val",
        ) => matches!(value, "0" | "1" | "true" | "false"),
        _ => false,
    }
}

fn paragraph(node: roxmltree::Node<'_, '_>, xml: &str, expected: &str) -> Option<String> {
    let raw = &xml[node.range()];
    if !raw.starts_with("<w:p") || raw.contains("xmlns") || raw.contains("<!") || raw.contains("<?")
    {
        return None;
    }
    let mut visible = String::new();
    let mut out = String::new();
    let mut start = node.range().start;
    for n in node.descendants() {
        let parent = n.parent_element()?.tag_name().name();
        if n.is_text() {
            if parent != "t" {
                return None;
            }
            visible.push_str(n.text()?);
            continue;
        }
        if !n.is_element()
            || n.tag_name().namespace() != Some(W)
            || !xml[n.range()].starts_with("<w:")
        {
            return None;
        }
        let tag = n.tag_name().name();
        if n != node
            && !matches!(
                (parent, tag),
                ("p", "r" | "pPr")
                    | (
                        "pPr",
                        "rPr"
                            | "spacing"
                            | "ind"
                            | "jc"
                            | "keepNext"
                            | "keepLines"
                            | "pageBreakBefore"
                            | "widowControl"
                    )
                    | ("r", "rPr" | "t")
                    | (
                        "rPr",
                        "rFonts"
                            | "sz"
                            | "szCs"
                            | "u"
                            | "vertAlign"
                            | "b"
                            | "bCs"
                            | "i"
                            | "iCs"
                            | "strike"
                            | "smallCaps"
                            | "caps"
                    )
            )
        {
            return None;
        }
        for a in n.attributes() {
            // Word writes session and paragraph IDs even in ordinary text. Remove them.
            if matches!(tag, "p" | "r")
                && matches!(
                    a.name(),
                    "rsidR" | "rsidRPr" | "rsidRDefault" | "rsidP" | "paraId" | "textId"
                )
                && a.value().len() == 8
                && a.value().bytes().all(|b| b.is_ascii_hexdigit())
            {
                out.push_str(xml[start..a.range().start].trim_end());
                start = a.range().end;
            } else if !(a.namespace() == Some(W) && property(tag, a.name(), a.value())
                || tag == "t"
                    && a.namespace() == Some("http://www.w3.org/XML/1998/namespace")
                    && a.name() == "space"
                    && a.value() == "preserve")
            {
                return None;
            }
        }
    }
    out.push_str(&xml[start..node.range().end]);
    (visible == expected && !visible.is_empty()).then_some(out)
}

pub(super) fn paragraphs(
    file: &[u8],
    original: &[Block],
    current: &[Block],
) -> Option<BTreeMap<String, String>> {
    let bytes = Package::open(file).ok()?.get("word/document.xml").ok()??;
    let xml = std::str::from_utf8(&bytes).ok()?;
    let parsed = docx::parse(xml).ok()?;
    let body = parsed
        .root_element()
        .children()
        .find(|n| n.has_tag_name((W, "body")))?;
    let elements = body
        .children()
        .filter(|n| n.is_element() && !n.has_tag_name((W, "sectPr")));
    if elements.clone().count() != original.len() {
        return None;
    }
    let by_id: BTreeMap<_, _> = current.iter().map(|b| (&b.id, b)).collect();
    let mut kept = BTreeMap::new();
    for (node, old) in elements.zip(original) {
        if old.style == Style::Paragraph
            && by_id.get(&old.id) == Some(&old)
            && node.has_tag_name((W, "p"))
            && let Some(raw) = paragraph(node, xml, &old.text)
        {
            kept.insert(old.id.clone(), raw);
        }
    }
    Some(kept)
}

#[test]
fn original_xml_must_account_for_every_word_and_attribute() {
    let check = |part: &str| {
        let xml = format!(r#"<w:document xmlns:w="{W}"><w:p>{part}</w:p></w:document>"#);
        let doc = docx::parse(&xml).unwrap();
        paragraph(
            doc.root_element().first_element_child().unwrap(),
            &xml,
            "Public",
        )
    };
    let allowed = "<w:pPr><w:keepNext/></w:pPr><w:r><w:t>Pub</w:t><w:t>lic</w:t></w:r>";
    assert_eq!(check(allowed), Some(format!("<w:p>{allowed}</w:p>")));
    for private in [
        "<!--private-->",
        "<w:del/>",
        "<w:r><w:rPr><w:vanish/></w:rPr><w:t>private</w:t></w:r>",
        "<w:r w:rsidR=\"private\"/>",
        "<w:bookmarkStart w:name=\"private\"/>",
        "<w:r><w:t>private</w:t></w:r>",
        "<w:r xmlns:q=\"private\"/>",
        "<w:commentReference/>",
    ] {
        assert_eq!(check(&format!("{allowed}{private}")), None);
    }
}
