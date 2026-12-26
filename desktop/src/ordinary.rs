//! An ordinary file edited without a project. The text lives in a recovery copy, and the
//! file changes only when the person saves.
use crate::{
    Desk, Outcome, ask, disk, files,
    library::{self, Entry, Plain},
    short,
};
use docgit_core::{
    project::{Project, inspect},
    store::{Error, Sqlite},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Whether every line ends as on Windows. A file is saved with the line ends that it had.
fn windows_lines(file: &[u8]) -> bool {
    let ends = file.iter().filter(|b| **b == b'\n').count();
    ends > 0 && file.windows(2).filter(|pair| pair == b"\r\n").count() == ends
}

impl Desk {
    pub(crate) fn open_file(&mut self, window: u64, path: &Path, request: &Value) -> Outcome {
        let path = path.canonicalize().map_err(|_| "missing")?;
        if !files::document(&path) {
            return Err("document");
        }
        let bytes = files::read(&path)?;
        let known = self.library.entries.iter().find_map(|entry| {
            let plain = entry.plain.as_ref().filter(|plain| plain.path == path)?;
            Some((entry.id.clone(), plain.sha256 == hash(&bytes)))
        });
        if let Some((id, unchanged)) = known {
            let state = match self.state(window, &id) {
                Err("elsewhere") => {
                    return Ok(json!({"error": "elsewhere", "window": self.open[&id].window}));
                }
                state => state?,
            };
            // With text that is not in the file yet, saving asks which version to keep.
            if unchanged || state["uncommitted"] == true {
                return Ok(state);
            }
            self.discard(&id)?;
        }
        let title = path.file_stem().unwrap_or_default().to_string_lossy();
        let mut request = request.clone();
        request["file"] = json!(files::name(&path));
        request["title"] = json!(title);
        let about = inspect(&request, &bytes);
        if about["error"].is_string() {
            let simple = match (files::markdown(&path), files::plain(&path)) {
                (true, _) => "markdown",
                (_, true) => "text",
                _ => return Ok(about),
            };
            return Ok(match about["error"].as_str() {
                Some("file" | "document" | "broken") => json!({"error": simple}),
                _ => about,
            });
        }
        let folder = self.folder.join("Drafts");
        fs::create_dir_all(&folder).map_err(disk)?;
        let id = library::fresh(None);
        let draft = folder.join(id.trim_start_matches('/'));
        files::place(&draft, |new| {
            let start = Sqlite::create(new);
            let start = start.and_then(|db| Project::from_document(db, &request, &bytes));
            start.map(drop).map_err(short)
        })?;
        let mut entry = Entry::new(&id, &draft, &title);
        entry.plain = Some(Plain {
            path,
            sha256: hash(&bytes),
            found: (about["found"].as_array().into_iter().flatten())
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect(),
            tracked: about["tracked"] == true,
            comments: about["comments"].is_u64(),
            accepted: false,
            kept: false,
        });
        self.library.add(entry)?;
        self.state(window, &id)
    }

    /// Write the text to its file, or to another one. The first time, say what is left out and
    /// keep the file as it was beside the new one.
    pub(crate) fn save_file(
        &mut self,
        window: u64,
        id: &str,
        message: &Value,
        chosen: Option<&Path>,
    ) -> Outcome {
        let request = &message["request"];
        let branch = request["branch"].as_str().unwrap_or("main");
        self.hold(window, id)?;
        let plain = (self.library.get(id).and_then(|e| e.plain.as_ref())).ok_or("unknown")?;
        if !plain.accepted && message["accept"] != true {
            return Ok(json!({
                "error": "lossy",
                "found": plain.found,
                "tracked": plain.tracked,
                "comments": plain.comments,
                "markdown": files::markdown(&plain.path),
                "text": files::plain(&plain.path),
            }));
        }
        let elsewhere = message["as"] == true;
        if elsewhere && chosen.is_none() {
            return Ok(ask("save", &files::name(&plain.path)));
        }
        let old = plain.path.clone();
        let mut path = chosen.map_or_else(|| old.clone(), Path::to_owned);
        if !files::document(&path) {
            path.as_mut_os_string().push(".docx");
        }
        let format = match (files::markdown(&path), files::plain(&path)) {
            (true, _) => "md",
            (_, true) => "txt",
            _ => "docx",
        };
        let here = files::same(&path, &old);
        let mut kept = plain.kept || !here;
        let mut lines = false;
        if here && let Ok(now) = fs::read(&old) {
            lines = format != "docx" && windows_lines(&now);
            // Another program saved the file since. Its version must not disappear.
            if hash(&now) != plain.sha256 {
                if message["replace"] != true {
                    return Err("external");
                }
                kept = false;
            }
            if !kept {
                files::write(&files::beside(&old, "original").map_err(disk)?, &now)
                    .map_err(disk)?;
                kept = true;
            }
        }
        let open = self.open.get_mut(id).ok_or("unknown")?;
        let mut bytes = if files::odt(&path) {
            open.project.ordinary_odt(branch)
        } else {
            open.project.ordinary(branch, format)
        }
        .map_err(|e| match e {
            Error::Document(_) if format == "md" => "markdownSave",
            Error::Document(_) if format == "txt" => "textSave",
            Error::Document(_) => "exportFailed",
            error => short(error),
        })?;
        if lines {
            // The writers never put a carriage return in a text.
            bytes = String::from_utf8_lossy(&bytes)
                .replace('\n', "\r\n")
                .into_bytes();
        }
        files::write(&path, &bytes).map_err(disk)?;
        let path = path.canonicalize().map_err(disk)?;
        // A commit in the recovery copy marks what is in the file.
        let prepared = open
            .project
            .run(&json!({"do": "prepare", "branch": branch}));
        if prepared["error"].is_null() {
            let mut commit = request.clone();
            commit["do"] = json!("commit");
            open.project.run(&commit);
        }
        if let Some(entry) = self.library.get_mut(id)
            && let Some(plain) = &mut entry.plain
        {
            plain.sha256 = hash(&bytes);
            plain.accepted = true;
            plain.kept = kept;
            plain.path = path.clone();
        }
        self.library.write()?;
        self.ours(&path);
        self.state(window, id)
    }

    /// Read the file again. The text on screen stays in the list as a recovered project.
    pub(crate) fn reload_file(&mut self, window: u64, id: &str, request: &Value) -> Outcome {
        self.hold(window, id)?;
        let entry = self.library.get(id).ok_or("unknown")?;
        let path = entry.plain.as_ref().ok_or("unknown")?.path.clone();
        // Check that it can be read before letting go of the text on screen.
        let bytes = files::read(&path)?;
        let about = inspect(&json!({"file": files::name(&path)}), &bytes);
        if about["error"].is_string() {
            return Ok(about);
        }
        let folder = self.folder.join("Recovered");
        fs::create_dir_all(&folder).map_err(disk)?;
        let name = files::safe_name(&entry.title) + ".docgit";
        let to = files::unique(&folder, &name).map_err(disk)?;
        let from = entry.path.clone();
        self.open.remove(id);
        fs::rename(&from, &to).map_err(disk)?;
        if let Some(entry) = self.library.get_mut(id) {
            entry.path = to.canonicalize().map_err(disk)?;
            entry.plain = None;
            entry.recovered = true;
        }
        self.library.write()?;
        self.open_file(window, &path, request)
    }

    /// Turn an ordinary file into a project. From then on the file changes only through an export.
    pub(crate) fn keep_history(&mut self, window: u64, id: &str, chosen: Option<&Path>) -> Outcome {
        let entry = self.library.get(id).ok_or("unknown")?;
        if entry.plain.is_none() {
            return Err("unknown");
        }
        let Some(to) = chosen else {
            return Ok(ask("save", &(files::safe_name(&entry.title) + ".docgit")));
        };
        let from = entry.path.clone();
        self.hold(window, id)?;
        self.free(to)?;
        let open = self.open.get_mut(id).ok_or("unknown")?;
        files::place(to, |new| {
            open.project.store().backend().copy_to(new).map_err(short)
        })?;
        self.open.remove(id);
        if let Some(entry) = self.library.get_mut(id) {
            entry.path = to.canonicalize().map_err(disk)?;
            entry.plain = None;
        }
        self.library.write()?;
        let _ = fs::remove_file(&from);
        self.state(window, id)
    }
}
