//! The review of a change: what is new against how things were done before.

use lexis::adapters::languages::BuiltinLanguages;
use lexis::adapters::lexicon::builtin;
use lexis::adapters::presentation::review::text;
use lexis::adapters::sources::admission::SourcePolicy;
use lexis::adapters::sources::memory::MemorySource;
use lexis::application::review::run;
use lexis::core::audit::change::{Matter, Review};

fn shop() -> Vec<(String, String)> {
    let mut files = vec![];
    for i in ["One", "Two", "Three", "Four", "Five", "Six"] {
        let low = i.to_lowercase();
        files.push((format!("src/billing/charge_{low}.ts"), format!("export function chargeInvoice{i}() {{ return 1 }}\n")));
        files.push((format!("src/orders/place_{low}.ts"), format!("import {{ chargeInvoice{i} }} from '../billing/charge_{low}'\nexport function placeOrder{i}() {{ return chargeInvoice{i}() }}\n")));
    }
    files.push(("src/orders/parcel.ts".into(), "export interface ParcelLabel {\n  carrier: string\n  weightGrams: number\n  trackingCode: string\n  postage: number\n  insured: boolean\n}\n".into()));
    files
}

fn review(change: &[(&str, &str)]) -> Review {
    let old = shop();
    let mut new: Vec<(String, String)> = old.iter().filter(|f| change.iter().all(|c| c.0 != f.0)).cloned().collect();
    new.extend(change.iter().map(|c| (c.0.to_string(), c.1.to_string())));
    run_on(&old, &new)
}

fn run_on(old: &[(String, String)], new: &[(String, String)]) -> Review {
    let source = |files: &[(String, String)]| files.iter().fold(MemorySource::new("shop", SourcePolicy { include_tests: false }), |s, (p, t)| s.with(p, t));
    run(&source(old), &source(new), &BuiltinLanguages, &|| Ok(builtin::dictionary()), Default::default()).expect("a review")
}

#[test]
fn a_change_that_keeps_to_the_ways_says_nothing() {
    let r = review(&[("src/orders/place_seven.ts", "import { chargeInvoiceTwo } from '../billing/charge_two'\nexport function placeOrderSeven() { return chargeInvoiceTwo() }\n")]);
    assert_eq!((r.changed.len(), r.findings.len()), (1, 0), "{}", text(&r));
}

#[test]
fn a_first_use_the_other_way_is_told_with_its_line() {
    let r = review(&[("src/billing/charge_one.ts", "import { placeOrderTwo } from '../orders/place_two'\nexport function chargeInvoiceOne() { return placeOrderTwo() }\n")]);
    assert_eq!(r.findings.len(), 1, "{}", text(&r));
    let f = &r.findings[0];
    assert_eq!((f.matter, f.path.as_str(), f.line), (Matter::Direction, "src/billing/charge_one.ts", 1));
    assert!(f.says.contains("src/orders/ used src/billing/ 6 times"), "{}", f.says);
}

#[test]
fn a_driver_among_business_files_is_told() {
    let r = review(&[("src/billing/charge_one.ts", "import Redis from 'ioredis'\nconst redis = new Redis()\nexport function chargeInvoiceOne() { return redis.incr('charges') }\n")]);
    assert_eq!(r.findings.iter().map(|f| f.matter).collect::<Vec<_>>(), [Matter::Machine], "{}", text(&r));
}

#[test]
fn a_type_copied_under_another_name_is_told_with_its_original() {
    let r = review(&[("src/billing/postage.ts", "export interface ShippingDetails {\n  carrier: string\n  weightGrams: number\n  trackingCode: string\n  postage: number\n  signedFor: boolean\n}\n")]);
    assert_eq!(r.findings.iter().map(|f| f.matter).collect::<Vec<_>>(), [Matter::Type], "{}", text(&r));
    assert!(r.findings[0].says.contains("`ParcelLabel` at src/orders/parcel.ts:1"), "{}", r.findings[0].says);
}

const TILL: &str = "import Redis from 'ioredis'
import { chargeInvoiceOne } from '../billing/charge_one'
const drawer = new Redis()
export function openTill(float: number) {
  return drawer.set('float', float)
}
export function closeTill(counted: number) {
  return drawer.get('float') === counted
}
export function payOut(amount: number) {
  chargeInvoiceOne()
  return drawer.decrby('float', amount)
}
";

