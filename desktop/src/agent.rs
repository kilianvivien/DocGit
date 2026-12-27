//! The person's own agent: one process for each window, which speaks the Agent Client Protocol on
//! its standard input and output. The page holds the conversation and runs the tools. This only
//! finds the program, moves lines and ends everything together. The page collects what arrived, so
//! no shell needs to know about any of it.
//!
//! The way to start each agent comes from Calqo, by the same author (MIT licence):
//! <https://github.com/kilianvivien/calqo/blob/main/src-tauri/src/agents.rs>
use crate::{Desk, Outcome, ask, disk, files, mcp};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, VecDeque},
    env, fs,
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, mpsc},
    thread,
};

const AGENTS: [&str; 3] = ["vibe", "codex", "agy"];
/// This one is never started from here. The person runs it, and it connects to the tools.
const OUTSIDE: &str = "claude";
/// Below the ports that systems give to other programs for a moment.
const PORTS: std::ops::Range<u16> = 21_000..29_000;
/// A message is one line of at most this length.
const LIMIT: u64 = 32 << 20;
/// Conversations kept for each project.
const KEPT: usize = 40;

/// What waits for the page: lines of the agent, calls of its tools, and its end.
#[derive(Clone, Default)]
pub struct Queue(Arc<Mutex<VecDeque<Value>>>);

impl Queue {
    pub fn push(&self, event: Value) {
        self.0.lock().unwrap().push_back(event);
    }
    pub(crate) fn take(&self) -> Vec<Value> {
        self.0.lock().unwrap().drain(..).collect()
    }
}

/// A random word that nobody can guess.
pub(crate) fn secret() -> Result<String, &'static str> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|_| "storage")?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

fn home() -> Option<PathBuf> {
    let name = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    env::var_os(name)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

/// Where people install such programs. An app started from the Finder does not have the `PATH` of
/// the terminal, and DocGit runs no shell to learn it.
fn places() -> Vec<PathBuf> {
    let path = env::var_os("PATH").unwrap_or_default();
    let mut all: Vec<_> = env::split_paths(&path).collect();
    if let Some(home) = home() {
        for folder in [
            ".local/bin",
            ".npm-global/bin",
            ".bun/bin",
            ".volta/bin",
            ".cargo/bin",
            "AppData/Roaming/npm",
            "AppData/Local/Programs/agy",
        ] {
            all.push(home.join(folder));
        }
        // The newest Node first.
        let nodes = fs::read_dir(home.join(".nvm/versions/node"));
        let mut nodes: Vec<_> = nodes.into_iter().flatten().flatten().collect();
        let version = |name: String| -> Vec<u32> {
            let parts = name.trim_start_matches('v').split('.');
            parts.filter_map(|n| n.parse().ok()).collect()
        };
        nodes.sort_by_key(|n| std::cmp::Reverse(version(files::name(&n.path()))));
        all.extend(nodes.iter().map(|n| n.path().join("bin")));
    }
    if cfg!(unix) {
        let usual = ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin", "/bin"];
        all.extend(usual.map(PathBuf::from));
    }
    all.retain(|folder| folder.is_absolute());
    let mut seen = std::collections::HashSet::new();
    all.retain(|folder| seen.insert(folder.clone()));
    all
}

fn runs(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    path.is_file()
}

fn find(name: &str) -> Option<PathBuf> {
    let ends: &[&str] = if cfg!(windows) {
        &[".exe", ".cmd"]
    } else {
        &[""]
    };
    (places().iter())
        .flat_map(|folder| {
            ends.iter()
                .map(move |end| folder.join(format!("{name}{end}")))
        })
        .find(|path| runs(path))
}

/// What the agent needs to start, to reach its provider and to find its own settings. Nothing else
/// of the surroundings of DocGit is passed on, such as the keys of other programs.
fn surroundings(command: &mut Command) -> Result<(), &'static str> {
    const NAMES: &[&str] = &[
        "HOME",
        "USER",
        "LOGNAME",
        "SHELL",
        "LANG",
        "LC_ALL",
        "LC_CTYPE",
        "TZ",
        "TMPDIR",
        // To open the browser for the sign-in.
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "XAUTHORITY",
        "XDG_RUNTIME_DIR",
        "XDG_CURRENT_DESKTOP",
        "DBUS_SESSION_BUS_ADDRESS",
        "BROWSER",
        // Where the agents keep their settings.
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_STATE_HOME",
        "XDG_CACHE_HOME",
        "VIBE_HOME",
        "CODEX_HOME",
        // The network of an office.
        "HTTPS_PROXY",
        "https_proxy",
        "HTTP_PROXY",
        "http_proxy",
        "ALL_PROXY",
        "all_proxy",
        "SSL_CERT_FILE",
        "SSL_CERT_DIR",
        "NODE_EXTRA_CA_CERTS",
        // Windows starts nothing without these.
        "SystemRoot",
        "SystemDrive",
        "windir",
        "ComSpec",
        "PATHEXT",
        "USERPROFILE",
        "USERNAME",
        "HOMEDRIVE",
        "HOMEPATH",
        "APPDATA",
        "LOCALAPPDATA",
        "ProgramData",
        "ProgramFiles",
        "TEMP",
        "TMP",
    ];
    let path = env::join_paths(places()).map_err(|_| "storage")?;
    command.env_clear().env("PATH", path);
    for name in NAMES {
        if let Some(value) = env::var_os(name) {
            command.env(name, value);
        }
    }
    // The tools are on this computer, and never behind a proxy.
    let direct = env::var("NO_PROXY").or_else(|_| env::var("no_proxy"));
    let direct = [direct.unwrap_or_default(), "127.0.0.1,localhost".into()].join(",");
    let direct = direct.trim_start_matches(',');
    command.env("NO_PROXY", direct).env("no_proxy", direct);
    Ok(())
}

