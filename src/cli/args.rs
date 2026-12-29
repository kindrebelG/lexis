//! Command-line arguments.

use clap::{Parser, Subcommand, ValueEnum};
use lexis::adapters::sources::admission::is_hub;
use lexis::application::analyze::Settings;
use std::io::IsTerminal;
use std::path::PathBuf;

const COMMANDS: &[&str] =
    &["scan", "audit", "model", "about", "parts", "check", "review", "conflicts", "live", "agent", "fitness", "history", "compare", "mcp", "packet", "explain", "dict", "vocab", "grade", "background", "grade-contexts", "help", "-h", "--help", "-V", "--version"];

/// The whole manual: what most people came for first, then agents, then the rest.
const MANUAL: &str = "lexis shows how a codebase is put together. Experimental. It reads your code and never changes it.

START
  lexis                    in a project: opens a live map of it in your browser
  lexis PATH               the same for another folder

CONNECT AN AGENT
  lexis agent              how to add lexis to Claude Code, Codex and others

LOOK AT A PROJECT
  lexis model PATH         what it is built on and what is worth changing; --html FILE saves the map
  lexis audit PATH         design problems, each with the lines it rests on
  lexis about PATH NAME    everything about one name: where it is, who uses it
  lexis parts PATH         which folders can be worked on alone
  lexis history PATH       how its folders and circles changed over time
  lexis scan PATH          five qualities on one screen, for any language

CHECK A CHANGE
  lexis review             did it break an import or bend a boundary?
  lexis fitness main       did the architecture get worse than on main?
  lexis conflicts          does it break what others changed at the same time?

SERVE
  lexis live PATH          the live map, with its options
  lexis mcp                the tools an agent uses, over stdin and stdout

lexis COMMAND --help has the options of each. --version prints the version.
";

/// How to connect an agent. It only says so: whose settings to change is not
/// for this program to decide.
pub const AGENT: &str = "Add lexis to a coding agent. Run one of these once, in your project:

Claude Code
  claude mcp add lexis -- lexis mcp

Codex
  codex mcp add lexis -- lexis mcp

Any other agent with MCP: a server named lexis, run as
  lexis mcp

Then ask it something like:
  Use lexis to tell me what this project is built on.
  Before you finish, run a lexis review of your changes.

It gets seven tools that only read: model, audit, about, parts, review, fitness, conflicts.
An agent with a shell needs none of this: it can run the same commands. `lexis --help` lists them.
";

/// Whether this directory looks like a project, so that `lexis` alone in a home
/// directory does not start to read everything below it.
fn in_a_project() -> bool {
    let Ok(here) = std::env::current_dir() else { return false };
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let marks = [".git", "Cargo.toml", "package.json", "pyproject.toml", "setup.py", "go.mod", "tsconfig.json"];
    here.ancestors().take_while(|d| Some(*d) != home.as_deref()).any(|d| marks.iter().any(|m| d.join(m).exists()))
}

/// Parse the process arguments. `lexis` and `lexis <path>` open the live map for
/// somebody at a terminal; a script or an agent gets text that ends. With options
/// after it, `lexis <path>` is shorthand for `lexis scan <path>`.
pub fn parse() -> Cmd {
    let mut argv: Vec<String> = std::env::args().collect();
    let person = std::io::stdout().is_terminal();
    if argv.len() == 1 {
        if !person || !in_a_project() {
            print!("{MANUAL}");
            std::process::exit(0);
        }
        argv.push("live".into());
    } else if argv.len() == 2 && ["-h", "--help", "help"].contains(&argv[1].as_str()) {
        print!("{MANUAL}");
        std::process::exit(0);
    }
    if !COMMANDS.contains(&argv[1].as_str()) {
        // A misspelt command would otherwise be told it is not a directory.
        if !argv[1].starts_with('-') && !std::path::Path::new(&argv[1]).exists() {
            eprintln!("Error: `{}` is neither a command nor a directory here. `lexis --help` lists the commands.", argv[1]);
            std::process::exit(1);
        }
        let of_live = |o: &String| ["--port", "--open", "--no-open", "--runs"].iter().any(|k| o == k || o.starts_with(&format!("{k}=")));
        let live = !argv[1].starts_with('-') && argv.get(2).map_or(person, of_live);
        argv.insert(1, if live { "live" } else { "scan" }.into());
    }
    Cli::parse_from(argv).cmd
}

