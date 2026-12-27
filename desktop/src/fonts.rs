//! The fonts of this computer, for the pages and the PDF. Nothing here is copied or sent.
use docgit_core::fonts::{File, SYSTEM, System};
use fontdb::{Database, Family, ID, Query, Stretch, Style, Weight};
use std::{
    collections::{BTreeSet, HashMap},
    sync::{Mutex, OnceLock},
};
use ttf_parser::Face;

fn all() -> &'static Database {
    static ALL: OnceLock<Database> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = Database::new();
        all.load_system_fonts();
        all
    })
}

/// The bytes stay as long as the app runs, and each font is read once.
fn bytes(id: ID) -> Option<File> {
    static READ: Mutex<Option<HashMap<ID, File>>> = Mutex::new(None);
    let mut read = READ.lock().ok()?;
    let read = read.get_or_insert_default();
    if let Some(file) = read.get(&id) {
        return Some(*file);
    }
    let file = all().with_face_data(id, |data, index| {
        let data: &'static [u8] = Box::leak(data.into());
        (data, index)
    })?;
    read.insert(id, file);
    Some(file)
}

fn names() -> Vec<String> {
    let first = |face: &fontdb::FaceInfo| Some(face.families.first()?.0.clone());
    // This one of macOS has a box for every character, and would hide the font that has the letter.
    let usable = |name: &String| name != ".LastResort";
    let names: BTreeSet<_> = all().faces().filter_map(first).filter(usable).collect();
    names.into_iter().collect()
}

fn wanted<'a>(families: &'a [Family<'a>], bold: bool, italic: bool) -> Query<'a> {
    Query {
        families,
        weight: if bold { Weight::BOLD } else { Weight::NORMAL },
        stretch: Stretch::Normal,
        style: if italic { Style::Italic } else { Style::Normal },
    }
}

fn find(name: &str, bold: bool, italic: bool) -> Option<File> {
    bytes(all().query(&wanted(&[Family::Name(name)], bold, italic))?)
}

/// The font that had the last such character comes first, so that a text stays in one font.
fn covering(c: char, bold: bool, italic: bool) -> Option<File> {
    static HELPED: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let has = |id: ID| {
        let found = all().with_face_data(id, |data, index| {
            let face = Face::parse(data, index).ok()?;
            let drawn = face.tables().glyf.is_some() || face.tables().cff.is_some();
            let free = face.permissions() != Some(ttf_parser::Permissions::Restricted);
            face.glyph_index(c).filter(|id| id.0 > 0 && drawn && free)
        });
        found.flatten().is_some()
    };
    let in_family = |name: &str| {
        let id = all().query(&wanted(&[Family::Name(name)], bold, italic))?;
        has(id).then_some(id)
    };
    let mut helped = HELPED.lock().ok()?;
    if let Some(id) = helped.iter().find_map(|name| in_family(name)) {
        return bytes(id);
    }
    let name = names().into_iter().find(|name| in_family(name).is_some())?;
    let id = in_family(&name)?;
    helped.push(name);
    bytes(id)
}

/// Let the core use them. They are read when a document first needs one.
pub fn offer() {
    let _ = SYSTEM.set(System {
        names,
        find,
        covering,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_computer_has_fonts() {
        // A machine without any still works, with the fonts of DocGit.
        let Some(name) = names().into_iter().next() else {
            return;
        };
        let (data, index) = find(&name, false, false).unwrap();
        assert!(Face::parse(data, index).is_ok());
        assert_eq!(find(&name, false, false).unwrap().0.as_ptr(), data.as_ptr());
        assert!(find("No such font", false, false).is_none());
        assert!(covering('a', false, false).is_some());
        assert!(covering('\u{10ffff}', true, false).is_none());
        assert!(!names().contains(&".LastResort".to_string()));
    }
}
