//! New versions of the app, from GitHub Releases. A version is used only if a key of the owner
//! signed its description, and only once the person asks for it. Nothing about the person, the
//! computer or the documents is sent.
//!
//! The download runs apart, so that every window still saves. The change itself is made after the
//! app has ended, by the same program started with `--update`. It puts the version before back if
//! the new one does not start.
use base64::{Engine, engine::general_purpose::STANDARD};
use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    thread,
    time::{Duration, Instant},
};

/// The version of this app, as in the names of the releases. It is raised with each release.
pub const VERSION: &str = "0.1.0";
/// The public keys of the owner, in base64, made by `npm run update:key`. As long as there is
/// none, the app looks for nothing.
const KEYS: &[&str] = &["cBfijlK7PBUI+DHUdGQyBEJjPFCGrlvsZuZ4kto6bVM="];
const LIST: &str = "https://api.github.com/repos/kilianvivien/DocGit/releases?per_page=10";
const FILES: &str = "https://github.com/kilianvivien/DocGit/releases/download";
const MANIFEST: &str = "DocGit-update.json";

const PLATFORM: &str = if cfg!(target_os = "macos") {
    "mac-arm64"
} else if cfg!(windows) {
    "windows-x64"
} else {
    "linux-x64"
};

/// How long a new version has to show its page.
pub const PATIENCE: Duration = Duration::from_secs(60);

type Done<T> = Result<T, &'static str>;

/// Where new versions come from. The tests have their own.
pub struct Source {
    pub list: String,
    pub files: String,
    pub keys: Vec<String>,
    /// What gets replaced: the bundle on a Mac, else the program. None: not possible here.
    pub app: Option<PathBuf>,
    /// Whether a package of the system is installed instead.
    pub package: bool,
}

impl Default for Source {
    fn default() -> Self {
        Self {
            list: LIST.into(),
            files: FILES.into(),
            keys: KEYS.iter().map(|key| key.to_string()).collect(),
            app: installed(),
            package: cfg!(target_os = "linux"),
        }
    }
}

/// The installed app, if it can be replaced from here.
fn installed() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    if cfg!(windows) {
        return Some(program);
    }
    let program = program.canonicalize().ok()?;
    if cfg!(target_os = "linux") {
        // Only what the package installed. A copy built by hand is left alone.
        let ready = program == Path::new("/usr/bin/docgit")
            && tool(&["/usr/bin/pkexec"]).is_some()
            && tool(&["/usr/bin/dpkg"]).is_some();
        return ready.then_some(program);
    }
    let bundle = (program.ancestors()).find(|p| p.extension().is_some_and(|end| end == "app"))?;
    // An app started from where it was unzipped runs from a copy that macOS made.
    let mut parts = bundle.components();
    let moved = parts.any(|part| part.as_os_str() == "AppTranslocation");
    (!moved).then(|| bundle.to_owned())
}

fn tool(places: &[&str]) -> Option<PathBuf> {
    places.iter().map(PathBuf::from).find(|path| path.is_file())
}

fn quiet(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut command = Command::new(program);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    // No console window beside the app.
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    command
}

/// The curl of the system. It knows the proxy and the certificates of this computer.
pub(crate) fn system_curl() -> Done<Command> {
    let program = if cfg!(windows) {
        let system = std::env::var_os("SystemRoot").ok_or("offline")?;
        Path::new(&system).join("System32").join("curl.exe")
    } else {
        tool(&["/usr/bin/curl", "/usr/local/bin/curl"]).ok_or("offline")?
    };
    Ok(quiet(program))
}

