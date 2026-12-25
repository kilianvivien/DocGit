//! The parts of an Office package. Only the parts asked for are unpacked.
use super::Error;
use miniz_oxide::inflate::{TINFLStatus, decompress_to_vec_with_limit};
use std::collections::BTreeMap;

/// The largest part that is unpacked. Text of 100 pages takes about 3 MB.
const PART: usize = 32 << 20;
const PARTS: usize = 10_000;

struct Part {
    at: usize,
    packed: usize,
    size: usize,
    deflated: bool,
    check: u32,
}

pub struct Package<'a> {
    data: &'a [u8],
    parts: BTreeMap<String, Part>,
}

fn number(data: &[u8], at: usize, length: usize) -> Result<usize, Error> {
    let bytes = (at.checked_add(length)).and_then(|end| data.get(at..end));
    let bytes = bytes.ok_or(Error::Unreadable)?;
    Ok(bytes.iter().rev().fold(0, |n, b| n << 8 | usize::from(*b)))
}

fn crc(data: &[u8]) -> u32 {
    let table: [u32; 256] =
        std::array::from_fn(|i| (0..8).fold(i as u32, |c, _| (c >> 1) ^ (0xedb8_8320 * (c & 1))));
    !data
        .iter()
        .fold(!0, |c, b| table[(c as u8 ^ b) as usize] ^ (c >> 8))
}

/// Office treats part names as the same whatever their case.
fn key(name: &str) -> String {
    name.trim_start_matches('/').to_ascii_lowercase()
}

impl<'a> Package<'a> {
    pub fn open(data: &'a [u8]) -> Result<Self, Error> {
        if data.starts_with(&[0xd0, 0xcf, 0x11, 0xe0]) {
            return Err(Error::Protected);
        }
        if !data.starts_with(b"PK\x03\x04") {
            return Err(Error::NotADocument);
        }
        // The end record is last, before a comment of at most 64 KB.
        let from = data.len().saturating_sub(22 + 0xffff);
        let end = (data[from..].windows(4))
            .rposition(|w| w == b"PK\x05\x06")
            .ok_or(Error::Unreadable)?
            + from;
        let count = number(data, end + 10, 2)?;
        if count > PARTS {
            return Err(Error::TooLarge);
        }
        let mut at = number(data, end + 16, 4)?;
        let mut parts = BTreeMap::new();
        for _ in 0..count {
            if number(data, at, 4)? != 0x0201_4b50 {
                return Err(Error::Unreadable);
            }
            let flags = number(data, at + 8, 2)?;
            let method = number(data, at + 10, 2)?;
            let lengths = [28, 30, 32].map(|i| number(data, at + i, 2));
            let [name, extra, comment] = lengths;
            let (name, extra, comment) = (name?, extra?, comment?);
            if flags & 1 != 0 {
                return Err(Error::Protected);
            }
            if !matches!(method, 0 | 8) {
                return Err(Error::Unreadable);
            }
            let bytes = data.get(at + 46..at + 46 + name).ok_or(Error::Unreadable)?;
            let part = Part {
                at: number(data, at + 42, 4)?,
                packed: number(data, at + 20, 4)?,
                size: number(data, at + 24, 4)?,
                deflated: method == 8,
                check: number(data, at + 16, 4)? as u32,
            };
            // Two parts with one name could show one text here and another in Word.
            let name_text = key(&String::from_utf8_lossy(bytes));
            if parts.insert(name_text, part).is_some() {
                return Err(Error::Unreadable);
            }
            at += 46 + name + extra + comment;
        }
        Ok(Self { data, parts })
    }

    pub fn get(&self, name: &str) -> Result<Option<Vec<u8>>, Error> {
        let Some(part) = self.parts.get(&key(name)) else {
            return Ok(None);
        };
        if part.size > PART {
            return Err(Error::TooLarge);
        }
        if number(self.data, part.at, 4)? != 0x0403_4b50 {
            return Err(Error::Unreadable);
        }
        let start = part.at
            + 30
            + number(self.data, part.at + 26, 2)?
            + number(self.data, part.at + 28, 2)?;
        let end = start.checked_add(part.packed).ok_or(Error::Unreadable)?;
        let packed = self.data.get(start..end).ok_or(Error::Unreadable)?;
        // The announced size can be a lie, so it is also the limit.
        let bytes = match part.deflated {
            true => {
                decompress_to_vec_with_limit(packed, part.size).map_err(|e| match e.status {
                    TINFLStatus::HasMoreOutput => Error::TooLarge,
                    _ => Error::Unreadable,
                })?
            }
            false => packed.to_vec(),
        };
        match bytes.len() == part.size && crc(&bytes) == part.check {
            true => Ok(Some(bytes)),
            false => Err(Error::Unreadable),
        }
    }
}
