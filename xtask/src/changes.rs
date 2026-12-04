//! `changes`: whether a change needs the heavy checks, for the `changes` job of CI.
//!
//! The workflow appends the one line this prints, `code=true` or `code=false`, to
//! `$GITHUB_OUTPUT` and skips the jobs `static`, `cargo-test` and `acceptance` on `code=false`;
//! the `docs` job runs on every change. `code=false` only when every file that changed since
//! the base is documentation (see [`is_docs`]). In doubt every check runs: without a base (a
//! push to `main`), when git fails and when nothing changed. See
//! `docs/adr/0008-path-filter-for-documentation-only-changes.md`.

use std::path::Path;

use crate::repo;

/// Whether a changed file, relative to the repository root with `/`, is documentation only:
/// `README.md` and `LICENSE-*` at the top, and Markdown files (`.md`, lower case) anywhere below
/// `docs/`. No build reads them, and the checks that do (ADR numbers, `.editorconfig`, links)
/// run in the `docs` job.
pub fn is_docs(path: &str) -> bool {
    let top_level = !path.contains('/');
    let markdown = Path::new(path).extension().is_some_and(|ext| ext == "md");
    path == "README.md"
        || (top_level && path.starts_with("LICENSE-"))
        || (path.starts_with("docs/") && markdown)
}

/// Whether the heavy checks must run for the files that changed since `base`, and why, in one
/// line for standard error.
pub fn classify(base: &str, changed: &[String]) -> (bool, String) {
    let count = changed.len();
    if count == 0 {
        return (
            true,
            format!("nothing changed since {base}: every check runs"),
        );
    }
    match changed.iter().find(|path| !is_docs(path)) {
        Some(code) => (
            true,
            format!(
                "{count} file(s) changed since {base}, {code} is not documentation: \
                 every check runs"
            ),
        ),
        None => (
            false,
            format!(
                "{count} file(s) changed since {base}, documentation only: \
                 the heavy checks are skipped"
            ),
        ),
    }
}

/// Asks git in `root` which files changed since `base` and classifies them, see [`classify`].
/// Without a base, or when git fails, every check runs.
pub fn run(root: &Path, base: Option<&str>) -> (bool, String) {
    let Some(base) = base else {
        return (true, "no base given: every check runs".to_owned());
    };
    // The changes of the branch alone: since the commit where it left the base. A renamed file
    // counts at its old path too. `--end-of-options` keeps a base starting with `-` from being
    // read as an option.
    let range = format!("{base}...HEAD");
    let args = [
        "diff",
        "--name-only",
        "--no-renames",
        "-z",
        "--end-of-options",
        &range,
        "--",
    ];
    match repo::git(root, &args, &[]).and_then(|output| repo::fields(&output)) {
        Ok(changed) => classify(base, &changed),
        Err(err) => (true, format!("{err}: every check runs")),
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn paths(paths: &[&str]) -> Vec<String> {
        paths.iter().map(|path| (*path).to_owned()).collect()
    }

    #[test]
    fn documentation_is_the_readme_the_licenses_and_markdown_below_docs() {
        for docs in [
            "README.md",
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "docs/testset.md",
            "docs/adr/0008-path-filter.md",
            "docs/deep/down/notes.md",
        ] {
            assert!(is_docs(docs), "{docs}");
        }
        for code in [
            "Cargo.toml",
            "scripts/ci.sh",
            "xtask/src/main.rs",
            "bench/README.md",
            "bench/LICENSE-MIT",
            "bench/docs/notes.md",
            "CHANGELOG.md",
            "LICENSE",
            "README.txt",
            "docs/diagram.png",
            "docs/notes.MD",
            "docs/adr",
            "docs/.md",
            "docs/notes.md.orig",
            "docsx/notes.md",
            ".github/workflows/ci.yml",
            "",
        ] {
            assert!(!is_docs(code), "{code}");
        }
    }

    #[test]
    fn documentation_only_skips_the_heavy_checks() {
        let changed = paths(&["README.md", "docs/adr/0008-path-filter.md", "LICENSE-MIT"]);
        assert_eq!(
            classify("origin/main", &changed),
            (
                false,
                "3 file(s) changed since origin/main, documentation only: \
                 the heavy checks are skipped"
                    .to_owned()
            )
        );
    }

    #[test]
    fn one_code_file_runs_every_check() {
        let changed = paths(&["README.md", "xtask/src/main.rs", "Cargo.toml"]);
        assert_eq!(
            classify("origin/main", &changed),
            (
                true,
                "3 file(s) changed since origin/main, xtask/src/main.rs is not documentation: \
                 every check runs"
                    .to_owned()
            )
        );
    }

    #[test]
    fn nothing_changed_runs_every_check() {
        assert_eq!(
            classify("origin/main", &[]),
            (
                true,
                "nothing changed since origin/main: every check runs".to_owned()
            )
        );
    }

    #[test]
    fn without_a_base_every_check_runs() {
        assert_eq!(
            run(Path::new("."), None),
            (true, "no base given: every check runs".to_owned())
        );
    }

    /// A relative path as git prints it: one to four names separated by `/`.
    const PATH: &str = "[a-z0-9_-]{1,8}(/[a-z0-9_-]{1,8}){0,3}";

    proptest! {
        #[test]
        fn markdown_below_docs_alone_skips_the_heavy_checks(
            names in prop::collection::vec(PATH, 1..10),
        ) {
            let changed: Vec<String> = names.iter().map(|name| format!("docs/{name}.md")).collect();
            prop_assert!(!classify("base", &changed).0);
        }

        #[test]
        fn any_file_outside_docs_runs_every_check(
            names in prop::collection::vec(PATH, 0..10),
            code in "(src|bench|xtask|scripts)/[a-z0-9_-]{1,8}\\.(rs|sh|toml|md)",
            at in any::<prop::sample::Index>(),
        ) {
            let mut changed: Vec<String> = names.iter().map(|name| format!("docs/{name}.md")).collect();
            changed.insert(at.index(changed.len().saturating_add(1)), code.clone());
            let (needs_code, reason) = classify("base", &changed);
            prop_assert!(needs_code);
            prop_assert!(reason.contains(&format!("{code} is not documentation")), "{reason}");
        }
    }
}
