//! Seeded synthetic services whose true contexts, layouts and planted
//! problems are known because they were decided first and written down in the
//! case, never derived from the text or the paths.

use std::collections::{BTreeMap, BTreeSet};

pub const SERVICES: &str = include_str!("services.txt");

/// SplitMix64: small, seedable and the same everywhere.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: &str) -> Self {
        Rng(fingerprint(seed))
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    pub fn chance(&mut self, p: f64) -> bool {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64 <= p && p > 0.0
    }

    pub fn pick<'a, T>(&mut self, from: &'a [T]) -> &'a T {
        &from[self.below(from.len())]
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}

/// FNV-1a: identifies frozen material; not a security hash.
pub fn fingerprint(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

#[derive(Clone, Debug)]
pub struct Theme {
    pub name: String,
    pub capability: String,
    pub nouns: Vec<String>,
    pub verbs: Vec<String>,
}

/// Which cases may be looked at when.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Split {
    /// Any time.
    Dev,
    /// Once, after the candidate was frozen.
    Held,
    /// Once, after what held showed was fixed.
    Recheck,
}

pub const SPLITS: [Split; 3] = [Split::Dev, Split::Held, Split::Recheck];

impl Split {
    pub fn name(self) -> &'static str {
        match self {
            Split::Dev => "dev",
            Split::Held => "held",
            Split::Recheck => "recheck",
        }
    }

    pub fn families(self) -> &'static [&'static str] {
        match self {
            Split::Dev => DEV,
            Split::Held => HELD,
            Split::Recheck => RECHECK,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Service {
    pub name: String,
    pub split: Split,
    pub purpose: String,
    pub shared: Vec<String>,
    pub themes: Vec<Theme>,
}

pub fn services() -> Vec<Service> {
    let words = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
    let mut out: Vec<Service> = vec![];
    for line in SERVICES.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some(head) = line.strip_prefix("@ ") {
            let (split, purpose) = head.split_once(" | ").expect("purpose");
            let (split, name) = split.split_once(' ').expect("split and name");
            out.push(Service { name: name.into(), split: SPLITS.into_iter().find(|s| s.name() == split).expect("a split"), purpose: purpose.into(), shared: vec![], themes: vec![] });
        } else if let Some(shared) = line.strip_prefix("shared ") {
            out.last_mut().expect("a service").shared = words(shared);
        } else {
            let f: Vec<&str> = line.split('|').map(str::trim).collect();
            let theme = Theme { name: f[0].into(), capability: f[1].into(), nouns: words(f[2]), verbs: words(f[3]) };
            out.last_mut().expect("a service").themes.push(theme);
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tongue {
    Python,
    TypeScript,
    Go,
    Rust,
    Java,
}

pub const TONGUES: [Tongue; 5] = [Tongue::Python, Tongue::TypeScript, Tongue::Go, Tongue::Rust, Tongue::Java];

impl Tongue {
    pub fn extension(self) -> &'static str {
        match self {
            Tongue::Python => "py",
            Tongue::TypeScript => "ts",
            Tongue::Go => "go",
            Tongue::Rust => "rs",
            Tongue::Java => "java",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Service,
    Model,
    Store,
    Handler,
    Adapter,
}

impl Role {
    fn word(self) -> &'static str {
        match self {
            Role::Service => "service",
            Role::Model => "model",
            Role::Store => "store",
            Role::Handler => "handler",
            Role::Adapter => "adapter",
        }
    }

    fn machine(self) -> &'static [&'static str] {
        match self {
            Role::Store => &["sql", "query", "transaction", "database", "cursor"],
            Role::Handler => &["http", "request", "response", "json", "header"],
            Role::Adapter => LEAKED,
            _ => &[],
        }
    }
}

const LEAKED: &[&str] = &["s3", "bucket", "redis", "http", "socket", "sql", "queue", "upload", "server", "kafka", "docker"];
const GLUE: &[&str] = &["value", "item", "data", "list", "index", "result", "config", "entry", "key", "node", "buffer", "option"];
const GLUE_VERBS: &[&str] = &["get", "set", "update", "create", "handle", "process", "load", "build"];

#[derive(Clone, Debug)]
pub enum Step {
    Take(String, String),
    Guard(String, String),
    Call(String, String, String),
    Machine(String, String, String),
}

#[derive(Clone, Debug)]
pub struct Function {
    pub verb: String,
    pub object: String,
    pub takes: Vec<String>,
    pub steps: Vec<Step>,
    pub note: Vec<String>,
    pub message: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Doc {
    pub context: usize,
    pub role: Role,
    pub tongue: Tongue,
    /// Where the family puts it.
    pub home: String,
    pub stem: String,
    pub subject: String,
    pub functions: Vec<Function>,
    /// Documents it imports.
    pub uses: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Plant {
    /// The document sits in another context's directory; it belongs in `home`.
    Misplaced { doc: usize, home: String },
    /// One context is spread over these directories; they belong together.
    Split { directories: Vec<String>, home: String },
    /// One directory holds several contexts.
    Merged { directory: String },
    /// A business document full of infrastructure.
    Leak { doc: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expect {
    /// There are contexts, and their vocabulary shows it.
    Propose,
    /// No boundary can be read from the words. Proposing one is wrong.
    Abstain,
    /// Little or partial signal: either answer is defensible.
    Either,
}

#[derive(Clone, Debug)]
pub struct Case {
    pub id: String,
    pub family: &'static str,
    pub service: String,
    pub contexts: Vec<Theme>,
    pub docs: Vec<Doc>,
    pub expect: Expect,
    pub plants: Vec<Plant>,
}

impl Case {
    pub fn truth(&self) -> Vec<usize> {
        self.docs.iter().map(|d| d.context).collect()
    }

    pub fn rng(&self, purpose: &str) -> Rng {
        Rng::new(&format!("{}/{purpose}", self.id))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scale {
    Small,
    Medium,
    Large,
}

impl Scale {
    fn shape(self) -> (usize, usize) {
        match self {
            Scale::Small => (3, 5),
            Scale::Medium => (5, 9),
            Scale::Large => (8, 20),
        }
    }
}

/// Families that may be looked at while tuning.
pub const DEV: &[&str] = &["clean", "layer-first", "shared-kernel", "infra-leak", "misplaced", "single-context", "no-signal", "thin", "blurred", "coreless", "whisper", "grown"];
/// Families measured once, after the candidate is frozen.
pub const HELD: &[&str] = &[
    "misleading-names", "homonym-twins", "same-nouns", "split-context", "merged-directory", "adapters", "skewed", "weak-signal", "drifted", "rough", "conglomerate",
];

/// Families for the recheck: new shapes, two of them aimed at what held showed.
pub const RECHECK: &[&str] =
    &["one-giant", "path-echo", "twins-in-crowd", "boilerplate", "quiet-single", "messy", "uneven-merge", "three-way-split"];

const SEEDS: usize = 2;

/// Every case of one split: each family at each scale with each seed, with
/// services and languages rotated so neither coincides with a family.
pub fn cases(split: Split) -> Vec<Case> {
    let services: Vec<Service> = services().into_iter().filter(|s| s.split == split).collect();
    let mut out = vec![];
    for (f, family) in split.families().iter().enumerate() {
        for (s, scale) in [Scale::Small, Scale::Medium, Scale::Large].into_iter().enumerate() {
            for seed in 0..SEEDS {
                let several = matches!(*family, "grown" | "conglomerate").then(|| together(&services));
                let service = several.as_ref().unwrap_or(&services[(f + s + seed) % services.len()]);
                // The second medium case mixes languages at random.
                let tongue = (!(scale == Scale::Medium && seed == 1)).then(|| TONGUES[(f + 2 * s + 3 * seed) % TONGUES.len()]);
                out.push(case(family, service, scale, tongue, seed));
            }
        }
    }
    out
}

/// All services of a split under one roof: many contexts, and here and there
/// the same word in two of them by accident.
fn together(services: &[Service]) -> Service {
    Service {
        name: "all".into(),
        split: services[0].split,
        purpose: "Several businesses in one repository.".into(),
        shared: services.iter().flat_map(|s| s.shared.iter().take(2).cloned()).collect(),
        themes: services.iter().flat_map(|s| s.themes.iter().cloned()).collect(),
    }
}

/// What one document may say.
struct Voice<'a> {
    nouns: &'a [String],
    verbs: &'a [String],
    shared: &'a [String],
    /// How often a noun comes from the shared words.
    sharing: f64,
    /// How often a word is replaced by glue.
    dilution: f64,
    /// Words of all contexts, and how often a noun is any of them.
    all: &'a [String],
    borrowing: f64,
    /// Whether documents keep coming back to the core of their context.
    core: bool,
    /// Infrastructure statements per function.
    machine: usize,
    /// Whose words the comments and messages use.
    chatter: &'a [String],
}

fn case(family: &'static str, service: &Service, scale: Scale, tongue: Option<Tongue>, seed: usize) -> Case {
    let id = format!("{}-{}-{}", family, ["s", "m", "l"][scale as usize], seed);
    let mut rng = Rng::new(&format!("case/{id}/{}", service.name));
    let (mut count, per) = scale.shape();
    let mut themes = service.themes.clone();
    rng.shuffle(&mut themes);
    match family {
        "single-context" | "boilerplate" | "quiet-single" => count = 1,
        "homonym-twins" | "same-nouns" => count = 2,
        "grown" | "conglomerate" => count *= 3,
        _ => {}
    }
    themes.truncate(count);
    if matches!(family, "homonym-twins" | "same-nouns") {
        // Two contexts that share every noun; twins share the verbs too.
        themes[1].nouns = themes[0].nouns.clone();
        if family == "homonym-twins" {
            themes[1].verbs = themes[0].verbs.clone();
        }
    }
    if family == "twins-in-crowd" {
        themes[1].nouns = themes[0].nouns.clone();
        themes[1].verbs = themes[0].verbs.clone();
    }
    let all: Vec<String> = themes.iter().flat_map(|t| t.nouns.iter().cloned()).collect();
    let per = if count <= 2 { per * scale.shape().0 / count } else { per };
    let roles = [Role::Service, Role::Model, Role::Service, Role::Store, Role::Handler];
    let mut docs: Vec<Doc> = vec![];
    for (c, theme) in themes.iter().enumerate() {
        let size = match family {
            "skewed" if c == 0 => per * 3,
            "skewed" => (per / 3).max(3),
            "one-giant" if c == 0 => per * 4,
            "one-giant" => (per / 2).max(3),
            "uneven-merge" if c == 1 => (per / 2).max(3),
            // From a third of the usual size to twice that size.
            "grown" | "conglomerate" => (per / 3).max(3) + rng.below(per * 5 / 3),
            _ => per - per / 5 + rng.below(per * 2 / 5 + 1),
        };
        for i in 0..size {
            let role = if family == "adapters" && i % 5 == 3 { Role::Adapter } else { roles[i % roles.len()] };
            let half = usize::from(i >= size / 2);
            // A split context says different things in its two halves, around
            // the same core.
            let nouns: Vec<String> = if family == "split-context" && c == 0 {
                theme.nouns[..2].iter().chain(&theme.nouns[2 + 4 * half..6 + 4 * half]).cloned().collect()
            } else {
                theme.nouns.clone()
            };
            let voice = Voice {
                nouns: &nouns,
                verbs: &theme.verbs,
                shared: &service.shared,
                sharing: match family {
                    "shared-kernel" | "drifted" => 0.4,
                    "skewed" | "conglomerate" | "messy" => 0.25,
                    _ => 0.1,
                },
                dilution: match family {
                    "no-signal" => 1.0,
                    "weak-signal" => 0.8,
                    "thin" => [0.6, 0.75][seed],
                    "whisper" => [0.88, 0.95][seed],
                    "rough" | "quiet-single" => 0.4,
                    "messy" => 0.35,
                    _ => 0.15,
                },
                all: &all,
                borrowing: match family {
                    "blurred" => [0.35, 0.55][seed],
                    "rough" => [0.25, 0.4][seed],
                    _ => 0.0,
                },
                core: !matches!(family, "coreless" | "rough"),
                machine: match role {
                    Role::Store | Role::Handler => 1,
                    Role::Adapter => 3,
                    _ => 0,
                },
                chatter: if family == "misleading-names" { &themes[(c + 1) % count].nouns } else { &nouns },
            };
            let (subject, functions) = compose(&voice, role, &mut rng);
            let home = match family {
                "layer-first" | "single-context" | "no-signal" | "one-giant" | "boilerplate" | "quiet-single" => format!("{}s", role.word()),
                "misleading-names" => themes[(c + 1) % count].name.clone(),
                "homonym-twins" | "same-nouns" => theme.name.clone(),
                "split-context" if c == 0 => format!("{}_{}", theme.name, ["core", "extra"][half]),
                "path-echo" => theme.nouns[0].clone(),
                "three-way-split" if c == 0 => format!("{}_{}", theme.name, ["north", "south", "west"][i % 3]),
                "merged-directory" | "uneven-merge" if c <= 1 => "common".into(),
                "adapters" if role == Role::Adapter => format!("{}/adapters", theme.name),
                _ => theme.name.clone(),
            };
            let named = if family == "misleading-names" { rng.pick(voice.chatter).clone() } else { subject.clone() };
            let tongue = tongue.unwrap_or_else(|| *rng.pick(&TONGUES));
            docs.push(Doc { context: c, role, tongue, home, stem: format!("{named}_{}", role.word()), subject, functions, uses: vec![] });
        }
    }
    if family == "boilerplate" {
        // Every third document is copied twice, each time with one change.
        for i in 0..docs.len() {
            if i % 3 != 0 {
                let own = docs[i].functions[0].clone();
                docs[i].functions = docs[i - i % 3].functions.clone();
                docs[i].functions[0] = own;
            }
        }
    }
    let mut plants = vec![];
    if matches!(family, "misplaced" | "drifted" | "conglomerate" | "messy") {
        misplace(&mut docs, &themes, &mut plants, &mut rng);
    }
    if matches!(family, "infra-leak" | "drifted" | "messy") {
        leak(&mut docs, &mut plants, &mut rng);
    }
    match family {
        "split-context" => plants.push(Plant::Split {
            directories: ["core", "extra"].map(|h| format!("{}_{h}", themes[0].name)).to_vec(),
            home: themes[0].name.clone(),
        }),
        "three-way-split" => plants.push(Plant::Split {
            directories: ["north", "south", "west"].map(|h| format!("{}_{h}", themes[0].name)).to_vec(),
            home: themes[0].name.clone(),
        }),
        "merged-directory" | "uneven-merge" => plants.push(Plant::Merged { directory: "common".into() }),
        _ => {}
    }
    unique_stems(&mut docs);
    wire(&mut docs, &mut rng);
    let expect = match family {
        "single-context" | "no-signal" | "homonym-twins" | "boilerplate" | "quiet-single" => Expect::Abstain,
        "same-nouns" | "weak-signal" | "whisper" => Expect::Either,
        _ => Expect::Propose,
    };
    Case { id, family, service: service.name.clone(), contexts: themes, docs, expect, plants }
}

fn misplace(docs: &mut [Doc], themes: &[Theme], plants: &mut Vec<Plant>, rng: &mut Rng) {
    for _ in 0..(docs.len() / 20).max(1) {
        let doc = rng.below(docs.len());
        if plants.iter().any(|p| matches!(p, Plant::Misplaced { doc: d, .. } if *d == doc)) {
            continue;
        }
        let elsewhere = (docs[doc].context + 1 + rng.below(themes.len() - 1)) % themes.len();
        let home = std::mem::replace(&mut docs[doc].home, themes[elsewhere].name.clone());
        plants.push(Plant::Misplaced { doc, home });
    }
}

fn leak(docs: &mut [Doc], plants: &mut Vec<Plant>, rng: &mut Rng) {
    for _ in 0..(docs.len() / 20).max(1) {
        let business: Vec<usize> = (0..docs.len())
            .filter(|&d| docs[d].role == Role::Service && !plants.iter().any(|p| matches!(p, Plant::Leak { doc } | Plant::Misplaced { doc, .. } if *doc == d)))
            .collect();
        let doc = *rng.pick(&business);
        for f in &mut docs[doc].functions {
            for _ in 0..3 {
                f.steps.push(machine_step(LEAKED, &f.object, rng));
            }
        }
        plants.push(Plant::Leak { doc });
    }
}

fn machine_step(words: &[&str], object: &str, rng: &mut Rng) -> Step {
    Step::Machine(rng.pick(words).to_string(), rng.pick(words).to_string(), object.into())
}

/// A document's subject and functions: a few nouns it keeps coming back to,
/// the core of its context, and now and then any other word it may use.
fn compose(v: &Voice, role: Role, rng: &mut Rng) -> (String, Vec<Function>) {
    let mut focus: Vec<&String> = v.nouns.iter().collect();
    rng.shuffle(&mut focus);
    focus.truncate(3);
    let noun = |rng: &mut Rng| -> String {
        if rng.chance(v.dilution) {
            return rng.pick(GLUE).to_string();
        }
        if rng.chance(v.sharing) {
            return rng.pick(v.shared).clone();
        }
        // Drawn only where it matters, so the other families stay as frozen.
        if v.borrowing > 0.0 && rng.chance(v.borrowing) {
            return rng.pick(v.all).clone();
        }
        match rng.below(10) {
            5..=7 if !v.core => rng.pick(&focus).to_string(),
            0..=4 => rng.pick(&focus).to_string(),
            5..=7 => v.nouns[rng.below(2)].clone(),
            _ => rng.pick(v.nouns).clone(),
        }
    };
    let verb = |rng: &mut Rng| if rng.chance(v.dilution.max(0.25)) { rng.pick(GLUE_VERBS).to_string() } else { rng.pick(v.verbs).clone() };
    let chatter = |rng: &mut Rng| {
        (0..4).map(|_| if rng.chance(v.dilution) { rng.pick(GLUE).to_string() } else { rng.pick(v.chatter).clone() }).collect::<Vec<_>>()
    };
    let functions: Vec<Function> = (0..3 + rng.below(4))
        .map(|_| {
            let object = noun(rng);
            let mut takes = vec![object.clone()];
            for _ in 0..1 + rng.below(2) {
                let another = noun(rng);
                if !takes.contains(&another) {
                    takes.push(another);
                }
            }
            let mut steps: Vec<Step> = (0..2 + rng.below(4))
                .map(|_| {
                    let on = rng.pick(&takes).clone();
                    match rng.below(3) {
                        0 => Step::Take(on, noun(rng)),
                        1 => Step::Guard(on, noun(rng)),
                        _ => Step::Call(verb(rng), noun(rng), on),
                    }
                })
                .collect();
            for _ in 0..v.machine {
                steps.push(machine_step(role.machine(), &object, rng));
            }
            Function { verb: verb(rng), object, takes, steps, note: chatter(rng), message: chatter(rng) }
        })
        .collect();
    let subject = if v.dilution >= 1.0 { rng.pick(GLUE).to_string() } else { focus[0].clone() };
    (subject, functions)
}

/// File names must differ across the whole case, so that any document can
/// take any other's place.
fn unique_stems(docs: &mut [Doc]) {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for d in docs {
        let n = seen.entry(d.stem.clone()).or_insert(0);
        *n += 1;
        if *n > 1 {
            d.stem = format!("{}_{n}", d.stem);
        }
    }
}

/// Mostly imports from the document's own context, sometimes from another.
fn wire(docs: &mut [Doc], rng: &mut Rng) {
    for i in 0..docs.len() {
        let near: Vec<usize> = (0..docs.len()).filter(|&j| j != i && docs[j].context == docs[i].context).collect();
        let mut uses = BTreeSet::new();
        for _ in 0..2 {
            uses.insert(if rng.chance(0.8) { *rng.pick(&near) } else { (i + 1 + rng.below(docs.len() - 1)) % docs.len() });
        }
        docs[i].uses = uses.into_iter().collect();
    }
}

/// Where the documents are put. The documents themselves stay the same, but
/// their import statements follow the layout, as they would in real code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// As the family has it.
    Native,
    /// One directory per technical role.
    Layered,
    /// Every document takes the directory and name of a random other one.
    Shuffled,
}

/// The path of every document, by document.
pub fn paths(case: &Case, layout: Layout) -> Vec<String> {
    let name = |home: &str, stem: &str, t: Tongue| format!("src/{home}/{stem}.{}", t.extension());
    let docs = &case.docs;
    match layout {
        Layout::Native => docs.iter().map(|d| name(&d.home, &d.stem, d.tongue)).collect(),
        Layout::Layered => docs.iter().map(|d| name(&format!("{}s", d.role.word()), &d.stem, d.tongue)).collect(),
        Layout::Shuffled => {
            let mut places: Vec<usize> = (0..docs.len()).collect();
            case.rng("shuffled").shuffle(&mut places);
            docs.iter().zip(places).map(|(d, p)| name(&docs[p].home, &docs[p].stem, d.tongue)).collect()
        }
    }
}

/// What a planted problem looks like once somebody fixed it.
pub fn repaired(case: &Case) -> Case {
    let mut fixed = case.clone();
    for plant in &case.plants {
        match plant {
            Plant::Misplaced { doc, home } => fixed.docs[*doc].home = home.clone(),
            Plant::Split { directories, home } => {
                fixed.docs.iter_mut().filter(|d| directories.contains(&d.home)).for_each(|d| d.home = home.clone());
            }
            Plant::Merged { directory } => {
                fixed.docs.iter_mut().filter(|d| d.home == *directory).for_each(|d| d.home = case.contexts[d.context].name.clone());
            }
            Plant::Leak { doc } => {
                fixed.docs[*doc].functions.iter_mut().for_each(|f| f.steps.retain(|s| !matches!(s, Step::Machine(..))));
            }
        }
    }
    fixed.plants.clear();
    fixed
}

/// Changes that mean nothing: functions in another order, other comments and
/// log messages. Rendered loosely, too (see `Dress`).
pub fn cosmetic(case: &Case) -> Case {
    let mut same = case.clone();
    let mut rng = case.rng("cosmetic");
    for d in &mut same.docs {
        rng.shuffle(&mut d.functions);
        for f in &mut d.functions {
            f.note = vec!["reworded".into(), "remark".into()];
            f.message.reverse();
        }
    }
    same
}

/// The same amount of text with no contexts in it: every function is dealt to
/// a random document.
pub fn scrambled(case: &Case) -> Case {
    let mut mixed = case.clone();
    let mut all: Vec<Function> = mixed.docs.iter_mut().flat_map(|d| std::mem::take(&mut d.functions)).collect();
    case.rng("scrambled").shuffle(&mut all);
    let n = mixed.docs.len();
    for (i, f) in all.into_iter().enumerate() {
        mixed.docs[i % n].functions.push(f);
    }
    mixed
}

/// A real change: one document is rewritten to do another context's work.
/// Returns the document and its new context.
pub fn transplanted(case: &Case) -> Option<(Case, usize, usize)> {
    let mut rng = case.rng("transplant");
    let doc = rng.below(case.docs.len());
    let to: Vec<usize> = (0..case.docs.len()).filter(|&d| case.docs[d].context != case.docs[doc].context).collect();
    if to.is_empty() {
        return None;
    }
    let model = *rng.pick(&to);
    let mut changed = case.clone();
    changed.docs[doc].functions = case.docs[model].functions.clone();
    changed.docs[doc].subject = case.docs[model].subject.clone();
    changed.docs[doc].context = case.docs[model].context;
    let context = changed.docs[doc].context;
    Some((changed, doc, context))
}
