//! Narwhal.app: a native macOS window for Narwhal, the security and coding
//! chat that runs on lab3 behind Marina's bridge, plus Narwhal's coding agent
//! (View → Code), which works on files on this Mac.
//!
//! The app opens only after a YubiKey tap (`ssh-keygen -Y sign` with the
//! resident key, verified against a pinned public key) and locks again when
//! the key is unplugged.
//!
//! Once unlocked it serves the chat page (ui/index.html, built in) on a
//! random 127.0.0.1 port and proxies `/narwhal/...` to the bridge, adding
//! the bridge token, so the token never reaches the page. Sessions live on
//! lab3, so the phone sees the same chats and replies as they stream.
//!
//! Code is a second webview in the same window, showing the coding agent's
//! own web UI (see code.rs). Switching keeps each page as it was. Claude is
//! one of the chat's models: the page runs it through claude.rs.

mod claude;
mod mac;
mod code;

use std::{
    fs::{self, OpenOptions},
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::Duration,
};

use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu, accelerator::Accelerator};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Window, WindowBuilder},
};
use wry::{
    NewWindowResponse, Rect, WebView, WebViewBuilder,
    dpi::{LogicalPosition, LogicalSize as WryLogicalSize},
};

/// Where Marina's bridge may be: the LAN first, then Tailscale for when
/// the Mac is away from home. ~/.narwhal/bridges (one URL per line) overrides.
const BRIDGES: &[&str] = &["http://192.168.1.15:8765", "https://lab3.tail35b6c6.ts.net"];

const UI: &str = include_str!("../ui/index.html");
const LOCK_PAGE: &str = include_str!("lock.html");

/// Homebrew's OpenSSH: Apple's build can't talk to FIDO security keys.
const SSH_KEYGEN: &str = "/opt/homebrew/bin/ssh-keygen";
/// Signature namespace, so an unlock signature can't be reused as anything else.
const UNLOCK_NAMESPACE: &str = "narwhal-unlock";

#[derive(Debug, Clone, Copy)]
enum Step {
    Key,
    Tap,
    Lab3,
}

impl Step {
    fn id(self) -> &'static str {
        match self {
            Step::Key => "key",
            Step::Tap => "tap",
            Step::Lab3 => "lab3",
        }
    }
}

#[derive(Debug)]
enum UserEvent {
    Status(Step, String),
    Ready,
    Failed { step: Step, title: String, detail: String },
    Locked(String),
    Retry,
    Menu(MenuEvent),
    ShowChat,
    ShowCode,
    /// The coding agent is up at this URL (for start number `.0`).
    CodeReady(u64, String),
    CodeFailed(u64, String, String),
    CodeExited(u64, String),
}

#[derive(Clone, Copy, PartialEq)]
enum View {
    Chat,
    Code,
}

pub(crate) fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/".into()))
}

pub(crate) fn dir() -> PathBuf {
    home().join(".narwhal")
}

fn log_line(msg: &str) {
    let _ = fs::create_dir_all(dir());
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(dir().join("app.log")) {
        let _ = writeln!(f, "{msg}");
    }
}

