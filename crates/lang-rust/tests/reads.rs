use lexis_lang_rust::Rust;
use lexis_model::Model;
use lexis_tree::{outline, Files, Language};
use std::collections::BTreeMap;

const ORDERS: &str = r#"
use crate::db::{self, Row as DbRow};
pub mod money;
pub use money::*;

pub trait Store { fn save(&self, order: &Order) -> Result<(), Error>; }

pub struct Orders { rows: Vec<DbRow> }

impl Store for Orders {
    fn save(&self, order: &Order) -> Result<(), Error> {
        if order.lines.is_empty() { return Err(Error::Empty { id: order.id }); }
        for line in &order.lines { self.total += money::price(line); }
        match db::open(order.id)? {
            Some(row) => row.write(),
            None => assert!(self.rows.is_empty(), "{}", money::ZERO),
        }
        Ok(())
    }
}
"#;

#[test]
fn a_file_becomes_a_neutral_tree() {
    let unit = Rust.read("orders.rs", ORDERS).unwrap();
    assert!(!unit.partial);
    assert_eq!(outline(&unit).trim(), r#"
use db from crate
use Row from crate::db
pass on * from self::money
pass on * from money
open contract Store
  open function save: Result Error
    takes order: Order
open type Orders
  field rows: Vec DbRow
more of Orders
  is a Store
  function save: Result Error
    takes order: Order
    if
      call order.lines.is_empty
      return
        call Err
          make Error.Empty
    each
      let line
      change this.total
        call money.price
    match
      call db.open
      let row
      call row.write
      call assert
        call this.rows.is_empty
    call Ok
"#.trim());
}

struct Memory(BTreeMap<&'static str, &'static str>);

impl Files for Memory {
    fn has(&self, path: &str) -> bool {
        self.0.contains_key(path)
    }
    fn read(&self, path: &str) -> Option<String> {
        self.0.get(path).map(|s| s.to_string())
    }
    fn named(&self, file: &str) -> Vec<String> {
        self.0.keys().filter(|p| p.rsplit('/').next() == Some(file)).map(|p| p.to_string()).collect()
    }
    fn inside(&self, dir: &str) -> Vec<String> {
        self.0.keys().filter(|p| p.rsplit_once('/').map_or("", |(d, _)| d) == dir).map(|p| p.to_string()).collect()
    }
}

#[test]
fn modules_are_found_the_way_the_compiler_finds_them() {
    let files = Memory(BTreeMap::from([
        ("app/Cargo.toml", "[package]\nname = \"app\""),
        ("app/src/lib.rs", ""),
        ("app/src/db.rs", ""),
        ("app/src/db/rows.rs", ""),
        ("app/src/web/mod.rs", ""),
        ("app/src/web/page.rs", ""),
        ("app/tests/it.rs", ""),
        ("app/tests/common/mod.rs", ""),
        ("money/Cargo.toml", "[package]\nname = \"shop-money\"\n[lib]\npath = \"lib.rs\""),
        ("money/lib.rs", ""),
        ("money/round.rs", ""),
    ]));
    let r = Rust.resolver(&files);
    assert_eq!(r.files("crate::db::rows", "app/src/web/page.rs"), ["app/src/db/rows.rs"]);
    assert_eq!(r.files("self::rows", "app/src/db.rs"), ["app/src/db/rows.rs"]);
    assert_eq!(r.files("super::page", "app/src/web/page.rs"), ["app/src/web/page.rs"]);
    assert_eq!(r.files("super::super::db", "app/src/web/page.rs"), ["app/src/db.rs"]);
    assert_eq!(r.files("self::common", "app/tests/it.rs"), ["app/tests/common/mod.rs"]);
    assert_eq!(r.files("app::web", "app/tests/it.rs"), ["app/src/web/mod.rs"]);
    assert_eq!(r.files("shop_money::round", "app/src/db.rs"), ["money/round.rs"]);
    assert!(r.files("serde", "app/src/db.rs").is_empty());
    let (found, rest) = r.nearest("crate::db::Kind", "app/src/lib.rs").unwrap();
    assert_eq!((found, rest), (vec!["app/src/db.rs".to_string()], vec!["Kind".to_string()]));
    assert!(r.sees("app/src/db/rows.rs", "app/src/db.rs"));
    assert!(!r.sees("app/src/db.rs", "app/src/db/rows.rs"));
}

#[test]
fn mentions_are_linked_across_files() {
    let files = Memory(BTreeMap::from([
        ("Cargo.toml", "[package]\nname = \"shop\""),
        ("src/lib.rs", "pub mod order;\npub mod desk;"),
        ("src/order.rs", "pub struct Order { pub total: u32 }\nimpl Order { pub fn open() -> Self { Order { total: 0 } } pub fn close(&self) {} }\npub enum State { Paid }\npub mod pick;"),
        ("src/order/pick.rs", "use super::State;\nfn pick() -> State { use State::*; Paid }"),
        ("src/desk.rs", "use crate::order::{Order, State::Paid};\nfn run(all: &[Order]) {\n    let one = Order::open();\n    one.close();\n    all.iter().for_each(|o| println!(\"{}\", o.total));\n    matches!(x, Paid);\n}"),
    ]));
    let paths = files.0.keys().map(|p| p.to_string()).collect();
    let model = Model::read(paths, &files, &[&Rust]);
    let mut used: Vec<(&str, u32)> = model.links.iter().filter(|l| model.paths[l.from.file as usize] == "src/desk.rs" && model.paths[l.to.file as usize] == "src/order.rs").map(|l| (model.name(l.to), model.line(l.from))).collect();
    used.sort();
    used.dedup();
    assert_eq!(used, [("Order", 2), ("Order", 3), ("Paid", 6), ("close", 4), ("open", 3), ("total", 5)]);
    // A case brought in from a type the file itself imported.
    assert!(model.links.iter().any(|l| model.paths[l.from.file as usize] == "src/order/pick.rs" && model.name(l.to) == "Paid"));
}

#[test]
fn a_program_starts_where_its_manifest_says() {
    let files = Memory(BTreeMap::from([
        ("Cargo.toml", "[package]\nname = \"rg\"\n\n[[bin]]\nname = \"rg\"\npath = \"crates/core/main.rs\"\n"),
        ("crates/core/main.rs", ""),
        ("crates/core/flags/mod.rs", ""),
        ("crates/core/flags/low.rs", ""),
    ]));
    assert_eq!(Rust.resolver(&files).files("crate::flags::low", "crates/core/flags/mod.rs"), ["crates/core/flags/low.rs"]);
}

#[test]
fn a_crate_that_only_passes_others_on_is_seen_through() {
    let files = Memory(BTreeMap::from([
        ("facade/Cargo.toml", "[package]\nname = \"facade\""),
        ("facade/src/lib.rs", "pub extern crate my_search as search;"),
        ("search/Cargo.toml", "[package]\nname = \"my-search\""),
        ("search/src/lib.rs", "pub struct Finder;\nimpl Finder { pub fn new() -> Finder { Finder } }"),
        ("app/Cargo.toml", "[package]\nname = \"app\""),
        ("app/src/main.rs", "use facade::search::Finder;\nfn main() { Finder::new(); }\nfn other(f: &facade::search::Finder) {}"),
    ]));
    let paths = files.0.keys().map(|p| p.to_string()).collect();
    let model = Model::read(paths, &files, &[&Rust]);
    let mut used: Vec<(&str, u32)> = model.links.iter().filter(|l| model.paths[l.from.file as usize].starts_with("app") && model.paths[l.to.file as usize].starts_with("search")).map(|l| (model.name(l.to), model.line(l.from))).collect();
    used.sort();
    used.dedup();
    assert_eq!(used, [("Finder", 2), ("Finder", 3), ("new", 2)]);
}
