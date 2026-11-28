//! Narwhal's lab3 models working on this Mac. The model runs on lab3, so
//! when it wants to look at or change something here, the bridge sends a
//! "mac_tool" event; the chat page asks you first for anything that changes
//! something (writes, commands), then posts the call here, and this runs it
//! and returns the text the model gets back.
//!
//! Reads skip secrets (SSH keys, keychains, tokens, .env files): what a model
//! reads could otherwise end up in a web search.

use std::{
    io::Read,
    net::TcpStream,
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const READ_LINES: usize = 400;
const READ_CHARS: usize = 60_000;
const OUT_CHARS: usize = 20_000;
const RUN_SECONDS: u64 = 120;

fn json(stream: &mut TcpStream, code: u16, v: serde_json::Value) {
    crate::respond(stream, code, "application/json", v.to_string().as_bytes());
}

/// POST /mac/tool {name, args} -> {result}
pub fn handle(body: &[u8], mut stream: TcpStream) {
    let req: serde_json::Value = serde_json::from_slice(body).unwrap_or(serde_json::Value::Null);
    let args = &req["args"];
    let result = match req["name"].as_str().unwrap_or("") {
        "list_dir" => list_dir(args),
        "read_file" => read_file(args),
        "search_files" => search_files(args),
        "write_file" => write_file(args),
        "run_command" => run_command(args),
        other => format!("No tool called {other}."),
    };
    json(&mut stream, 200, serde_json::json!({ "result": result }));
}

fn expand(p: &str) -> PathBuf {
    let p = p.trim();
    if p == "~" || p.is_empty() {
        return crate::home();
    }
    if let Some(rest) = p.strip_prefix("~/") {
        return crate::home().join(rest);
    }
    let path = PathBuf::from(p);
    if path.is_absolute() { path } else { crate::home().join(path) }
}

fn short(p: &Path) -> String {
    let home = crate::home();
    match p.strip_prefix(&home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".into(),
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => p.display().to_string(),
    }
}

/// Secrets no model gets to read, list into or overwrite.
fn secret(p: &Path) -> bool {
    let home = crate::home();
    let under = |d: &str| p.starts_with(home.join(d));
    if under(".ssh") || under(".gnupg") || under(".aws") || under(".config/gh") || under(".kube")
        || under("Library/Keychains") || under("Library/Cookies") || under(".narwhal/code/lab3.key")
        || under(".password-store") || under(".docker/config.json") || under(".netrc")
    {
        return true;
    }
    let name = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    name.starts_with(".env") || name.starts_with("id_rsa") || name.starts_with("id_ed25519")
        || name.ends_with(".pem") || name.ends_with(".key") || name.ends_with(".p12")
        || name.contains("token") || name.contains("secret") || name == "credentials.json"
}

fn list_dir(a: &serde_json::Value) -> String {
    let dir = expand(a["path"].as_str().unwrap_or("~"));
    if secret(&dir) {
        return "That folder holds secrets, so it isn't shown.".into();
    }
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return format!("Can't open {}.", short(&dir));
    };
    let mut items: Vec<(bool, String, u64)> = rd
        .filter_map(Result::ok)
        .map(|e| {
            let md = e.metadata().ok();
            (md.as_ref().map(|m| m.is_dir()).unwrap_or(false), e.file_name().to_string_lossy().into_owned(),
             md.map(|m| m.len()).unwrap_or(0))
        })
        .collect();
    items.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.to_lowercase().cmp(&b.1.to_lowercase())));
    let total = items.len();
    let mut out = format!("{} ({} items)\n", short(&dir), total);
    for (is_dir, name, size) in items.into_iter().take(300) {
        if is_dir {
            out += &format!("  {name}/\n");
        } else {
            out += &format!("  {name}  {size} B\n");
        }
    }
    if total > 300 {
        out += &format!("  … and {} more\n", total - 300);
    }
    out
}

fn read_file(a: &serde_json::Value) -> String {
    let path = expand(a["path"].as_str().unwrap_or(""));
    if secret(&path) {
        return "That file holds secrets, so it can't be read.".into();
    }
    let Ok(bytes) = std::fs::read(&path) else {
        return format!("Can't read {}.", short(&path));
    };
    if bytes.iter().take(8000).any(|&b| b == 0) {
        return format!("{} is a binary file ({} bytes).", short(&path), bytes.len());
    }
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<&str> = text.lines().collect();
    let start = (a["start_line"].as_u64().unwrap_or(1).max(1) as usize).min(lines.len().max(1));
    let mut out = String::new();
    let mut last = start - 1;
    for (i, line) in lines.iter().enumerate().skip(start - 1).take(READ_LINES) {
        if out.len() + line.len() > READ_CHARS {
            break;
        }
        out += &format!("{:>5}  {}\n", i + 1, line);
        last = i + 1;
    }
    if last < lines.len() {
        out += &format!("[lines {start}-{last} of {}; read on with start_line {}]\n", lines.len(), last + 1);
    }
    out
}

