//! Which files of a repository are admitted as source, judged by name alone.

/// Directories that are almost never hand-written source.
pub const SKIP_DIRS: &[&str] = &[
    "node_modules", "target", "dist", "build", "out", "vendor", "third_party", "__pycache__",
    ".venv", "venv", "env", ".next", ".nuxt", ".svelte-kit", "Pods", "DerivedData", ".git",
    "coverage", ".turbo", ".cache", "bower_components", "site-packages", "generated", "gen",
];

/// Directories that hold tests and fixtures.
pub const TEST_DIRS: &[&str] = &[
    "test", "tests", "__tests__", "spec", "specs", "__fixtures__", "fixtures", "testdata",
    "__snapshots__", "__mocks__", "e2e", "testing", "benches", "benchmark", "benchmarks",
];

#[derive(Clone, Copy, Debug)]
pub struct SourcePolicy {
    /// Include tests, specs and fixtures. Off by default: their vocabulary
    /// describes the test harness more than the product.
    pub include_tests: bool,
}

impl SourcePolicy {
    /// Should a directory with this name be descended into?
    pub fn admits_dir(&self, name: &str) -> bool {
        !(SKIP_DIRS.contains(&name) || (!self.include_tests && is_test_dir(name)))
    }

    /// Should a file with this name be considered?
    pub fn admits_file(&self, name: &str) -> bool {
        (self.include_tests || !is_test_file(name)) && !is_released(name) && !is_lockfile(name) && crate::adapters::languages::detect(name).is_some()
    }
}

/// `tests`, and a project of tests beside the one it is for: `Shop.Tests`.
fn is_test_dir(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    TEST_DIRS.contains(&name.as_str()) || name.rsplit_once('.').is_some_and(|(_, last)| ["test", "tests"].contains(&last))
}

/// `jquery-3.5.1.js`, `chart.min.js`: somebody else's, as it was released.
pub fn is_released(name: &str) -> bool {
    let version = name.rsplit_once('-').map_or("", |x| x.1);
    name.contains(".min.") || version.starts_with(|c: char| c.is_ascii_digit()) && version.matches('.').count() >= 2
}

/// `pnpm-lock.yaml`, `.terraform.lock.hcl`: written by a package manager.
fn is_lockfile(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(stem, ending)| ["yaml", "yml", "toml", "hcl"].contains(&ending) && (stem.ends_with("-lock") || stem.ends_with(".lock")))
}

/// True for files that are tests by naming convention.
pub fn is_test_file(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.contains(".test.") || n.contains(".test-d.") || n.contains(".spec.") || n.ends_with("_test.go") || n.ends_with("_test.py")
        || n.starts_with("test_") || n.ends_with("_spec.rb") || n.ends_with("tests.swift")
        || n.ends_with("test.java") || n.ends_with("test.kt") || n.ends_with("_tests.rs") || n.contains(".stories.")
}

/// Barrel and manifest files (`mod.rs`, `index.ts`, `Cargo.toml`…) list
/// other modules rather than doing anything; they would glue unrelated
/// contexts together.
pub fn is_hub(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    matches!(
        name,
        "mod.rs" | "lib.rs" | "__init__.py" | "Cargo.toml" | "package.json" | "pyproject.toml" | "go.mod" | "build.gradle"
    ) || name.split_once('.').is_some_and(|(stem, ext)| stem == "index" && matches!(ext, "ts" | "js" | "tsx" | "jsx" | "mjs"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_package_manager_wrote_is_no_source() {
        let policy = SourcePolicy { include_tests: true };
        for name in ["pnpm-lock.yaml", "conda-lock.yml", ".terraform.lock.hcl"] {
            assert!(!policy.admits_file(name), "{name}");
        }
        for name in ["lock.rs", "file-lock.ts", "block.yaml", "deadlock.py"] {
            assert!(policy.admits_file(name), "{name}");
        }
    }
}
