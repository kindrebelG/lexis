//! The audit on small collections in memory: each claim where it belongs, no
//! claim where it does not, and the same claims whatever the language.

use lexis::adapters::languages::BuiltinLanguages;
use lexis::adapters::lexicon::builtin;
use lexis::adapters::presentation::audit as show;
use lexis::adapters::sources::admission::SourcePolicy;
use lexis::adapters::sources::memory::MemorySource;
use lexis::application::audit::{run, Known};
use lexis::core::audit::{Audit, Claim, Kind};

fn audit(files: &[(&str, &str)], known: Vec<Known>) -> Audit {
    let empty = MemorySource::new("shop", SourcePolicy { include_tests: false });
    let source = files.iter().fold(empty, |s, (path, text)| s.with(path, text));
    run(&source, &BuiltinLanguages, builtin::dictionary(), Default::default(), known, true).expect("an audit")
}

fn claims(a: &Audit, kind: Kind) -> Vec<&Claim> {
    a.claims.iter().filter(|c| c.kind == kind).collect()
}

/// `orders` uses `billing` six times; `billing` reaches back once.
fn shop(extension: &str, declare: fn(&str) -> String, take: fn(&str, &str, &str) -> String) -> Audit {
    let mut files: Vec<(String, String)> = vec![];
    for i in ["One", "Two", "Three", "Four", "Five", "Six"] {
        let low = i.to_lowercase();
        files.push((format!("src/billing/charge_{low}.{extension}"), declare(&format!("chargeInvoice{i}"))));
        files.push((format!("src/orders/place_{low}.{extension}"), format!("{}{}", take(&format!("chargeInvoice{i}"), "billing", &format!("charge_{low}")), declare(&format!("placeOrder{i}")))));
    }
    files[0].1 = format!("{}{}", take("placeOrderTwo", "orders", "place_two"), files[0].1);
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    audit(&files, vec![])
}

#[test]
fn the_same_claim_in_every_language() {
    let shops = [
        shop("ts", |n| format!("export function {n}() {{ return 1 }}\n"), |n, d, f| format!("import {{ {n} }} from '../{d}/{f}'\nconst total = {n}()\n")),
        shop("py", |n| format!("def {n}():\n    return 1\n"), |n, d, f| format!("from src.{d}.{f} import {n}\ntotal = {n}()\n")),
        shop("rs", |n| format!("pub fn {n}() -> u32 {{ 1 }}\n"), |n, d, f| format!("use crate::{d}::{f}::{n};\nfn total() -> u32 {{ {n}() }}\n")),
        // These say nothing about where a name comes from.
        shop("swift", |n| format!("func {n}() -> Int {{ return 1 }}\n"), |n, _, _| format!("let total = {n}()\n")),
        shop("go", |n| format!("func {n}() int {{ return 1 }}\n"), |n, _, _| format!("var total = {n}()\n")),
    ];
    for a in &shops {
        let language = a.corpus.files[0].lang;
        let found = claims(a, Kind::AgainstTheGrain);
        assert_eq!(found.len(), 1, "{language}: {}", show::text(a, 9));
        assert_eq!(found[0].subject, "src/billing/", "{language}");
        assert_eq!(found[0].exhibits.iter().filter(|e| e.at.is_some()).count(), 1, "{language}");
        assert_eq!(found[0].exhibits[0].at.as_ref().map(|x| x.1), Some(1), "{language}: the line that says so");
        assert_eq!(a.claims.len(), 1, "{language}: {}", show::text(a, 9));
    }
}

/// Each type is used by two files beside it: only then can it be mixed up.
fn with_users<'a>(files: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let user = "import { OrderLine } from './line'\nlet first: OrderLine\n";
    files.iter().copied().chain([("api/one.ts", user), ("api/two.ts", user), ("web/one.ts", user), ("web/two.ts", user)]).collect()
}