/// One conversation. Dropping it ends the process with all it started, closes the tools and
/// deletes the folder.
pub struct Chat {
    id: String,
    child: Child,
    input: mpsc::SyncSender<String>,
    events: Queue,
    tools: mcp::Server,
    cwd: PathBuf,
}

impl Drop for Chat {
    fn drop(&mut self) {
        self.tools.close();
        #[cfg(unix)]
        // SAFETY: the child leads its own group and has not been waited for, so the number is its own.
        unsafe {
            libc::kill(-(self.child.id() as i32), libc::SIGKILL);
        }
        #[cfg(windows)]
        let _ = Command::new("taskkill")
            .args(["/T", "/F", "/PID", &self.child.id().to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.cwd);
    }
}

/// The tools of one window, open to an agent that the person started. Dropping it closes them.
pub struct Link {
    id: String,
    pub window: u64,
    events: Queue,
    tools: mcp::Server,
}

impl Drop for Link {
    fn drop(&mut self) {
        self.tools.close();
    }
}

/// Where the agent finds the tools. It stays the same from one day to the next, because the agent
/// keeps it in its own settings.
#[derive(serde::Serialize, serde::Deserialize)]
struct Address {
    port: u16,
    token: String,
}

impl Address {
    fn new() -> Result<Self, &'static str> {
        let mut any = [0; 2];
        getrandom::fill(&mut any).map_err(|_| "storage")?;
        let port = PORTS.start + u16::from_ne_bytes(any) % (PORTS.end - PORTS.start);
        let token = secret()?;
        Ok(Self { port, token })
    }
}

/// Each line is an object. Anything else ends the conversation.
fn lines(from: impl Read, mut each: impl FnMut(Value)) {
    let mut from = BufReader::new(from);
    loop {
        let mut line = Vec::new();
        match from.by_ref().take(LIMIT).read_until(b'\n', &mut line) {
            Ok(n) if n > 0 && (n as u64) < LIMIT => {}
            _ => return,
        }
        if line.trim_ascii().is_empty() {
            continue;
        }
        match serde_json::from_slice::<Value>(&line) {
            Ok(message) if message.is_object() => each(message),
            _ => return,
        }
    }
}

