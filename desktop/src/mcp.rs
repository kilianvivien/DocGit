//! The tools of one conversation, over the Model Context Protocol and HTTP, on this computer only.
//! The page describes the tools and runs them. This checks who asks, passes the call on and waits.
use crate::agent::Queue;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    io::{self, BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

/// Versions of the protocol that have what is used here. An agent that asks for another gets the
/// first of these, and decides.
const VERSIONS: [&str; 3] = ["2025-06-18", "2025-11-25", "2025-03-26"];
/// Text only, so far less than a message of the conversation.
const LARGEST: usize = 4 << 20;
/// The page asks the person within this time, and refuses by itself before the agent gives up.
const PATIENCE: Duration = Duration::from_secs(150);
const AT_ONCE: usize = 32;

struct Shared {
    token: String,
    guide: String,
    tools: Vec<Value>,
    events: Queue,
    count: AtomicU64,
    busy: AtomicUsize,
    closed: AtomicBool,
    waiting: Mutex<HashMap<u64, mpsc::Sender<Value>>>,
}

pub struct Server {
    pub port: u16,
    shared: Arc<Shared>,
    listener: Mutex<Option<thread::JoinHandle<()>>>,
}

impl Server {
    /// On this port, or on any free one with 0.
    pub fn start(
        port: u16,
        token: &str,
        guide: &str,
        tools: &Value,
        events: Queue,
    ) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
        let port = listener.local_addr()?.port();
        let shared = Arc::new(Shared {
            token: token.to_owned(),
            guide: guide.to_owned(),
            tools: tools.as_array().cloned().unwrap_or_default(),
            events,
            count: AtomicU64::new(0),
            busy: AtomicUsize::new(0),
            closed: AtomicBool::new(false),
            waiting: Mutex::default(),
        });
        let server = shared.clone();
        let listener = thread::spawn(move || {
            for stream in listener.incoming() {
                if server.closed.load(Ordering::SeqCst) {
                    return;
                }
                let Ok(stream) = stream else { continue };
                if server.busy.fetch_add(1, Ordering::SeqCst) >= AT_ONCE {
                    server.busy.fetch_sub(1, Ordering::SeqCst);
                    continue;
                }
                let server = server.clone();
                thread::spawn(move || {
                    let _ = server.serve(stream, port);
                    server.busy.fetch_sub(1, Ordering::SeqCst);
                });
            }
        });
        Ok(Self {
            port,
            shared,
            listener: Mutex::new(Some(listener)),
        })
    }

    pub fn answer(&self, call: u64, result: &Value, failed: bool) {
        let waiting = self.shared.waiting.lock().unwrap().remove(&call);
        if let Some(waiting) = waiting {
            let text = match result {
                Value::String(text) => text.clone(),
                result => result.to_string(),
            };
            let content = json!([{"type": "text", "text": text}]);
            let _ = waiting.send(json!({"content": content, "isError": failed}));
        }
    }

    /// Nothing is answered from here on, not even with the right token.
    pub fn close(&self) {
        self.shared.closed.store(true, Ordering::SeqCst);
        self.shared.waiting.lock().unwrap().clear();
        // Wake the listener, so that it sees this and gives the port back.
        let here = SocketAddr::from((Ipv4Addr::LOCALHOST, self.port));
        let woken = TcpStream::connect_timeout(&here, Duration::from_millis(200));
        // The next connection wants the same port at once.
        if let (Ok(_), Some(listener)) = (woken, self.listener.lock().unwrap().take()) {
            let _ = listener.join();
        }
    }
}

struct Request {
    method: String,
    path: String,
    headers: HashMap<String, String>,
}

fn line(from: &mut impl BufRead) -> io::Result<String> {
    let mut text = Vec::new();
    from.by_ref().take(16 << 10).read_until(b'\n', &mut text)?;
    if text.pop() != Some(b'\n') {
        return Err(io::ErrorKind::InvalidData.into());
    }
    String::from_utf8(text)
        .map(|text| text.trim_end().to_owned())
        .map_err(|_| io::ErrorKind::InvalidData.into())
}

fn head(from: &mut impl BufRead) -> io::Result<Request> {
    let first = line(from)?;
    let mut words = first.split(' ');
    let mut word = || words.next().unwrap_or_default().to_owned();
    let (method, path) = (word(), word());
    let mut headers = HashMap::new();
    loop {
        let next = line(from)?;
        if next.is_empty() {
            break;
        }
        let (name, value) = (next.split_once(':')).ok_or(io::ErrorKind::InvalidData)?;
        let old = headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
        // Two hosts or two lengths can mean something else to each reader.
        if headers.len() > 100
            || old.is_some() && ["host", "content-length"].contains(&&*name.to_ascii_lowercase())
        {
            return Err(io::ErrorKind::InvalidData.into());
        }
    }
    Ok(Request {
        method,
        path,
        headers,
    })
}

