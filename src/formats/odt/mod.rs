//! OpenDocument text, as LibreOffice Writer saves it. It holds the same things as a Word copy:
//! the reader shares its rules with the one of Word, and only the names in the file differ.
//! Nothing is loaded from outside the package.
mod read;
mod styles;
mod write;

pub use read::{read, read_after};
pub use write::write;
pub(crate) use write::write_with;

use roxmltree::Node;

const MIME: &str = "application/vnd.oasis.opendocument.text";

/// The kind of an element, from its namespace, and its name: `("text", "p")`.
fn tag<'a>(node: Node<'a, '_>) -> (&'a str, &'a str) {
    let space = node.tag_name().namespace().unwrap_or_default();
    let space = match space.strip_prefix("urn:oasis:names:tc:opendocument:xmlns:") {
        Some(rest) => match rest.split(':').next().unwrap_or_default() {
            "drawing" => "draw",
            "svg-compatible" => "svg",
            name => name,
        },
        None if space == "http://purl.org/dc/elements/1.1/" => "dc",
        None => "",
    };
    (space, node.tag_name().name())
}

/// The names of the attributes that matter here are the same in no two namespaces.
fn attr<'a>(node: Node<'a, '_>, key: &str) -> Option<&'a str> {
    let found = node.attributes().find(|a| a.name() == key);
    found.map(|a| a.value())
}

/// A length in twentieths of a point.
fn length(text: &str) -> Option<f64> {
    let text = text.trim();
    let at = text.find(|c: char| c.is_ascii_alphabetic() || c == '%')?;
    let number: f64 = text[..at].trim().parse().ok()?;
    let unit = match &text[at..] {
        "pt" => 20.0,
        "in" => 1440.0,
        "cm" => 1440.0 / 2.54,
        "mm" => 144.0 / 2.54,
        "pc" => 240.0,
        "px" => 15.0,
        _ => return None,
    };
    number.is_finite().then_some(number * unit)
}
