//! The catalogue belongs to the app. A page may name a copy by its random key only.
use super::{Desk, Outcome, disk, files, library, short};
use docgit_core::{project::Project, store::Sqlite};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Default, Serialize, Deserialize)]
struct Catalogue {
    disabled: bool,
    folder: Option<PathBuf>,
    copies: Vec<Copy>,
}
#[derive(Serialize, Deserialize)]
struct Copy {
    key: String,
    project: String,
    title: String,
    path: PathBuf,
    time: u64,
    size: u64,
    branches: Vec<String>,
}

fn verified(path: &Path) -> Result<Project<Sqlite>, &'static str> {
    if !path.symlink_metadata().map_err(disk)?.is_file() {
        return Err("damaged");
    }
    let db = Sqlite::open(path).map_err(|_| "damaged")?;
    if !db.sound().map_err(short)? {
        return Err("damaged");
    }
    let project = Project::open(db).map_err(|_| "damaged")?;
    if !project.store().verify().map_err(short)?.is_empty() {
        return Err("damaged");
    }
    Ok(project)
}

fn catalogue(folder: &Path) -> Result<Catalogue, &'static str> {
    match fs::read(folder.join("backups.json")) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| "storage"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Catalogue::default()),
        Err(_) => Err("storage"),
    }
}

// Gregorian calendar month in UTC, using March as the first month of the year.
fn month(days: u64) -> u64 {
    let days = days + 719468;
    let era = days / 146097;
    let day = days % 146097;
    let year = (day - day / 1460 + day / 36524 - day / 146096) / 365;
    let ordinal = day - (365 * year + year / 4 - year / 100);
    (era * 400 + year) * 12 + (5 * ordinal + 2) / 153
}

impl Copy {
    fn remove(&self) -> Result<(), &'static str> {
        if self.key.len() != 32
            || !self.key.bytes().all(|b| b.is_ascii_hexdigit())
            || self.path.file_name() != Some(std::ffi::OsStr::new(&format!("{}.docgit", self.key)))
        {
            return Err("unknown");
        }
        fs::remove_file(&self.path).map_err(disk)
    }
}

impl Catalogue {
    fn save(&self, folder: &Path) -> Result<(), &'static str> {
        files::write(
            &folder.join("backups.json"),
            &serde_json::to_vec(self).map_err(|_| "storage")?,
        )
        .map_err(disk)
    }
    fn root(&self, folder: &Path) -> PathBuf {
        self.folder
            .clone()
            .unwrap_or_else(|| folder.join("Backups"))
    }
    fn thin(&mut self, now: u64, budget: u64) {
        if self
            .copies
            .iter()
            .all(|c| now.saturating_sub(c.time) < 86400)
            && self.copies.iter().map(|c| c.size).sum::<u64>() <= budget
        {
            return;
        }
        // Keep a verified copy per project even when the budget is exhausted.
        let mut protected = BTreeSet::new();
        let mut keep = BTreeSet::new();
        let mut left = budget;
        for copy in self.copies.iter().rev() {
            if !protected.contains(&copy.project) && verified(&copy.path).is_ok() {
                protected.insert(copy.project.clone());
                keep.insert(copy.key.clone());
                left = left.saturating_sub(copy.size);
            }
        }
        let mut periods = BTreeSet::new();
        for copy in self.copies.iter().rev() {
            let age = now.saturating_sub(copy.time) / 86400;
            let day = copy.time / 86400;
            let first = periods.insert((
                &copy.project,
                age >= 30,
                if age < 30 { day } else { month(day) },
            ));
            if !keep.contains(&copy.key) && (age == 0 || first) && copy.size <= left {
                left -= copy.size;
                keep.insert(copy.key.clone());
            }
        }
        self.copies.retain(|copy| {
            !protected.contains(&copy.project) || keep.contains(&copy.key) || copy.remove().is_err()
        });
    }
}