/// The shop with more files before, held against the shop with others after.
fn between(before: &[(&str, &str)], after: &[(&str, &str)]) -> Review {
    let with = |more: &[(&str, &str)]| {
        let mut files: Vec<(String, String)> = shop().into_iter().filter(|f| more.iter().all(|m| m.0 != f.0)).collect();
        files.extend(more.iter().filter(|m| !m.1.is_empty()).map(|m| (m.0.to_string(), m.1.to_string())));
        files
    };
    run_on(&with(before), &with(after))
}

fn moves(r: &Review) -> Vec<(&str, &str)> {
    r.moved.iter().map(|m| (m.0.as_str(), m.1.as_str())).collect()
}

/// A move is told once, as a move, and is nothing to look at.
fn assert_only_moved(r: &Review, expected: &[(&str, &str)]) {
    let said = text(r);
    assert_eq!(moves(r), expected, "{said}");
    assert!(r.findings.is_empty(), "{said}");
    assert_eq!(said.to_lowercase().matches("moved").count(), 1, "{said}");
    assert!(!said.contains("same as") && !said.contains("new file"), "{said}");
}

#[test]
fn a_moved_file_is_no_new_file() {
    let r = between(&[("src/orders/till.ts", TILL)], &[("src/counter/till.ts", TILL)]);
    assert_only_moved(&r, &[("src/orders/till.ts", "src/counter/till.ts")]);
}

#[test]
fn a_move_that_changed_the_import_lines_is_still_a_move() {
    let deeper = TILL.replace("'../billing/", "'../../billing/");
    // Two lines only, one of them the import that had to change.
    let place = "import { chargeInvoiceOne } from '../../billing/charge_one'\nexport function placeOrderOne() { return chargeInvoiceOne() }\n";
    let r = between(&[("src/orders/till.ts", TILL)], &[("src/orders/till.ts", ""), ("src/orders/front/till.ts", &deeper), ("src/orders/place_one.ts", ""), ("src/orders/front/place_one.ts", place)]);
    assert_only_moved(&r, &[("src/orders/place_one.ts", "src/orders/front/place_one.ts"), ("src/orders/till.ts", "src/orders/front/till.ts")]);
}

#[test]
fn a_renamed_file_with_a_line_of_its_own_changed_is_a_move() {
    let edited = TILL.replace("return drawer.decrby('float', amount)", "return drawer.decrby('cash', amount)");
    let r = between(&[("src/orders/till.ts", TILL)], &[("src/orders/drawer.ts", &edited)]);
    assert_only_moved(&r, &[("src/orders/till.ts", "src/orders/drawer.ts")]);
}

#[test]
fn a_file_that_left_only_a_way_to_its_new_place_was_moved() {
    let r = between(&[("src/orders/till.ts", TILL)], &[("src/orders/till.ts", "export * from '../counter/till'\n"), ("src/counter/till.ts", TILL)]);
    assert_eq!(moves(&r), [("src/orders/till.ts", "src/counter/till.ts")], "{}", text(&r));
    assert!(r.findings.is_empty(), "{}", text(&r));
}

#[test]
fn a_file_that_is_still_there_was_copied() {
    let r = between(&[("src/orders/till.ts", TILL)], &[("src/orders/till.ts", TILL), ("src/counter/till.ts", TILL)]);
    assert!(r.moved.is_empty(), "{}", text(&r));
    assert_eq!(r.findings.iter().map(|f| f.matter).collect::<Vec<_>>(), [Matter::Copy], "{}", text(&r));
    assert!(r.findings[0].says.contains("same as src/orders/till.ts"), "{}", r.findings[0].says);
}

#[test]
fn a_copy_of_a_moved_file_is_held_against_where_it_is_now() {
    let r = between(&[("src/orders/till.ts", TILL)], &[("src/counter/till.ts", TILL), ("src/kiosk/till.ts", TILL)]);
    assert_eq!(moves(&r), [("src/orders/till.ts", "src/counter/till.ts")], "{}", text(&r));
    assert_eq!(r.findings.iter().map(|f| f.matter).collect::<Vec<_>>(), [Matter::Copy], "{}", text(&r));
    let copy = &r.findings[0];
    assert!(copy.path == "src/kiosk/till.ts" && copy.says.contains("same as src/counter/till.ts"), "{}", text(&r));
}