#[test]
fn copies_are_told_from_namesakes() {
    let model = "export interface OrderLine {\n  sku: string\n  quantity: number\n  price: number\n  discount: number\n  currency: string\n}\n";
    let drifted = model.replace("  discount: number\n", "  discount: number\n  giftNote: string\n");
    let namesake = "export interface OrderLine {\n  canvas: string\n  thickness: number\n  dash: number\n  arrowHead: number\n  cap: string\n}\n";
    let said = |other: &str| {
        let a = audit(&with_users(&[("api/line.ts", model), ("web/line.ts", other)]), vec![]);
        a.claims.iter().map(|c| (c.kind, c.exhibits[1].text.clone())).collect::<Vec<_>>()
    };
    assert_eq!(said(model), [(Kind::WrittenTwice, "the same names".into())]);
    assert_eq!(said(&drifted), [(Kind::WrittenTwice, "has also `giftNote`".into())]);
    assert!(said(namesake).is_empty(), "one name for two things is no fault");
    // A shader and its host have to agree, so both have to say it.
    let a = audit(&[("api/line.ts", model), ("gpu/line.swift", "struct OrderLine {\n  let sku: Int\n  let quantity: Int\n  let price: Int\n  let discount: Int\n  let currency: Int\n}\n")], vec![]);
    assert!(a.claims.is_empty());
}

#[test]
fn one_machine_matter_is_an_adapter_and_a_price_list_is_none() {
    let business = "export function invoiceTotal() {}\nexport function customerName() {}\nexport function refundInvoice() {}\nexport function orderLines() {}\nexport function customerOrders() {}\nexport function invoiceDue() {}\nexport function cartTotal() {}\nexport function orderCart() {}\nexport function customerCart() {}\nexport function refundOrder() {}\nexport function invoiceCustomer() {}\nexport function orderInvoice() {}\n";
    let storage = "saveDatabaseRow()\ndatabaseUrlless()\nredisCache()\npersistCache()\nopenDatabase()\n";
    let security = "encryptPassword()\nlogout()\nreadCredential()\nverifyPassword()\n";
    let network = "fetchEndpoint()\nopenWebsocket()\nsendHttp()\nuploadHeader()\n";
    let padding: Vec<(String, String)> = (0..12).map(|i| (format!("src/pad/p{i}.ts"), format!("export function padding{i}() {{}}\n"))).collect();
    let found = |body: String| {
        let mut files: Vec<(&str, &str)> = padding.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
        files.push(("src/invoice.ts", &body));
        claims(&audit(&files, vec![]), Kind::ManyConcerns).len()
    };
    assert_eq!(found(format!("{business}{storage}{security}{network}")), 1);
    assert_eq!(found(format!("{business}{storage}")), 0);
    let nouns = "const databaseGB = 1\nconst redisCacheRate = 1\nconst sqlRowsRate = 1\nconst storageCacheRate = 1\nconst passwordRate = 1\nconst credentialRate = 1\nconst encryptionPasswordRate = 1\nconst jwtRate = 1\nconst httpRate = 1\nconst websocketRate = 1\nconst endpointHttpRate = 1\nconst bandwidthRate = 1\n";
    assert_eq!(found(format!("{business}{nouns}")), 0);
}

#[test]
fn known_links_are_added_to_those_from_names() {
    let files = [("src/a/run.ts", "import x from '@b/x'\nx()\n"), ("src/b/x.ts", "export default () => 1\n")];
    assert_eq!(audit(&files, vec![]).links.uses.len(), 0, "a default export has no name to go by");
    let known = |used: &str| Known { user: "src/a/run.ts".into(), used: used.into(), line: 1, names: vec!["x".into()], only_types: false };
    let a = audit(&files, vec![known("src/b/x.ts"), known("src/b/gone.ts")]);
    assert_eq!(a.links.uses.keys().count(), 1);
}

#[test]
fn an_audit_is_the_same_every_time() {
    let once = || show::json(&shop("ts", |n| format!("export function {n}() {{ return 1 }}\n"), |n, d, f| format!("import {{ {n} }} from '../{d}/{f}'\nconst total = {n}()\n"))).to_string();
    assert_eq!(once(), once());
}

