//! Files on the disk of a person. Nothing is ever half written, and no name is trusted.
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::Value;
use std::{
    fs, io,
    io::{Read, Write},
    path::{Path, PathBuf},
    time::SystemTime,
};

pub fn encode(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}
pub fn decode(value: &Value) -> Result<Vec<u8>, &'static str> {
    let text = value.as_str().unwrap_or_default();
    STANDARD.decode(text).map_err(|_| "storage")
}

/// Enough to notice that a file is not the one we last wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen(Option<(u64, u64, Option<SystemTime>)>);

impl Seen {
    /// Only asks the system about the file. Opening it here would release SQLite's lock.
    pub fn of(path: &Path) -> Self {
        Self(fs::metadata(path).ok().map(|m| {
            #[cfg(unix)]
            let node = std::os::unix::fs::MetadataExt::ino(&m);
            // Windows does not replace a file while it is open.
            #[cfg(not(unix))]
            let node = 0;
            (node, m.len(), m.modified().ok())
        }))
    }
}

pub fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

pub fn markdown(path: &Path) -> bool {
    let end = path.extension().unwrap_or_default();
    end.eq_ignore_ascii_case("md") || end.eq_ignore_ascii_case("markdown")
}
pub fn plain(path: &Path) -> bool {
    (path.extension()).is_some_and(|end| end.eq_ignore_ascii_case("txt"))
}
pub fn document(path: &Path) -> bool {
    markdown(path)
        || plain(path)
        || odt(path)
        || (path.extension()).is_some_and(|end| end.eq_ignore_ascii_case("docx"))
}

/// Whether two paths lead to one file. A path that does not exist is compared by its folder.
pub fn same(a: &Path, b: &Path) -> bool {
    let whole = |path: &Path| {
        path.canonicalize().ok().or_else(|| {
            let folder = path.parent()?.canonicalize().ok()?;
            Some(folder.join(path.file_name()?))
        })
    };
    a == b || matches!((whole(a), whole(b)), (Some(a), Some(b)) if a == b)
}

/// A title as a file name that every system accepts, without an extension.
pub fn safe_name(title: &str) -> String {
    let mut clean: String = title
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            c if c.is_control() => '-',
            c => c,
        })
        .take(80)
        .collect();
    while clean.len() > 200 {
        clean.pop();
    }
    let clean = clean.trim_matches(|c: char| c == '.' || c.is_whitespace());
    let stem = clean.split('.').next().unwrap_or_default().trim();
    let lower = stem.to_ascii_lowercase();
    let taken = matches!(
        lower.as_str(),
        "con" | "prn" | "aux" | "nul" | "conin$" | "conout$"
    ) || ["com", "lpt"].iter().any(|prefix| {
        lower
            .strip_prefix(prefix)
            .is_some_and(|n| n.chars().count() == 1 && "0123456789¹²³".contains(n))
    });
    match clean {
        "" => "DocGit".into(),
        clean if taken => format!("_{clean}"),
        clean => clean.to_owned(),
    }
}

/// A free name in a folder, with a number if needed.
pub fn unique(folder: &Path, name: &str) -> io::Result<PathBuf> {
    let (stem, end) = name.rsplit_once('.').unwrap_or((name, ""));
    for path in (1..).map(|n| match n {
        1 => folder.join(name),
        n => folder.join(format!("{stem} ({n}).{end}")),
    }) {
        match path.symlink_metadata() {
            Ok(_) => continue,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(path),
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}

/// `Name.docx` becomes `Name (label).docx`, in the same folder.
pub fn beside(path: &Path, label: &str) -> io::Result<PathBuf> {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let end = path.extension().unwrap_or_default().to_string_lossy();
    unique(
        path.parent().unwrap_or(Path::new("")),
        &format!("{stem} ({label}).{end}"),
    )
}

/// Build a file under a temporary name in the same folder, then put it in place in one step.
pub fn place(
    path: &Path,
    build: impl FnOnce(&Path) -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    let folder = path.parent().ok_or("storage")?;
    let new = folder.join(format!(".docgit-{}", crate::library::random()));
    let journal = folder.join(format!("{}-journal", name(&new)));
    let done = build(&new).and_then(|()| {
        // What was there keeps its access rights, for example in a shared folder.
        if let Ok(old) = fs::metadata(path) {
            let _ = fs::set_permissions(&new, old.permissions());
        }
        (fs::File::options().write(true).open(&new))
            .and_then(|file| file.sync_all())
            .and_then(|()| fs::rename(&new, path))
            .map_err(|_| "storage")
    });
    if done.is_err() {
        let _ = fs::remove_file(&new);
        let _ = fs::remove_file(&journal);
    }
    #[cfg(unix)]
    if done.is_ok() {
        // The new name is safe only once its folder is stored. Some disks refuse this.
        let _ = fs::File::open(folder).and_then(|folder| folder.sync_all());
    }
    done
}

/// Remove what an app that was stopped left half written in this folder, with the words that it
/// holds. Only names that `place` makes, and only after a day: another copy of the app, or another
/// computer in a shared folder, can be writing one now.
pub fn sweep(folder: &Path) {
    let ours = |name: &str| {
        let key = name.strip_prefix(".docgit-").unwrap_or_default();
        let key = key.strip_suffix("-journal").unwrap_or(key);
        key.len() == 32 && key.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    };
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let old = |m: fs::Metadata| {
            let age = m.modified().ok().and_then(|t| t.elapsed().ok());
            m.is_file() && age.is_some_and(|age| age.as_secs() > 86400)
        };
        if entry.file_name().to_str().is_some_and(ours) && entry.metadata().is_ok_and(old) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    place(path, |new| {
        (fs::File::create_new(new))
            .and_then(|mut file| file.write_all(bytes))
            .map_err(|_| "storage")
    })
    .map_err(|_| io::Error::other("not written"))
}

/// The largest document the core reads.
const LARGEST: u64 = 20 << 20;

/// Read a document of limited size, and only from a regular file.
pub fn read(path: &Path) -> Result<Vec<u8>, &'static str> {
    let about = fs::metadata(path).map_err(|_| "missing")?;
    if !about.is_file() {
        return Err("document");
    }
    if about.len() > LARGEST {
        return Err("file");
    }
    let file = fs::File::open(path).map_err(|_| "storage")?;
    read_document(file, about.len())
}

// Another application can still be writing after the size check.
fn read_document(file: impl Read, expected: u64) -> Result<Vec<u8>, &'static str> {
    let mut bytes = Vec::with_capacity(expected as usize + 1);
    file.take(LARGEST + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "storage")?;
    if bytes.len() as u64 > LARGEST {
        return Err("file");
    }
    if bytes.len() as u64 != expected {
        return Err("storage");
    }
    Ok(bytes)
}

#[test]
fn a_document_changing_size_during_open_is_not_imported() {
    assert_eq!(read_document(&b"abc"[..], 3).unwrap(), b"abc");
    assert_eq!(read_document(&b"abc"[..], 4), Err("storage"));
    assert_eq!(read_document(&b"abc"[..], 2), Err("storage"));
    assert_eq!(read_document(io::repeat(0), LARGEST), Err("file"));
}

pub fn odt(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("odt"))
}

#[test]
fn portable_names() {
    assert_eq!(safe_name("COM¹.été"), "_COM¹.été");
    assert_eq!(safe_name("Comp"), "Comp");
    assert_eq!(safe_name(" . . "), "DocGit");
    assert_eq!(safe_name(&"📄".repeat(80)), "📄".repeat(50));
    assert!(unique(Path::new("."), "bad\0name").is_err());
}
