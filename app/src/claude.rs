//! Claude as one of the chat's models: when the Claude pill is picked, the
//! chat page sends the message here, and this runs Anthropic's own Claude
//! Code CLI for it (`claude -p`, signed in with your subscription through
//! `claude` → /login; Narwhal never sees the login) in the chat's project
//! folder, streaming its stream-json events back as they come. The page then
//! stores the finished turn in the synced chat on lab3.
//!
//! Claude Code keeps the conversation itself (`--resume`); which Claude
//! session and folder belong to which Narwhal chat is kept here, in
//! ~/.narwhal/claude/sessions.json.

use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    os::unix::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    thread,
};

/// Running `claude` processes by chat id (their process group ids), so Stop
/// and Lock can end them.
#[derive(Default)]
pub struct Runs(Mutex<HashMap<String, i32>>);

impl Runs {
    pub fn stop(&self, chat: &str) {
        if let Some(pgid) = self.0.lock().unwrap().remove(chat) {
            unsafe {
                libc::kill(-pgid, libc::SIGTERM);
            }
        }
    }
    pub fn stop_all(&self) {
        for (_, pgid) in self.0.lock().unwrap().drain() {
            unsafe {
                libc::kill(-pgid, libc::SIGTERM);
            }
        }
    }
}

fn dir() -> PathBuf {
    crate::dir().join("claude")
}