#[test]
fn a_name_counts_once_and_locals_do_not() {
    let text = "export function getOrderById() {\n  const result = 1\n  return result\n}\nexport function openDatabase() {}\nexport class CustomerDatabase {}\nexport function getValue() {}\n";
    let a = audit(&[("src/a.ts", text)], vec![]);
    let n = lexis::core::declarations::of_files(&a.corpus, a.corpus.files.iter());
    assert_eq!([n.business, n.both, n.machine, n.plain], [1, 1, 1, 1]);
}

#[test]
fn a_move_is_only_advised_when_it_settles_the_direction() {
    // `core` and `store` use each other, and `core/manager.ts` is all of one way.
    let names = ["Alpha", "Beta", "Gamma", "Delta"];
    let mut files: Vec<(String, String)> = vec![];
    let mut manager = String::new();
    for (i, n) in names.iter().enumerate() {
        files.push((format!("src/store/table{i}.ts"), format!("import {{ mask{n}Bits }} from '../core/mask{i}'\nexport function open{n}Table() {{ return mask{n}Bits() }}\n")));
        files.push((format!("src/core/mask{i}.ts"), format!("export function mask{n}Bits() {{ return 1 }}\n")));
        manager += &format!("import {{ open{n}Table }} from '../store/table{i}'\n");
    }
    files.push(("src/core/manager.ts".into(), manager + "export function runManager() { return 1 }\n"));
    let said = |files: &[(String, String)]| {
        let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
        claims(&audit(&files, vec![]), Kind::Entangled).iter().map(|c| c.action.clone()).collect::<Vec<_>>()
    };
    let one = said(&files);
    assert_eq!(one.len(), 1);
    assert!(one[0].starts_with("Consider src/core/manager.ts for src/store/: nothing in src/core/"), "{}", one[0]);
    // The same links from four files: no one or two of them are the reason.
    files.pop();
    for (i, n) in names.iter().enumerate() {
        files.push((format!("src/core/user{i}.ts"), format!("import {{ open{n}Table }} from '../store/table{i}'\nexport function use{n}Table() {{ return open{n}Table() }}\n")));
    }
    let four = said(&files);
    assert!(four[0].starts_with("src/core/ takes only `openAlphaTable`") || four[0].starts_with("src/store/ takes only `maskAlphaBits`"), "{}", four[0]);
    // What every directory has is no stray, and what is long is no detail.
    let mut custom = files[..8].to_vec();
    custom.push(("src/core/manager.ts".into(), names.iter().enumerate().map(|(i, n)| format!("import {{ open{n}Table }} from '../store/table{i}'\n")).collect::<String>() + "export function runManager() { return 1 }\n"));
    for place in ["orders", "users"] {
        custom.push((format!("src/{place}/manager.ts"), format!("export function {place}Manager() {{ return 1 }}\n")));
    }
    assert!(!said(&custom)[0].starts_with("Consider"), "{}", said(&custom)[0]);
}

#[test]
fn a_copied_directory_is_one_claim() {
    let model = |n: &str| format!("export interface {n}Order {{\n  sku: string\n  quantity: number\n  price: number\n  discount: number\n  customer: string\n  address: string\n  note: string\n  weight: number\n  status: string\n  total: number\n}}\n");
    let mut files = vec![];
    for n in ["Open", "Paid", "Late"] {
        files.push((format!("src/{n}.ts"), model(n)));
        files.push((format!("old/src/{n}.ts"), model(n)));
    }
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    let a = audit(&files, vec![]);
    assert_eq!(a.claims.iter().map(|c| c.kind).collect::<Vec<_>>(), [Kind::CopiedDirectory], "{}", show::text(&a, 9));
    // Two shared files are two files.
    let two: Vec<(&str, &str)> = files[..4].to_vec();
    assert!(audit(&two, vec![]).claims.iter().all(|c| c.kind == Kind::WrittenTwice));
}

