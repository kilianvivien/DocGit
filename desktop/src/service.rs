//! A service with the API of OpenAI, such as Albert API, for which the person has a key. The page
//! holds the conversation and runs the tools. This keeps the key, which the page never gets back,
//! sends one request with the curl of the system and hands on the lines of its answer.
use crate::{
    Desk, Outcome,
    agent::{Queue, private, secret},
    disk, files, update,
};
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::{Child, Command, Stdio},
    thread,
};

/// A question or an answer is at most this long.
const LIMIT: u64 = 32 << 20;
/// Questions of one window at the same time: a conversation and a quick correction.
const AT_ONCE: usize = 4;

/// One request. Dropping it ends it.
pub struct Request {
    id: String,
    pub window: u64,
    child: Child,
    events: Queue,
    #[cfg(not(unix))]
    _key: Option<Handed>,
}

impl Drop for Request {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Only this computer is reached without encryption. Returns whether it is this computer.
fn local(url: &str) -> Result<bool, &'static str> {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"-._~:/[]%".contains(&b);
    if url.len() > 500 || !url.bytes().all(plain) {
        return Err("address");
    }
    let (kind, rest) = url.split_once("://").ok_or("address")?;
    let host = rest.split('/').next().unwrap_or_default();
    let name = match host.strip_prefix("[::1]") {
        Some(_) => "[::1]",
        None => host.split(':').next().unwrap_or_default(),
    };
    let here = ["localhost", "127.0.0.1", "[::1]"].contains(&name);
    match kind {
        "https" if !name.is_empty() => Ok(here),
        "http" if here => Ok(true),
        _ => Err("address"),
    }
}

/// The first lines say how it went, then come those of the answer.
fn answer(from: impl Read, events: &Queue) {
    let mut from = BufReader::new(from.take(LIMIT));
    let mut status = 0;
    let mut wait = serde_json::Map::new();
    let mut line = Vec::new();
    let mut head = true;
    loop {
        line.clear();
        if !matches!(from.read_until(b'\n', &mut line), Ok(n) if n > 0) {
            break;
        }
        let text = String::from_utf8_lossy(line.trim_ascii_end());
        if !head {
            events.push(json!({ "line": text }));
        } else if let Some(rest) = text.strip_prefix("HTTP/") {
            let code = rest.split(' ').nth(1).and_then(|n| n.parse().ok());
            status = code.unwrap_or(0);
            wait.clear();
        } else if text.is_empty() {
            // "Continue" comes before the real answer.
            if status >= 200 {
                head = false;
                events.push(json!({"status": status, "wait": wait}));
            }
        } else if let Some((name, value)) = text.split_once(':') {
            let name = name.to_ascii_lowercase();
            if name == "retry-after"
                || name.starts_with("x-ratelimit-reset")
                || name.starts_with("x-ratelimit-remaining")
            {
                wait.insert(name, json!(value.trim()));
            }
        }
    }
    events.push(json!({ "done": true }));
}

/// Where the key is kept. The app for the Mac uses the Keychain. Elsewhere, and in the tests, it is
/// a file in a folder that only this person can open.
fn keep(keychain: bool, folder: &Path, url: &str, key: &str) -> Result<(), &'static str> {
    #[cfg(target_os = "macos")]
    if keychain {
        return security_framework::passwords::set_generic_password(PLACE, url, key.as_bytes())
            .map_err(|_| "storage");
    }
    let _ = (keychain, url);
    files::write(&folder.join("key"), key.as_bytes()).map_err(disk)
}
fn kept(keychain: bool, folder: &Path, url: &str) -> Result<String, &'static str> {
    #[cfg(target_os = "macos")]
    if keychain {
        let bytes = security_framework::passwords::get_generic_password(PLACE, url);
        return String::from_utf8(bytes.map_err(|_| "keychain")?).map_err(|_| "keychain");
    }
    let _ = (keychain, url);
    fs::read_to_string(folder.join("key")).map_err(disk)
}
fn drop_key(keychain: bool, folder: &Path, url: &str) -> Result<(), &'static str> {
    #[cfg(target_os = "macos")]
    if keychain {
        const NOT_FOUND: i32 = -25300;
        return match security_framework::passwords::delete_generic_password(PLACE, url) {
            Err(error) if error.code() != NOT_FOUND => Err("storage"),
            _ => Ok(()),
        };
    }
    let _ = (keychain, url);
    remove(&folder.join("key"))
}
#[cfg(target_os = "macos")]
const PLACE: &str = "DocGit agent service";

