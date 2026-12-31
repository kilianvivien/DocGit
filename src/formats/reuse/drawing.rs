//! Layout of one embedded raster picture or a simple Word shape. Rebuild the tree, never copy a relationship,
//! extension, file name or alternative description from the package.
use super::{A, R, W, among, escape};
use crate::picture::Picture;
use roxmltree::Node;

const WPS: &str = "http://schemas.microsoft.com/office/word/2010/wordprocessingShape";
const WP: &str = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";
const PIC: &str = "http://schemas.openxmlformats.org/drawingml/2006/picture";

pub(super) fn layout(node: Node, picture: &Picture) -> Option<String> {
    let mut xml = String::from("<w:drawing>");
    let mut children = node.children().filter(Node::is_element);
    let frame = children.next()?;
    if children.next().is_some() {
        return None;
    }
    write(frame, "drawing", Some(picture), &mut xml)?;
    xml.push_str("</w:drawing>");
    Some(xml)
}

/// Store a self-contained fragment with a fixed identifier. Only the writer allocates
/// document-wide IDs. A text box must contain plain paragraphs with literal runs.
pub(crate) fn shape(node: Node, boxed: bool) -> Option<String> {
    if !node.has_tag_name((W, "drawing")) {
        return None;
    }
    let count = |ns, tag| {
        node.descendants()
            .filter(|n| n.has_tag_name((ns, tag)))
            .count()
    };
    if count(WP, "docPr") != 1
        || count(WP, "extent") != 1
        || count(WPS, "wsp") != 1
        || count(WPS, "spPr") != 1
        || count(WPS, "bodyPr") != 1
        || count(WPS, "cNvSpPr") != 1
        || count(A, "prstGeom") != 1
        || count(W, "txbxContent") != usize::from(boxed)
        || count(WPS, "txbx") != usize::from(boxed)
    {
        return None;
    }
    let mut frames = node.children().filter(Node::is_element);
    let frame = frames.next()?;
    if frames.next().is_some() {
        return None;
    }
    let mut xml =
        format!(r#"<w:drawing xmlns:w="{W}" xmlns:wp="{WP}" xmlns:a="{A}" xmlns:wps="{WPS}">"#);
    write(frame, "drawing", None, &mut xml)?;
    xml.push_str("</w:drawing>");
    Some(xml)
}

fn write(node: Node, parent: &str, picture: Option<&Picture>, xml: &mut String) -> Option<()> {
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
        "graphicData" if picture.is_none() => (WPS, "wps", "wsp"),
        "wsp" => (WPS, "wps", "cNvSpPr spPr txbx bodyPr"),
        "txbx" => (W, "w", "txbxContent"),
        "txbxContent" => (W, "w", "p"),
        "p" => (W, "w", "r"),
        "r" => (W, "w", "t"),
        "bodyPr" => (A, "a", "noAutofit spAutoFit"),
        "graphicData" => (PIC, "pic", "pic"),
        "pic" => (PIC, "pic", "nvPicPr blipFill spPr"),
        "nvPicPr" => (PIC, "pic", "cNvPr cNvPicPr"),
        "cNvPicPr" => (A, "a", "picLocks"),
        "blipFill" => (A, "a", "blip srcRect stretch"),
        "stretch" => (A, "a", "fillRect"),
        "spPr" if picture.is_none() => (A, "a", "xfrm prstGeom noFill solidFill ln"),
        "ln" if picture.is_none() => (A, "a", "noFill solidFill"),
        "solidFill" => (A, "a", "srgbClr"),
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
        "t" => {
            if node.children().any(|n| n.is_element()) {
                return None;
            }
            let words = node.text().unwrap_or_default();
            xml.push_str(&format!(r#" xml:space="preserve">{}</w:t>"#, escape(words)));
            return Some(());
        }
        "docPr" if picture.is_none() => xml.push_str(r#" id="1" name="Shape""#),
        "docPr" | "cNvPr" => {
            xml.push_str(" id=\"\x01\" name=\"Picture \x01\"");
            if tag == "docPr" {
                xml.push_str(&format!(r#" descr="{}""#, escape(&picture?.alt)));
            }
        }
        "graphicData" if picture.is_none() && node.attribute("uri") == Some(WPS) => {
            xml.push_str(&format!(r#" uri="{WPS}""#))
        }
        "graphicData" if picture.is_some() && node.attribute("uri") == Some(PIC) => {
            xml.push_str(&format!(r#" uri="{PIC}""#))
        }
        "graphicData" => return None,
        "blip" => {
            node.attribute((R, "embed"))?;
            xml.push_str(&format!(r#" r:embed="p{}""#, &picture?.asset[..40]));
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
            ("prstGeom", "prst") if picture.is_none() => {
                among("rect roundRect ellipse triangle diamond line", v)
            }
            ("cNvSpPr", "txBox") => among("0 1 true false", v),
            ("srgbClr", "val") => v.len() == 6 && v.bytes().all(|c| c.is_ascii_hexdigit()),
            ("ln", "w") if picture.is_none() => v.parse::<u32>().is_ok(),
            ("bodyPr", "lIns" | "rIns" | "tIns" | "bIns" | "rot") => v.parse::<i32>().is_ok(),
            ("bodyPr", "wrap") => among("square none", v),
            ("bodyPr", "anchor") => among("t ctr b just dist", v),
            ("bodyPr", "vert") => among("horz vert vert270", v),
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