#[test]
fn a_hub_is_one_claim_and_says_what_is_needed_of_it() {
    let parts = ["Orders", "Users", "Prices", "Stock", "Mail"];
    let mut files: Vec<(String, String)> = vec![];
    let mut world = String::new();
    for p in parts {
        let low = p.to_lowercase();
        files.push((format!("src/{low}/{low}Service.ts"), format!("import {{ ShopWorld }} from '../world/shopWorld'\nexport function run{p}Service(shopWorld: ShopWorld) {{ return shopWorld.clock{p} }}\n")));
        world += &format!("import {{ run{p}Service }} from '../{low}/{low}Service'\n");
    }
    files.push(("src/world/shopWorld.ts".into(), world + "export class ShopWorld { start() { return 1 } }\n"));
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    let a = audit(&files, vec![]);
    assert_eq!(a.claims.iter().map(|c| (c.kind, c.subject.as_str())).collect::<Vec<_>>(), [(Kind::Hub, "src/world/")], "{}", show::text(&a, 9));
    let said: Vec<&str> = a.claims[0].exhibits.iter().map(|e| e.text.as_str()).collect();
    assert!(said.contains(&"`ShopWorld` is taken by 5 of them"), "{said:?}");
    assert!(said.iter().any(|t| t.contains("reaches at least `clockMail` through `shopworld`")), "{said:?}");
}

#[test]
fn a_type_after_const_is_no_declaration() {
    let files = [
        ("src/ops/attention.cpp", "const metal::MetalBuffer &gates = pick();\nconst CommandRows *rows = all();\n"),
        ("src/kernels/tile.h", "using namespace metal;\nint widthOf(CommandRows r) { return 1; }\n"),
    ];
    let a = audit(&files, vec![]);
    assert!(a.links.uses.is_empty(), "{:?}", a.links.uses.keys().collect::<Vec<_>>());
}


/// Does `user` use `used`, by what lexis reads from these files?
fn linked(files: &[(&str, &str)], user: &str, used: &str) -> bool {
    let a = audit(files, vec![]);
    let at = |p: &str| a.corpus.files.iter().position(|f| f.path == p).unwrap_or_else(|| panic!("no {p}"));
    a.links.uses.contains_key(&(at(user), at(used)))
}

#[test]
fn what_an_outside_library_brings_is_not_ours() {
    // Something here is called `django` too; that does not make django ours.
    let mut files: Vec<(String, String)> = (0..8).map(|i| (format!("shop/part{i}.py"), format!("from django.db import RemoteThing{i}\n\ndef order_part{i}():\n    return RemoteThing{i}\n"))).collect();
    files.push(("shop/setup.py".into(), "django = 1\n".into()));
    files.push(("shop/control/forms.py".into(), "class SplitDateField:\n    order_day = 1\n".into()));
    files.push(("shop/api/fields.py".into(), "from django import forms\n\ndef order_fields():\n    return forms.SplitDateField\n".into()));
    files.push(("shop/api/own.py".into(), "from shop.control import forms\n\ndef own_fields():\n    return forms.SplitDateField\n".into()));
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    assert!(!linked(&files, "shop/api/fields.py", "shop/control/forms.py"));
    assert!(linked(&files, "shop/api/own.py", "shop/control/forms.py"));
}

#[test]
fn a_package_is_not_the_directory_that_differs_in_case() {
    let component = ("app/scenes/History/History.tsx", "export function History() {\n  return 1\n}\n");
    let package = [component, ("app/utils/sentry.ts", "import type { History } from 'history'\nexport function initSentry(h: History) {}\n")];
    assert!(!linked(&package, "app/utils/sentry.ts", component.0));
    let own = [component, ("app/scenes/page.ts", "import { History } from './History/History'\nexport function openPage(h: History) {}\n")];
    assert!(linked(&own, "app/scenes/page.ts", component.0));
}

#[test]
fn a_type_inside_another_is_reached_through_it() {
    let model = ("web/ExportModel.cs", "public class ExportModel {\n    public class FileInfo {\n        public int Size;\n    }\n}\n");
    let stranger = ("core/ModulePart.cs", "public class ModulePart {\n    void Load() { new FileInfo(1); }\n}\n");
    let friend = ("web/ExportPage.cs", "public class ExportPage {\n    void Show() { new ExportModel.FileInfo(); }\n}\n");
    let files = [model, stranger, friend];
    assert!(!linked(&files, stranger.0, model.0));
    assert!(linked(&files, friend.0, model.0));
}

