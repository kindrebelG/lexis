//! Anti-leakage tests: canaries in every channel that must stay closed, and
//! mutations of where documents live that must change nothing.

use lexis::adapters::languages::BuiltinLanguages;
use lexis::adapters::lexicon::builtin;
use lexis::adapters::similarity::cpu::CpuSimilarity;
use lexis::adapters::sources::admission::SourcePolicy;
use lexis::adapters::sources::memory::MemorySource;
use lexis::application::blind;
use lexis::core::contexts::{discover, Params};
use lexis::core::reading::profile::{profile, Profile, Weights};
use lexis::ports::{LanguageCatalog, SourceRepository};

/// One document per language with an invoice in its code and a different
/// canary in each closed channel.
const CANARIES: &[(&str, &str)] = &[
    ("walrus/walrus.py", "from walrus.pelican import Pelican\nimport walrus\n# giraffe\ndef charge_invoice(invoice):\n    \"\"\"giraffe\"\"\"\n    walrus.settle(invoice, 'giraffe')\n"),
    ("walrus/walrus.ts", "import {\n  Pelican,\n} from \"../walrus/pelican\";\nexport * from './walrus';\nconst w = require('walrus');\n/* giraffe */\nexport function chargeInvoice(invoice) { settle(invoice, `giraffe`); } // giraffe\n"),
    ("walrus/walrus.go", "package walrus\nimport (\n\t\"app/pelican\"\n)\n// giraffe\nfunc ChargeInvoice(invoice Invoice) { pelican.Settle(invoice, \"giraffe\") }\n"),
    ("walrus/walrus.rs", "//! giraffe\npub mod pelican;\nuse crate::walrus::{\n    pelican::Pelican,\n};\npub fn charge_invoice(invoice: &Invoice) { walrus::settle(invoice, \"giraffe\"); }\n"),
    ("walrus/Walrus.java", "package app.walrus;\nimport app.walrus.Pelican;\n/** giraffe */\nclass Billing { void chargeInvoice(Invoice invoice) { settle(invoice, \"giraffe\"); } }\n"),
    ("walrus/walrus.cs", "using App.Pelican;\nnamespace App.Walrus {\nclass Billing { void ChargeInvoice(Invoice invoice) { Settle(invoice, \"giraffe\"); } }\n}\n"),
];

fn read(path: &str, text: &str, weights: &Weights) -> Profile {
    profile(path, text, BuiltinLanguages.language_of(path).unwrap(), &builtin::dictionary(), weights).unwrap()
}

fn holds(p: &Profile, word: &str) -> bool {
    p.terms.contains_key(word) || p.passages.iter().any(|x| x.terms.contains_key(word))
}

#[test]
fn canaries_never_enter_an_identifiers_only_profile() {
    for (path, text) in CANARIES {
        let open = read(path, text, &Weights::default());
        let strict = read(path, text, &Weights::IDENTIFIERS);
        for canary in ["walrus", "pelican", "giraffe"] {
            assert!(holds(&open, canary), "{path}: the canary {canary} must be readable to begin with");
            assert!(!holds(&strict, canary), "{path}: {canary} leaked: {:?}", strict.terms.keys());
        }
        assert!(holds(&strict, "invoice"), "{path}: the code itself must still be read");
    }
}

#[test]
fn a_zero_weight_inserts_no_key() {
    let (path, text) = CANARIES[0];
    let closed = [
        ("giraffe", Weights { comment: 0.0, string: 0.0, ..Weights::default() }),
        ("pelican", Weights { imports: 0.0, ..Weights::default() }),
        ("walrus", Weights { imports: 0.0, path: 0.0, ..Weights::default() }),
        ("invoice", Weights { code: 0.0, ..Weights::default() }),
    ];
    for (word, weights) in closed {
        let p = read(path, text, &weights);
        assert!(!holds(&p, word), "{word} is present at weight {:?}", p.terms.get(word));
    }
}

