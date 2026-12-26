//! Pictures in a document. A block names its picture by the hash of the file, which is kept
//! exactly as it came, beside the text.
use crate::store::{Kind, identify};
use serde_json::{Map, Value, json};
use std::sync::Arc;

/// The largest file, and the most points: enough for a scan of a page at 600 dpi.
pub const LIMIT: usize = 10 << 20;
const POINTS: u64 = 50_000_000;

/// The file itself, only while a document is read or written. It says nothing that the hash does
/// not say already.
#[derive(Clone, Default)]
pub struct Bytes(pub Option<Arc<Vec<u8>>>);
impl PartialEq for Bytes {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for Bytes {}
impl std::fmt::Debug for Bytes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} bytes", self.0.as_ref().map_or(0, |b| b.len()))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    /// The hash of the file, which is also its name in the project.
    pub asset: String,
    /// On the page, in twentieths of a point.
    pub width: u16,
    pub height: u16,
    /// What it shows, for those who cannot see it.
    pub alt: String,
    pub bytes: Bytes,
}

/// What a file says of itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub jpeg: bool,
    pub width: u32,
    pub height: u32,
    /// Of a JPEG: 1 for grey, 3 for colours, 4 for the inks of a printer.
    pub channels: u8,
}

/// The kind and the size of a picture, or nothing when DocGit cannot show it everywhere.
pub fn look(file: &[u8]) -> Option<Look> {
    let two = |at: usize| Some(u32::from(*file.get(at)?) << 8 | u32::from(*file.get(at + 1)?));
    let found = if file.starts_with(b"\x89PNG\r\n\x1a\n") && file.get(12..16)? == b"IHDR" {
        let four = |at| Some(two(at)? << 16 | two(at + 2)?);
        Look {
            jpeg: false,
            width: four(16)?,
            height: four(20)?,
            channels: 0,
        }
    } else if file.starts_with(b"\xff\xd8\xff") {
        let mut at = 2;
        loop {
            while file.get(at + 1)? == &0xff {
                at += 1;
            }
            let (start, kind) = (*file.get(at)?, *file.get(at + 1)?);
            if start != 0xff || matches!(kind, 0xd9 | 0xda) {
                return None;
            }
            // Baseline, extended and progressive. The others are not read by a PDF.
            if matches!(kind, 0xc0..=0xc2) {
                break Look {
                    jpeg: true,
                    height: two(at + 5)?,
                    width: two(at + 7)?,
                    channels: *file.get(at + 9)?,
                };
            }
            at += 2 + two(at + 2)?.max(2) as usize;
        }
    } else {
        return None;
    };
    let points = u64::from(found.width) * u64::from(found.height);
    let known = !found.jpeg || matches!(found.channels, 1 | 3 | 4);
    (known && points > 0 && points <= POINTS && file.len() <= LIMIT).then_some(found)
}

impl Picture {
    /// A picture as it came in a file. Without a size it is as large as on a screen.
    pub fn new(file: Vec<u8>, size: Option<(u16, u16)>, alt: &str) -> Option<Self> {
        let look = look(&file)?;
        let alt: String = (alt.chars().filter(|c| !c.is_control()))
            .take(1000)
            .collect();
        let (width, height) = size.filter(|s| s.0 > 0 && s.1 > 0).unwrap_or_else(|| {
            // 96 points of the picture make an inch, up to the width of a page.
            let scale = (9000.0 / f64::from(look.width)).min(15.0);
            let side = |n: u32| (f64::from(n) * scale).round().clamp(1.0, 65535.0) as u16;
            (side(look.width), side(look.height))
        });
        Some(Self {
            asset: identify(Kind::Blob, &file).to_string(),
            width,
            height,
            alt: alt.trim().to_owned(),
            bytes: Bytes(Some(Arc::new(file))),
        })
    }

    /// Its size where it has at most this room. A picture is never stretched.
    pub fn fitted(&self, width: u16, height: u16) -> (u16, u16) {
        let side = |n: u16| f64::from(n.max(1));
        let scale = (side(width) / side(self.width)).min(side(height) / side(self.height));
        if scale >= 1.0 {
            return (self.width, self.height);
        }
        let side = |n: u16| (f64::from(n) * scale).floor().max(1.0) as u16;
        (side(self.width), side(self.height))
    }

    pub(crate) fn parse(from: &Value) -> Option<Self> {
        let asset = from["asset"].as_str()?;
        let hex = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
        let side = |key: &str| {
            let n = u16::try_from(from[key].as_u64()?).ok()?;
            (n > 0).then_some(n)
        };
        let alt = match &from["alt"] {
            Value::Null => "",
            value => value.as_str()?,
        };
        let good = asset.len() == 64
            && asset.bytes().all(hex)
            && alt.chars().count() <= 1000
            && !alt.contains(char::is_control);
        good.then_some(Self {
            asset: asset.to_owned(),
            width: side("width")?,
            height: side("height")?,
            alt: alt.to_owned(),
            bytes: Bytes::default(),
        })
    }

    pub(crate) fn json(&self) -> Map<String, Value> {
        let mut out = Map::new();
        out.insert("asset".into(), json!(self.asset));
        out.insert("width".into(), json!(self.width));
        out.insert("height".into(), json!(self.height));
        if !self.alt.is_empty() {
            out.insert("alt".into(), json!(self.alt));
        }
        out
    }
}