#[test]
fn areas_cut_across_layers() {
    let mut files: Vec<(String, String)> = vec![];
    for subject in ["invoice", "patient", "shipment", "recipe", "teacher"] {
        for layer in ["controllers", "models", "services"] {
            files.push((format!("app/{layer}/{subject}_{}.py", &layer[..layer.len() - 1]), format!("def {subject}_{layer}():\n    pass\n")));
        }
    }
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    let a = audit(&files, vec![]);
    let mut names: Vec<&str> = a.areas.iter().map(|x| x.name.as_str()).collect();
    names.sort();
    assert_eq!(names, ["invoice", "patient", "recipe", "shipment", "teacher"]);
    assert!(a.areas.iter().all(|x| x.across.len() == 3));
}

#[test]
fn one_name_is_a_hunch_and_an_import_nobody_uses_is_nothing() {
    let shop = |back: &str| {
        let mut files: Vec<(String, String)> = vec![];
        for i in ["One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten"] {
            let low = i.to_lowercase();
            files.push((format!("src/billing/charge_{low}.ts"), format!("export function chargeInvoice{i}() {{\n  return 1\n}}\n")));
            files.push((format!("src/orders/place_{low}.ts"), format!("import {{ chargeInvoice{i} }} from '../billing/charge_{low}'\nexport function placeOrder{i}() {{\n  return chargeInvoice{i}()\n}}\n")));
        }
        files[0].1 = format!("{back}{}", files[0].1);
        let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
        let a = audit(&files, vec![]);
        a.claims.iter().filter(|c| c.kind == Kind::AgainstTheGrain).map(|c| c.is_hunch()).collect::<Vec<bool>>()
    };
    let (one, two) = ("import { placeOrderTwo } from '../orders/place_two'\n", "import { placeOrderThree } from '../orders/place_three'\n");
    assert_eq!(shop(&format!("{one}placeOrderTwo()\n")), [true]);
    assert_eq!(shop(&format!("{one}{two}placeOrderTwo()\nplaceOrderThree()\n")), [false]);
    assert!(shop(one).is_empty(), "brought in, and left lying");
}

const RETRY: &str = "export function retryPayment(attempts, pause, onGiveUp) {\n  const deadline = startClock(pause)\n  const outcome = tryCharge(attempts, deadline)\n  if (outcome.refused) return onGiveUp(outcome.reason)\n  recordAttempt(outcome.receipt, deadline)\n  notifyCustomer(outcome.receipt)\n  return settleInvoice(outcome.receipt, outcome.amount)\n}\nexport function pauseBetween(attempts) {\n  return growSlowly(attempts, longestPause)\n}\n";

#[test]
fn a_file_that_is_there_twice_is_said_once_and_a_role_is_no_copy() {
    let twice = |a: &str, b: &str| {
        let a = audit(&[(a, RETRY), (b, RETRY), ("shop/cart.ts", "export function addToCart(line) {\n  return line\n}\n")], vec![]);
        claims(&a, Kind::WrittenTwice).iter().map(|c| c.subject.clone()).collect::<Vec<String>>()
    };
    assert_eq!(twice("desktop/retry.ts", "server/shared/retry.ts"), ["retry.ts"]);
    // Three files play the part of `route.ts`: that two are alike is the pattern.
    let route = audit(&[("a/route.ts", RETRY), ("b/route.ts", RETRY), ("c/route.ts", "export function listOrders(shop) {\n  return findOrders(shop, today, page, limit, sorting, filters, currency, language, region, channel)\n}\n")], vec![]);
    assert!(claims(&route, Kind::WrittenTwice).is_empty());
}

#[test]
fn a_file_of_comments_is_an_empty_one() {
    let shop = |init: &str| {
        let a = audit(&[("shop/__init__.py", init), ("shop/cart.py", "def add_to_cart(line):\n    return line\n")], vec![]);
        a.corpus.files.len()
    };
    assert_eq!(shop("# reviewed: nothing to see\n"), shop(""));
}

