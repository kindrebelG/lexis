//! The command line: one module for each command, and `wiring`, which chooses
//! the adapters they run on.

mod args;
mod audit;
mod background;
mod check;
mod conflicts;
mod exact;
mod fitness;
mod history;
mod inspect;
mod live;
mod mcp;
mod about;
mod model;
mod output;
mod packet;
mod parts;
mod quality;
mod review;
mod scan;
mod versions;
mod wiring;

use anyhow::Result;
use std::io::IsTerminal;
use args::Cmd;
use wiring::{dictionary, directory};

pub fn run() -> Result<()> {
    match args::parse() {
        Cmd::Scan(a) => scan::scan(a),
        Cmd::Audit(a) => audit::audit(a),
        Cmd::Check(a) => check::check(a),
        Cmd::Review(a) => review::review(a),
        Cmd::Fitness(a) => fitness::fitness(a),
        Cmd::Conflicts(a) => conflicts::conflicts(a),
        Cmd::Compare { before, after, json, limit, tests } => check::compare(&before, &after, json, limit, tests),
        Cmd::Model { path, tests, most, html, open, history, runs } => model::model(&path, tests, most, html.as_deref(), open, history, runs.as_deref()),
        Cmd::History { path, points, most } => history::points(&path, points).map(|p| print!("{}", history::report(&p, &fitness::declared(&path), most))),
        Cmd::Live { path, port, open, no_open, runs } => live::live(&path, port, open || (!no_open && std::io::stdout().is_terminal()), runs.as_deref()),
        Cmd::Agent => {
            print!("{}", args::AGENT);
            Ok(())
        }
        Cmd::About { path, subject, tests, most } => about::about(&path, &subject.join(" "), tests, most).map(|text| print!("{text}")),
        Cmd::Parts(a) => parts::parts(a),
        Cmd::Mcp { root, evidence: true } => mcp::evidence(&root),
        Cmd::Mcp { root, evidence: false } => mcp::serve(&root),
        Cmd::Packet { path, key, tests } => packet::packet(&path, key.as_deref(), tests),
        Cmd::Explain { idents, dict } => inspect::explain(&idents, &dictionary(&dict)?),
        Cmd::Dict => inspect::categories(&dictionary(&[])?),
        Cmd::Vocab { path, top, tests } => inspect::vocabulary(&directory(&path, tests), top),
        Cmd::Grade { terms, verbose, ppm, keyness, repos } => quality::words(&terms, verbose, ppm, keyness, repos.as_deref()),
        Cmd::GradeContexts(a) => quality::contexts(a),
        Cmd::Background { dirs, out, min_ppm } => background::background(&dirs, &out, min_ppm),
    }
}
