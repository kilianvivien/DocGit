//! Git's object encoding, with SHA-256. Nothing here reads or writes storage.
use super::{Error, Result};
use miniz_oxide::{deflate::compress_to_vec_zlib, inflate::decompress_to_vec_zlib_with_limit};
use sha2::{Digest, Sha256};
use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(pub [u8; 32]);

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

impl fmt::Debug for Id {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self}")
    }
}

impl Id {
    pub fn parse(hex: &str) -> Option<Self> {
        if hex.len() != 64 || !hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return None;
        }
        let mut id = [0; 32];
        for (i, byte) in id.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()?;
        }
        Some(Self(id))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Blob,
    Tree,
    Commit,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Blob => "blob",
            Self::Tree => "tree",
            Self::Commit => "commit",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        [Self::Blob, Self::Tree, Self::Commit]
            .into_iter()
            .find(|k| k.name() == name)
    }
}

/// An object as it is stored: Git's header and content, compressed with zlib.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packed {
    pub kind: Kind,
    pub size: usize,
    pub data: Vec<u8>,
}

fn frame(kind: Kind, body: &[u8]) -> Vec<u8> {
    let mut raw = format!("{} {}\0", kind.name(), body.len()).into_bytes();
    raw.extend(body);
    raw
}

pub fn identify(kind: Kind, body: &[u8]) -> Id {
    Id(Sha256::digest(frame(kind, body)).into())
}

pub fn pack(kind: Kind, body: &[u8]) -> (Id, Packed) {
    let raw = frame(kind, body);
    let packed = Packed {
        kind,
        size: body.len(),
        data: compress_to_vec_zlib(&raw, 6),
    };
    (Id(Sha256::digest(&raw).into()), packed)
}

/// Every read goes through here, so damage never reaches the text.
pub fn unpack(id: Id, kind: Kind, packed: &Packed) -> Result<Vec<u8>> {
    let header = format!("{} {}\0", kind.name(), packed.size).into_bytes();
    let limit = packed.size.saturating_add(header.len());
    let mut raw =
        decompress_to_vec_zlib_with_limit(&packed.data, limit).map_err(|_| Error::Damaged(id))?;
    if Sha256::digest(&raw).as_slice() != id.0 || !raw.starts_with(&header) {
        return Err(Error::Damaged(id));
    }
    raw.drain(..header.len());
    Ok(raw)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub folder: bool,
    pub id: Id,
}

const FILE: &str = "100644";
const FOLDER: &str = "40000";

pub fn write_tree(mut entries: Vec<Entry>) -> Vec<u8> {
    // Git compares folders as if their names ended in a slash.
    let key = |e: &Entry| {
        let mut name = e.name.clone().into_bytes();
        name.extend(e.folder.then_some(b'/'));
        name
    };
    entries.sort_by_key(key);
    let mut body = Vec::new();
    for e in entries {
        let mode = if e.folder { FOLDER } else { FILE };
        body.extend(format!("{mode} {}\0", e.name).bytes());
        body.extend(e.id.0);
    }
    body
}

pub fn read_tree(id: Id, mut body: &[u8]) -> Result<Vec<Entry>> {
    let mut entries = Vec::new();
    while !body.is_empty() {
        let entry = (|| {
            let end = body.iter().position(|b| *b == 0)?;
            let (mode, name) = std::str::from_utf8(&body[..end]).ok()?.split_once(' ')?;
            let folder = match mode {
                FILE => false,
                FOLDER => true,
                _ => return None,
            };
            let child = body.get(end + 1..end + 33)?.try_into().ok()?;
            body = &body[end + 33..];
            Some(Entry {
                name: name.to_owned(),
                folder,
                id: Id(child),
            })
        })();
        entries.push(entry.ok_or(Error::Damaged(id))?);
    }
    Ok(entries)
}

/// Who did something, and when. Git's email field stays empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    pub name: String,
    /// Seconds since 1970.
    pub time: i64,
    /// Minutes ahead of UTC.
    pub offset: i16,
}

impl Signature {
    pub fn when(&self) -> String {
        let (sign, minutes) = (
            if self.offset < 0 { '-' } else { '+' },
            self.offset.unsigned_abs(),
        );
        format!("{} {sign}{:02}{:02}", self.time, minutes / 60, minutes % 60)
    }

