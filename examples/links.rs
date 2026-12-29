//! Print the links lexis reads from names, to compare with a compiler's:
//! `[user, used, names]`.
use lexis::adapters::languages::BuiltinLanguages;
use lexis::adapters::sources::{admission::SourcePolicy, filesystem::FsSource};
use lexis::core::{audit::links::graph::Links, reading::naming};
use lexis::ports::{LanguageCatalog, SourceRepository};

fn main() {
    let source = FsSource::confined(std::env::args().nth(1).expect("a directory"), SourcePolicy { include_tests: false }, 512 * 1024);
    let paths = source.list().expect("a readable directory");
    let namings = paths.iter().map(|p| naming::read(&source.read(p).unwrap_or_default(), BuiltinLanguages.language_of(p).expect("listed"))).collect();
    let links = Links::between(&paths, namings).uses;
    let links: Vec<(&str, &str, Vec<&str>)> = links.iter().map(|(&(a, b), u)| (paths[a].as_str(), paths[b].as_str(), u.iter().map(|u| u.name.as_str()).collect())).collect();
    println!("{}", serde_json::to_string(&links).expect("strings"));
}
