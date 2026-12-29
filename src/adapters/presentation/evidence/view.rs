//! Bounded looks at an evidence document. `lexis check --view … --json` and
//! the MCP tools return exactly these values.

use super::{Check, Context, Evidence};
use serde_json::{json, Value};

/// Items per list when nobody asks, and at most.
pub const USUAL: usize = 20;
pub const MOST: usize = 100;
/// Items in the lists inside a listed item.
const INNER: usize = 5;
/// Items in any list inside another (or the limit asked for, if that is more).
const NESTED: usize = 20;
/// Characters in any text, the mark for what was cut included.
const TEXT: usize = 400;
/// Bytes of an answer as compact JSON. Names and paths come from the scanned
/// source and can be any size, so this holds whatever the source says.
pub const BYTES: usize = 200_000;

/// A text as it may be repeated in an answer or an error.
pub fn short(text: &str) -> String {
    clipped(text, 120)
}

/// At most `most` characters; the last one shows that some are missing.
pub fn clipped(text: &str, most: usize) -> String {
    if text.chars().count() <= most { text.into() } else { text.chars().take(most - 1).chain(['…']).collect() }
}

/// How much of an answer to keep.
#[derive(Clone, Copy)]
struct Room {
    nested: usize,
    text: usize,
}

/// Cut what is too long, and say how often that happened.
fn bounded(mut v: Value, room: Room) -> Value {
    fn cut(v: &mut Value, depth: usize, room: Room, times: &mut usize) {
        match v {
            Value::String(s) if s.chars().count() > room.text => {
                *s = clipped(s, room.text);
                *times += 1;
            }
            Value::Array(list) => {
                // Lists at the top have pages, or a size that does not depend
                // on the source.
                let most = if depth > 1 { room.nested } else { MOST };
                if list.len() > most {
                    list.truncate(most);
                    *times += 1;
                }
                list.iter_mut().for_each(|x| cut(x, depth + 1, room, times));
            }
            Value::Object(o) => o.values_mut().for_each(|x| cut(x, depth + 1, room, times)),
            _ => {}
        }
    }
    let mut times = 0;
    cut(&mut v, 0, room, &mut times);
    v["shortened"] = json!(times);
    v
}

/// Build an answer that fits. When it is too large, build it with fewer
/// items, so that what it says about the rest stays true; when a single item
/// is too large, shorten what is in it.
fn fitting(mut page: Page, build: impl Fn(Page) -> Value) -> Value {
    let mut room = Room { nested: page.limit.max(NESTED), text: TEXT };
    loop {
        let v = bounded(build(page), room);
        if v.to_string().len() <= BYTES {
            return v;
        }
        if page.limit > 1 {
            page.limit /= 2;
            room.nested = page.limit.max(NESTED);
        } else if room.nested > 1 || room.text > 20 {
            room = Room { nested: (room.nested / 2).max(1), text: (room.text / 2).max(20) };
        } else {
            // Only a document that lexis did not write gets here.
            return json!({ "schema": v["schema"], "view": v["view"], "error": "too large to show", "shortened": v["shortened"] });
        }
    }
}

/// Which part of a list to show.
#[derive(Clone, Copy, Debug)]
pub struct Page {
    pub limit: usize,
    pub offset: usize,
}

impl Page {
    pub fn new(limit: Option<usize>, offset: Option<usize>) -> Self {
        Page { limit: limit.unwrap_or(USUAL).clamp(1, MOST), offset: offset.unwrap_or(0) }
    }

    /// The items on this page and how many come after it.
    fn cut<'a, T>(&self, items: &'a [T]) -> (&'a [T], usize) {
        let from = self.offset.min(items.len());
        let to = (from + self.limit).min(items.len());
        (&items[from..to], items.len() - to)
    }
}

fn head(e: &Evidence, view: &str) -> Value {
    json!({ "schema": e.schema, "version": e.version, "view": view, "name": e.name, "answer": e.verdict.answer })
}

fn with(mut base: Value, more: Value) -> Value {
    if let (Value::Object(base), Value::Object(more)) = (&mut base, more) {
        base.extend(more);
    }
    base
}

/// The verdict, the contexts and checks in one line each, and the limits.
pub fn overview(e: &Evidence, page: Page) -> Value {
    fitting(page, |page| build_overview(e, page))
}

