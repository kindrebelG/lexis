//! Architecture fitness tests: the hexagon's dependency rules, plus proof
//! that the use case runs on injected ports alone.

use lexis::adapters::languages::BuiltinLanguages;
use lexis::adapters::lexicon::builtin;
use lexis::adapters::similarity::cpu::CpuSimilarity;
use lexis::adapters::sources::admission::SourcePolicy;
use lexis::adapters::sources::memory::MemorySource;
use lexis::application::analyze::{Analyzer, Settings};
use lexis::application::intake::{Ports};
use lexis::core::contexts::space::vector::Row;
use lexis::ports::SimilarityEngine;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

fn sources(dir: &str) -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(dir);
    let mut out = vec![];
    let mut stack = vec![root];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push((p.display().to_string(), std::fs::read_to_string(&p).unwrap()));
            }
        }
    }
    out
}

fn file(name: &str) -> (String, String) {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(name);
    (p.display().to_string(), std::fs::read_to_string(&p).unwrap())
}

fn assert_free_of(files: &[(String, String)], forbidden: &[&str]) {
    for (path, text) in files {
        for f in forbidden {
            assert!(!text.contains(f), "{path} must not depend on `{f}`");
        }
    }
}

/// Things that mean IO, devices, terminals or a specific outer layer.
const OUTSIDE: &[&str] = &[
    "std::fs", "std::io", "std::process", "std::env", "std::path", "wgpu", "ignore::", "terminal_size",
    "crate::adapters", "crate::application", "println!", "eprintln!", "include_str!", "serde",
];

#[test]
fn core_is_pure() {
    assert_free_of(&sources("core"), &[OUTSIDE, &["crate::ports::Renderer", "crate::ports::SourceRepository", "crate::ports::LanguageCatalog"]].concat());
}

#[test]
fn application_depends_only_on_core_and_ports() {
    let inner: Vec<&str> = OUTSIDE.iter().copied().filter(|f| *f != "crate::application").collect();
    assert_free_of(&sources("application"), &inner);
}

#[test]
fn ports_depend_only_on_core() {
    assert_free_of(&[file("ports.rs")], OUTSIDE);
}

#[test]
fn adapters_do_not_reach_into_the_application() {
    assert_free_of(&sources("adapters"), &["crate::application"]);
}

/// A similarity engine that counts calls and delegates to the CPU engine.
#[derive(Default)]
struct Spy {
    knn: AtomicUsize,
    gram: AtomicUsize,
}

impl SimilarityEngine for Spy {
    fn knn(&self, rows: &[Row], dim: usize, k: usize) -> Vec<Row> {
        self.knn.fetch_add(1, Ordering::SeqCst);
        CpuSimilarity.knn(rows, dim, k)
    }
    fn gram(&self, rows: &[Row], dim: usize) -> Vec<f32> {
        self.gram.fetch_add(1, Ordering::SeqCst);
        CpuSimilarity.gram(rows, dim)
    }
    fn describe(&self) -> String {
        "spy".into()
    }
    fn accelerated(&self) -> bool {
        false
    }
}

#[test]
fn analyzer_runs_on_injected_ports() {
    let billing = |n: usize| {
        format!(
            "// Invoice {n}: charge the customer, apply payment, issue refund credit.\n\
             export function invoiceTotal{n}(invoice, customer, payment) {{ return invoice.amount - payment.amount + customer.credit; }}\n\
             export function refundInvoice{n}(invoice, refund, customer) {{ customer.credit += refund.amount; return invoice; }}\n"
        )
    };
    let infra = |n: usize| {
        format!(
            "// Upload {n}: put object into the s3 bucket over http with a redis cache.\n\
             export async function upload{n}(s3, bucket, redis, http) {{ await s3.putObject(bucket); await redis.set(bucket); return http.request(bucket); }}\n\
             export function cacheKey{n}(redis, bucket, s3) {{ return redis.key(s3.bucket(bucket)); }}\n"
        )
    };
    let mut src = MemorySource::new("memshop", SourcePolicy { include_tests: false });
    for i in 0..4 {
        src = src.with(&format!("billing/invoice{i}.ts"), &billing(i)).with(&format!("infra/upload{i}.ts"), &infra(i));
    }
    src = src.with("billing/invoice.test.ts", &billing(9)).with(".lexis.dict", "[domain]\nrefund\n");

    let spy = Spy::default();
    let ports = Ports { source: &src, languages: &BuiltinLanguages, similarity: &spy };
    let analysis = Analyzer::new(ports, builtin::dictionary(), Settings::default()).run().expect("analysis");

    assert_eq!(analysis.name, "memshop");
    assert_eq!(analysis.engine, "spy");
    assert_eq!(analysis.corpus.files.len(), 8, "test file excluded by the policy");
    assert_eq!(spy.knn.load(Ordering::SeqCst), 1, "contexts use the injected engine");
    assert_eq!(spy.gram.load(Ordering::SeqCst), 1, "the map uses the injected engine");
    let alt = |p: &str| analysis.abstraction.modules[analysis.corpus.modules.iter().position(|m| m.path == p).unwrap()].altitude.unwrap();
    assert!(alt("billing") > alt("infra") + 0.3, "billing {} infra {}", alt("billing"), alt("infra"));
}

/// A new directory must be given one of the rules above.
#[test]
fn every_directory_has_a_rule() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for entry in std::fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        assert!(!entry.path().is_dir() || ["adapters", "application", "cli", "core"].contains(&name.as_str()), "no rule for src/{name}");
    }
}