fn random_hex(n: usize) -> String {
    let mut buf = vec![0u8; n];
    if let Ok(mut f) = fs::File::open("/dev/urandom") {
        let _ = f.read_exact(&mut buf);
    }
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

// --- YubiKey ---------------------------------------------------------------

/// Is a YubiKey plugged in over USB?
fn yubikey_present() -> bool {
    Command::new("/usr/sbin/ioreg")
        .args(["-p", "IOUSB", "-w0"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_lowercase().contains("yubikey"))
        .unwrap_or(false)
}

/// Prove the user's YubiKey is here and touched: have it sign a fresh random
/// challenge with its SSH key (needs a tap) and check the signature against
/// the public key pinned in ~/.narwhal/yubikey_allowed_signers.
fn yubikey_unlock() -> Result<(), (Step, String)> {
    let key = home().join(".ssh/id_ed25519_sk");
    let signers = dir().join("yubikey_allowed_signers");
    if !key.exists() || !signers.exists() {
        return Err((
            Step::Key,
            "The YubiKey isn't set up for Narwhal (missing ~/.ssh/id_ed25519_sk or \
             ~/.narwhal/yubikey_allowed_signers). Run macos/install.sh again."
                .into(),
        ));
    }
    let tap = |e: String| (Step::Tap, e);
    let run = dir().join("run");
    let _ = fs::create_dir_all(&run);
    let challenge = run.join(format!("unlock-{}", std::process::id()));
    let sig = challenge.with_extension("sig");
    let _ = fs::remove_file(&sig);
    fs::write(&challenge, random_hex(32)).map_err(|e| tap(format!("Couldn't write the challenge: {e}")))?;

    let result = (|| -> Result<(), String> {
        let out = Command::new(SSH_KEYGEN)
            .args(["-Y", "sign", "-n", UNLOCK_NAMESPACE, "-f"])
            .arg(&key)
            .arg(&challenge)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("Couldn't run ssh-keygen: {e}"))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            log_line(&format!("--- yubikey sign failed: {}", err.trim()));
            return Err(if err.contains("device not found") {
                "The YubiKey wasn't found. Plug it in and press Unlock.".into()
            } else {
                "The YubiKey wasn't tapped in time. Press Unlock and tap the gold contact \
                 when it flashes."
                    .into()
            });
        }
        let ok = Command::new(SSH_KEYGEN)
            .args(["-Y", "verify", "-I", "narwhal", "-n", UNLOCK_NAMESPACE, "-f"])
            .arg(&signers)
            .arg("-s")
            .arg(&sig)
            .stdin(fs::File::open(&challenge).map_err(|e| e.to_string())?)
            .output()
            .map_err(|e| format!("Couldn't run ssh-keygen: {e}"))?;
        if ok.status.success() {
            Ok(())
        } else {
            log_line(&format!(
                "--- yubikey verify failed: {}",
                String::from_utf8_lossy(&ok.stderr).trim()
            ));
            Err("That key isn't the YubiKey Narwhal is paired with.".into())
        }
    })();
    let _ = fs::remove_file(&challenge);
    let _ = fs::remove_file(&sig);
    result.map_err(|e| if e.starts_with("The YubiKey wasn't found") { (Step::Key, e) } else { tap(e) })
}

/// While unlocked, watch for the YubiKey being unplugged. Stops quietly
/// once `generation` moves on.
fn watch_yubikey(proxy: EventLoopProxy<UserEvent>, generation: Arc<AtomicU64>, mine: u64) {
    thread::spawn(move || {
        while generation.load(Ordering::SeqCst) == mine {
            if !yubikey_present() {
                // Re-check once so a USB hiccup doesn't lock Narwhal.
                thread::sleep(Duration::from_millis(800));
                if generation.load(Ordering::SeqCst) == mine && !yubikey_present() {
                    let _ = proxy.send_event(UserEvent::Locked(
                        "Your YubiKey was unplugged, so Narwhal locked. Replies keep running on \
                         lab3. Plug the key back in and press Unlock."
                            .into(),
                    ));
                }
                return;
            }
            thread::sleep(Duration::from_secs(2));
        }
    });
}

// --- the bridge ------------------------------------------------------------

struct Shared {
    unlocked: AtomicBool,
    /// Sent by the page with every API call, so other programs on this Mac
    /// can't use the proxy.
    key: String,
    token: Mutex<String>,
    bridges: Mutex<Vec<String>>,
    agent: ureq::Agent,
    claude: Arc<claude::Runs>,
}

fn bridges() -> Vec<String> {
    match fs::read_to_string(dir().join("bridges")) {
        Ok(s) => s
            .lines()
            .map(|l| l.trim().trim_end_matches('/').to_string())
            .filter(|l| l.starts_with("http"))
            .collect(),
        Err(_) => BRIDGES.iter().map(|s| s.to_string()).collect(),
    }
}

/// Finds a bridge that answers with the token; puts it first in the list.
fn find_bridge(shared: &Shared) -> Result<String, (String, String)> {
    let token = shared.token.lock().unwrap().clone();
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(4))
        .timeout_read(Duration::from_secs(8))
        .build();
    let mut problems = vec![];
    let list = bridges();
    for b in &list {
        match agent.get(&format!("{b}/narwhal/sessions")).set("Authorization", &format!("Bearer {token}")).call() {
            Ok(_) => {
                let mut order = vec![b.clone()];
                order.extend(list.iter().filter(|x| *x != b).cloned());
                *shared.bridges.lock().unwrap() = order;
                return Ok(b.clone());
            }
            Err(ureq::Error::Status(403, _)) => {
                return Err((
                    "lab3 refused the token".into(),
                    "The bridge didn't accept ~/.narwhal/bridge.token. Run macos/install.sh again \
                     to fetch the current one."
                        .into(),
                ));
            }
            Err(ureq::Error::Status(404, _)) => problems.push(format!(
                "{b} answered, but its bridge doesn't have synced Narwhal sessions yet."
            )),
            Err(e) => problems.push(format!("{b}: {e}")),
        }
    }
    Err(("Can't reach lab3".into(), problems.join("\n")))
}