fn build_overview(e: &Evidence, page: Page) -> Value {
    let first = Page { offset: 0, ..page };
    let (contexts, more_contexts) = first.cut(&e.contexts);
    let (checks, more_checks) = first.cut(&e.checks);
    let brief = |k: &Context| {
        json!({
            "id": k.id, "name": k.name, "kind": k.kind, "confidence": k.confidence, "files": k.files.len(),
            "does": k.responsibilities.iter().take(3).map(|r| r.duty.as_str()).collect::<Vec<_>>(),
            "mostly_in": k.directories.first().map(|d| d.directory.as_str()),
        })
    };
    let line = |k: &Check| json!({ "id": k.id, "level": k.level, "priority": k.priority, "confidence": k.confidence, "claim": k.claim });
    with(head(e, "overview"), json!({
        "verdict": e.verdict,
        "reading": e.reading,
        "vocabulary": e.vocabulary,
        "layout": e.layout,
        "contexts": contexts.iter().map(brief).collect::<Vec<_>>(),
        "more_contexts": more_contexts,
        "checks": checks.iter().map(line).collect::<Vec<_>>(),
        "more_checks": more_checks,
        "ungrouped": e.ungrouped.len(),
        "limits": e.limits,
    }))
}

/// Candidate contexts with their evidence; long lists inside are cut.
pub fn contexts(e: &Evidence, page: Page) -> Value {
    fitting(page, |page| build_contexts(e, page))
}

fn build_contexts(e: &Evidence, page: Page) -> Value {
    let (contexts, more) = page.cut(&e.contexts);
    let shown = |k: &Context| {
        let mut v = json!(k);
        let lists = v.as_object_mut().expect("a context is an object").iter_mut();
        lists.filter_map(|(name, x)| Some((name, x.as_array_mut()?))).filter(|(name, _)| *name != "counterevidence").for_each(|(_, x)| x.truncate(INNER));
        v["files"] = json!(k.files.iter().take(INNER).map(|f| f.path.as_str()).collect::<Vec<_>>());
        v["file_count"] = json!(k.files.len());
        v
    };
    with(head(e, "contexts"), json!({ "verdict": e.verdict, "contexts": contexts.iter().map(shown).collect::<Vec<_>>(), "more": more }))
}

/// Checks in full.
pub fn mismatches(e: &Evidence, page: Page) -> Value {
    fitting(page, |page| {
        let (checks, more) = page.cut(&e.checks);
        with(head(e, "mismatches"), json!({ "layout": e.layout, "checks": checks, "more": more }))
    })
}

/// Everything about one context (`C2`), one check or one file.
pub fn detail(e: &Evidence, id: &str, page: Page) -> Result<Value, String> {
    let head = || head(e, "detail");
    let first = |page: Page| Page { offset: 0, ..page };
    if let Some(k) = e.contexts.iter().find(|k| k.id == id) {
        let about: Vec<&str> = e.checks.iter().filter(|c| c.contexts.iter().any(|x| x == id)).map(|c| c.id.as_str()).collect();
        return Ok(fitting(page, |page| {
            let (files, more) = page.cut(&k.files);
            let (checks, more_checks) = first(page).cut(&about);
            let mut context = json!(k);
            context["files"] = json!(files);
            with(head(), json!({ "context": context, "file_count": k.files.len(), "more": more, "checks": checks, "more_checks": more_checks }))
        }));
    }
    if let Some(k) = e.checks.iter().find(|k| k.id == id) {
        return Ok(fitting(page, |_| with(head(), json!({ "check": k }))));
    }
    let path = id.replace('\\', "/");
    let path = path.strip_prefix("./").unwrap_or(&path);
    let context = e.contexts.iter().find_map(|k| k.files.iter().find(|f| f.path == path).map(|f| (k, f)));
    let checks: Vec<&Check> = e.checks.iter().filter(|c| c.subject.iter().any(|s| s == path || s.trim_end_matches('/') == path)).collect();
    if context.is_none() && checks.is_empty() && !e.ungrouped.iter().any(|p| p == path) {
        return Err(format!("no context, check or grouped file called {:?}; the overview lists the ids", short(id)));
    }
    Ok(fitting(page, |page| {
        let (checks, more_checks) = first(page).cut(&checks);
        with(head(), json!({
            "path": path,
            "context": context.map(|(k, f)| json!({ "id": k.id, "name": k.name, "settled": f.settled })),
            "checks": checks,
            "more_checks": more_checks,
        }))
    }))
}

/// Differences between two documents, with every list cut to the limit.
pub fn changes(c: &super::compare::Changes, page: Page) -> Value {
    fitting(page, |page| build_changes(c, page))
}

/// These hold a value before and one after; they are not lists.
const PAIRS: &[&str] = &["answer", "agreement_with_layout"];

fn build_changes(c: &super::compare::Changes, page: Page) -> Value {
    let mut v = json!(c);
    let mut more = serde_json::Map::new();
    for (name, x) in v.as_object_mut().expect("changes are an object").iter_mut().filter(|(name, _)| !PAIRS.contains(&name.as_str())) {
        if let Some(list) = x.as_array_mut() {
            if list.len() > page.limit {
                more.insert(name.clone(), json!(list.len() - page.limit));
                list.truncate(page.limit);
            }
        }
    }
    v["more"] = Value::Object(more);
    v
}