/// Narwhal chat id -> {"session": Claude Code session id, "cwd": folder}.
fn links() -> serde_json::Map<String, serde_json::Value> {
    fs::read_to_string(dir().join("sessions.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn link(chat: &str, session: &str, cwd: &str) {
    static LOCK: Mutex<()> = Mutex::new(());
    let _g = LOCK.lock().unwrap();
    let mut all = links();
    all.insert(chat.into(), serde_json::json!({ "session": session, "cwd": cwd }));
    let _ = fs::create_dir_all(dir());
    let tmp = dir().join("sessions.json.tmp");
    if fs::write(&tmp, serde_json::Value::Object(all).to_string()).is_ok() {
        let _ = fs::rename(&tmp, dir().join("sessions.json"));
    }
}

/// Where the CLI is: the official installer's place first, then Homebrew/npm.
pub fn binary() -> Option<PathBuf> {
    let home = crate::home();
    [
        home.join(".local/bin/claude"),
        home.join(".claude/local/claude"),
        PathBuf::from("/opt/homebrew/bin/claude"),
        PathBuf::from("/usr/local/bin/claude"),
    ]
    .into_iter()
    .find(|p| p.exists())
}

pub(crate) fn path_env() -> String {
    format!(
        "{}:/opt/homebrew/opt/node@24/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin",
        crate::home().join(".local/bin").display()
    )
}

const MODES: &[&str] = &["plan", "acceptEdits", "bypassPermissions", "default"];
const MODELS: &[&str] = &["", "opus", "sonnet", "haiku", "fable"];
const EFFORTS: &[&str] = &["", "low", "medium", "high", "xhigh", "max"];

fn json(stream: &mut TcpStream, code: u16, v: serde_json::Value) {
    crate::respond(stream, code, "application/json", v.to_string().as_bytes());
}

/// `/claude/...` from the page (already checked for the key and the lock).
pub fn handle(method: &str, path: &str, body: &[u8], mut stream: TcpStream, runs: Arc<Runs>) {
    let req: serde_json::Value = serde_json::from_slice(body).unwrap_or(serde_json::Value::Null);
    let (path, query) = path.split_once('?').unwrap_or((path, ""));
    match (method, path) {
        ("GET", "/claude/status") => {
            let Some(bin) = binary() else {
                return json(&mut stream, 200, serde_json::json!({ "installed": false }));
            };
            let version = Command::new(&bin)
                .arg("--version")
                .env("PATH", path_env())
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_default();
            json(&mut stream, 200, serde_json::json!({ "installed": true, "version": version }))
        }
        ("GET", "/claude/chat") => {
            // Which folder this chat's Claude works in, and whether it has
            // a Claude session to continue yet.
            let id = query.split('&').find_map(|kv| kv.strip_prefix("id=")).unwrap_or("");
            let l = links().get(id).cloned().unwrap_or_default();
            json(&mut stream, 200, serde_json::json!({
                "cwd": l["cwd"].as_str().unwrap_or(""),
                "session": l["session"].as_str().map(|s| !s.is_empty()).unwrap_or(false),
                "home": crate::home().display().to_string(),
            }))
        }
        ("POST", "/claude/pick") => {
            // The system folder picker, in front of Narwhal.
            let out = Command::new("/usr/bin/osascript")
                .args(["-e", "POSIX path of (choose folder with prompt \"Project folder for Claude\")"])
                .output();
            let path = out
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().trim_end_matches('/').to_string())
                .unwrap_or_default();
            json(&mut stream, 200, serde_json::json!({ "path": path }))
        }
        ("POST", "/claude/stop") => {
            if let Some(chat) = req["chat"].as_str() {
                runs.stop(chat);
            }
            json(&mut stream, 200, serde_json::json!({ "ok": true }))
        }
        ("POST", "/claude/send") => send(req, stream, runs),
        _ => json(&mut stream, 404, serde_json::json!({ "error": "not found" })),
    }
}

fn send(req: serde_json::Value, mut stream: TcpStream, runs: Arc<Runs>) {
    let chat = req["chat"].as_str().unwrap_or("").to_string();
    let text = req["text"].as_str().unwrap_or("").to_string();
    let cwd = match req["cwd"].as_str().unwrap_or("") {
        "" => crate::home(),
        c => PathBuf::from(c),
    };
    let mode = req["mode"].as_str().unwrap_or("acceptEdits");
    let model = req["model"].as_str().unwrap_or("");
    let effort = req["effort"].as_str().unwrap_or("");
    if chat.is_empty() || text.trim().is_empty() {
        return json(&mut stream, 400, serde_json::json!({ "error": "chat and text are required" }));
    }
    if !cwd.is_absolute() || !cwd.is_dir() {
        return json(&mut stream, 400, serde_json::json!({ "error": "pick a project folder that exists" }));
    }
    if !MODES.contains(&mode) || !MODELS.contains(&model) || !EFFORTS.contains(&effort) {
        return json(&mut stream, 400, serde_json::json!({ "error": "unknown mode, model or effort" }));
    }
    if chat.chars().any(|c| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')) {
        return json(&mut stream, 400, serde_json::json!({ "error": "bad chat id" }));
    }
    let cwd_s = cwd.display().to_string();
    // Carry on the chat's Claude session, unless its folder changed.
    let session = links()
        .get(&chat)
        .filter(|l| l["cwd"].as_str() == Some(cwd_s.as_str()))
        .and_then(|l| l["session"].as_str().map(String::from))
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        .unwrap_or_default();
    let Some(bin) = binary() else {
        return json(&mut stream, 409, serde_json::json!({ "error": "Claude Code isn't installed" }));
    };
    if runs.0.lock().unwrap().contains_key(&chat) {
        return json(&mut stream, 409, serde_json::json!({ "error": "that chat is still running" }));
    }

    let mut cmd = Command::new(bin);
    cmd.args(["-p", "--output-format", "stream-json", "--verbose", "--include-partial-messages"])
        .args(["--permission-mode", mode]);
    if !model.is_empty() {
        cmd.args(["--model", model]);
    }
    if !effort.is_empty() {
        cmd.args(["--effort", effort]);
    }
    if !session.is_empty() {
        cmd.args(["--resume", &session]);
    }
    // The subscription login, never an API key that happens to be set.
    cmd.env_remove("ANTHROPIC_API_KEY")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env("PATH", path_env())
        .current_dir(&cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return json(&mut stream, 500, serde_json::json!({ "error": format!("couldn't start claude: {e}") })),
    };
    runs.0.lock().unwrap().insert(chat.clone(), child.id() as i32);
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(text.as_bytes());
    }
    let stderr = child.stderr.take().unwrap();
    let err_tail = Arc::new(Mutex::new(Vec::<String>::new()));
    {
        let err_tail = err_tail.clone();
        thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                let mut t = err_tail.lock().unwrap();
                t.push(line);
                if t.len() > 20 {
                    t.remove(0);
                }
            }
        });
    }

    let head = "HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\nCache-Control: no-store\r\n\
                Transfer-Encoding: chunked\r\nConnection: close\r\n\r\n";
    let mut alive = stream.write_all(head.as_bytes()).is_ok();
    let chunk = |stream: &mut TcpStream, line: &str| -> bool {
        let data = format!("{line}\n");
        write!(stream, "{:x}\r\n", data.len()).is_ok()
            && stream.write_all(data.as_bytes()).is_ok()
            && stream.write_all(b"\r\n").is_ok()
            && stream.flush().is_ok()
    };
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    loop {
        line.clear();
        match out.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        if line.contains("\"session_id\"") {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) {
                if let Some(id) = v["session_id"].as_str() {
                    if id != session && (v["type"] == "system" || v["type"] == "result") {
                        link(&chat, id, &cwd_s);
                    }
                }
            }
        }
        // The page went away (window closed, reload): keep the run going so
        // Claude Code finishes and saves its session, just stop forwarding.
        if alive && !line.trim().is_empty() {
            alive = chunk(&mut stream, line.trim_end());
        }
    }
    let mut rest = String::new();
    let _ = out.read_to_string(&mut rest);
    let status = child.wait().ok();
    runs.0.lock().unwrap().remove(&chat);
    if alive {
        let done = serde_json::json!({
            "type": "narwhal_exit",
            "code": status.and_then(|s| s.code()),
            "stderr": err_tail.lock().unwrap().join("\n"),
        });
        chunk(&mut stream, &done.to_string());
        let _ = stream.write_all(b"0\r\n\r\n");
        let _ = stream.flush();
    }
}
