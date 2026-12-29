//! A small hand-written repository and the means to run lexis on it.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

/// Contexts of a car garage: directory, nouns, verbs.
pub const GARAGE: &[(&str, [&str; 6], [&str; 3])] = &[
    ("repairs", ["gearbox", "brake", "mechanic", "bolt", "rust", "leakage"], ["tighten", "weld", "polish"]),
    ("parking", ["parking", "driveway", "visitor", "fence", "meadow", "lantern"], ["occupy", "vacate", "reserve"]),
    ("invoicing", ["invoice", "discount", "receipt", "debt", "cheque", "refund"], ["charge", "settle", "forgive"]),
];

pub fn lexis(args: &[&str]) -> (String, String, bool) {
    let out = Command::new(env!("CARGO_BIN_EXE_lexis")).args(args).output().expect("run lexis");
    (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap(), out.status.success())
}

pub fn ok(args: &[&str]) -> String {
    let (stdout, stderr, fine) = lexis(args);
    assert!(fine, "lexis {args:?}: {stderr}");
    stdout
}

pub fn scratch(name: &str) -> PathBuf {
    // Tests run side by side, and some ask for the same name.
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("lexis-{}-{n}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Write the garage under `dir/src`. `elsewhere` may give a file (named like
/// `repairs/gearbox_1.py`) another place.
pub fn garage(dir: &Path, elsewhere: impl Fn(&str) -> Option<String>) {
    for (context, nouns, verbs) in GARAGE {
        for n in 0..7 {
            let noun = |k: usize| nouns[(n + k) % 6];
            let verb = |k: usize| verbs[(n + k) % 3];
            let text: String = (0..3)
                .map(|k| {
                    let (a, b, c) = (noun(k), noun(k + 1), noun(k + 3));
                    format!("def {}_{a}({a}, {b}):\n    if not {a}.{c}: return\n    {}_{b}({b})\n", verb(k), verb(k + 1))
                })
                .collect();
            let name = format!("{context}/{}_{n}.py", noun(0));
            let place = dir.join("src").join(elsewhere(&name).unwrap_or(name));
            std::fs::create_dir_all(place.parent().unwrap()).unwrap();
            std::fs::write(place, text).unwrap();
        }
    }
}

pub fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() { stack.push(p) } else { out.push(p) }
        }
    }
    out.sort();
    out
}

/// Everything in a directory: names, contents and times of change.
pub fn tree(dir: &Path) -> Vec<(PathBuf, Vec<u8>, std::time::SystemTime)> {
    files(dir).into_iter().map(|p| (p.clone(), std::fs::read(&p).unwrap(), p.metadata().unwrap().modified().unwrap())).collect()
}

/// Make `at` a link to a file. False, with a note, where the system does not
/// let this user do so (Windows without developer mode).
pub fn link(at: &Path, to: &Path) -> bool {
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(to, at);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(to, at);
    // Only a missing privilege is an excuse.
    match made {
        Ok(()) => true,
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied || e.raw_os_error() == Some(1314) => {
            eprintln!("NOT TESTED HERE: file links need a privilege ({e})");
            false
        }
        Err(e) => panic!("linking {}: {e}", at.display()),
    }
}

/// Make `at` lead to a directory: a junction on Windows, which needs no
/// privilege, a symbolic link elsewhere.
pub fn junction(at: &Path, to: &Path) -> bool {
    #[cfg(unix)]
    std::os::unix::fs::symlink(to, at).unwrap();
    #[cfg(windows)]
    {
        let native = |p: &Path| p.to_str().unwrap().replace('/', "\\");
        let out = Command::new("cmd").args(["/C", "mklink", "/J", &native(at), &native(to)]).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
    true
}

/// Remove a link to a directory and leave the directory alone.
pub fn unlink(at: &Path) {
    #[cfg(unix)]
    std::fs::remove_file(at).unwrap();
    #[cfg(windows)]
    std::fs::remove_dir(at).unwrap();
}