/// What it brings is trusted only for its signature.
fn curl(address: &str, most: u64) -> Done<Command> {
    // The addresses of the tests are on this computer.
    let kinds = if address.starts_with("https:") {
        "=https"
    } else {
        "=file"
    };
    let mut command = system_curl()?;
    command
        // First: no settings of the person, such as a different output.
        .args(["-q", "--silent", "--fail", "--location", "--proto", kinds])
        .args(["--proto-redir", kinds, "--connect-timeout", "15"])
        .args(["--speed-limit", "500", "--speed-time", "60"])
        .args([
            "--max-filesize",
            &most.to_string(),
            "--user-agent",
            "DocGit",
        ]);
    Ok(command)
}

/// A small file, in memory.
fn fetch(address: &str) -> Done<Vec<u8>> {
    const MOST: u64 = 4 << 20;
    let mut child = curl(address, MOST)?
        .args(["--max-time", "60", "--", address])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| "offline")?;
    let mut bytes = Vec::new();
    let read = child
        .stdout
        .take()
        .unwrap()
        .take(MOST + 1)
        .read_to_end(&mut bytes);
    if bytes.len() as u64 > MOST {
        let _ = child.kill();
    }
    let ended = child.wait();
    match read.is_ok() && ended.is_ok_and(|status| status.success()) {
        true => Ok(bytes),
        false => Err("offline"),
    }
}

/// `1.2.3` or `1.2.3-alpha.4`, in an order where a final version comes after its previews.
fn order(version: &str) -> Option<(u32, u32, u32, u8, u32)> {
    let number = |text: &str| {
        let plain = text.len() < 8 && text.bytes().all(|b| b.is_ascii_digit());
        plain.then(|| text.parse().ok()).flatten()
    };
    let (main, preview) = match version.split_once('-') {
        Some((main, preview)) => (main, Some(preview.split_once('.')?)),
        None => (version, None),
    };
    let parts: Vec<u32> = main.split('.').map(number).collect::<Option<_>>()?;
    let &[a, b, c] = &parts[..] else { return None };
    let (kind, n) = match preview {
        Some(("alpha", n)) => (0, number(n)?),
        Some(("beta", n)) => (1, number(n)?),
        Some(("rc", n)) => (2, number(n)?),
        Some(_) => return None,
        None => (3, 0),
    };
    Some((a, b, c, kind, n))
}

#[derive(Clone, Deserialize)]
struct Package {
    name: String,
    size: u64,
    sha256: String,
}
/// The signed description of a version.
#[derive(Clone, Deserialize)]
struct Manifest {
    product: String,
    format: u32,
    version: String,
    date: String,
    notes: Value,
    packages: std::collections::BTreeMap<String, Package>,
}

impl Manifest {
    fn read(bytes: &[u8], signature: &[u8], keys: &[String]) -> Done<Self> {
        let signature = std::str::from_utf8(signature)
            .ok()
            .and_then(|text| STANDARD.decode(text.trim()).ok())
            .and_then(|bytes| Signature::from_slice(&bytes).ok())
            .ok_or("invalid")?;
        let known = keys.iter().any(|key| {
            (STANDARD.decode(key).ok())
                .and_then(|key| VerifyingKey::from_bytes(&key.try_into().ok()?).ok())
                .is_some_and(|key| key.verify_strict(bytes, &signature).is_ok())
        });
        // Nothing of an unsigned text is read.
        if !known {
            return Err("invalid");
        }
        let manifest: Self = serde_json::from_slice(bytes).map_err(|_| "invalid")?;
        let good = manifest.product == "DocGit"
            && manifest.format == 1
            && order(&manifest.version).is_some();
        good.then_some(manifest).ok_or("invalid")
    }
    fn package(&self) -> Done<&Package> {
        let package = self.packages.get(PLATFORM).ok_or("manual")?;
        let plain = |b: u8| b.is_ascii_alphanumeric() || b"._-".contains(&b);
        let good = package.name.bytes().all(plain) && !package.name.starts_with(['.', '-']);
        // Far more than the app will ever need.
        (good && package.size < 1 << 30)
            .then_some(package)
            .ok_or("invalid")
    }
}

