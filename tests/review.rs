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
    let source = |files: &[(String, String)]| files.iter().fold(MemorySource::new("shop", SourcePolicy { include_tests: false }), |s, (p, t)| s.with(p, t));
    run(&source(&old), &source(&new), &BuiltinLanguages, &|| Ok(builtin::dictionary()), Default::default()).expect("a review")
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