fn body(from: &mut impl BufRead, headers: &HashMap<String, String>) -> io::Result<Vec<u8>> {
    let wrong = || io::Error::from(io::ErrorKind::InvalidData);
    let mut out = Vec::new();
    if (headers.get("transfer-encoding")).is_some_and(|v| v.eq_ignore_ascii_case("chunked")) {
        loop {
            let size = line(from)?;
            let size = size.split(';').next().unwrap_or_default().trim();
            let size = usize::from_str_radix(size, 16).map_err(|_| wrong())?;
            if size > LARGEST || out.len() + size > LARGEST {
                return Err(wrong());
            }
            if size == 0 {
                while !line(from)?.is_empty() {}
                return Ok(out);
            }
            let start = out.len();
            out.resize(start + size, 0);
            from.read_exact(&mut out[start..])?;
            line(from)?;
        }
    }
    let size = headers.get("content-length").map_or(Ok(0), |v| v.parse());
    let size: usize = size.map_err(|_| wrong())?;
    if size > LARGEST {
        return Err(wrong());
    }
    out.resize(size, 0);
    from.read_exact(&mut out)?;
    Ok(out)
}

/// Compare without telling by the time it takes how much was right.
fn same(a: &str, b: &str) -> bool {
    let differs = a
        .bytes()
        .zip(b.bytes())
        .fold(0, |all, (x, y)| all | (x ^ y));
    a.len() == b.len() && differs == 0
}

impl Shared {
    fn serve(&self, stream: TcpStream, port: u16) -> io::Result<()> {
        stream.set_read_timeout(Some(Duration::from_secs(60)))?;
        stream.set_write_timeout(Some(Duration::from_secs(20)))?;
        let mut from = BufReader::new(stream.try_clone()?);
        // A client can send one request after the other on the same connection.
        while !from.fill_buf()?.is_empty() {
            let request = head(&mut from)?;
            let status = self.check(&request, port);
            if status != 200 {
                return reply(&stream, status, None, false);
            }
            if (request.headers.get("expect")).is_some_and(|v| v.contains("100")) {
                (&stream).write_all(b"HTTP/1.1 100 Continue\r\n\r\n")?;
            }
            let body = body(&mut from, &request.headers)?;
            let Ok(message) = serde_json::from_slice::<Value>(&body) else {
                return reply(&stream, 400, None, false);
            };
            let answer = match &message {
                // Older clients send several at once.
                Value::Array(all) => {
                    let all: Vec<_> = all.iter().filter_map(|m| self.message(m)).collect();
                    (!all.is_empty()).then(|| json!(all))
                }
                message => self.message(message),
            };
            if self.closed.load(Ordering::SeqCst) {
                return reply(&stream, 404, None, false);
            }
            match answer {
                Some(answer) => reply(&stream, 200, Some(&answer), true)?,
                None => reply(&stream, 202, None, true)?,
            }
        }
        Ok(())
    }

    /// Only a program of this computer that has the token of this conversation, and never a page
    /// of a browser.
    fn check(&self, request: &Request, port: u16) -> u16 {
        let header = |name: &str| request.headers.get(name).map_or("", String::as_str);
        let hosts = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
        if !hosts.iter().any(|host| host == header("host"))
            || request.headers.contains_key("origin")
        {
            return 403;
        }
        let token = header("authorization").strip_prefix("Bearer ");
        if !token.is_some_and(|token| same(token, &self.token)) {
            return 401;
        }
        match (&*request.path, &*request.method) {
            _ if self.closed.load(Ordering::SeqCst) => 404,
            ("/mcp", "POST") => 200,
            ("/mcp", _) => 405,
            _ => 404,
        }
    }