#[test]
fn named_contexts_gather_their_files_across_layers() {
    let files = [
        (".lexis.contexts", "# ours\nbilling: invoices and refunds\nshipping: parcels, carriers\n"),
        ("src/models/invoice.ts", "export class Invoice { total: number }\n"),
        ("src/models/parcel.ts", "export class Parcel { weight: number }\n"),
        ("src/services/refund_service.ts", "import { Invoice } from '../models/invoice'\nexport function refund(i: Invoice) { return i.total }\n"),
        ("src/services/carrier_service.ts", "import { Parcel } from '../models/parcel'\nexport function carry(p: Parcel) { return p.weight }\n"),
    ];
    let found = audit(&files, vec![]);
    let placed = found.named.as_ref().expect("the file is read");
    let of = |c: usize| placed.contexts[c].files.iter().map(|&f| found.corpus.files[f].path.as_str()).collect::<Vec<_>>();
    assert_eq!(of(0), ["src/models/invoice.ts", "src/services/refund_service.ts"]);
    assert_eq!(of(1), ["src/models/parcel.ts", "src/services/carrier_service.ts"]);
    assert!(audit(&files[1..], vec![]).named.is_none(), "nobody asked");
}

#[test]
fn a_list_of_contexts_with_a_fault_says_which_line() {
    use lexis::core::audit::named::parse;
    assert!(parse("billing: a\n\n: b\n").err().unwrap().contains("line 3"));
    assert!(parse("billing\nbilling\n").err().unwrap().contains("twice"));
    assert!(parse("billing\n").is_err());
}

#[test]
fn a_driver_among_business_files_is_a_leak_whatever_the_names() {
    let page = |n: &str| format!("export class {n}Order {{ customer: string; address: string; invoice: string; carrier: string }}\nexport function price{n}(order: {n}Order) {{ return order.invoice }}\n");
    let mut files: Vec<(String, String)> = ["Open", "Paid", "Late", "Lost", "Gift", "Bulk"].iter().map(|n| (format!("src/orders/{}.ts", n.to_lowercase()), page(n))).collect();
    files.push(("src/orders/index.ts".into(), "import { priceOpen } from './open'\nimport { pricePaid } from './paid'\nexport function all(a: any) { return priceOpen(a) + pricePaid(a) }\n".into()));
    let leaks = |files: &[(String, String)]| {
        let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
        claims(&audit(&files, vec![]), Kind::Leak).iter().map(|c| c.subject.clone()).collect::<Vec<_>>()
    };
    assert!(leaks(&files).is_empty());
    let clean = files[0].1.clone();
    files[0].1 = format!("import {{ Client }} from 'pg'\n{clean}export async function archiveOpen(text: string) {{ const c = new Client(); await c.query(text) }}\n");
    assert_eq!(leaks(&files), ["src/orders/open.ts"]);
    // Where everybody does it, it is how things are done here.
    for f in &mut files[1..4] {
        f.1 = format!("import {{ Client }} from 'pg'\n{}", f.1);
    }
    assert!(leaks(&files).is_empty());
}

#[test]
fn the_brief_says_what_nobody_looked_for() {
    let text = show::brief(&audit(&[("a.ts", "export const a = 1")], vec![]), false, 1, &|_| None);
    assert!(text.contains("It does not see"), "{text}");
}

/// Types that lie in directories of their own, each written twice under two names.
fn many_copies(n: usize) -> Vec<(String, String)> {
    (0..n)
        .flat_map(|i| {
            let fields = |more: &str| ["Key", "Owner", "Amount", "Reason", "Origin"].map(|f| format!("  item{i}{f}: string;\n")).concat() + more;
            [
                (format!("left{i}/a.ts"), format!("export interface Parcel{i}Form {{\n{}}}\n", fields(""))),
                (format!("right{i}/b.ts"), format!("export interface Parcel{i}Record {{\n{}}}\n", fields("  extra: string;\n"))),
            ]
        })
        .collect()
}

