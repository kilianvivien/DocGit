//! The projects a person has opened. It holds places and titles only, never text.
use crate::{files, watch::Watched};
use serde::{Deserialize, Serialize};
use std::{
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hasher},
    io,
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
pub struct Entry {
    /// What the page calls it. The page never sees the path.
    pub id: String,
    pub path: PathBuf,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plain: Option<Plain>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watch: Option<Watched>,
    /// The text of an ordinary file that was read again from the disk.
    #[serde(default)]
    pub recovered: bool,
}

/// An ordinary document. Its entry is a recovery copy that the person never sees as a project.
#[derive(Serialize, Deserialize)]
pub struct Plain {
    pub path: PathBuf,
    /// The file as DocGit last read or wrote it.
    pub sha256: String,
    /// What the reader left out.
    pub found: Vec<String>,
    pub tracked: bool,
    /// It has comments, which stay in the file.
    #[serde(default)]
    pub comments: bool,
    /// The person knows what saving leaves out.
    pub accepted: bool,
    /// The file as it was received is safe beside the new one.
    pub kept: bool,
}

impl Entry {
    pub fn new(id: &str, path: &Path, title: &str) -> Self {
        Self {
            id: id.to_owned(),
            path: path.canonicalize().unwrap_or_else(|_| path.to_owned()),
            title: title.to_owned(),
            plain: None,
            watch: None,
            recovered: false,
        }
    }
}

#[derive(Default)]
pub struct Library {
    file: PathBuf,
    pub entries: Vec<Entry>,
}

impl Library {
    pub fn read(folder: &Path) -> io::Result<Self> {
        let file = folder.join("projects.json");
        let entries = match std::fs::read(&file) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(entries) => entries,
                Err(_) => {
                    // Keep the odd list for inspection. The projects themselves are not in it.
                    std::fs::rename(&file, files::beside(&file, "damaged")?)?;
                    Vec::new()
                }
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error),
        };
        Ok(Self { file, entries })
    }

    pub fn write(&self) -> Result<(), &'static str> {
        let bytes = serde_json::to_vec_pretty(&self.entries).map_err(|_| "storage")?;
        files::write(&self.file, &bytes).map_err(|_| "storage")
    }

    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }
    pub fn get_mut(&mut self, id: &str) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|entry| entry.id == id)
    }
    pub fn at(&self, path: &Path) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.path == path)
    }
    pub fn add(&mut self, entry: Entry) -> Result<(), &'static str> {
        self.entries.push(entry);
        self.write()
    }
    pub fn remove(&mut self, id: &str) -> Result<(), &'static str> {
        self.entries.retain(|entry| entry.id != id);
        self.write()
    }
}

pub fn random() -> String {
    // Each state has its own keys from the system.
    let part = || RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", part(), part())
}

/// An ID in the form the page knows from the browser.
pub fn fresh(kind: Option<&str>) -> String {
    match kind {
        Some(kind) => format!("/sample-{kind}-{}.docgit", random()),
        None => format!("/{}.docgit", random()),
    }
}
