//! Identifier splitting: `getS3BucketURL` -> `get`, `S3`, `Bucket`, `URL`.
//! Digits stay attached to the letters before them so that `s3`, `sha256`
//! and `utf8` survive; the classifier decides whether to peel them off.

/// Push the sub-words of `ident` (original case) into `out`.
pub fn split_ident<'a>(ident: &'a str, out: &mut Vec<&'a str>) {
    for part in ident.split(['_', '$']) {
        if part.is_empty() {
            continue;
        }
        let b = part.as_bytes();
        let mut start = 0;
        for k in 1..b.len() {
            let prev = b[k - 1];
            let c = b[k];
            let next = b.get(k + 1).copied();
            let lower_to_upper = (prev.is_ascii_lowercase() || prev.is_ascii_digit()) && c.is_ascii_uppercase();
            let acronym_end = prev.is_ascii_uppercase()
                && c.is_ascii_uppercase()
                && next.is_some_and(|n| n.is_ascii_lowercase());
            if lower_to_upper || acronym_end {
                out.push(&part[start..k]);
                start = k;
            }
        }
        out.push(&part[start..]);
    }
}

/// The words of a name or a path, lowercase and singular.
pub fn parts(name: &str) -> Vec<String> {
    let mut parts = vec![];
    // Paths too: `user-store.ts`.
    name.split(|c: char| !c.is_alphanumeric() && c != '_' && c != '$').for_each(|n| split_ident(n, &mut parts));
    parts.iter().filter(|p| !p.is_empty()).map(|p| singular(&p.to_ascii_lowercase()).into_owned()).collect()
}

/// Split a lowercase word into its alphabetic runs (`render3d` -> `render`, `d`).
pub fn alpha_runs(word: &str) -> impl Iterator<Item = &str> {
    word.split(|c: char| c.is_ascii_digit()).filter(|s| !s.is_empty())
}

/// Light, deterministic plural folding. Deliberately conservative: it only
/// needs to merge `users`/`user` and `categories`/`category`, not be a stemmer.
pub fn singular(w: &str) -> std::borrow::Cow<'_, str> {
    use std::borrow::Cow;
    let n = w.len();
    if n <= 3 {
        return Cow::Borrowed(w);
    }
    const IRREGULAR: &[(&str, &str)] = &[
        ("indices", "index"), ("vertices", "vertex"), ("matrices", "matrix"), ("children", "child"),
        ("people", "person"), ("criteria", "criterion"), ("analyses", "analysis"), ("aliases", "alias"),
        ("statuses", "status"), ("buses", "bus"), ("caches", "cache"), ("niches", "niche"),
    ];
    if let Some((_, s)) = IRREGULAR.iter().find(|(p, _)| *p == w) {
        return Cow::Borrowed(s);
    }
    if let Some(stem) = w.strip_suffix("ies") {
        if n > 4 {
            return Cow::Owned(format!("{stem}y"));
        }
    }
    for suf in ["sses", "shes", "ches", "xes", "zzes"] {
        if w.ends_with(suf) {
            return Cow::Borrowed(&w[..n - 2]);
        }
    }
    const KEEP: &[&str] = &[
        "chaos", "kudos", "cosmos", "pathos", "macos", "ios", "canvas", "alias", "atlas", "bias", "pandas",
        "christmas", "texas", "vegas", "whereas", "redis", "has", "was", "does", "its", "this", "yes",
    ];
    if w.ends_with('s') && !w.ends_with("ss") && !w.ends_with("us") && !w.ends_with("is") && !KEEP.contains(&w) {
        return Cow::Borrowed(&w[..n - 1]);
    }
    Cow::Borrowed(w)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(i: &str) -> Vec<&str> {
        let mut v = vec![];
        split_ident(i, &mut v);
        v
    }

    #[test]
    fn splits() {
        assert_eq!(s("getS3BucketURL"), ["get", "S3", "Bucket", "URL"]);
        assert_eq!(s("HTTPServer"), ["HTTP", "Server"]);
        assert_eq!(s("user_account_id"), ["user", "account", "id"]);
        assert_eq!(s("parseJSON2"), ["parse", "JSON2"]);
        assert_eq!(s("userID"), ["user", "ID"]);
        assert_eq!(s("__init__"), ["init"]);
    }

    #[test]
    fn singulars() {
        assert_eq!(singular("users"), "user");
        assert_eq!(singular("categories"), "category");
        assert_eq!(singular("addresses"), "address");
        assert_eq!(singular("status"), "status");
        assert_eq!(singular("class"), "class");
        assert_eq!(singular("batches"), "batch");
        assert_eq!(singular("scenarios"), "scenario");
        assert_eq!(singular("canvas"), "canvas");
        assert!(verb_bases("created").contains(&"create".to_string()));
        assert!(verb_bases("loading").contains(&"load".to_string()));
        assert!(verb_bases("stopped").contains(&"stop".to_string()));
    }
}

/// Base-form candidates for an inflected verb (`created` -> `create`,
/// `loading` -> `load`, `stopped` -> `stop`). Used only to look words up in
/// the dictionary; unknown words keep their surface form.
pub fn verb_bases(w: &str) -> Vec<String> {
    let mut out = Vec::new();
    let n = w.len();
    if n < 5 {
        return out;
    }
    let mut push_stem = |stem: &str| {
        out.push(stem.to_string());
        out.push(format!("{stem}e"));
        let b = stem.as_bytes();
        if b.len() >= 2 && b[b.len() - 1] == b[b.len() - 2] {
            out.push(stem[..stem.len() - 1].to_string());
        }
    };
    if let Some(stem) = w.strip_suffix("ied") {
        out.push(format!("{stem}y"));
    } else if let Some(stem) = w.strip_suffix("ed") {
        push_stem(stem);
    } else if let Some(stem) = w.strip_suffix("ing") {
        push_stem(stem);
    }
    out
}