impl Desk {
    pub(crate) fn service(&mut self, window: u64, message: &Value) -> Outcome {
        let folder = self.folder.join("service");
        let about = folder.join("service.json");
        let keychain = self.keychain;
        // Whether there is a key is written here, because the Keychain may ask the person each time.
        let now: Value = (fs::read(&about).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let state = |now: &Value| json!({"url": now["url"], "key": now["key"] == true});
        let old = now["url"].as_str();
        match message["action"].as_str().unwrap_or_default() {
            "serviceState" => Ok(state(&now)),
            "serviceSet" => {
                let url = message["url"].as_str().ok_or("address")?;
                local(url)?;
                let new = message["key"].as_str().unwrap_or_default();
                let plain = |b: u8| b.is_ascii_graphic() && b != b'"' && b != b'\\';
                if new.len() > 4000 || !new.bytes().all(plain) {
                    return Err("key");
                }
                self.requests.clear();
                private(&folder).map_err(disk)?;
                let mut has = now["key"] == true && old == Some(url);
                // A key is only for the address that it was given for.
                if message["key"].is_string() || old != Some(url) {
                    remove(&about)?;
                    if let Some(old) = old {
                        drop_key(keychain, &folder, old)?;
                    }
                    has = !new.is_empty();
                    if has {
                        keep(keychain, &folder, url, new)?;
                    }
                }
                let now = json!({"url": url, "key": has});
                files::write(&about, now.to_string().as_bytes()).map_err(disk)?;
                Ok(state(&now))
            }
            "serviceForget" => {
                self.requests.clear();
                if let Some(old) = old {
                    drop_key(keychain, &folder, old)?;
                }
                remove(&about)?;
                Ok(state(&Value::Null))
            }
            "serviceAsk" => {
                let url = old.ok_or("missing")?;
                let here = local(url)?;
                let body = message["body"].as_str();
                let path = match message["path"].as_str() {
                    Some("models") if body.is_none() => "models",
                    Some("chat/completions") if body.is_some() => "chat/completions",
                    _ => return Err("unknown"),
                };
                if body.is_some_and(|body| body.len() as u64 > LIMIT) {
                    return Err("limit");
                }
                if self.requests.iter().filter(|r| r.window == window).count() >= AT_ONCE {
                    return Err("busy");
                }
                let key = match now["key"] == true {
                    true => Some(kept(keychain, &folder, url)?),
                    false => None,
                };
                let request = start(window, &format!("{url}/{path}"), here, key, &folder, body)?;
                let id = request.id.clone();
                self.requests.push(request);
                Ok(json!({ "request": id }))
            }
            "serviceNext" => {
                let at = |r: &Request| r.window == window && message["request"] == *r.id;
                let at = self.requests.iter().position(at).ok_or("closed")?;
                let events = self.requests[at].events.take();
                if events.last().is_some_and(|event| event["done"] == true) {
                    self.requests.remove(at);
                }
                Ok(json!({ "events": events }))
            }
            "serviceStop" => {
                let at = |r: &Request| r.window == window && message["request"] == *r.id;
                self.requests.retain(|r| !at(r));
                Ok(json!({}))
            }
            _ => Err("unknown"),
        }
    }
}

/// Give curl the key as a line of its settings, through a pipe that only it inherits. As an argument
/// every program could see it, and a file would stay behind after a crash.
#[cfg(unix)]
fn hand_over(command: &mut Command, key: &str) -> std::io::Result<std::io::PipeReader> {
    use std::os::{fd::AsRawFd, unix::process::CommandExt};
    let (from, mut to) = std::io::pipe()?;
    // It is short, so the pipe holds it until curl reads it.
    writeln!(to, "header = \"Authorization: Bearer {key}\"")?;
    let fd = from.as_raw_fd();
    command.arg("--config").arg(format!("/dev/fd/{fd}"));
    // SAFETY: between fork and exec only this one call, which is allowed there.
    unsafe {
        command.pre_exec(move || match libc::fcntl(fd, libc::F_SETFD, 0) {
            -1 => Err(std::io::Error::last_os_error()),
            _ => Ok(()),
        });
    }
    Ok(from)
}
/// Windows has no such pipes. The file is deleted when the request is over.
#[cfg(not(unix))]
struct Handed(std::path::PathBuf);
#[cfg(not(unix))]
fn hand_over(command: &mut Command, key: &str, folder: &Path) -> Result<Handed, &'static str> {
    let handed = Handed(folder.join(format!("ask-{}", secret()?)));
    let line = format!("header = \"Authorization: Bearer {key}\"\n");
    fs::write(&handed.0, line).map_err(disk)?;
    command.arg("--config").arg(&handed.0);
    Ok(handed)
}
#[cfg(not(unix))]
impl Drop for Handed {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn remove(path: &Path) -> Result<(), &'static str> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(disk(error)),
        _ => Ok(()),
    }
}