#[test]
fn a_type_that_moved_to_another_file_is_no_new_type() {
    let details = "export interface ShippingDetails {\n  carrier: string\n  weightGrams: number\n  trackingCode: string\n  postage: number\n  signedFor: boolean\n}\n";
    let rest = "export function postageDue() { return 1 }\n";
    let r = between(&[("src/billing/postage.ts", &format!("{details}{rest}"))], &[("src/billing/postage.ts", rest), ("src/billing/shipping.ts", details)]);
    assert!(r.findings.is_empty(), "{}", text(&r));
}

#[test]
fn what_a_moved_file_used_before_is_no_new_use() {
    // Against the way already: what was there stays quiet, wherever it goes.
    let refund = "import { placeOrderOne } from '../orders/place_one'\nexport function refundInvoice(invoice: number) {\n  return placeOrderOne() - invoice\n}\n";
    let deeper = refund.replace("'../orders/", "'../../orders/");
    let r = between(&[("src/billing/refund.ts", refund)], &[("src/billing/refunds/refund.ts", &deeper)]);
    assert_only_moved(&r, &[("src/billing/refund.ts", "src/billing/refunds/refund.ts")]);
}

#[test]
fn a_use_that_a_move_turned_against_the_way_is_told() {
    let tax = "export function taxOf(sum: number) {\n  return sum / 5\n}\n";
    let user = "import { taxOf } from '../billing/tax'\nexport const bill = () => taxOf(1)\n";
    let after = user.replace("'../billing/tax'", "'../orders/tax'");
    let r = between(&[("src/billing/tax.ts", tax), ("src/billing/bill.ts", user)], &[("src/billing/tax.ts", ""), ("src/orders/tax.ts", tax), ("src/billing/bill.ts", &after)]);
    assert_eq!(r.findings.iter().map(|f| (f.matter, f.path.as_str())).collect::<Vec<_>>(), [(Matter::Direction, "src/billing/bill.ts")], "{}", text(&r));
}

#[test]
fn a_file_that_never_held_anything_of_its_own_was_not_moved() {
    let way = "export * from './parcel'\n";
    let r = between(&[("src/orders/index.ts", way)], &[("src/orders/index.ts", way), ("src/billing/index.ts", way)]);
    assert!(r.moved.is_empty(), "{}", text(&r));
}

#[test]
fn one_line_that_many_files_say_does_not_make_two_of_them_one() {
    let panel = "'use client'\nexport * from './panel_view'\n";
    let menu = "'use client'\nexport * from './menu_view'\n";
    let r = between(&[("src/orders/panel.ts", panel)], &[("src/billing/menu.ts", menu)]);
    assert!(r.moved.is_empty(), "{}", text(&r));
}

#[test]
fn a_file_rewritten_under_another_name_brings_nothing_in_that_the_old_one_did_not() {
    // Too little of it is left, line for line, to call it moved.
    let rewritten = TILL
        .replace("return drawer.set('float', float)", "const opened = float\n  const done = drawer.set('float', opened)\n  return done")
        .replace("return drawer.get('float') === counted", "const held = drawer.get('float')\n  const same = held === counted\n  return same")
        .replace("return drawer.decrby('float', amount)", "const paid = amount\n  const left = drawer.decrby('float', paid)\n  return left");
    let r = between(&[("src/orders/till.ts", TILL)], &[("src/counter/drawer.ts", &rewritten)]);
    assert!(r.moved.is_empty() && r.findings.is_empty(), "{}", text(&r));
}

#[test]
fn a_comment_beside_the_way_to_the_new_place_holds_nothing() {
    let way = "// Moved to the counter; kept for those who still ask here.\nexport * from '../counter/till'\n";
    let r = between(&[("src/orders/till.ts", TILL)], &[("src/orders/till.ts", way), ("src/counter/till.ts", TILL)]);
    assert_eq!(moves(&r), [("src/orders/till.ts", "src/counter/till.ts")], "{}", text(&r));
    assert!(r.findings.is_empty(), "{}", text(&r));
}

#[test]
fn a_header_that_many_files_open_with_does_not_make_two_of_them_one() {
    let header: String = (1..12).map(|n| format!("// Clause {n} of the licence.\n")).collect();
    let one = format!("{header}export const till = 1\n");
    let other = format!("{header}export const drawer = 2\n");
    let r = between(&[("src/orders/till.ts", &one)], &[("src/orders/drawer.ts", &other)]);
    assert!(r.moved.is_empty(), "{}", text(&r));
}