    /// Nothing for a notification, which has no answer.
    fn message(&self, message: &Value) -> Option<Value> {
        let id = message.get("id").filter(|id| !id.is_null())?;
        let method = message["method"].as_str()?;
        let params = &message["params"];
        let result = match method {
            "initialize" => {
                let asked = params["protocolVersion"].as_str().unwrap_or_default();
                let version = VERSIONS.iter().find(|v| **v == asked);
                // The page shows that an agent has come, and names it.
                self.events
                    .push(json!({"hello": params["clientInfo"]["name"]}));
                Ok(json!({
                    "protocolVersion": version.unwrap_or(&VERSIONS[0]),
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": "docgit", "title": "DocGit",
                        "version": env!("CARGO_PKG_VERSION")},
                    "instructions": self.guide,
                }))
            }
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({"tools": self.tools})),
            "tools/call" => self.call(params),
            _ => Err((-32601, "Unknown method")),
        };
        let mut out = json!({"jsonrpc": "2.0", "id": id});
        match result {
            Ok(result) => out["result"] = result,
            Err((code, text)) => out["error"] = json!({"code": code, "message": text}),
        }
        Some(out)
    }

    fn call(&self, params: &Value) -> Result<Value, (i32, &'static str)> {
        let name = &params["name"];
        if !self.tools.iter().any(|tool| tool["name"] == *name) {
            return Err((-32602, "Unknown tool"));
        }
        let call = self.count.fetch_add(1, Ordering::SeqCst) + 1;
        let (answer, wait) = mpsc::channel();
        self.waiting.lock().unwrap().insert(call, answer);
        let given = match &params["arguments"] {
            Value::Object(given) => json!(given),
            _ => json!({}),
        };
        self.events
            .push(json!({"call": call, "tool": name, "arguments": given}));
        let answer = wait.recv_timeout(PATIENCE);
        self.waiting.lock().unwrap().remove(&call);
        answer.map_err(|_| {
            (
                -32000,
                "DocGit did not answer. The conversation may be over",
            )
        })
    }
}

fn reply(mut to: &TcpStream, status: u16, body: Option<&Value>, stay: bool) -> io::Result<()> {
    let reason = match status {
        200 => "OK",
        202 => "Accepted",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        405 => "Method Not Allowed",
        _ => "Not Found",
    };
    let body = body.map(Value::to_string).unwrap_or_default();
    let mut out = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n",
        body.len()
    );
    if !body.is_empty() {
        out += "Content-Type: application/json\r\n";
    }
    if status == 405 {
        out += "Allow: POST\r\n";
    }
    if !stay {
        out += "Connection: close\r\n";
    }
    out += "\r\n";
    out += &body;
    to.write_all(out.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(port: u16, head: &str, body: &Value) -> (u16, Value) {
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        let body = body.to_string();
        let length = body.len();
        write!(
            stream,
            "{head}Content-Length: {length}\r\nConnection: close\r\n\r\n{body}"
        )
        .unwrap();
        stream.shutdown(std::net::Shutdown::Write).unwrap();
        let mut text = String::new();
        stream.read_to_string(&mut text).unwrap();
        let status = text[9..12].parse().unwrap();
        let body = text.split("\r\n\r\n").nth(1).unwrap_or_default();
        (status, serde_json::from_str(body).unwrap_or(Value::Null))
    }

    #[test]
    fn only_the_agent_of_the_conversation_reaches_the_tools() {
        let tools = json!([{"name": "docgit_read"}]);
        let events = Queue::default();
        let server = Server::start(0, "secret", "Guide", &tools, events).unwrap();
        let port = server.port;
        let host = format!("Host: 127.0.0.1:{port}\r\n");
        let key = "Authorization: Bearer secret\r\n";
        let list = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"});
        let status = |head: String| ask(port, &head, &list).0;

        let (code, answer) = ask(port, &format!("POST /mcp HTTP/1.1\r\n{host}{key}"), &list);
        assert_eq!((code, &answer["result"]["tools"]), (200, &tools));
        // Without the token, or with a wrong one.
        assert_eq!(status(format!("POST /mcp HTTP/1.1\r\n{host}")), 401);
        let wrong = "Authorization: Bearer secre7\r\n";
        assert_eq!(status(format!("POST /mcp HTTP/1.1\r\n{host}{wrong}")), 401);
        // A page of a browser, even one whose name leads to this computer.
        let origin = "Origin: http://example.com\r\n";
        assert_eq!(
            status(format!("POST /mcp HTTP/1.1\r\n{host}{key}{origin}")),
            403
        );
        let other = format!("POST /mcp HTTP/1.1\r\nHost: example.com:{port}\r\n{key}");
        assert_eq!(status(other), 403);
        let both = format!("POST /mcp HTTP/1.1\r\n{host}Host: example.com\r\n{key}");
        assert!(std::panic::catch_unwind(|| ask(port, &both, &list)).is_err());
        assert_eq!(status(format!("GET /mcp HTTP/1.1\r\n{host}{key}")), 405);
        assert_eq!(status(format!("POST /other HTTP/1.1\r\n{host}{key}")), 404);

        // A tool that the page did not name never reaches it.
        let call = json!({"id": 2, "method": "tools/call", "params": {"name": "docgit_erase"}});
        let (_, answer) = ask(port, &format!("POST /mcp HTTP/1.1\r\n{host}{key}"), &call);
        assert_eq!(answer["error"]["code"], -32602);

        server.close();
        thread::sleep(Duration::from_millis(50));
        assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
    }
}