#[derive(Default)]
struct State {
    /// `checking`, `none`, `available`, `downloading`, `ready` or nothing yet.
    phase: &'static str,
    error: Option<&'static str>,
    next: Option<Manifest>,
    got: u64,
    /// A version that did not start, and was taken back.
    failed: Option<String>,
}

/// What the helper has to do once the app has ended.
#[derive(Clone, Serialize, Deserialize)]
struct Plan {
    to: String,
    app: PathBuf,
    /// What takes its place: another app, or a package of the system.
    new: PathBuf,
    package: bool,
    sha256: String,
    /// On the same disk as the app, so that nothing has to be copied in between.
    aside: PathBuf,
}

pub struct Updates {
    /// Belongs to the updates alone. It is emptied between two of them.
    folder: PathBuf,
    source: Arc<Source>,
    state: Arc<Mutex<State>>,
    stop: Arc<AtomicBool>,
}

fn sum(path: &Path) -> std::io::Result<String> {
    let (mut file, mut hash) = (fs::File::open(path)?, Sha256::new());
    let mut part = vec![0; 1 << 16];
    loop {
        match file.read(&mut part)? {
            0 => break,
            n => hash.update(&part[..n]),
        }
    }
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

fn read_plan(folder: &Path) -> Option<Plan> {
    serde_json::from_slice(&fs::read(folder.join("plan.json")).ok()?).ok()
}

/// The new version and the helper may both want to decide at the same moment. The first one does.
fn decide(folder: &Path, what: &str) -> String {
    use std::io::Write;
    let path = folder.join("decision");
    if let Ok(mut file) = fs::File::options().write(true).create_new(true).open(&path) {
        let _ = file.write_all(what.as_bytes());
        return what.into();
    }
    // The other one may still be writing its word.
    for _ in 0..20 {
        match fs::read_to_string(&path) {
            Ok(text) if !text.is_empty() => return text,
            _ => thread::sleep(Duration::from_millis(50)),
        }
    }
    what.into()
}

impl Updates {
    pub fn new(folder: &Path, source: Source) -> Self {
        let folder = folder.join("update");
        let failed = fs::read_to_string(folder.join("failed")).ok();
        // Leftovers. While a new version is on trial, the helper still needs them.
        let plan = read_plan(&folder);
        let trial = plan.as_ref().is_some_and(|plan| plan.to == VERSION)
            && !folder.join("decision").exists();
        if !trial {
            if let Some(plan) = plan {
                let _ = fs::remove_dir_all(plan.aside);
            }
            let _ = fs::remove_dir_all(&folder);
        }
        Self {
            folder,
            source: source.into(),
            state: Arc::new(Mutex::new(State {
                failed: failed.filter(|version| order(version).is_some()),
                ..State::default()
            })),
            stop: Arc::default(),
        }
    }

    /// The page is there and asks for its projects: the new version works.
    pub fn started(&self) {
        let trial = read_plan(&self.folder).is_some_and(|plan| plan.to == VERSION);
        if trial && decide(&self.folder, "started") == "back" {
            // Too late: the version before is on its way back. Nothing is open yet.
            std::process::exit(0);
        }
    }

    pub fn act(&mut self, action: &str) -> Done<Value> {
        if self.source.keys.is_empty() {
            return Ok(json!({"version": VERSION, "set": false}));
        }
        match action {
            "update" => {}
            "updateCheck" => self.check(),
            "updateDownload" => self.download()?,
            "updateStop" => self.stop.store(true, Relaxed),
            "updateInstall" => {
                if self.state.lock().unwrap().phase != "ready" {
                    return Err("unknown");
                }
                // The shell now closes every window, then calls `restart`.
                return Ok(json!({"restart": true}));
            }
            _ => return Err("unknown"),
        }
        let state = self.state.lock().unwrap();
        let mut out = json!({
            "version": VERSION, "set": true, "phase": state.phase, "error": state.error,
            "failed": state.failed, "here": self.source.app.is_some(),
        });
        if let Some(next) = &state.next {
            let size = next.package().map_or(0, |package| package.size);
            out["next"] = json!({
                "version": next.version, "date": next.date, "notes": next.notes,
                "size": size, "got": state.got,
            });
        }
        Ok(out)
    }

    fn check(&self) {
        let mut state = self.state.lock().unwrap();
        // A second window may ask too. What was found or fetched stays.
        if matches!(state.phase, "checking" | "downloading" | "ready") {
            return;
        }
        state.phase = "checking";
        state.error = None;
        drop(state);
        let (source, state) = (self.source.clone(), self.state.clone());
        thread::spawn(move || {
            let found = look(&source);
            let mut state = state.lock().unwrap();
            (state.phase, state.error, state.next) = match found {
                Ok(Some(next)) => ("available", None, Some(next)),
                Ok(None) => ("none", None, None),
                Err(error) => ("", Some(error), None),
            };
        });
    }

    fn download(&self) -> Done<()> {
        let mut state = self.state.lock().unwrap();
        if state.phase != "available" {
            return Ok(());
        }
        let app = self.source.app.clone().ok_or("manual")?;
        let next = state.next.clone().ok_or("unknown")?;
        state.phase = "downloading";
        (state.error, state.got) = (None, 0);
        drop(state);
        self.stop.store(false, Relaxed);
        let (source, folder) = (self.source.clone(), self.folder.clone());
        let (state, stop) = (self.state.clone(), self.stop.clone());
        thread::spawn(move || {
            let got = |bytes| state.lock().unwrap().got = bytes;
            let plan = bring(&source, &folder, app, &next, &stop, got);
            if plan.is_err() {
                let _ = fs::remove_dir_all(&folder);
            }
            let mut state = state.lock().unwrap();
            state.error = plan.err().filter(|error| *error != "stopped");
            state.phase = if plan.is_ok() { "ready" } else { "available" };
        });
        Ok(())
    }

    /// The app is about to end. Leave a helper that waits for that, then puts the new version in
    /// place and starts it.
    pub fn restart(&self) -> bool {
        let Ok(program) = std::env::current_exe() else {
            return false;
        };
        let helper = quiet(program)
            .arg("--update")
            .arg(&self.folder)
            .stdin(Stdio::piped())
            .spawn();
        let Ok(mut helper) = helper else {
            return false;
        };
        // The system closes this end when the app has really ended. The helper waits for that.
        std::mem::forget(helper.stdin.take());
        true
    }
}

/// The newest signed version, if it is newer than this one.
fn look(source: &Source) -> Done<Option<Manifest>> {
    let list: Vec<Value> = serde_json::from_slice(&fetch(&source.list)?).map_err(|_| "offline")?;
    for release in &list {
        let tag = release["tag_name"].as_str().unwrap_or_default();
        let Some(version) = tag.strip_prefix('v').and_then(order) else {
            continue;
        };
        if Some(version) <= order(VERSION) {
            continue;
        }
        let signed = (release["assets"].as_array().into_iter().flatten())
            .any(|asset| asset["name"] == MANIFEST);
        if !signed {
            continue;
        }
        let address = format!("{}/{tag}/{MANIFEST}", source.files);
        let (text, signature) = (fetch(&address)?, fetch(&format!("{address}.sig"))?);
        let manifest = Manifest::read(&text, &signature, &source.keys)?;
        // A real signature of another version proves nothing about this one.
        if order(&manifest.version) != Some(version) {
            return Err("invalid");
        }
        return Ok(Some(manifest));
    }
    Ok(None)
}

/// Fetch, check and unpack a version. The app itself is not touched.
fn bring(
    source: &Source,
    folder: &Path,
    app: PathBuf,
    next: &Manifest,
    stop: &AtomicBool,
    got: impl Fn(u64),
) -> Done<()> {
    let package = next.package()?;
    let _ = fs::remove_dir_all(folder);
    fs::create_dir_all(folder).map_err(|_| "storage")?;
    let file = folder.join(&package.name);
    let address = format!("{}/v{}/{}", source.files, next.version, package.name);
    let mut child = curl(&address, package.size)?
        .arg("--output")
        .arg(&file)
        .args(["--", &address])
        .spawn()
        .map_err(|_| "offline")?;
    let ended = loop {
        if stop.load(Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("stopped");
        }
        if let Some(status) = child.try_wait().map_err(|_| "offline")? {
            break status;
        }
        got(fs::metadata(&file).map_or(0, |file| file.len()));
        thread::sleep(Duration::from_millis(100));
    };
    match ended.code() {
        Some(0) => {}
        // It could not write: the disk is full, for example.
        Some(23) => return Err("storage"),
        // Larger than its description says.
        Some(63) => return Err("invalid"),
        _ => return Err("offline"),
    }
    let size = fs::metadata(&file).map_err(|_| "storage")?.len();
    if size < package.size {
        return Err("offline");
    }
    if size > package.size || sum(&file).map_err(|_| "storage")? != package.sha256 {
        return Err("invalid");
    }
    got(size);
    let inside = Path::new("new").join(match cfg!(target_os = "macos") {
        true => PathBuf::from("DocGit.app"),
        false => Path::new("DocGit").join(app.file_name().ok_or("manual")?),
    });
    let aside = app.parent().ok_or("manual")?.join(".docgit-update");
    let plan = Plan {
        to: next.version.clone(),
        new: if source.package {
            file.clone()
        } else {
            aside.join(inside)
        },
        app,
        package: source.package,
        sha256: package.sha256.clone(),
        aside,
    };
    // First of all: the next start removes what this names, whatever happens now.
    let text = serde_json::to_vec(&plan).map_err(|_| "storage")?;
    fs::write(folder.join("plan.json"), text).map_err(|_| "storage")?;
    if !source.package {
        let _ = fs::remove_dir_all(&plan.aside);
        // The person may not have the right to change this folder.
        fs::create_dir(&plan.aside).map_err(|_| "manual")?;
        if let Err(error) = unpack(&file, &plan) {
            let _ = fs::remove_dir_all(&plan.aside);
            return Err(error);
        }
        let _ = fs::remove_file(&file);
    }
    Ok(())
}

fn unpack(file: &Path, plan: &Plan) -> Done<()> {
    let into = plan.aside.join("new");
    fs::create_dir(&into).map_err(|_| "storage")?;
    let run = |command: &mut Command, error| match command.status() {
        Ok(status) if status.success() => Ok(()),
        _ => Err(error),
    };
    if cfg!(target_os = "macos") {
        let mut ditto = quiet("/usr/bin/ditto");
        run(ditto.args(["-x", "-k"]).arg(file).arg(&into), "storage")?;
        // The app is there and signed. An ad hoc signature names nobody, so it proves no more than
        // that. The package itself was checked before, against the signed description.
        let mut check = quiet("/usr/bin/codesign");
        return run(check.arg("--display").arg(&plan.new), "invalid");
    }
    // Windows has a tar that reads zip files. The tests use a tar file.
    let tar = match std::env::var_os("SystemRoot") {
        Some(system) if cfg!(windows) => Path::new(&system).join("System32").join("tar.exe"),
        _ => tool(&["/usr/bin/tar", "/bin/tar"]).ok_or("storage")?,
    };
    run(
        quiet(tar).arg("-xf").arg(file).arg("-C").arg(&into),
        "storage",
    )?;
    plan.new.is_file().then_some(()).ok_or("invalid")
}

/// An antivirus may hold a file for a moment on Windows.
fn rename(from: &Path, to: &Path) -> bool {
    (0..20).any(|n| {
        thread::sleep(Duration::from_millis(if n == 0 { 0 } else { 250 }));
        fs::rename(from, to).is_ok()
    })
}

fn launch(app: &Path) -> Option<Child> {
    if cfg!(target_os = "macos") {
        return quiet("/usr/bin/open").arg("-n").arg(app).spawn().ok();
    }
    quiet(app).spawn().ok()
}

/// The part of the helper, in a program of its own. `patience` is how long the new version has to
/// show its page.
pub fn finish(folder: &Path, patience: Duration) {
    // Ends when the app that started us has ended.
    let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
    replace(folder, patience);
}

/// Put the new version in place, or the one before back. The app must have ended.
pub fn replace(folder: &Path, patience: Duration) {
    let Some(plan) = read_plan(folder) else {
        return;
    };
    let failed = || drop(fs::write(folder.join("failed"), &plan.to));
    if plan.package {
        // The file has waited on the disk, and is about to get the rights of the administrator.
        let same = sum(&plan.new).is_ok_and(|sum| sum == plan.sha256);
        // The system asks for the password.
        let done = same
            && quiet("/usr/bin/pkexec")
                .args(["/usr/bin/dpkg", "--install"])
                .arg(&plan.new)
                .status()
                .is_ok_and(|status| status.success());
        if !done {
            failed();
        }
        launch(&plan.app);
        return;
    }
    let old = plan.aside.join("old");
    if !rename(&plan.app, &old) {
        failed();
        launch(&plan.app);
        return;
    }
    let placed = rename(&plan.new, &plan.app);
    let mut child = placed.then(|| launch(&plan.app)).flatten();
    let end = Instant::now() + patience;
    let decision = folder.join("decision");
    while let Some(running) = &mut child {
        if decision.exists() || Instant::now() > end {
            break;
        }
        // On a Mac this is `open`, which ends well as soon as it has started the app.
        if let Ok(Some(status)) = running.try_wait()
            && !(cfg!(target_os = "macos") && status.success())
        {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    if decide(folder, "back") == "started" {
        // Windows keeps the program of this helper until it ends. The next start removes the rest.
        let _ = fs::remove_dir_all(&plan.aside);
        let _ = fs::remove_file(folder.join("plan.json"));
        let _ = fs::remove_file(&decision);
        return;
    }
    if let Some(mut child) = child {
        let _ = child.kill();
        let _ = child.wait();
    }
    failed();
    if placed {
        rename(&plan.app, &plan.aside.join("bad"));
    }
    rename(&old, &plan.app);
    launch(&plan.app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_in_order() {
        let list = [
            "0.1.0-alpha.2",
            "0.1.0-alpha.10",
            "0.1.0-beta.1",
            "0.1.0-rc.1",
            "0.1.0",
        ];
        assert!(list.is_sorted_by(|a, b| order(a) < order(b)));
        assert!(order("0.1.0") < order("0.2.0-alpha.1"));
        for bad in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "1.2.3-x.1",
            "1.2.3-alpha",
            "+1.2.3",
            "1.2.3-rc.-1",
        ] {
            assert_eq!(order(bad), None, "{bad}");
        }
        assert!(order(VERSION).is_some());
    }

    #[test]
    fn the_version_is_newer_than_every_published_one() {
        let notes = concat!(env!("CARGO_MANIFEST_DIR"), "/../docs/releases");
        for file in fs::read_dir(notes).unwrap() {
            let name = file.unwrap().file_name().into_string().unwrap();
            let version = name.strip_prefix('v').unwrap().strip_suffix(".md").unwrap();
            assert!(order(version).unwrap() <= order(VERSION).unwrap(), "{name}");
        }
    }

    #[test]
    fn the_keys_are_keys() {
        for key in KEYS {
            let key = STANDARD.decode(key).unwrap().try_into().unwrap();
            VerifyingKey::from_bytes(&key).unwrap();
        }
    }
}