fn search_files(a: &serde_json::Value) -> String {
    let dir = expand(a["path"].as_str().unwrap_or("~"));
    let pattern = a["pattern"].as_str().unwrap_or("");
    if pattern.is_empty() {
        return "No pattern given.".into();
    }
    if secret(&dir) {
        return "That folder holds secrets, so it isn't searched.".into();
    }
    let mut cmd = Command::new("/usr/bin/grep");
    cmd.args(["-rInE", "-m", "5"]);
    for d in [".git", "node_modules", "target", ".venv", "venv", "dist", "build", "Library", ".ssh", ".gnupg"] {
        cmd.arg(format!("--exclude-dir={d}"));
    }
    for f in [".env*", "*.pem", "*.key", "*token*", "*secret*", "id_*"] {
        cmd.arg(format!("--exclude={f}"));
    }
    cmd.arg("-e").arg(pattern).arg(&dir);
    let out = run(cmd, 30);
    if out.trim().is_empty() {
        return format!("Nothing matched in {}.", short(&dir));
    }
    let home = crate::home().display().to_string();
    let lines: Vec<String> = out.lines().take(200).map(|l| l.replacen(&home, "~", 1)).collect();
    lines.join("\n")
}

fn write_file(a: &serde_json::Value) -> String {
    let path = expand(a["path"].as_str().unwrap_or(""));
    if secret(&path) {
        return "That's a secrets file, so it can't be written.".into();
    }
    let content = a["content"].as_str().unwrap_or("");
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let existed = path.exists();
    match std::fs::write(&path, content) {
        Ok(()) => format!("{} {} ({} lines).", if existed { "Saved" } else { "Created" }, short(&path),
                          content.lines().count()),
        Err(e) => format!("Couldn't write {}: {e}", short(&path)),
    }
}

fn run_command(a: &serde_json::Value) -> String {
    let command = a["command"].as_str().unwrap_or("");
    if command.trim().is_empty() {
        return "No command given.".into();
    }
    let cwd = expand(a["cwd"].as_str().unwrap_or("~"));
    if !cwd.is_dir() {
        return format!("{} isn't a folder.", short(&cwd));
    }
    let mut cmd = Command::new("/bin/zsh");
    cmd.args(["-lc", command]).current_dir(&cwd);
    let out = run(cmd, RUN_SECONDS);
    if out.trim().is_empty() { "(no output)".into() } else { out }
}

/// Runs to the end (or `secs`), stdout and stderr together, capped.
fn run(mut cmd: Command, secs: u64) -> String {
    cmd.env("PATH", crate::claude::path_env())
        .env_remove("ANTHROPIC_API_KEY")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return format!("Couldn't start it: {e}"),
    };
    let mut so = child.stdout.take().unwrap();
    let mut se = child.stderr.take().unwrap();
    let t1 = thread::spawn(move || { let mut b = Vec::new(); let _ = so.read_to_end(&mut b); b });
    let t2 = thread::spawn(move || { let mut b = Vec::new(); let _ = se.read_to_end(&mut b); b });
    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        if let Ok(Some(s)) = child.try_wait() {
            break Some(s);
        }
        if start.elapsed() > Duration::from_secs(secs) {
            unsafe { libc::killpg(child.id() as i32, libc::SIGKILL) };
            let _ = child.wait();
            timed_out = true;
            break None;
        }
        thread::sleep(Duration::from_millis(100));
    };
    let mut out = String::from_utf8_lossy(&t1.join().unwrap_or_default()).into_owned();
    let err = String::from_utf8_lossy(&t2.join().unwrap_or_default()).into_owned();
    if !err.trim().is_empty() {
        out += &err;
    }
    if out.len() > OUT_CHARS {
        let cut = out.char_indices().map(|(i, _)| i).take_while(|&i| i <= OUT_CHARS).last().unwrap_or(0);
        out.truncate(cut);
        out += "\n[…output cut]";
    }
    if timed_out {
        out += &format!("\n[stopped after {secs} s]");
    } else if let Some(code) = status.and_then(|s| s.code()).filter(|&c| c != 0) {
        out += &format!("\n[exit code {code}]");
    }
    out
}
