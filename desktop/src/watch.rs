//! A folder where parties leave their files. New ones are offered for review, never imported.
use crate::{Desk, Outcome, disk, files};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

/// Size and time of a file.
pub type Mark = (u64, u64);

#[derive(Serialize, Deserialize)]
pub struct Watched {
    pub path: PathBuf,
    seen: BTreeMap<String, Mark>,
}

/// Plain text files are often notes and logs, so they come in only when somebody opens them.
fn offered(path: &Path) -> bool {
    files::document(path) && !files::plain(path)
}

/// The documents in a folder. Links, hidden files and the lock files of Word are left out.
fn documents(folder: &Path) -> std::io::Result<BTreeMap<String, Mark>> {
    let mut found = BTreeMap::new();
    for item in fs::read_dir(folder)? {
        let item = item?;
        let Ok(name) = item.file_name().into_string() else {
            continue;
        };
        let Ok(about) = item.metadata() else { continue };
        if about.is_file() && !name.starts_with(['.', '~']) && offered(Path::new(&name)) {
            let time = about.modified().ok();
            let time = time.and_then(|t| t.duration_since(UNIX_EPOCH).ok());
            let time = time.map_or(0, |t| t.as_millis() as u64);
            found.insert(name, (about.len(), time));
        }
    }
    Ok(found)
}

impl Desk {
    /// What is already in the folder is not new.
    pub(crate) fn watch(&mut self, id: &str, folder: Option<&Path>) -> Outcome {
        let watch = match folder {
            Some(folder) => Some(Watched {
                path: folder.canonicalize().map_err(|_| "missing")?,
                seen: documents(folder).map_err(disk)?,
            }),
            None => None,
        };
        let entry = self.library.get_mut(id).ok_or("unknown")?;
        entry.watch = watch;
        let name = entry.watch.as_ref().map(|watch| files::name(&watch.path));
        self.library.write()?;
        Ok(json!({"watch": name}))
    }

    /// A file that DocGit writes in a watched folder did not come from someone else.
    pub(crate) fn ours(&mut self, path: &Path) {
        let Ok(path) = path.canonicalize() else {
            return;
        };
        let mut changed = false;
        for watch in self
            .library
            .entries
            .iter_mut()
            .filter_map(|e| e.watch.as_mut())
        {
            if path.parent() == Some(&watch.path)
                && let Ok(now) = documents(&watch.path)
                && let Some(mark) = now.get(&files::name(&path))
            {
                watch.seen.insert(files::name(&path), *mark);
                changed = true;
            }
        }
        if changed {
            let _ = self.library.write();
        }
    }

    /// Look at the folders of open projects. The shell calls this every few seconds. A file counts
    /// once it has kept its size between two looks, so that a copy in progress is not read.
    pub fn arrivals(&mut self) -> Vec<Value> {
        let mut new = Vec::new();
        let mut settling = std::collections::HashMap::new();
        for entry in &mut self.library.entries {
            let (Some(open), Some(watch)) = (self.open.get(&entry.id), &mut entry.watch) else {
                continue;
            };
            // The folder can be on a disk that comes back later.
            let Ok(now) = documents(&watch.path) else {
                continue;
            };
            for (name, mark) in now {
                if watch.seen.get(&name) == Some(&mark) {
                    continue;
                }
                let path = watch.path.join(&name);
                if self.settling.get(&path) == Some(&mark) {
                    new.push(json!({"window": open.window, "file": entry.id, "name": name}));
                    watch.seen.insert(name, mark);
                } else {
                    settling.insert(path, mark);
                }
            }
        }
        self.settling = settling;
        if !new.is_empty() {
            let _ = self.library.write();
        }
        new
    }

    /// The content of a file in the watched folder, and of no other.
    pub(crate) fn arrival(&mut self, id: &str, name: &str) -> Outcome {
        let entry = self.library.get(id).ok_or("unknown")?;
        let watch = entry.watch.as_ref().ok_or("unknown")?;
        if !documents(&watch.path).map_err(disk)?.contains_key(name) {
            return Err("missing");
        }
        let bytes = files::read(&watch.path.join(name))?;
        Ok(json!({"name": name, "bytes": files::encode(&bytes)}))
    }
}
