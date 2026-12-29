//! A page that is served to this computer alone and says when there is a newer
//! one, and the watch on a directory that makes it so.

use super::sources::admission::SourcePolicy;
use anyhow::{Context, Result};
use notify::{RecursiveMode, Watcher};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// Editors write a file in several goes, and tools many files at once.
const QUIET: Duration = Duration::from_millis(250);
/// A build that never pauses must not keep the page old forever.
const PATIENCE: usize = 8;
/// How often a silent line is checked for somebody still listening.
const PULSE: Duration = Duration::from_secs(10);
const LONGEST_LINE: u64 = 8192;

#[derive(Default)]
struct Shown {
    version: u64,
    page: String,
    facts: String,
}

/// What is shown now, and the wish to begin anew.
#[derive(Clone, Default)]
pub struct Board {
    shown: Arc<(Mutex<Shown>, Condvar)>,
    anew: Arc<Mutex<bool>>,
}

impl Board {
    pub fn show(&self, version: u64, page: String, facts: String) {
        *lock(&self.shown.0) = Shown { version, page, facts };
        self.shown.1.notify_all();
    }

    /// Whether somebody asked for a new session since this was last asked.
    pub fn asked_anew(&self) -> bool {
        std::mem::take(&mut *lock(&self.anew))
    }
}

/// A thread that died leaves nothing half done here.
fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Starts to answer and gives the address.
pub fn serve(port: u16, board: Board) -> Result<String> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).with_context(|| format!("cannot use port {port}; `--port 0` takes any that is free"))?;
    let port = listener.local_addr()?.port();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let board = board.clone();
            std::thread::spawn(move || answer(stream, port, &board));
        }
    });
    Ok(format!("http://127.0.0.1:{port}/"))
}

fn answer(mut stream: TcpStream, port: u16, board: &Board) -> std::io::Result<()> {
    stream.set_read_timeout(Some(PULSE))?;
    let mut lines = BufReader::new(stream.try_clone()?).take(LONGEST_LINE * 8).lines();
    let first = lines.next().transpose()?.unwrap_or_default();
    let mut head = vec![];
    for line in lines {
        let line = line?;
        if line.is_empty() {
            break;
        }
        head.push(line);
    }
    let header = |name: &str| head.iter().filter_map(|l| l.split_once(':')).find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.trim());
    // Another site can point its own name at this address; the name gives it away.
    let hosts = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    if !header("host").is_some_and(|h| hosts.iter().any(|k| k == h)) {
        return reply(&mut stream, "403 Forbidden", "text/plain", "only for this computer");
    }
    let mut asked = first.split(' ');
    let (way, target) = (asked.next().unwrap_or_default(), asked.next().unwrap_or_default());
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    match (way, path) {
        ("GET", "/") => {
            let page = lock(&board.shown.0).page.clone();
            reply(&mut stream, "200 OK", "text/html; charset=utf-8", &page)
        }
        ("GET", "/session") => {
            let facts = lock(&board.shown.0).facts.clone();
            reply(&mut stream, "200 OK", "application/json", &facts)
        }
        // Another site's page cannot send this header without being allowed to.
        ("POST", "/session") if header("x-lexis").is_some() => {
            *lock(&board.anew) = true;
            reply(&mut stream, "202 Accepted", "text/plain", "")
        }
        ("GET", "/events") => {
            let seen = query.strip_prefix("after=").and_then(|v| v.parse().ok()).unwrap_or(0);
            tell(stream, seen, board)
        }
        _ => reply(&mut stream, "404 Not Found", "text/plain", "not here"),
    }
}

fn reply(stream: &mut TcpStream, status: &str, kind: &str, body: &str) -> std::io::Result<()> {
    write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{body}", body.len())
}

/// Keeps the line open until there is something newer than `seen`.
fn tell(mut stream: TcpStream, seen: u64, board: &Board) -> std::io::Result<()> {
    write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: close\r\n\r\nretry: 1000\n\n")?;
    let (shown, news) = &*board.shown;
    loop {
        let (now, _) = news.wait_timeout_while(lock(shown), PULSE, |s| s.version == seen).unwrap_or_else(|e| e.into_inner());
        let version = now.version;
        drop(now);
        if version != seen {
            return write!(stream, "event: changed\ndata: {version}\n\n");
        }
        // Fails once nobody listens any more, which ends the thread.
        write!(stream, ": still here\n\n")?;
    }
}

/// Tells when something happens below a directory where lexis would look, or a
/// commit is made. What it was does not matter: whoever is told looks again.
pub struct Watch {
    told: Receiver<()>,
    _watcher: notify::RecommendedWatcher,
}

impl Watch {
    pub fn on(directory: &Path) -> Result<Watch> {
        let (tell, told) = channel();
        let root = std::fs::canonicalize(directory)?;
        let top = root.clone();
        let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            // What went wrong may have hidden a change.
            if event.map_or(true, |e| !e.kind.is_access() && (e.paths.is_empty() || e.paths.iter().any(|p| matters(p.strip_prefix(&top).unwrap_or(p))))) {
                let _ = tell.send(());
            }
        })?;
        watcher.watch(&root, RecursiveMode::Recursive).with_context(|| format!("cannot watch {}", directory.display()))?;
        Ok(Watch { told, _watcher: watcher })
    }

    /// Waits for something to happen and then for quiet, but at most `most`.
    pub fn wait(&self, most: Duration) -> bool {
        if self.told.recv_timeout(most).is_err() {
            return false;
        }
        for _ in 0..PATIENCE {
            std::thread::sleep(QUIET);
            if self.told.try_iter().count() == 0 {
                break;
            }
        }
        true
    }
}

/// A compiler writes thousands of files that nobody reads here.
fn matters(path: &Path) -> bool {
    if path.starts_with(".git") {
        return path == Path::new(".git/logs/HEAD");
    }
    if path.extension().is_some_and(|e| e == "info" || e == "lcov") {
        return true;
    }
    let policy = SourcePolicy { include_tests: false };
    path.parent().is_none_or(|d| d.components().all(|c| {
        let name = c.as_os_str().to_string_lossy();
        !name.starts_with('.') && policy.admits_dir(&name)
    }))
}

#[cfg(test)]
mod tests {
    use super::matters;
    use std::path::Path;

    #[test]
    fn what_tools_write_does_not_matter_and_a_commit_does() {
        for (path, does) in [("src/a.rs", true), ("a.ts", true), (".lexis.fitness", true), (".git/logs/HEAD", true),
            (".git/index", false), ("target/lcov.info", true), ("target/debug/x.rs", false), ("web/node_modules/a/b.js", false)] {
            assert_eq!(matters(Path::new(path)), does, "{path}");
        }
    }
}