/// Two small contexts, placed by `place(context, n)`.
fn shop(name: &str, dictionary: &str, place: impl Fn(&str, usize) -> String) -> MemorySource {
    let mut s = MemorySource::new(name, SourcePolicy { include_tests: false }).with(".lexis.dict", dictionary);
    for (context, words) in [("billing", ["invoice", "payment", "refund"]), ("shipping", ["parcel", "courier", "pallet"])] {
        for n in 0..5 {
            let [a, b, c] = [words[n % 3], words[(n + 1) % 3], words[2 - n % 3]];
            s = s.with(&place(context, n), &format!("def handle_{a}({a}, {b}):\n    {a}.{b} = {c}_{a}\n    return {n}\ndef check_{c}({c}): pass\n"));
        }
    }
    s
}

/// Groups by content: (words of the document, its group).
fn grouping(source: &MemorySource) -> Vec<(String, Option<usize>)> {
    let read = blind::read(source, &source.list().unwrap(), &BuiltinLanguages, builtin::dictionary(), &Weights::IDENTIFIERS);
    let found = discover(&read.corpus, &CpuSimilarity, &Params::default(), None);
    assert!(found.contexts.len() > 1, "the fixture must have groups to compare");
    let mut out: Vec<_> = read.paths.iter().map(|p| source.read(p).unwrap()).zip(found.file_ctx).collect();
    out.sort();
    out
}

#[test]
fn moving_renaming_and_hinting_change_nothing() {
    let here = grouping(&shop("shop", "", |c, n| format!("{c}/{c}_{n}.py")));
    let flat = grouping(&shop("parcel", "[stop]\ninvoice parcel\n", |c, n| format!("z{}{n}.py", c.len())));
    let swapped = grouping(&shop("invoice", "[domain]\nhandle\n", |c, n| {
        format!("{}/deep/{}.py", if n % 2 == 0 { "billing" } else { "shipping" }, 9 - n + c.len())
    }));
    assert_eq!(here, flat);
    assert_eq!(here, swapped);
}

#[test]
fn a_variable_named_like_a_directory_is_read_everywhere() {
    // Found by the held-out run: `invoice.` was taken for a module only when
    // a directory called `invoice` was imported.
    for (path, import, body) in [
        ("a.go", "import \"app/invoice\"\n", "func Close(invoice Invoice) { invoice.total }\n"),
        ("a.py", "from app.invoice import store\n", "def close(invoice):\n    return invoice.total\n"),
        ("a.ts", "import { x } from \"../invoice/x\";\n", "export function close(invoice) { return invoice.total; }\n"),
        ("a.rs", "use crate::invoice::store;\n", "fn close(invoice: &Invoice) { invoice.total() }\n"),
        ("A.java", "import app.invoice.Store;\n", "class A { void close(Invoice invoice) { invoice.total(); } }\n"),
    ] {
        let (with, without) = (read(path, &format!("{import}{body}"), &Weights::IDENTIFIERS), read(path, body, &Weights::IDENTIFIERS));
        assert_eq!(with.terms["invoice"], without.terms["invoice"], "{path}");
    }
}

#[test]
fn an_alias_in_csharp_is_left_out() {
    let p = read("c.cs", "using Walrus = App.Pelican;\nclass Billing { void Charge(Invoice invoice) { Walrus.Settle(invoice.ledger); } }\n", &Weights::IDENTIFIERS);
    assert!(!holds(&p, "walrus") && !holds(&p, "pelican") && holds(&p, "invoice"));
}

#[test]
fn a_blind_corpus_does_not_hold_the_paths() {
    let source = shop("walrus", "", |c, n| format!("walrus/{c}{n}.py"));
    let read = blind::read(&source, &source.list().unwrap(), &BuiltinLanguages, builtin::dictionary(), &Weights::IDENTIFIERS);
    assert!(read.corpus.files.iter().all(|f| !f.path.contains("walrus") && !f.path.contains('/')));
    assert_eq!(read.corpus.modules.len(), 1);
    assert!(!read.corpus.vocab.terms.iter().any(|t| t == "walrus"));
}