fn status_text(code: u16) -> &'static str {
    match code {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        423 => "Locked",
        502 => "Bad Gateway",
        _ => "Status",
    }
}

pub(crate) fn respond(stream: &mut TcpStream, code: u16, ctype: &str, body: &[u8]) {
    let _ = write!(
        stream,
        "HTTP/1.1 {code} {}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\
         Connection: close\r\n\r\n",
        status_text(code),
        body.len()
    );
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn json_error(stream: &mut TcpStream, code: u16, msg: &str) {
    let body = serde_json::json!({ "error": msg }).to_string();
    respond(stream, code, "application/json", body.as_bytes());
}

/// One request from the page: the page itself, or an API call passed on to
/// the bridge with the token, streamed back as it arrives.
fn handle(mut stream: TcpStream, shared: Arc<Shared>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });
    let mut line = String::new();
    if reader.read_line(&mut line).is_err() {
        return;
    }
    let mut parts = line.split_whitespace();
    let (method, target) = match (parts.next(), parts.next()) {
        (Some(m), Some(t)) => (m.to_string(), t.to_string()),
        _ => return,
    };
    let mut length = 0usize;
    let mut key = String::new();
    let mut ctype = String::from("application/json");
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h).is_err() || h.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = h.split_once(':') {
            let value = value.trim().to_string();
            match name.trim().to_ascii_lowercase().as_str() {
                "content-length" => length = value.parse().unwrap_or(0),
                "x-narwhal-key" => key = value,
                "content-type" => ctype = value,
                _ => {}
            }
        }
    }
    let mut body = vec![0u8; length.min(64 << 20)];
    if reader.read_exact(&mut body).is_err() {
        return;
    }

    let path = target.split('?').next().unwrap_or("");
    if method == "GET" && (path == "/" || path == "/index.html") {
        return respond(&mut stream, 200, "text/html; charset=utf-8", UI.as_bytes());
    }
    let is_claude = path.starts_with("/claude/");
    let is_mac = path == "/mac/tool";
    if !path.starts_with("/narwhal/") && !is_claude && !is_mac {
        return json_error(&mut stream, 404, "not found");
    }
    if key.len() != shared.key.len() || key != shared.key {
        return json_error(&mut stream, 403, "forbidden");
    }
    if !shared.unlocked.load(Ordering::SeqCst) {
        return json_error(&mut stream, 423, "locked");
    }
    if is_mac {
        if method != "POST" {
            return json_error(&mut stream, 405, "POST only");
        }
        // A command may run for up to two minutes.
        let _ = stream.set_read_timeout(None);
        return mac::handle(&body, stream);
    }
    if is_claude {
        // Claude runs can take many minutes between lines.
        let _ = stream.set_read_timeout(None);
        return claude::handle(&method, target.as_str(), &body, stream, shared.claude.clone());
    }

    let token = shared.token.lock().unwrap().clone();
    let list = shared.bridges.lock().unwrap().clone();
    let mut upstream = None;
    for (i, b) in list.iter().enumerate() {
        let req = shared
            .agent
            .request(&method, &format!("{b}{target}"))
            .set("Authorization", &format!("Bearer {token}"))
            .set("Content-Type", &ctype);
        let res = if body.is_empty() && method == "GET" { req.call() } else { req.send_bytes(&body) };
        match res {
            Ok(r) | Err(ureq::Error::Status(_, r)) => {
                if i > 0 {
                    // Remember the one that worked.
                    let mut order = vec![b.clone()];
                    order.extend(list.iter().filter(|x| *x != b).cloned());
                    *shared.bridges.lock().unwrap() = order;
                }
                upstream = Some(r);
                break;
            }
            Err(e) => log_line(&format!("--- {b} failed: {e}")),
        }
    }
    let Some(r) = upstream else {
        return json_error(&mut stream, 502, "lab3 isn't answering");
    };

    let code = r.status();
    let rtype = r.header("content-type").unwrap_or("application/json").to_string();
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
    if write!(
        stream,
        "HTTP/1.1 {code} {}\r\nContent-Type: {rtype}\r\nCache-Control: no-store\r\n\
         Transfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
        status_text(code)
    )
    .is_err()
    {
        return;
    }
    let mut from = r.into_reader();
    let mut buf = [0u8; 16 * 1024];
    loop {
        if !shared.unlocked.load(Ordering::SeqCst) {
            break;
        }
        let n = match from.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        if write!(stream, "{n:x}\r\n").is_err()
            || stream.write_all(&buf[..n]).is_err()
            || stream.write_all(b"\r\n").is_err()
            || stream.flush().is_err()
        {
            return;
        }
    }
    let _ = stream.write_all(b"0\r\n\r\n");
    let _ = stream.flush();
}