#[test]
fn a_second_page_goes_on_where_the_first_had_no_room() {
    let files = many_copies(100);
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    let found = audit(&files, vec![]);
    let pages = [1, 2].map(|n| show::brief(&found, false, n, &|_| None));
    let copies = |text: &str| -> Vec<String> { text.lines().filter(|l| l.contains("[look] Parcel")).map(|l| l.split_once("[look]").unwrap().1.to_string()).collect() };
    let (first, second) = (copies(&pages[0]), copies(&pages[1]));
    assert!(!first.is_empty() && !second.is_empty(), "{} and {}", first.len(), second.len());
    assert!(first.iter().all(|l| !second.contains(l)), "nothing stands on both");
}

#[test]
fn each_number_of_the_brief_stands_for_its_paths() {
    let files = many_copies(3);
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    let (text, items) = show::numbered(&audit(&files, vec![]), false, 1, &|_| None);
    let list = show::list(&items);
    assert!(!items.is_empty());
    for (i, item) in items.iter().enumerate() {
        let line = text.lines().find(|l| l.starts_with(&format!("  {}. ", i + 1))).expect("the number is on the page");
        assert!(item.what != "copied-type" || item.paths.iter().any(|p| text.contains(p.as_str())), "{line}");
        assert!(list.contains(&format!("{}\t{}\t{}\n", i + 1, item.what, item.paths.join("\t"))));
    }
    assert!(!text.contains(&format!("  {}. ", items.len() + 1)), "no number without an item");
}

#[test]
fn trees_overrule_a_guess_and_an_import_confirms_one() {
    use lexis::application::audit::Trees;
    let files = [
        ("src/bill/invoice.ts", "export function issueInvoice() {}\n"),
        ("src/web/index.ts", "export { issueInvoice } from '../bill/invoice'\n"),
    ];
    let source = files.iter().fold(MemorySource::new("shop", SourcePolicy { include_tests: false }), |s, (p, t)| s.with(p, t));
    let read: Vec<String> = files.iter().map(|f| f.0.to_string()).collect();
    let links = |trees| run(&source, &BuiltinLanguages, builtin::dictionary(), trees, vec![], true).expect("an audit").links.uses.len();
    let trees = |imports| Trees { read: read.clone(), links: vec![], imports, claims: vec![] };
    let guessed = links(Trees::default());
    assert!(guessed > 0);
    assert_eq!(links(trees(vec![])), 0);
    assert_eq!(links(trees(vec![(read[1].clone(), read[0].clone())])), guessed);
}

#[test]
fn what_the_trees_say_joins_the_claims_unless_it_is_told_already() {
    use lexis::application::audit::Trees;
    use lexis::core::audit::Exhibit;
    let parcel = "export interface Parcel {\n  carrier: string\n  weightGrams: number\n  trackingCode: string\n  postage: number\n  insured: boolean\n}\n";
    let files = [("src/web/parcel.ts", parcel), ("src/mail/parcel.ts", parcel), ("src/mail/send.ts", "export function send() {}\n")];
    let source = files.iter().fold(MemorySource::new("shop", SourcePolicy { include_tests: false }), |s, (p, t)| s.with(p, t));
    let claim = |kind, says: &str, at: [&str; 2]| Claim {
        kind, subject: at[0].into(), says: says.into(), action: String::new(), weight: 1.0, thin: true,
        exhibits: at.iter().map(|p| Exhibit { text: String::new(), at: Some((p.to_string(), 1)) }).collect(),
    };
    let both = ["src/web/parcel.ts", "src/mail/parcel.ts"];
    let read = vec![claim(Kind::WrittenTwice, "again", both), claim(Kind::Repeated, "a rule", ["src/mail/send.ts", "src/web/parcel.ts"])];
    let a = run(&source, &BuiltinLanguages, builtin::dictionary(), Trees { claims: read, ..Trees::default() }, vec![], true).expect("an audit");
    let copies = a.claims.iter().filter(|c| matches!(c.kind, Kind::WrittenTwice | Kind::CopiedDirectory)).count();
    assert_eq!(copies, 1);
    assert!(a.claims.iter().all(|c| c.says != "again"));
    assert_eq!(claims(&a, Kind::Repeated).len(), 1);
}