/// A folder that only this person can open.
pub(crate) fn private(path: &Path) -> std::io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path)
}

/// The instructions, where agents look for them by themselves. The tools also give them.
fn skills(cwd: &Path, all: &Value) -> Result<(), &'static str> {
    for skill in all.as_array().into_iter().flatten() {
        let name = skill["name"].as_str().unwrap_or_default();
        let plain = |b: u8| b.is_ascii_lowercase() || b == b'-';
        if name.is_empty() || name.len() > 40 || !name.bytes().all(plain) {
            return Err("unknown");
        }
        let folder = cwd.join(".agents/skills").join(name);
        private(&folder).map_err(disk)?;
        let text = skill["text"].as_str().unwrap_or_default();
        fs::write(folder.join("SKILL.md"), text).map_err(disk)?;
    }
    Ok(())
}

/// The folders of conversations that a crash left behind.
pub fn sweep(folder: &Path) {
    let _ = fs::remove_dir_all(folder.join("agent"));
}

impl Desk {
    pub(crate) fn agent(&mut self, window: u64, message: &Value, chosen: Option<&Path>) -> Outcome {
        let agent = message["agent"].as_str().unwrap_or_default();
        match message["action"].as_str().unwrap_or_default() {
            "agentList" => Ok(self.agents()),
            "agentProgram" => {
                if !AGENTS.contains(&agent) {
                    return Err("unknown");
                }
                let mut own = self.programs();
                if message["usual"] == true {
                    own.remove(agent);
                } else {
                    let Some(path) = chosen else {
                        return Ok(ask("open", "program"));
                    };
                    if !runs(path) {
                        return Err("program");
                    }
                    own.insert(agent.to_owned(), path.to_owned());
                }
                let bytes = serde_json::to_vec_pretty(&own).map_err(|_| "storage")?;
                files::write(&self.folder.join("agents.json"), &bytes).map_err(disk)?;
                Ok(self.agents())
            }
            "agentStart" => self.start(window, agent, message),
            "agentLink" => self.link(window, message),
            "agentSend" => {
                let chat = self.chat(window, message)?;
                let line = message["message"].to_string();
                if !message["message"].is_object() || line.len() as u64 >= LIMIT {
                    return Err("limit");
                }
                chat.input.try_send(line).map_err(|_| "closed")?;
                Ok(json!({}))
            }
            "agentNext" => {
                let (events, _) = self.talk(window, message)?;
                Ok(json!({"events": events.take()}))
            }
            "agentAnswer" => {
                let (_, tools) = self.talk(window, message)?;
                let call = message["call"].as_u64().ok_or("unknown")?;
                let failed = message["failed"] == true;
                tools.answer(call, &message["result"], failed);
                Ok(json!({}))
            }
            "agentStop" => {
                if self.chat(window, message).is_ok() {
                    self.chats.remove(&window);
                }
                self.link.take_if(|link| message["chat"] == *link.id);
                Ok(json!({}))
            }
            "agentChats" => Ok(json!({"chats": self.kept(message)?})),
            "agentKeep" => {
                let new = &message["chat"];
                let id = new["id"].as_str().ok_or("unknown")?;
                let mut all = self.kept(message)?;
                all.retain(|chat| chat["id"] != id);
                all.insert(0, new.clone());
                all.truncate(KEPT);
                self.keep(message, &all)
            }
            "agentForget" => {
                let mut all = self.kept(message)?;
                all.retain(|chat| !message["chat"].is_null() && chat["id"] != message["chat"]);
                self.keep(message, &all)
            }
            _ => Err("unknown"),
        }
    }