    /// The local date and time to the minute, as a Word file has it.
    pub fn local(&self) -> String {
        let minutes = self.time.div_euclid(60) + i64::from(self.offset);
        let (days, minutes) = (minutes.div_euclid(1440), minutes.rem_euclid(1440));
        // Years start in March here, so that a leap day ends one.
        let days = days + 719_468;
        let era = days.div_euclid(146_097);
        let day = days.rem_euclid(146_097);
        let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
        let left = day - (365 * year + year / 4 - year / 100);
        let month = (5 * left + 2) / 153;
        let (day, next) = (left - (153 * month + 2) / 5 + 1, month >= 10);
        let month = if next { month - 9 } else { month + 3 };
        let year = era * 400 + year + i64::from(next);
        format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:00Z",
            minutes / 60,
            minutes % 60
        )
    }

    /// Git gives these characters a meaning, so a name cannot hold them.
    pub(crate) fn check(&self) -> Result<()> {
        let bad = |c: char| c.is_control() || matches!(c, '<' | '>');
        if self.name.is_empty()
            || self.name.trim() != self.name
            || self.name.contains(bad)
            // History dates must be representable by the web view (ECMAScript TimeClip).
            || !(0..=8_640_000_000_000).contains(&self.time)
            || self.offset.unsigned_abs() > 14 * 60
        {
            return Err(Error::InvalidName(self.name.clone()));
        }
        Ok(())
    }

    fn parse(text: &str) -> Option<Self> {
        let (name, when) = text.split_once(" <> ")?;
        let (time, zone) = when.split_once(' ')?;
        let sign = match zone.get(..1)? {
            "+" => 1,
            "-" => -1,
            _ => return None,
        };
        // Check the field widths before arithmetic, even on a damaged project.
        if zone.len() != 5 || !zone.as_bytes()[1..].iter().all(u8::is_ascii_digit) {
            return None;
        }
        let (hours, minutes): (i16, i16) =
            (zone.get(1..3)?.parse().ok()?, zone.get(3..)?.parse().ok()?);
        if minutes >= 60 {
            return None;
        }
        let signature = Self {
            name: name.to_owned(),
            time: time.parse().ok()?,
            offset: sign * (hours * 60 + minutes),
        };
        signature.check().ok()?;
        Some(signature)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    pub tree: Id,
    pub parents: Vec<Id>,
    /// The source of the text.
    pub author: Signature,
    /// The person who recorded it.
    pub committer: Signature,
    pub message: String,
}

impl Commit {
    pub(super) fn write(&self) -> Vec<u8> {
        let mut text = format!("tree {}\n", self.tree);
        for parent in &self.parents {
            text += &format!("parent {parent}\n");
        }
        for (role, who) in [("author", &self.author), ("committer", &self.committer)] {
            text += &format!("{role} {} <> {}\n", who.name, who.when());
        }
        (text + "\n" + &self.message).into_bytes()
    }

    pub(super) fn read(id: Id, body: &[u8]) -> Result<Self> {
        let parse = || {
            let (head, message) = std::str::from_utf8(body).ok()?.split_once("\n\n")?;
            let mut lines = head.lines().peekable();
            let tree = Id::parse(lines.next()?.strip_prefix("tree ")?)?;
            let mut parents = Vec::new();
            while let Some(parent) = lines.peek()?.strip_prefix("parent ") {
                parents.push(Id::parse(parent)?);
                lines.next();
            }
            let author = Signature::parse(lines.next()?.strip_prefix("author ")?)?;
            let committer = Signature::parse(lines.next()?.strip_prefix("committer ")?)?;
            Some(Self {
                tree,
                parents,
                author,
                committer,
                message: message.to_owned(),
            })
        };
        parse().ok_or(Error::Damaged(id))
    }
}

#[test]
fn stored_signatures_obey_the_same_limits_as_new_commits() {
    for zone in ["+0000", "-0330", "+0545", "-1400", "+1400"] {
        let when = format!("1700000000 {zone}");
        let who = Signature::parse(&format!("Ana <> {when}")).unwrap();
        assert_eq!(who.when(), when);
    }
    for when in [
        "1 +0060",
        "1 +1401",
        "1 -00-1",
        "1 +0132767",
        "1 +010",
        "-1 +0000",
        "8640000000001 +0000",
    ] {
        assert!(
            Signature::parse(&format!("Ana <> {when}")).is_none(),
            "{when}"
        );
    }
}
