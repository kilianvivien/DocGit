//! New versions of the app, from a stand-in for GitHub Releases on the disk. The app that gets
//! replaced is a script. The real programs of the Mac and of Windows are not used here.
#![cfg(target_os = "linux")]
use base64::{Engine, engine::general_purpose::STANDARD};
use docgit_desktop::{Desk, update::*};
use ed25519_dalek::{Signer, SigningKey};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

const NEXT: &str = "9.0.0-alpha.1";

struct Place(PathBuf);
impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn key(n: u8) -> SigningKey {
    SigningKey::from_bytes(&[n; 32])
}

impl Place {
    /// An installed app, and a signed release whose app runs `script`.
    fn new(name: &str, script: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("docgit-update-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let release = root.join("releases").join(format!("v{NEXT}"));
        for folder in ["installed", "packed/DocGit"] {
            fs::create_dir_all(root.join(folder)).unwrap();
        }
        fs::create_dir_all(&release).unwrap();
        let place = Self(root);
        let program = |path: &str, text: String| {
            let path = place.0.join(path);
            fs::write(&path, format!("#!/bin/sh\n{text}\n")).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        };
        let ran = place.0.join("ran").display().to_string();
        program("installed/docgit", format!("echo old >>{ran}"));
        let script = script.replace("FOLDER", &place.0.join("app/update").display().to_string());
        program(
            "packed/DocGit/docgit",
            format!("echo new >>{ran}\n{script}"),
        );
        let made = Command::new("tar")
            .arg("-cf")
            .arg(release.join("DocGit.tar"))
            .args([
                "-C".as_ref(),
                place.0.join("packed").as_os_str(),
                "DocGit".as_ref(),
            ])
            .status();
        assert!(made.unwrap().success());
        place.list(&format!("v{NEXT}"), true);
        place.sign(NEXT, &key(1));
        place
    }
    fn file(&self, name: &str) -> PathBuf {
        self.0.join("releases").join(format!("v{NEXT}")).join(name)
    }
    fn list(&self, tag: &str, signed: bool) {
        let mut assets = vec![json!({"name": "DocGit.tar"})];
        if signed {
            assets.push(json!({"name": "DocGit-update.json"}));
        }
        let list = json!([{"tag_name": tag, "assets": assets}]);
        fs::write(self.0.join("releases/list.json"), list.to_string()).unwrap();
    }
    fn sign(&self, version: &str, key: &SigningKey) {
        let package = fs::read(self.file("DocGit.tar")).unwrap();
        let sum: String = (Sha256::digest(&package).iter())
            .map(|b| format!("{b:02x}"))
            .collect();
        let text = json!({
            "product": "DocGit", "format": 1, "version": version, "date": "2027-01-05",
            "notes": {"en": "Better", "fr": "Mieux"},
            "packages": {"linux-x64": {
                "name": "DocGit.tar", "size": package.len(), "sha256": sum,
            }},
        })
        .to_string();
        let signature = STANDARD.encode(key.sign(text.as_bytes()).to_bytes());
        fs::write(self.file("DocGit-update.json"), text).unwrap();
        fs::write(self.file("DocGit-update.json.sig"), signature + "\n").unwrap();
    }
    fn desk(&self) -> Desk {
        let releases = format!("file://{}", self.0.join("releases").display());
        let source = Source {
            list: format!("{releases}/list.json"),
            files: releases,
            keys: vec![STANDARD.encode(key(1).verifying_key().to_bytes())],
            app: Some(self.0.join("installed/docgit")),
            package: false,
        };
        Desk::with_updates(&self.0.join("app"), source).unwrap()
    }
    fn replace(&self) {
        replace(&self.0.join("app/update"), Duration::from_secs(2));
    }
    /// Which versions were started, once there are `n`.
    fn ran(&self, n: usize) -> Vec<String> {
        for _ in 0..100 {
            let text = fs::read_to_string(self.0.join("ran")).unwrap_or_default();
            if text.lines().count() >= n {
                return text.lines().map(String::from).collect();
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("not started");
    }
    fn installed(&self) -> bool {
        fs::read_to_string(self.0.join("installed/docgit"))
            .unwrap()
            .contains("echo new")
    }
    fn alone(&self) {
        let left = fs::read_dir(self.0.join("installed")).unwrap().count();
        assert_eq!(left, 1, "something was left beside the app");
    }
}

/// Ask, then wait until the work has ended.
fn ask(desk: &mut Desk, action: &str) -> Value {
    let mut state = desk.call(1, &json!({"action": action}), None);
    for _ in 0..200 {
        if !["checking", "downloading"]
            .iter()
            .any(|busy| state["phase"] == *busy)
        {
            return state;
        }
        std::thread::sleep(Duration::from_millis(20));
        state = desk.call(1, &json!({"action": "update"}), None);
    }
    panic!("still busy: {state}");
}
fn fetched(place: &Place) -> Desk {
    let mut desk = place.desk();
    assert_eq!(ask(&mut desk, "updateCheck")["phase"], "available");
    let state = ask(&mut desk, "updateDownload");
    assert_eq!(state["phase"], "ready", "{state}");
    // Nothing has changed before the person agrees.
    assert!(!place.installed());
    let answer = desk.call(1, &json!({"action": "updateInstall"}), None);
    assert_eq!(answer["restart"], true);
    desk
}

#[test]
fn without_a_key_nothing_is_looked_for() {
    let place = Place::new("off", "");
    let source = Source {
        keys: Vec::new(),
        ..Source::default()
    };
    let mut desk = Desk::with_updates(&place.0.join("app"), source).unwrap();
    for action in ["update", "updateCheck", "updateDownload", "updateInstall"] {
        let state = desk.call(1, &json!({"action": action}), None);
        assert_eq!(state, json!({"set": false, "version": VERSION}));
    }
}

#[test]
fn a_new_version_takes_the_place_of_the_old_one() {
    let place = Place::new("works", "printf started >FOLDER/decision");
    drop(fetched(&place));
    place.replace();
    assert_eq!(place.ran(1), ["new"]);
    assert!(place.installed());
    place.alone();
    assert_eq!(ask(&mut place.desk(), "update")["failed"], Value::Null);
}

#[test]
fn a_version_that_does_not_start_is_taken_back() {
    // One ends at once, the other one hangs.
    for (name, script) in [("ends", "exit 1"), ("hangs", "exec sleep 30")] {
        let place = Place::new(name, script);
        drop(fetched(&place));
        place.replace();
        assert_eq!(place.ran(2), ["new", "old"]);
        assert!(!place.installed());
        // The old one says so, and removes what is left.
        assert_eq!(ask(&mut place.desk(), "update")["failed"], NEXT);
        place.alone();
        assert_eq!(ask(&mut place.desk(), "update")["failed"], Value::Null);
    }
}

#[test]
fn a_download_that_is_never_used_is_removed_at_the_next_start() {
    let place = Place::new("unused", "");
    drop(fetched(&place));
    drop(place.desk());
    place.alone();
    assert!(!place.0.join("app/update").exists());
}

#[test]
fn only_a_signed_and_newer_version_is_offered() {
    let place = Place::new("signed", "");
    let check = || ask(&mut place.desk(), "updateCheck");
    assert_eq!(check()["next"]["notes"]["fr"], "Mieux");
    // Another key.
    place.sign(NEXT, &key(2));
    assert_eq!(
        (&check()["error"], &check()["next"]),
        (&json!("invalid"), &Value::Null)
    );
    // One letter of the text.
    place.sign(NEXT, &key(1));
    let text = fs::read_to_string(place.file("DocGit-update.json")).unwrap();
    fs::write(
        place.file("DocGit-update.json"),
        text.replace("Better", "Bitter"),
    )
    .unwrap();
    assert_eq!(check()["error"], "invalid");
    // The right signature, of another version.
    place.sign("8.0.0", &key(1));
    assert_eq!(check()["error"], "invalid");
    // An older one, and one that the owner has not signed yet.
    place.sign(NEXT, &key(1));
    place.list("v0.0.1", true);
    assert_eq!(check()["phase"], "none");
    place.list(&format!("v{NEXT}"), false);
    assert_eq!(check()["phase"], "none");
    // No network.
    fs::remove_file(place.0.join("releases/list.json")).unwrap();
    assert_eq!(check()["error"], "offline");
}

#[test]
fn a_bad_download_changes_nothing() {
    let place = Place::new("bad", "");
    let package = place.file("DocGit.tar");
    let whole = fs::read(&package).unwrap();
    let mut desk = place.desk();
    ask(&mut desk, "updateCheck");
    let mut fails = |error: &str| {
        let state = ask(&mut desk, "updateDownload");
        // It can be tried again.
        assert_eq!(
            (&state["error"], &state["phase"]),
            (&json!(error), &json!("available"))
        );
        let answer = desk.call(1, &json!({"action": "updateInstall"}), None);
        assert_eq!(answer["error"], "unknown");
        assert!(!place.installed());
        place.alone();
    };
    fs::write(&package, &whole[..whole.len() / 2]).unwrap();
    fails("offline");
    let mut other = whole.clone();
    other[600] ^= 1;
    fs::write(&package, &other).unwrap();
    fails("invalid");
    fs::write(&package, [&whole[..], b"more"].concat()).unwrap();
    fails("invalid");
    fs::remove_file(&package).unwrap();
    fails("offline");
    fs::write(&package, &whole).unwrap();
    // The folder of the app cannot be written.
    let folder: &Path = &place.0.join("app/update");
    fs::write(folder, "in the way").unwrap();
    fails("storage");
    fs::remove_file(folder).unwrap();
    assert_eq!(ask(&mut desk, "updateDownload")["phase"], "ready");
}