impl Desk {
    pub(super) fn backup(&self, id: &str, commit: bool) -> Result<(), &'static str> {
        let Some(entry) = self.library.get(id) else {
            return Err("unknown");
        };
        if entry.plain.is_some() || id.starts_with("/sample-") {
            return Ok(());
        }
        let mut book = catalogue(&self.folder)?;
        let time = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_err(|_| "storage")?
            .as_secs();
        if book.disabled
            || (!commit
                && book
                    .copies
                    .iter()
                    .rev()
                    .any(|c| c.project == id && time.saturating_sub(c.time) < 3600))
        {
            return Ok(());
        }
        let root = book.root(&self.folder);
        fs::create_dir_all(&root).map_err(disk)?;
        files::sweep(&root);
        let key = library::random();
        let path = root.join(format!("{key}.docgit"));
        let store = self.open.get(id).ok_or("unknown")?.project.store();
        let branches = store.branches().map_err(short)?;
        files::place(&path, |temp| {
            store.backend().copy_to(temp).map_err(short)?;
            if verified(temp)?.store().branches().map_err(short)? != branches {
                return Err("damaged");
            }
            Ok(())
        })?;
        let size = path.metadata().map_err(disk)?.len();
        book.copies.push(Copy {
            key,
            project: id.into(),
            title: entry.title.clone(),
            path: path.clone(),
            time,
            size,
            branches: branches.into_keys().collect(),
        });
        if let Err(e) = book.save(&self.folder) {
            let _ = fs::remove_file(path);
            return Err(e);
        }
        let before = book.copies.len();
        book.thin(time, 1_000_000_000);
        if book.copies.len() != before {
            book.save(&self.folder)?
        }
        Ok(())
    }

    pub(super) fn backups(&mut self, message: &Value, chosen: Option<&Path>) -> Outcome {
        let mut book = catalogue(&self.folder)?;
        match message["action"].as_str() {
            Some("backupFolder") => {
                let Some(folder) = chosen else {
                    return Ok(super::ask("folder", ""));
                };
                book.folder = Some(folder.canonicalize().map_err(disk)?.join("DocGit Backups"));
            }
            Some("backupEnable") => {
                book.disabled = !message["enabled"].as_bool().ok_or("unknown")?
            }
            Some("backupDelete" | "backupRestore") => {
                let at = book
                    .copies
                    .iter()
                    .position(|c| message["key"] == c.key)
                    .ok_or("unknown")?;
                let copy = &book.copies[at];
                if message["action"] == "backupDelete" {
                    copy.remove()?;
                    book.copies.remove(at);
                } else {
                    let backup = verified(&copy.path)?;
                    let to = if let Some(entry) = self.library.get(&copy.project) {
                        files::beside(&entry.path, "Restored").map_err(disk)?
                    } else if let Some(path) = chosen {
                        path.to_owned()
                    } else {
                        return Ok(super::ask("save", "Restored.docgit"));
                    };
                    if to.try_exists().map_err(disk)? || self.library.at(&to).is_some() {
                        return Err("exists");
                    }
                    // Publish without ever replacing a file, even if a sync client races us.
                    let temp = to.with_file_name(format!(".docgit-{}", library::random()));
                    files::place(&temp, |new| {
                        backup.store().backend().copy_to(new).map_err(short)?;
                        verified(new).map(drop)
                    })?;
                    let result = fs::hard_link(&temp, &to);
                    let _ = fs::remove_file(temp);
                    result.map_err(disk)?;
                    let id = library::fresh(None);
                    self.library
                        .add(library::Entry::new(&id, &to, &copy.title))?;
                    return Ok(json!({"file":id}));
                }
            }
            _ => {
                let copies: Vec<_> = book
                    .copies
                    .iter()
                    .rev()
                    .map(|c| {
                        json!({
                            "key":c.key,"project":c.project,"title":c.title,"time":c.time,
                            "size":c.size,"branches":c.branches,"available":c.path.is_file()
                        })
                    })
                    .collect();
                return Ok(
                    json!({"enabled":!book.disabled,"folder":book.root(&self.folder),"copies":copies}),
                );
            }
        }
        book.save(&self.folder)?;
        Ok(json!({}))
    }
}

#[test]
fn months_use_calendar_boundaries() {
    assert_eq!(month(0), month(30));
    assert_ne!(month(30), month(31));
    assert_eq!(month(31), month(58));
    assert_ne!(month(58), month(59));
}