    /// Programs that the person chose, in place of the ones that DocGit would find.
    fn programs(&self) -> BTreeMap<String, PathBuf> {
        let own = fs::read(self.folder.join("agents.json")).ok();
        own.and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    fn program(&self, agent: &str) -> Option<PathBuf> {
        let own = self.programs().remove(agent).filter(|path| runs(path));
        own.or_else(|| match agent {
            "vibe" => find("vibe-acp"),
            "codex" => find("codex-acp"),
            "agy" => find("agy"),
            OUTSIDE => find("claude"),
            _ => None,
        })
    }

    fn agents(&self) -> Value {
        let own = self.programs();
        let agents: Map<String, Value> = (AGENTS.iter().chain(&[OUTSIDE]))
            .map(|agent| {
                let path = self.program(agent);
                let about = json!({
                    "installed": path.is_some(),
                    "program": path.map(|p| p.to_string_lossy().into_owned()),
                    "chosen": own.contains_key(*agent),
                });
                ((*agent).to_owned(), about)
            })
            .collect();
        json!({"agents": agents})
    }

    fn chat(&mut self, window: u64, message: &Value) -> Result<&mut Chat, &'static str> {
        (self.chats.get_mut(&window))
            .filter(|chat| message["chat"] == *chat.id)
            .ok_or("closed")
    }

