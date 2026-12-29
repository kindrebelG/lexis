//! Code that is as it is on purpose: nobody would thank us for a note on it.

use lexis_model::{Model, Place};
use lexis_tree::Kind;

/// Written by a program, kept as it was for old data, handed out as a start
/// for somebody else's project, or there to test the rest.
pub fn is_settled(model: &Model, p: Place) -> bool {
    let unit = &model.units[p.file as usize];
    unit.generated || is_settled_path(&model.paths[p.file as usize]) || is_in_tests(model, p)
}

fn is_settled_path(path: &str) -> bool {
    const WHOLE: &[&str] = &["migrations", "migration", "examples", "example", "templates", "tests", "test", "mocks", "fixtures"];
    let mut before = "";
    path.split('/').any(|step| {
        let name = step.split('.').next().unwrap_or(step);
        // `versions/v1` is how things were; `api/v1` is in use.
        let is_old = matches!(before, "versions" | "legacy") && name.starts_with('v') && name[1..].starts_with(|c: char| c.is_ascii_digit());
        before = step;
        WHOLE.contains(&name) || is_old
    })
}

fn is_in_tests(model: &Model, p: Place) -> bool {
    model.around(p).any(|at| model.kind(at) == Kind::Space && matches!(model.name(at), "tests" | "test"))
}

#[cfg(test)]
mod tests {
    use super::is_settled_path;

    #[test]
    fn what_is_kept_on_purpose() {
        for path in ["api/src/database/migrations/2025-a.ts", "catalog/src/versions/v1.rs", "catalog/src/versions/v2/token.rs", "cli/templates/js/seed.js", "engine/src/tests.rs"] {
            assert!(is_settled_path(path), "{path}");
        }
        for path in ["src/api/v1/orders.ts", "src/versions/list.ts", "src/latest/a.ts", "src/templating/index.ts"] {
            assert!(!is_settled_path(path), "{path}");
        }
    }
}
