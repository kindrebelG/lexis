//! Paths as text: `/`-separated and relative to the collection.

pub fn directory(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |x| x.0)
}

pub fn file_name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |x| x.1)
}

/// The directories above a path, the closest first, `""` last.
pub fn ancestors(path: &str) -> impl Iterator<Item = &str> {
    let mut next = Some(directory(path));
    std::iter::from_fn(move || {
        let here = next?;
        next = (!here.is_empty()).then(|| directory(here));
        Some(here)
    })
}

/// `place` seen from `base`, with `.` and `..` worked out.
pub fn joined(base: &str, place: &str) -> String {
    let mut out: Vec<&str> = vec![];
    for part in base.split('/').chain(place.split('/')) {
        match part {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            p => out.push(p),
        }
    }
    out.join("/")
}

/// Is `path` this directory or below it?
pub fn holds(directory: &str, path: &str) -> bool {
    directory.is_empty() || path == directory || path.strip_prefix(directory).is_some_and(|r| r.starts_with('/'))
}

/// The deepest directory above both.
pub fn shared<'a>(a: &'a str, b: &str) -> &'a str {
    ancestors(a).find(|d| holds(d, b)).unwrap_or("")
}

/// How many directories two files have in common, from the top.
pub fn in_common(a: &str, b: &str) -> usize {
    directory(a).split('/').zip(directory(b).split('/')).take_while(|(a, b)| a == b).count()
}

/// What others call a document: its name, or, for one that stands for its
/// directory, that of the directory.
pub fn called(path: &str) -> &str {
    let own = file_name(path).split('.').next().unwrap_or("");
    if !["index", "mod", "lib", "main", "__init__"].contains(&own) {
        return own;
    }
    match file_name(directory(path)) {
        "src" => file_name(directory(directory(path))),
        place => place,
    }
}