    /// What has arrived for the page, and the tools that wait for its answers.
    fn talk(&self, window: u64, message: &Value) -> Result<(&Queue, &mcp::Server), &'static str> {
        let link = (self.link.as_ref())
            .filter(|link| link.window == window && message["chat"] == *link.id)
            .map(|link| (&link.events, &link.tools));
        let chat = (self.chats.get(&window))
            .filter(|chat| message["chat"] == *chat.id)
            .map(|chat| (&chat.events, &chat.tools));
        link.or(chat).ok_or("closed")
    }

    /// Open the tools of this window to the person's own agent. Only one window has them open, so
    /// that the agent never writes in another project than the one the person means.
    fn link(&mut self, window: u64, message: &Value) -> Outcome {
        self.link = None;
        self.chats.remove(&window);
        let folder = self.folder.join("link");
        let file = folder.join("address.json");
        let kept = (fs::read(&file).ok())
            .filter(|_| message["fresh"] != true)
            .and_then(|bytes| serde_json::from_slice::<Address>(&bytes).ok())
            .filter(|kept| PORTS.contains(&kept.port) && kept.token.len() == 64);
        let guide = message["instructions"].as_str().unwrap_or_default();
        let events = Queue::default();
        let open = |to: &Address| {
            let tools = &message["tools"];
            mcp::Server::start(to.port, &to.token, guide, tools, events.clone()).ok()
        };
        let old = kept.and_then(|kept| open(&kept).map(|tools| (kept, tools)));
        let new = old.is_none();
        let (address, tools) = match old {
            Some(old) => old,
            // Another program may have taken the port and seen the key, so both are new.
            None => {
                let mut found = None;
                for _ in 0..20 {
                    let address = Address::new()?;
                    if let Some(tools) = open(&address) {
                        found = Some((address, tools));
                        break;
                    }
                }
                found.ok_or("storage")?
            }
        };
        let link = Link {
            id: secret()?[..32].to_owned(),
            window,
            events,
            tools,
        };
        if new {
            private(&folder).map_err(disk)?;
            let bytes = serde_json::to_vec(&address).map_err(|_| "storage")?;
            files::write(&file, &bytes).map_err(disk)?;
        }
        let answer = json!({
            "chat": link.id, "token": address.token, "new": new,
            "url": format!("http://127.0.0.1:{}/mcp", address.port),
        });
        self.link = Some(link);
        Ok(answer)
    }

    fn start(&mut self, window: u64, agent: &str, message: &Value) -> Outcome {
        if !AGENTS.contains(&agent) {
            return Err("unknown");
        }
        let program = self.program(agent).ok_or("missing")?;
        // A window has one conversation at a time.
        self.chats.remove(&window);
        let mut command = Command::new(program);
        surroundings(&mut command)?;
        if agent == "agy" {
            command.args(["acp", "--process-per-session"]);
        }
        // Without the person's own Codex, the adapter uses the one it came with.
        if let Some(codex) = find("codex").filter(|_| agent == "codex") {
            command.env("CODEX_PATH", codex);
        }
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        #[cfg(windows)]
        // No console window beside the app.
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);

        let id = secret()?[..32].to_owned();
        let cwd = self.folder.join("agent").join(&id);
        private(&cwd).map_err(disk)?;
        let cwd = cwd.canonicalize().map_err(disk)?;
        let undo = |error| {
            let _ = fs::remove_dir_all(&cwd);
            error
        };
        skills(&cwd, &message["skills"]).map_err(undo)?;
        let events = Queue::default();
        let token = secret().map_err(undo)?;
        let guide = message["instructions"].as_str().unwrap_or_default();
        let tools = mcp::Server::start(0, &token, guide, &message["tools"], events.clone())
            .map_err(|e| undo(disk(e)))?;
        let port = tools.port;
        let child = (command.current_dir(&cwd))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            // It can quote the text, so nothing of it is read or kept.
            .stderr(Stdio::null())
            .spawn();
        let mut child = child.map_err(|_| undo("program"))?;
        let mut stdin = child.stdin.take().ok_or("program")?;
        let stdout = child.stdout.take().ok_or("program")?;
        let (input, waiting) = mpsc::sync_channel::<String>(64);
        thread::spawn(move || {
            for line in waiting {
                if writeln!(stdin, "{line}")
                    .and_then(|()| stdin.flush())
                    .is_err()
                {
                    break;
                }
            }
        });
        let out = events.clone();
        thread::spawn(move || {
            lines(stdout, |message| out.push(json!({"message": message})));
            out.push(json!({"closed": true}));
        });
        let answer = json!({
            "chat": id, "cwd": cwd, "token": token,
            "url": format!("http://127.0.0.1:{port}/mcp"),
        });
        let chat = Chat {
            id,
            child,
            input,
            events,
            tools,
            cwd,
        };
        self.chats.insert(window, chat);
        Ok(answer)
    }

    /// The conversations of a project stay on this computer, beside the list of projects.
    fn notebook(&self, project: &str) -> PathBuf {
        let name: String = (Sha256::digest(project).iter())
            .map(|b| format!("{b:02x}"))
            .collect();
        self.folder.join("chats").join(name + ".json")
    }

    fn kept(&self, message: &Value) -> Result<Vec<Value>, &'static str> {
        let id = message["file"].as_str().unwrap_or_default();
        self.library.get(id).ok_or("unknown")?;
        let kept = fs::read(self.notebook(id)).ok();
        Ok(kept
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default())
    }

    fn keep(&self, message: &Value, all: &[Value]) -> Outcome {
        let id = message["file"].as_str().unwrap_or_default();
        if all.is_empty() {
            self.forget_chats(id);
            return Ok(json!({}));
        }
        private(&self.folder.join("chats")).map_err(disk)?;
        let bytes = serde_json::to_vec(all).map_err(|_| "storage")?;
        files::write(&self.notebook(id), &bytes).map_err(disk)?;
        Ok(json!({}))
    }

    pub(crate) fn forget_chats(&self, project: &str) {
        let _ = fs::remove_file(self.notebook(project));
    }
}

#[test]
fn a_line_that_is_no_message_ends_the_conversation() {
    let mut seen = Vec::new();
    let text = "{\"id\":1}\n\n{\"id\":2}\nWarning: old version\n{\"id\":3}\n";
    lines(text.as_bytes(), |message| seen.push(message));
    assert_eq!(seen, [json!({"id": 1}), json!({"id": 2})]);
}
