//! Narwhal's coding agent: DeepSeek Harness (`dsh web`) on this Mac, set up
//! in ~/.narwhal/code to use KAT-Coder on lab3. The app starts it the first
//! time you open Code, shows it beside the chat, and stops it when Narwhal
//! locks or quits. Its sessions stay in ~/.narwhal/code/home.

use std::{
    fs::{self, OpenOptions},
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, TcpStream},
    os::unix::process::CommandExt,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

use tao::event_loop::EventLoopProxy;

use crate::UserEvent;

/// llama-swap on lab3, which the agent talks to directly over the LAN.
const LAB3: &str = "192.168.1.15:8080";
const NODE_BIN: &str = "/opt/homebrew/opt/node@24/bin";

pub type Server = Arc<Mutex<Option<Child>>>;

pub fn dir() -> PathBuf {
    crate::dir().join("code")
}

fn log_line(msg: &str) {
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(dir().join("app.log")) {
        let _ = writeln!(f, "{msg}");
    }
}

/// Stop the agent and everything it spawned (it runs in its own process group).
pub fn stop(server: &Server) {
    if let Some(mut child) = server.lock().unwrap().take() {
        let pgid = child.id() as i32;
        unsafe {
            libc::kill(-pgid, libc::SIGTERM);
        }
        for _ in 0..30 {
            if let Ok(Some(_)) = child.try_wait() {
                return;
            }
            thread::sleep(Duration::from_millis(100));
        }
        unsafe {
            libc::kill(-pgid, libc::SIGKILL);
        }
        let _ = child.wait();
        log_line("--- stopped dsh web");
    }
}

fn lab3_reachable() -> bool {
    let addr: SocketAddr = LAB3.parse().unwrap();
    TcpStream::connect_timeout(&addr, Duration::from_secs(3)).is_ok()
}

/// Start `dsh web` and report its tokenised URL (or why it couldn't start)
/// back to the window, tagged with `run` so a stale start is ignored.
pub fn start(proxy: EventLoopProxy<UserEvent>, server: Server, run: u64) {
    thread::spawn(move || {
        let send = |e| {
            let _ = proxy.send_event(e);
        };
        let fail = |title: &str, detail: String| {
            let _ = proxy.send_event(UserEvent::CodeFailed(run, title.into(), detail));
        };
        let code = dir();
        let dsh = code.join("app/node_modules/.bin/dsh");
        let key = match fs::read_to_string(code.join("lab3.key")) {
            Ok(k) if !k.trim().is_empty() => k.trim().to_string(),
            _ => return fail("The coding agent isn't set up", "There's no ~/.narwhal/code/lab3.key. Run macos/install.sh.".into()),
        };
        if !dsh.exists() {
            return fail("The coding agent isn't set up", "DeepSeek Harness is missing from ~/.narwhal/code/app.".into());
        }
        if !lab3_reachable() {
            return fail(
                "Can't reach lab3",
                format!(
                    "The coding agent talks to lab3 at {LAB3} over the home network, and nothing answered. \
                     Check that this Mac is on the home network (or Tailscale), then try again."
                ),
            );
        }

        let path = format!(
            "{NODE_BIN}:{}:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin",
            crate::home().join(".local/bin").display()
        );
        // dsh runs under a tiny sh supervisor in its own process group: if
        // the app dies without cleaning up (force quit, crash), the
        // supervisor notices within ~2 s and takes the whole group down.
        const SUPERVISOR: &str = r#"app=$1; shift
"$@" & srv=$!
stop() { trap '' TERM INT HUP; kill -TERM 0 2>/dev/null; exit 143; }
trap stop TERM INT HUP
while kill -0 "$app" 2>/dev/null && kill -0 "$srv" 2>/dev/null; do sleep 2; done
kill -0 "$app" 2>/dev/null || stop
wait "$srv"; exit $?"#;
        let child = Command::new("/bin/sh")
            .arg("-c")
            .arg(SUPERVISOR)
            .arg("narwhal-code")
            .arg(std::process::id().to_string())
            .arg(&dsh)
            .args(["--profile", "web", "--no-open", "--port", "0"])
            .current_dir(crate::home())
            .env("PATH", path)
            .env("DSH_HOME", code.join("home"))
            .env("DSH_TELEMETRY_MODE", "DISABLED")
            .env("NARWHAL_LAB3_KEY", key)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn();
        let mut child = match child {
            Ok(c) => c,
            Err(e) => return fail("The coding agent didn't start", format!("Couldn't run DeepSeek Harness: {e}")),
        };
        log_line(&format!("--- started dsh web (pid {})", child.id()));
        let stdout = child.stdout.take().unwrap();
        let stderr = child.stderr.take().unwrap();
        *server.lock().unwrap() = Some(child);

        thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                log_line(&format!("[err] {line}"));
            }
        });
        let mut announced = false;
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            log_line(&line);
            if !announced {
                if let Some(i) = line.find("http://127.0.0.1:") {
                    let url = line[i..].split_whitespace().next().unwrap_or("").to_string();
                    announced = true;
                    send(UserEvent::CodeReady(run, url));
                }
            }
        }
        // stdout closed: the agent has exited (or was stopped).
        let status = server.lock().unwrap().take().and_then(|mut c| c.wait().ok()).map(|s| s.to_string());
        if let Some(status) = status {
            log_line(&format!("--- dsh web exited: {status}"));
            send(UserEvent::CodeExited(run, status));
        }
    });
}