#[derive(Parser)]
#[command(name = "lexis", version, about = "Experimental static analysis and code visualization, to help people and agents grok the architecture of a project from a high level.")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
pub enum Cmd {
    /// What the code is built around and what is worth changing, read from its
    /// syntax and from who uses what.
    Model {
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Include tests, specs and fixtures.
        #[arg(long)]
        tests: bool,
        /// How many notes to show.
        #[arg(long, default_value_t = 20)]
        most: usize,
        /// Write a page to explore it in: one file, for any browser.
        #[arg(long)]
        html: Option<PathBuf>,
        /// Open that page.
        #[arg(long, requires = "html")]
        open: bool,
        /// At how many points in time that page shows how it came to this;
        /// 0 for none. Left out where git would have to fetch the past first.
        #[arg(long, requires = "html", value_name = "POINTS", num_args = 0..=1, default_missing_value = "24")]
        history: Option<usize>,
        /// A report of what tests ran, in LCOV, to show what really runs and what
        /// no test reaches. Default: `lcov.info` or `coverage/lcov.info`, if there.
        #[arg(long, value_name = "LCOV")]
        runs: Option<PathBuf>,
    },
    /// A map of the code in your browser, kept up to date while you work. It
    /// shows what this session has changed, better and worse. Only this computer
    /// can open it.
    Live {
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Default: 7421, or the next that is free. 0 for any.
        #[arg(long)]
        port: Option<u16>,
        /// Only print the address. Outside a terminal that is the default.
        #[arg(long)]
        no_open: bool,
        #[arg(long, hide = true, conflicts_with = "no_open")]
        open: bool,
        /// A report of what tests ran, in LCOV; followed like the code.
        #[arg(long, value_name = "LCOV")]
        runs: Option<PathBuf>,
    },
    /// How to connect a coding agent.
    Agent,
    /// Everything on one subject: what is named after it, who uses that and
    /// on which lines. `lexis about . "join column"`.
    About {
        path: PathBuf,
        /// A word, several words, or a name from the code.
        #[arg(required = true)]
        subject: Vec<String>,
        /// Include tests, specs and fixtures.
        #[arg(long)]
        tests: bool,
        /// How many entries to show in each part.
        #[arg(long, default_value_t = 40)]
        most: usize,
    },
    /// How far each directory can be worked on by itself, what one needs and
    /// owes, and which links between directories are new.
    Parts(super::parts::PartsArgs),
    /// How the division into directories changed over time, and which uses
    /// between them are new. Reads the commits; checks nothing out.
    History {
        #[arg(default_value = ".")]
        path: PathBuf,
        /// At how many points in time to look.
        #[arg(long, default_value_t = 8)]
        points: usize,
        /// How many new uses to show for each.
        #[arg(long, default_value_t = 6)]
        most: usize,
    },
    /// Candidate contexts with evidence, how they compare with the
    /// directories, and what is worth a look. Reads only; needs no setup.
    #[command(hide = true)]
    Check(CheckArgs),
    /// What a change does to the boundaries: uses against the way directories
    /// depend on each other, new database or service access, types and files
    /// that exist already. `lexis review`, `lexis review main`, `lexis review main..mine`.
    Review(super::review::ReviewArgs),
    /// Does the architecture stay as good as it was? Fails on a new loop between
    /// directories, on the first dealings of a directory with files, networks or
    /// databases, and on either in what `.lexis.fitness` declares as core.
    Fitness(super::fitness::FitnessArgs),
    /// Where two changes made at the same time break each other although git
    /// merges them: what one changed that the other newly uses. Without
    /// arguments, this directory against every other worktree.
    Conflicts(super::conflicts::ConflictArgs),
    /// What changed between two repositories or `check --json` snapshots.
    #[command(hide = true)]
    Compare {
        /// A directory, or a file written by `lexis check --json`.
        before: PathBuf,
        after: PathBuf,
        #[arg(long)]
        json: bool,
        /// Items per list in the JSON (at most 100).
        #[arg(long)]
        limit: Option<usize>,
        /// Include tests, specs and fixtures.
        #[arg(long)]
        tests: bool,
    },
    /// Is this code easy to change? Five qualities on one screen, any language.
    /// The default: `lexis <path>`.
    Scan(ScanArgs),
    /// Where boundaries do not hold: directories that use each other the wrong
    /// way, hubs, files that are two in one, concepts written down twice. Every
    /// claim names the lines it rests on.
    Audit(AuditArgs),
    /// Serve model, audit, about, parts, review, fitness and conflicts to an MCP
    /// client over stdin and stdout. Read-only.
    Mcp {
        /// Only directories inside this one can be read, and the other
        /// worktrees of a repository that lies in it.
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// Serve the views of `lexis check` instead.
        #[arg(long)]
        evidence: bool,
    },
    /// Anonymous words of a directory, for a reader who must not know where
    /// they come from: no paths, names, comments, strings or imports.
    #[command(hide = true)]
    Packet {
        path: PathBuf,
        /// Write which unit is which file here: a new file outside `path`,
        /// never over an existing one. Keep it from the reader.
        #[arg(long)]
        key: Option<PathBuf>,
        /// Include tests, specs and fixtures.
        #[arg(long)]
        tests: bool,
    },
    /// Show how identifiers are split and classified.
    #[command(hide = true)]
    Explain {
        /// Identifiers, e.g. `getS3BucketForUser`.
        idents: Vec<String>,
        /// Extra dictionary file(s).
        #[arg(long)]
        dict: Vec<PathBuf>,
    },
    /// List dictionary categories.
    #[command(hide = true)]
    Dict,
    /// Score the classifier against a hand-labelled gold set (eval/terms.tsv).
    #[command(hide = true)]
    Grade {
        #[arg(default_value = "eval/terms.tsv")]
        terms: PathBuf,
        /// Print every misclassified word.
        #[arg(long, short)]
        verbose: bool,
        /// Override the background cut-off (ppm; 0 disables it).
        #[arg(long)]
        ppm: Option<u32>,
        /// Override the repo-keyness multiplier (0 disables rescue).
        #[arg(long)]
        keyness: Option<f32>,
        /// Grade in context: run the real pipeline on <repos>/<repo> for
        /// each gold row instead of classifying words in isolation.
        #[arg(long)]
        repos: Option<PathBuf>,
    },
    /// Grade context discovery against a known partition: either several
    /// repos mixed into one (`--mix a b c`, truth = repo) or one repo's
    /// directory structure (`--dirs repo --depth 2`, truth = path prefix).
    #[command(hide = true)]
    GradeContexts(ContextGradeArgs),
    /// Build a background word-frequency table from library code
    /// (e.g. ~/.cargo/registry/src, node_modules, site-packages).
    #[command(hide = true)]
    Background {
        /// Library directories, grouped by language automatically.
        dirs: Vec<PathBuf>,
        #[arg(long, default_value = "dict/background.tsv")]
        out: PathBuf,
        /// Keep words found in at least this many parts per million of files.
        #[arg(long, default_value_t = 300)]
        min_ppm: u32,
    },
    /// Dump the classified vocabulary of a directory as TSV
    /// (term, layer, category, files, weight), heaviest first.
    #[command(hide = true)]
    Vocab {
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Only this many rows.
        #[arg(long, default_value_t = 200)]
        top: usize,
        /// Include tests, specs and fixtures.
        #[arg(long)]
        tests: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum GpuMode {
    /// CPU sparse engine (fastest on vocabulary vectors today).
    Auto,
    /// Force the wgpu engine.
    On,
    /// CPU only.
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum View {
    Overview,
    Contexts,
    Mismatches,
}

#[derive(clap::Args)]
pub struct CheckArgs {
    /// Directory to check.
    #[arg(default_value = ".")]
    pub path: PathBuf,
    /// Print the evidence as JSON: all of it, or one bounded view.
    #[arg(long)]
    pub json: bool,
    /// Only this part, as JSON (the same as the MCP tools return).
    #[arg(long, value_enum, conflicts_with = "detail")]
    pub view: Option<View>,
    /// One context (C2), check id or file, as JSON.
    #[arg(long)]
    pub detail: Option<String>,
    /// Write the whole evidence as one HTML page to read offline. Must be a
    /// new file; an existing one is never replaced.
    #[arg(long, value_name = "FILE", conflicts_with_all = ["json", "view", "detail"])]
    pub html: Option<PathBuf>,
    /// Items per list in a view or detail (at most 100).
    #[arg(long)]
    pub limit: Option<usize>,
    /// Items to skip in a view or detail.
    #[arg(long)]
    pub offset: Option<usize>,
    /// Extra dictionary file(s). `<path>/.lexis.dict` is loaded automatically.
    #[arg(long)]
    pub dict: Vec<PathBuf>,
    /// Include tests, specs and fixtures.
    #[arg(long)]
    pub tests: bool,
}

#[derive(clap::Args)]
pub struct ScanArgs {
    /// Directory to analyze.
    #[arg(default_value = ".")]
    pub path: PathBuf,
    /// Write a single-file HTML report (default: lexis-<name>.html).
    #[arg(long, num_args = 0..=1, default_missing_value = "")]
    pub html: Option<PathBuf>,
    /// Open the HTML report when done.
    #[arg(long)]
    pub open: bool,
    /// Write the full report as JSON (`-` for stdout).
    #[arg(long)]
    pub json: Option<PathBuf>,
    /// Print every measure: vocabulary, modules, contexts, boundaries.
    #[arg(long)]
    pub details: bool,
    /// Module tree depth shown in the terminal, with --details.
    #[arg(long, default_value_t = 2)]
    pub depth: usize,
    /// Max module rows shown in the terminal, with --details.
    #[arg(long, default_value_t = 24)]
    pub rows: usize,
    /// Similarity engine.
    #[arg(long, value_enum, default_value_t = GpuMode::Auto)]
    pub gpu: GpuMode,
    /// Extra dictionary file(s). `<path>/.lexis.dict` is loaded automatically.
    #[arg(long)]
    pub dict: Vec<PathBuf>,
    /// Contexts you name, one a line: `billing: invoices, payments, refunds`.
    /// lexis says which files belong to each. `<path>/.lexis.contexts` is
    /// loaded automatically.
    #[arg(long, value_name = "FILE")]
    pub contexts: Option<PathBuf>,
    /// Skip files larger than this many KiB.
    #[arg(long, default_value_t = 512)]
    pub max_kb: u64,
    /// Include hidden files and directories.
    #[arg(long)]
    pub hidden: bool,
    /// Include tests, specs and fixtures.
    #[arg(long)]
    pub tests: bool,
    /// Louvain resolution: higher gives more, smaller contexts.
    #[arg(long, default_value_t = 1.0)]
    pub resolution: f32,
    /// Force colour on or off.
    #[arg(long)]
    pub color: Option<bool>,
    /// Print nothing to the terminal (useful with --json/--html).
    #[arg(long, short)]
    pub quiet: bool,
}

#[derive(clap::Args)]
pub struct ContextGradeArgs {
    #[arg(long, num_args = 1..)]
    pub mix: Vec<PathBuf>,
    #[arg(long)]
    pub dirs: Option<PathBuf>,
    #[arg(long, default_value_t = 2)]
    pub depth: usize,
    /// Grade `--dirs` against this file instead of its own directories: one
    /// `path<TAB>context` per line, kept outside the scanned directory.
    #[arg(long, requires = "dirs")]
    pub truth: Option<PathBuf>,
    #[arg(long)]
    pub resolution: Option<f32>,
    #[arg(long)]
    pub k: Option<usize>,
    #[arg(long)]
    pub min_sim: Option<f32>,
    #[arg(long)]
    pub dims: Option<usize>,
    #[arg(long)]
    pub min_terms: Option<usize>,
    #[arg(long)]
    pub tech: Option<f32>,
    /// Declaration-name multiplier.
    #[arg(long)]
    pub decl: Option<f32>,
    /// Path-word weight.
    #[arg(long)]
    pub path: Option<f32>,
    #[arg(long)]
    pub comment: Option<f32>,
    #[arg(long)]
    pub string: Option<f32>,
    /// Leave barrel/manifest files out of clustering.
    #[arg(long)]
    pub skip_hubs: bool,
    /// Embedding share of similarity (0 = off).
    #[arg(long)]
    pub embed: Option<f32>,
    /// LSA latent dimensions for the neighbour graph (0 = off).
    #[arg(long)]
    pub latent: Option<usize>,
    /// Background damping (ppm scale; 0 = off).
    #[arg(long)]
    pub damp: Option<f32>,
    /// Print each context's label and class composition.
    #[arg(long)]
    pub show: bool,
}

#[derive(clap::Args)]
pub struct AuditArgs {
    /// Directory to audit.
    #[arg(default_value = ".")]
    pub path: PathBuf,
    /// Claims to show of each kind.
    #[arg(long, default_value_t = 5)]
    pub most: usize,
    /// Links a tool that knows the language has found, added to those read
    /// from names: `user<TAB>used<TAB>line<TAB>names` per line, with paths
    /// relative to PATH.
    #[arg(long, value_name = "FILE")]
    pub links: Option<PathBuf>,
    /// Contexts you name, one a line: `billing: invoices, payments, refunds`.
    /// lexis says which files belong to each. `<path>/.lexis.contexts` is
    /// loaded automatically.
    #[arg(long, value_name = "FILE")]
    pub contexts: Option<PathBuf>,
    /// One screen for an agent: the claims, a line or two each, and what was
    /// not looked for.
    #[arg(long, conflicts_with = "json")]
    pub brief: bool,

    /// Which page of --brief: the second goes on where the first had no room
    #[arg(long, default_value_t = 1, value_name = "N", requires = "brief", conflicts_with = "all")]
    pub page: usize,

    /// Also write the next page of --brief to this file, without looking twice
    #[arg(long, value_name = "FILE", requires = "brief", conflicts_with = "all")]
    pub rest: Option<PathBuf>,

    /// Also write what each number of --brief stands for to this file: number,
    /// what it is, its paths, one item a line with tabs between
    #[arg(long, value_name = "FILE", requires = "brief")]
    pub numbers: Option<PathBuf>,
    /// Show every claim.
    #[arg(long)]
    pub all: bool,
    #[arg(long)]
    pub json: bool,
    /// Include tests, specs and fixtures.
    #[arg(long)]
    pub tests: bool,
    /// Extra dictionary file(s).
    #[arg(long)]
    pub dict: Vec<PathBuf>,
}

impl ContextGradeArgs {
    /// Defaults, with every flag that was given applied on top.
    pub fn settings(&self) -> Settings {
        fn set<T: Copy>(slot: &mut T, flag: Option<T>) {
            *slot = flag.unwrap_or(*slot);
        }
        let mut s = Settings::default();
        set(&mut s.contexts.resolution, self.resolution);
        set(&mut s.contexts.k, self.k);
        set(&mut s.contexts.min_sim, self.min_sim);
        set(&mut s.contexts.max_dims, self.dims);
        set(&mut s.contexts.min_terms, self.min_terms);
        set(&mut s.contexts.tech_weight, self.tech);
        set(&mut s.contexts.background_damp, self.damp);
        set(&mut s.contexts.latent, self.latent);
        set(&mut s.contexts.embed, self.embed);
        s.contexts.leave_out = self.skip_hubs.then_some(is_hub);
        set(&mut s.weights.declaration, self.decl);
        set(&mut s.weights.path, self.path);
        set(&mut s.weights.comment, self.comment);
        set(&mut s.weights.string, self.string);
        s
    }
}
