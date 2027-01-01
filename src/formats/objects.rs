//! Word objects are indivisible. Basic Office Math and simple shapes have a reusable
//! asset. Other objects contribute visible words, never the package they can point to.
use super::{docx, export::escape};
use crate::{
    document::{Block, NOTE, Object, Style},
    picture::Bytes,
    store::{Kind, identify},
};
use roxmltree::Node;
use std::sync::Arc;

pub(super) const M: &str = "http://schemas.openxmlformats.org/officeDocument/2006/math";
const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

fn text(node: Node) -> String {
    node.text()
        .unwrap_or_default()
        .replace(['\n', '\r'], " ")
        .replace(NOTE, "�")
}

fn visible(node: Node) -> bool {
    // An outer revision was already accepted or rejected by the document reader.
    !node
        .ancestors()
        .take_while(|a| !a.has_tag_name((M, "oMath")) && !a.has_tag_name((W, "txbxContent")))
        .any(|a| {
            a.has_tag_name((W, "del"))
                || a.has_tag_name((W, "moveFrom"))
                || (a.tag_name().name() == "r"
                    && a.children()
                        .filter(|n| n.has_tag_name((W, "rPr")))
                        .any(|p| {
                            p.children().any(|n| {
                                matches!(
                                    n.tag_name().name(),
                                    "vanish" | "webHidden" | "specVanish" | "rStyle"
                                )
                            })
                        }))
        })
}

/// Only literal runs of the text box. Skip fields, alternative representations,
/// nested objects and properties, even if they contain something named like text.
fn box_words(node: Node) -> String {
    let Some(body) = node
        .descendants()
        .find(|n| n.has_tag_name((W, "txbxContent")))
    else {
        return String::new();
    };
    let mut lines = Vec::new();
    for p in body.children().filter(|n| n.has_tag_name((W, "p"))) {
        let mut line = String::new();
        for r in p
            .children()
            .filter(|n| n.has_tag_name((W, "r")) && visible(*n))
        {
            for t in r.children().filter(|n| n.has_tag_name((W, "t"))) {
                line += &text(t);
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines.join(" ")
}

pub(super) fn read(node: Node, kind: &'static str) -> Block {
    let mut object = Object {
        kind,
        xml: None,
        bytes: Bytes::default(),
    };
    let (xml, words) = match filtered(node, kind) {
        Some((xml, words)) => (Some(xml), words),
        None => (
            None,
            match kind {
                "box" => box_words(node),
                "equation" => node
                    .descendants()
                    .filter(|n| {
                        n.has_tag_name((M, "t"))
                            && n.parent().is_some_and(|p| p.has_tag_name((M, "r")))
                            && visible(*n)
                            && n.ancestors().take_while(|a| *a != node).all(|a| {
                                a.tag_name().namespace() == Some(M)
                                    && !a.tag_name().name().ends_with("Pr")
                            })
                    })
                    .map(text)
                    .collect(),
                _ => String::new(),
            },
        ),
    };
    if let Some(xml) = xml {
        let file = xml.into_bytes();
        object.xml = Some(identify(Kind::Blob, &file).to_string());
        object.bytes = Bytes(Some(Arc::new(file)));
    }
    Block::new(String::new(), Style::Object(object), &words)
}

fn filtered(node: Node, kind: &str) -> Option<(String, String)> {
    match kind {
        "equation" => equation(node),
        "box" | "drawing" => Some((
            super::reuse::drawing::shape(node, kind == "box")?,
            box_words(node),
        )),
        _ => None,
    }
}

/// Reparse at the export boundary. Neither the asset hash nor the project is trusted.
pub(crate) fn checked(data: &[u8], kind: &str, words: &str) -> Option<String> {
    let doc = docx::parse(std::str::from_utf8(data).ok()?).ok()?;
    let (xml, shown) = filtered(doc.root_element(), kind)?;
    (shown == words && xml.as_bytes() == data).then_some(xml)
}

fn equation(root: Node) -> Option<(String, String)> {
    if root.has_tag_name((M, "oMathPara")) {
        let mut children = root.children().filter(Node::is_element);
        let first = children.next()?;
        let math = if first.has_tag_name((M, "oMathParaPr")) {
            children.next()?
        } else {
            first
        };
        if !math.has_tag_name((M, "oMath")) || children.next().is_some() {
            return None;
        }
        let (inner, words) = equation(math)?;
        return Some((
            format!(r#"<m:oMathPara xmlns:m="{M}">{inner}</m:oMathPara>"#),
            words,
        ));
    }
    if !root.has_tag_name((M, "oMath")) {
        return None;
    }
    let mut xml = format!(r#"<m:oMath xmlns:m="{M}">"#);
    let mut words = String::new();
    for node in root.children().filter(Node::is_element) {
        part(node, &mut xml, &mut words)?;
    }
    xml.push_str("</m:oMath>");
    (!words.is_empty()).then_some((xml, words))
}

fn part(node: Node, xml: &mut String, words: &mut String) -> Option<()> {
    let tag = node.tag_name().name();
    if node.tag_name().namespace() != Some(M) {
        return None;
    }
    let mut children = node.children().filter(Node::is_element);
    xml.push_str(&format!("<m:{tag}>"));
    match tag {
        "r" if visible(node) => {
            for child in children {
                if child.has_tag_name((W, "rPr")) {
                    continue;
                }
                if !child.has_tag_name((M, "t")) || child.children().any(|n| n.is_element()) {
                    return None;
                }
                let run = text(child);
                words.push_str(&run);
                xml.push_str(&format!("<m:t>{}</m:t>", escape(&run)));
            }
        }
        "f" | "sSup" | "sSub" | "sSubSup" => {
            let slots: &[(&str, &str)] = match tag {
                "f" => &[("num", "("), ("den", ")/(")],
                "sSup" => &[("e", "("), ("sup", ")^(")],
                "sSub" => &[("e", "("), ("sub", ")_(")],
                _ => &[("e", "("), ("sub", ")_("), ("sup", ")^(")],
            };
            for &(name, op) in slots {
                let slot = children.next().filter(|n| n.has_tag_name((M, name)))?;
                words.push_str(op);
                xml.push_str(&format!("<m:{name}>"));
                for child in slot.children().filter(Node::is_element) {
                    part(child, xml, words)?;
                }
                xml.push_str(&format!("</m:{name}>"));
            }
            if children.next().is_some() {
                return None;
            }
            words.push(')');
        }
        _ => return None,
    }
    xml.push_str(&format!("</m:{tag}>"));
    Some(())
}
