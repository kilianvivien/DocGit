//! Layout of a single embedded raster picture. Rebuild the tree, never copy a relationship,
//! extension, file name or alternative description from the package.
use super::{A, R, among, escape};
use crate::picture::Picture;
use roxmltree::Node;

const WP: &str = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";
const PIC: &str = "http://schemas.openxmlformats.org/drawingml/2006/picture";

pub(super) fn layout(node: Node, picture: &Picture) -> Option<String> {
    let mut xml = String::from("<w:drawing>");
    let mut children = node.children().filter(Node::is_element);
    let frame = children.next()?;
    if children.next().is_some() {
        return None;
    }
    write(frame, "drawing", picture, &mut xml)?;
    xml.push_str("</w:drawing>");
    Some(xml)
}

fn write(node: Node, parent: &str, picture: &Picture, xml: &mut String) -> Option<()> {
    let tag = node.tag_name().name();
    let (ns, prefix, allowed) = match parent {
        "drawing" => (WP, "wp", "inline anchor"),
        "inline" => (
            WP,
            "wp",
            "extent effectExtent docPr cNvGraphicFramePr graphic",
        ),
        "anchor" => (
            WP,
            "wp",
            "simplePos positionH positionV extent effectExtent wrapNone wrapSquare wrapTopAndBottom docPr cNvGraphicFramePr graphic",
        ),
        "positionH" | "positionV" => (WP, "wp", "align posOffset"),
        "cNvGraphicFramePr" => (A, "a", "graphicFrameLocks"),
        "graphic" => (A, "a", "graphicData"),
        "graphicData" => (PIC, "pic", "pic"),
        "pic" => (PIC, "pic", "nvPicPr blipFill spPr"),
        "nvPicPr" => (PIC, "pic", "cNvPr cNvPicPr"),
        "cNvPicPr" => (A, "a", "picLocks"),
        "blipFill" => (A, "a", "blip srcRect stretch"),
        "stretch" => (A, "a", "fillRect"),
        "spPr" => (A, "a", "xfrm prstGeom noFill ln"),
        "ln" => (A, "a", "noFill"),
        "xfrm" => (A, "a", "off ext"),
        "prstGeom" => (A, "a", "avLst"),
        _ => return None,
    };
    let (ns, prefix) = if tag == "graphic" {
        (A, "a")
    } else {
        (ns, prefix)
    };
    if node.tag_name().namespace() != Some(ns) || !among(allowed, tag) {
        return None;
    }
    xml.push_str(&format!("<{prefix}:{tag}"));
    // The writer substitutes the next drawing number for a character XML cannot contain.
    match tag {
        "docPr" | "cNvPr" => {
            xml.push_str(" id=\"\x01\" name=\"Picture \x01\"");
            if tag == "docPr" {
                xml.push_str(&format!(r#" descr="{}""#, escape(&picture.alt)));
            }
        }
        "graphicData" if node.attribute("uri") == Some(PIC) => {
            xml.push_str(&format!(r#" uri="{PIC}""#))
        }
        "graphicData" => return None,
        "blip" => {
            node.attribute((R, "embed"))?;
            xml.push_str(&format!(r#" r:embed="p{}""#, &picture.asset[..40]));
        }
        _ => {}
    }
    for a in node.attributes().filter(|a| a.namespace().is_none()) {
        let (key, v) = (a.name(), a.value());
        let valid = match (tag, key) {
            ("docPr" | "cNvPr", "id" | "name" | "descr" | "title") | ("graphicData", "uri") => {
                continue;
            }
            (
                "inline" | "anchor" | "wrapSquare" | "wrapTopAndBottom",
                "distT" | "distB" | "distL" | "distR",
            )
            | ("anchor", "relativeHeight")
            | ("extent" | "ext", "cx" | "cy")
            | ("blipFill", "dpi") => v.parse::<u32>().is_ok(),
            ("simplePos" | "off", "x" | "y")
            | ("effectExtent" | "srcRect" | "fillRect", "l" | "t" | "r" | "b")
            | ("xfrm", "rot") => v.parse::<i32>().is_ok(),
            ("anchor", "simplePos" | "behindDoc" | "locked" | "layoutInCell" | "allowOverlap")
            | (
                "graphicFrameLocks" | "picLocks",
                "noChangeAspect" | "noChangeArrowheads" | "noMove" | "noResize",
            )
            | ("blipFill", "rotWithShape")
            | ("xfrm", "flipH" | "flipV") => among("0 1 true false", v),
            ("positionH" | "positionV", "relativeFrom") => among(
                "margin page column character leftMargin rightMargin insideMargin outsideMargin paragraph line topMargin bottomMargin",
                v,
            ),
            ("wrapSquare", "wrapText") => among("bothSides left right largest", v),
            ("blip", "cstate") => among("none email screen print hqprint", v),
            ("prstGeom", "prst") => v == "rect",
            _ => false,
        };
        if !valid {
            return None;
        }
        xml.push_str(&format!(r#" {key}="{v}""#));
    }
    let mut children = node.children().filter(Node::is_element).peekable();
    if matches!(tag, "align" | "posOffset") {
        let v = node.text()?.trim();
        if (tag == "align" && !among("left right center top bottom inside outside", v))
            || (tag == "posOffset" && v.parse::<i32>().is_err())
            || children.next().is_some()
        {
            return None;
        }
        xml.push_str(&format!(">{v}</{prefix}:{tag}>"));
    } else if children.peek().is_none() {
        xml.push_str("/>");
    } else {
        xml.push('>');
        for child in children {
            // Office adds local DPI and tracking metadata here.
            if tag == "blip" && child.has_tag_name((A, "extLst")) {
                continue;
            }
            write(child, tag, picture, xml)?;
        }
        xml.push_str(&format!("</{prefix}:{tag}>"));
    }
    Some(())
}