/// The page and API proxy on 127.0.0.1. Returns the port.
fn serve(shared: Arc<Shared>) -> std::io::Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let shared = shared.clone();
            thread::spawn(move || handle(stream, shared));
        }
    });
    Ok(port)
}

// --- startup -----------------------------------------------------------------

fn unlock(proxy: EventLoopProxy<UserEvent>, shared: Arc<Shared>, generation: Arc<AtomicU64>) {
    let mine = generation.fetch_add(1, Ordering::SeqCst) + 1;
    thread::spawn(move || {
        let send = |e| {
            let _ = proxy.send_event(e);
        };
        if !yubikey_present() {
            send(UserEvent::Status(Step::Key, "Plug in your YubiKey to open Narwhal.".into()));
            while !yubikey_present() {
                if generation.load(Ordering::SeqCst) != mine {
                    return;
                }
                thread::sleep(Duration::from_secs(1));
            }
        }
        send(UserEvent::Status(
            Step::Tap,
            "Tap your YubiKey to unlock Narwhal, on the gold contact when it flashes.".into(),
        ));
        if let Err((step, detail)) = yubikey_unlock() {
            send(UserEvent::Failed { step, title: "Narwhal is locked".into(), detail });
            return;
        }
        if generation.load(Ordering::SeqCst) != mine {
            return;
        }
        log_line("--- unlocked with YubiKey");

        send(UserEvent::Status(Step::Lab3, "Reaching lab3…".into()));
        match fs::read_to_string(dir().join("bridge.token")) {
            Ok(t) if !t.trim().is_empty() => *shared.token.lock().unwrap() = t.trim().to_string(),
            _ => {
                send(UserEvent::Failed {
                    step: Step::Lab3,
                    title: "Narwhal isn't set up".into(),
                    detail: "There's no bridge token in ~/.narwhal/bridge.token. Run macos/install.sh \
                             to fetch it from lab3."
                        .into(),
                });
                return;
            }
        }
        // The first connection can trigger macOS's "allow local network"
        // prompt and fail while it is open, so try a few times.
        let mut last = None;
        for i in 0..4 {
            match find_bridge(&shared) {
                Ok(b) => {
                    log_line(&format!("--- bridge {b}"));
                    last = None;
                    break;
                }
                Err(e) => {
                    if e.0.contains("token") {
                        last = Some(e);
                        break;
                    }
                    if i == 0 {
                        send(UserEvent::Status(
                            Step::Lab3,
                            "Waiting for lab3… (if macOS asks to allow local network access, click Allow)"
                                .into(),
                        ));
                    }
                    last = Some(e);
                    thread::sleep(Duration::from_secs(3));
                }
            }
        }
        if let Some((title, detail)) = last {
            send(UserEvent::Failed { step: Step::Lab3, title, detail });
            return;
        }
        if generation.load(Ordering::SeqCst) != mine {
            return;
        }
        shared.unlocked.store(true, Ordering::SeqCst);
        watch_yubikey(proxy.clone(), generation.clone(), mine);
        send(UserEvent::Ready);
    });
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('\n', "<br>")
}

/// The lock screen (src/lock.html): the steps show where unlocking is up to;
/// `error` shows what went wrong and a button to try again.
fn lock_page(step: Step, status: &str, error: Option<(&str, &str)>) -> String {
    let (mode, title, detail) = match error {
        Some((t, d)) => ("error", t, d),
        None => ("work", "", ""),
    };
    let button = if title.contains("locked") { "Unlock" } else { "Try again" };
    // The logo comes from the chat page, so there's one copy of it.
    let mark = UI
        .find("<symbol id=\"mark-wide\"")
        .and_then(|a| UI[a..].find("</symbol>").map(|b| &UI[a..a + b + "</symbol>".len()]))
        .unwrap_or("");
    LOCK_PAGE
        .replace("{{MARK}}", mark)
        .replace("{{KIND}}", "")
        .replace("{{TITLE}}", "Narwhal")
        .replace("{{ACTION}}", "retry")
        .replace("{{STEP}}", step.id())
        .replace("{{MODE}}", mode)
        .replace("{{STATUS}}", &esc(status))
        .replace("{{ERR_TITLE}}", &esc(title))
        .replace("{{ERR_DETAIL}}", &esc(detail))
        .replace("{{BUTTON}}", button)
}