fn start(
    window: u64,
    address: &str,
    here: bool,
    key: Option<String>,
    folder: &Path,
    body: Option<&str>,
) -> Result<Request, &'static str> {
    let mut command = update::system_curl()?;
    // First: no settings of the person. No other address is followed, because the key would go along.
    command.args(["-q", "--silent", "--no-buffer", "--include", "--globoff"]);
    command.args(["--suppress-connect-headers", "--user-agent", "DocGit"]);
    command.args(["--connect-timeout", "20", "--max-time", "900"]);
    command.args(["--proto", if here { "=http,https" } else { "=https" }]);
    if here {
        command.args(["--noproxy", "*"]);
    }
    #[cfg(unix)]
    let handed = match &key {
        Some(key) => Some(hand_over(&mut command, key).map_err(|_| "storage")?),
        None => None,
    };
    #[cfg(unix)]
    let _ = folder;
    #[cfg(not(unix))]
    let handed = match &key {
        Some(key) => Some(hand_over(&mut command, key, folder)?),
        None => None,
    };
    if body.is_some() {
        command.args(["--header", "Content-Type: application/json"]);
        command.args(["--header", "Expect:", "--data-binary", "@-"]);
    }
    let mut child = command
        .args(["--url", address])
        .stdin(match body {
            Some(_) => Stdio::piped(),
            None => Stdio::null(),
        })
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| "offline")?;
    // Only curl still has the end of the pipe.
    #[cfg(unix)]
    drop(handed);
    if let (Some(mut input), Some(body)) = (child.stdin.take(), body) {
        let body = body.to_owned();
        thread::spawn(move || {
            let _ = input.write_all(body.as_bytes());
        });
    }
    let events = Queue::default();
    let (from, to) = (child.stdout.take().unwrap(), events.clone());
    thread::spawn(move || answer(from, &to));
    Ok(Request {
        id: secret()?[..32].to_owned(),
        window,
        child,
        events,
        #[cfg(not(unix))]
        _key: handed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_computer_is_reached_without_encryption() {
        assert_eq!(local("https://albert.api.etalab.gouv.fr/v1"), Ok(false));
        assert_eq!(local("http://localhost:11434/v1"), Ok(true));
        assert_eq!(local("http://127.0.0.1:1234/v1"), Ok(true));
        assert_eq!(local("http://[::1]:1234/v1"), Ok(true));
        for wrong in [
            "http://example.com/v1",
            "http://localhost.example.com/v1",
            "http://localhost@example.com/v1",
            "https://example.com/v1?key=1",
            "https:///v1",
            "file:///etc/passwd",
            "example.com",
            "https://example.com/\"\nurl",
        ] {
            assert_eq!(local(wrong), Err("address"), "{wrong}");
        }
    }

    #[test]
    fn an_answer_is_read_after_its_last_heading() {
        let events = Queue::default();
        let from = "HTTP/1.1 100 Continue\r\n\r\nHTTP/2 429\r\nRetry-After: 7\r\nX-Other: 1\r\n\r\n{}\nHTTP/x\n";
        answer(from.as_bytes(), &events);
        let all = events.take();
        assert_eq!(all[0], json!({"status": 429, "wait": {"retry-after": "7"}}));
        assert_eq!(all[1], json!({"line": "{}"}));
        assert_eq!(all[2], json!({"line": "HTTP/x"}));
        assert_eq!(all[3], json!({"done": true}));
        assert_eq!(all.len(), 4);
    }
}