/// What the Code view shows while the coding agent starts, or why it didn't.
fn code_page(status: &str, error: Option<(&str, &str)>) -> String {
    lock_page(Step::Key, status, error)
        .replace("<body class=\"work \">", "<body class=\"work code\">")
        .replace("<body class=\"error \">", "<body class=\"error code\">")
        .replace("<h1>Narwhal</h1>", "<h1>Narwhal · Code</h1>")
        .replace("postMessage('retry')", "postMessage('code')")
        .replace("postMessage(\"retry\")", "postMessage(\"code\")")
        .replace(">Unlock</button>", ">Try again</button>")
}

struct Items {
    quit: MenuItem,
    lock: MenuItem,
    reload: MenuItem,
    chat: MenuItem,
    code: MenuItem,
}

fn build_menu() -> (Menu, Items) {
    let menu = Menu::new();
    let quit = MenuItem::new("Quit Narwhal", true, "CmdOrCtrl+Q".parse::<Accelerator>().ok());
    let lock = MenuItem::new("Lock Narwhal", true, "CmdOrCtrl+L".parse::<Accelerator>().ok());
    let reload = MenuItem::new("Reload", true, "CmdOrCtrl+R".parse::<Accelerator>().ok());
    let chat = MenuItem::new("Chat", true, "CmdOrCtrl+1".parse::<Accelerator>().ok());
    let code = MenuItem::new("Code", true, "CmdOrCtrl+2".parse::<Accelerator>().ok());
    let app = Submenu::with_items(
        "Narwhal",
        true,
        &[
            &PredefinedMenuItem::about(Some("About Narwhal"), None),
            &PredefinedMenuItem::separator(),
            &lock,
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::hide(None),
            &PredefinedMenuItem::hide_others(None),
            &PredefinedMenuItem::show_all(None),
            &PredefinedMenuItem::separator(),
            &quit,
        ],
    )
    .unwrap();
    let edit = Submenu::with_items(
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(None),
            &PredefinedMenuItem::redo(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::cut(None),
            &PredefinedMenuItem::copy(None),
            &PredefinedMenuItem::paste(None),
            &PredefinedMenuItem::select_all(None),
        ],
    )
    .unwrap();
    let view = Submenu::with_items(
        "View",
        true,
        &[
            &chat,
            &code,
            &PredefinedMenuItem::separator(),
            &reload,
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::fullscreen(None),
        ],
    )
    .unwrap();
    let window = Submenu::with_items(
        "Window",
        true,
        &[&PredefinedMenuItem::minimize(None), &PredefinedMenuItem::close_window(None)],
    )
    .unwrap();
    menu.append_items(&[&app, &edit, &view, &window]).unwrap();
    (menu, Items { quit, lock, reload, chat, code })
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let (menu, items) = build_menu();
    menu.init_for_nsapp();
    {
        let proxy = proxy.clone();
        MenuEvent::set_event_handler(Some(move |e| {
            let _ = proxy.send_event(UserEvent::Menu(e));
        }));
    }

    let window = WindowBuilder::new()
        .with_title("Narwhal")
        .with_inner_size(LogicalSize::new(1240.0, 840.0))
        .with_min_inner_size(LogicalSize::new(720.0, 520.0))
        .build(&event_loop)
        .unwrap();

    let shared = Arc::new(Shared {
        unlocked: AtomicBool::new(false),
        key: random_hex(24),
        token: Mutex::new(String::new()),
        bridges: Mutex::new(bridges()),
        agent: ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(5))
            // Follow streams send a ping every 15 s; anything quieter is gone.
            .timeout_read(Duration::from_secs(60))
            .build(),
        claude: Arc::new(claude::Runs::default()),
    });
    let port = serve(shared.clone()).expect("couldn't open the local page server");
    let app_url = format!("http://127.0.0.1:{port}/?k={}", shared.key);

    let window_bounds = |w: &Window| {
        let size = w.inner_size().to_logical::<f64>(w.scale_factor());
        Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: WryLogicalSize::new(size.width, size.height).into(),
        }
    };
    let ipc = |proxy: EventLoopProxy<UserEvent>| {
        move |req: wry::http::Request<String>| {
            let e = match req.body().as_str() {
                "retry" => UserEvent::Retry,
                "lock" => UserEvent::Locked("You locked Narwhal. Tap your YubiKey to open it again.".into()),
                "code" => UserEvent::ShowCode,
                "chat" => UserEvent::ShowChat,
                _ => return,
            };
            let _ = proxy.send_event(e);
        }
    };
    // Links that try to open a new window go to the default browser.
    let external = |url: String, _| {
        let _ = Command::new("/usr/bin/open").arg(url).spawn();
        NewWindowResponse::Deny
    };
    let chat: WebView = WebViewBuilder::new()
        .with_bounds(window_bounds(&window))
        .with_html(lock_page(Step::Key, "Waking up…", None))
        .with_devtools(cfg!(debug_assertions))
        .with_background_color((23, 24, 28, 255))
        .with_ipc_handler(ipc(proxy.clone()))
        .with_new_window_req_handler(external)
        .build_as_child(&window)?;
    let code_view: WebView = WebViewBuilder::new()
        .with_bounds(window_bounds(&window))
        .with_html(code_page("Starting the coding agent…", None))
        .with_visible(false)
        .with_devtools(cfg!(debug_assertions))
        .with_background_color((23, 24, 28, 255))
        .with_ipc_handler(ipc(proxy.clone()))
        .with_new_window_req_handler(external)
        .build_as_child(&window)?;

    // Bumped on every (re)unlock so stale waits and USB watchers stop.
    let generation = Arc::new(AtomicU64::new(0));
    unlock(proxy.clone(), shared.clone(), generation.clone());

    let agent: code::Server = Arc::new(Mutex::new(None));
    let mut view = View::Chat;
    // Bumped whenever the agent is started or stopped, so late news from an
    // old start is ignored.
    let mut code_run = 0u64;
    let mut code_url: Option<String> = None;
    let mut code_starting = false;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        let show = |v: View, view: &mut View| {
            *view = v;
            let _ = chat.set_visible(v == View::Chat);
            let _ = code_view.set_visible(v == View::Code);
            let _ = match v {
                View::Chat => chat.focus(),
                View::Code => code_view.focus(),
            };
            window.set_title(match v {
                View::Chat => "Narwhal",
                View::Code => "Narwhal · Code",
            });
        };
        let stop_code = |code_run: &mut u64, code_url: &mut Option<String>, code_starting: &mut bool| {
            *code_run += 1;
            *code_url = None;
            *code_starting = false;
            code::stop(&agent);
            let _ = code_view.load_html(&code_page("Starting the coding agent…", None));
        };
        match event {
            Event::UserEvent(UserEvent::Status(step, s)) => {
                let _ = chat.evaluate_script(&format!(
                    "window.setStep && window.setStep({}, {})",
                    serde_json::to_string(step.id()).unwrap(),
                    serde_json::to_string(&s).unwrap()
                ));
            }
            Event::UserEvent(UserEvent::Ready) => {
                let _ = chat.load_url(&app_url);
            }
            Event::UserEvent(UserEvent::Failed { step, title, detail }) => {
                let _ = chat.load_html(&lock_page(step, "", Some((&title, &detail))));
            }
            Event::UserEvent(UserEvent::Locked(why)) => {
                generation.fetch_add(1, Ordering::SeqCst);
                shared.unlocked.store(false, Ordering::SeqCst);
                // The coding agent can touch files on this Mac, so it stops
                // with the lock; its sessions are kept.
                stop_code(&mut code_run, &mut code_url, &mut code_starting);
                shared.claude.stop_all();
                show(View::Chat, &mut view);
                log_line("--- locked");
                let _ = chat.load_html(&lock_page(Step::Key, "", Some(("Narwhal is locked", &why))));
            }
            Event::UserEvent(UserEvent::Retry) => {
                shared.unlocked.store(false, Ordering::SeqCst);
                show(View::Chat, &mut view);
                let _ = chat.load_html(&lock_page(Step::Key, "Waking up…", None));
                unlock(proxy.clone(), shared.clone(), generation.clone());
            }
            Event::UserEvent(UserEvent::ShowChat) => show(View::Chat, &mut view),
            Event::UserEvent(UserEvent::ShowCode) => {
                if !shared.unlocked.load(Ordering::SeqCst) {
                    return;
                }
                if code_url.is_none() && !code_starting {
                    code_starting = true;
                    code_run += 1;
                    let _ = code_view.load_html(&code_page("Starting the coding agent…", None));
                    code::start(proxy.clone(), agent.clone(), code_run);
                }
                show(View::Code, &mut view);
            }
            Event::UserEvent(UserEvent::CodeReady(run, url)) if run == code_run => {
                code_starting = false;
                code_url = Some(url.clone());
                let _ = code_view.load_url(&url);
            }
            Event::UserEvent(UserEvent::CodeFailed(run, title, detail)) if run == code_run => {
                code_starting = false;
                let _ = code_view.load_html(&code_page("", Some((&title, &detail))));
            }
            Event::UserEvent(UserEvent::CodeExited(run, status)) if run == code_run => {
                code_starting = false;
                code_url = None;
                let _ = code_view.load_html(&code_page(
                    "",
                    Some(("The coding agent stopped", &format!("It exited ({status}). Your sessions are kept."))),
                ));
            }
            Event::UserEvent(UserEvent::Menu(e)) => {
                if e.id == *items.quit.id() {
                    code::stop(&agent);
                    shared.claude.stop_all();
                    *control_flow = ControlFlow::Exit;
                } else if e.id == *items.lock.id() {
                    if shared.unlocked.load(Ordering::SeqCst) {
                        let _ = proxy.send_event(UserEvent::Locked(
                            "You locked Narwhal. Tap your YubiKey to open it again.".into(),
                        ));
                    }
                } else if e.id == *items.chat.id() {
                    let _ = proxy.send_event(UserEvent::ShowChat);
                } else if e.id == *items.code.id() {
                    let _ = proxy.send_event(UserEvent::ShowCode);
                } else if e.id == *items.reload.id() {
                    if !shared.unlocked.load(Ordering::SeqCst) {
                        let _ = proxy.send_event(UserEvent::Retry);
                    } else if view == View::Chat {
                        let _ = chat.load_url(&app_url);
                    } else if let Some(u) = &code_url {
                        let _ = code_view.load_url(u);
                    } else {
                        let _ = proxy.send_event(UserEvent::ShowCode);
                    }
                }
            }
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => {
                let b = window_bounds(&window);
                let _ = chat.set_bounds(b);
                let _ = code_view.set_bounds(b);
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                code::stop(&agent);
                shared.claude.stop_all();
                *control_flow = ControlFlow::Exit;
            }
            Event::LoopDestroyed => code::stop(&agent),
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    //! Needs dev/fake_bridge.py on 127.0.0.1:8799:
    //!     cargo test -- --ignored
    use super::*;
    use std::time::Instant;

    fn proxy() -> (String, Arc<Shared>) {
        let shared = Arc::new(Shared {
            unlocked: AtomicBool::new(true),
            key: "testkey".into(),
            token: Mutex::new("unused-locally".into()),
            // A dead address first: the proxy should fall through to the next.
            bridges: Mutex::new(vec!["http://127.0.0.1:9".into(), "http://127.0.0.1:8799".into()]),
            agent: ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(2)).build(),
            claude: Arc::new(claude::Runs::default()),
        });
        let port = serve(shared.clone()).unwrap();
        (format!("http://127.0.0.1:{port}"), shared)
    }

    #[test]
    #[ignore]
    fn serves_the_page_and_guards_the_api() {
        let (base, shared) = proxy();
        let page = ureq::get(&format!("{base}/?k=testkey")).call().unwrap().into_string().unwrap();
        assert!(page.contains("Message Narwhal"));
        match ureq::get(&format!("{base}/narwhal/sessions")).call() {
            Err(ureq::Error::Status(403, _)) => {}
            other => panic!("no key should be refused, got {other:?}"),
        }
        let ok = ureq::get(&format!("{base}/narwhal/sessions")).set("x-narwhal-key", "testkey").call().unwrap();
        assert_eq!(ok.status(), 200);
        shared.unlocked.store(false, Ordering::SeqCst);
        match ureq::get(&format!("{base}/narwhal/sessions")).set("x-narwhal-key", "testkey").call() {
            Err(ureq::Error::Status(423, _)) => {}
            other => panic!("locked should refuse, got {other:?}"),
        }
    }

    #[test]
    fn mac_tools_run_here_and_keep_secrets() {
        let (base, _shared) = proxy();
        let call = |name: &str, args: serde_json::Value| -> String {
            let r = ureq::post(&format!("{base}/mac/tool")).set("x-narwhal-key", "testkey")
                .send_string(&serde_json::json!({"name": name, "args": args}).to_string()).unwrap();
            let v: serde_json::Value = serde_json::from_str(&r.into_string().unwrap()).unwrap();
            v["result"].as_str().unwrap().to_string()
        };
        let dir = std::env::temp_dir().join(format!("narwhal-mac-test-{}", std::process::id()));
        let f = dir.join("hello.txt");
        let d = dir.display().to_string();
        assert!(call("write_file", serde_json::json!({"path": f, "content": "one\ntwo\n"})).starts_with("Created"));
        assert!(call("list_dir", serde_json::json!({"path": d})).contains("hello.txt"));
        assert!(call("read_file", serde_json::json!({"path": f})).contains("2  two"));
        assert!(call("search_files", serde_json::json!({"path": d, "pattern": "tw."})).contains("hello.txt:2:two"));
        assert!(call("run_command", serde_json::json!({"command": "cat hello.txt | wc -l", "cwd": d})).trim().ends_with('2'));
        assert!(call("run_command", serde_json::json!({"command": "exit 3", "cwd": d})).contains("exit code 3"));
        assert!(call("read_file", serde_json::json!({"path": "~/.ssh/id_ed25519"})).contains("secrets"));
        assert!(call("write_file", serde_json::json!({"path": dir.join(".env"), "content": "x"})).contains("secrets"));
        match ureq::post(&format!("{base}/mac/tool")).send_string("{}") {
            Err(ureq::Error::Status(403, _)) => {}
            other => panic!("no key should be refused, got {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore]
    fn notes_round_trip_through_the_proxy() {
        let (base, _shared) = proxy();
        let k = ("x-narwhal-key", "testkey");
        let json = |r: ureq::Response| -> serde_json::Value { serde_json::from_str(&r.into_string().unwrap()).unwrap() };
        let n = json(ureq::post(&format!("{base}/narwhal/notes")).set(k.0, k.1).set("Content-Type", "application/json")
            .send_string(r#"{"title": "Proxy test", "body": "lab3 192.168.1.15"}"#).unwrap());
        let id = n["id"].as_str().unwrap().to_string();
        let p = json(ureq::request("PATCH", &format!("{base}/narwhal/notes/{id}")).set(k.0, k.1).set("Content-Type", "application/json")
            .send_string(r#"{"enabled": false}"#).unwrap());
        assert_eq!(p["enabled"], false);
        let listing = json(ureq::get(&format!("{base}/narwhal/notes")).set(k.0, k.1).call().unwrap());
        assert!(listing["notes"].as_array().unwrap().iter().any(|x| x["id"] == id.as_str()));
        ureq::delete(&format!("{base}/narwhal/notes/{id}")).set(k.0, k.1).call().unwrap();
        let listing = json(ureq::get(&format!("{base}/narwhal/notes")).set(k.0, k.1).call().unwrap());
        assert!(!listing["notes"].as_array().unwrap().iter().any(|x| x["id"] == id.as_str()));
    }

    #[test]
    #[ignore]
    fn streams_a_reply_as_it_comes() {
        let (base, _shared) = proxy();
        let k = ("x-narwhal-key", "testkey");
        let s: serde_json::Value = ureq::post(&format!("{base}/narwhal/sessions"))
            .set(k.0, k.1).send_string("{}").unwrap().into_string().map(|s| serde_json::from_str(&s).unwrap()).unwrap();
        let id = s["id"].as_str().unwrap().to_string();
        let sent: serde_json::Value = ureq::post(&format!("{base}/narwhal/sessions/{id}/messages"))
            .set(k.0, k.1).set("Content-Type", "application/json")
            .send_string(r#"{"text": "nmap the lab subnet"}"#).unwrap().into_string().map(|s| serde_json::from_str(&s).unwrap()).unwrap();
        assert_eq!(sent["model"], "narwhal");
        let started = Instant::now();
        let r = ureq::get(&format!("{base}/narwhal/sessions/{id}/follow?after=0")).set(k.0, k.1).call().unwrap();
        let mut first_text = None;
        let mut done = None;
        for line in BufReader::new(r.into_reader()).lines() {
            let ev: serde_json::Value = serde_json::from_str(&line.unwrap()).unwrap();
            match ev["type"].as_str().unwrap() {
                "text" if first_text.is_none() => first_text = Some(started.elapsed()),
                "done" => {
                    done = Some((started.elapsed(), ev));
                    break;
                }
                _ => {}
            }
        }
        let (at, ev) = done.expect("reply finished");
        let first = first_text.expect("text arrived");
        assert!(at - first > Duration::from_millis(300), "events were buffered: {first:?} vs {at:?}");
        assert_eq!(ev["turn"]["model"], "narwhal");
        assert_eq!(ev["tok_s"], 26.5);
    }
}
