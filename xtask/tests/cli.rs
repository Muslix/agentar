//! Runs the built `xtask` binary the way `scripts/ci.sh` does.
// Cargo builds this file for tests only; the attribute tells clippy, so helpers may unwrap,
// expect, panic and index like the tests themselves (clippy.toml).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Runs xtask with `args` in the directory `cwd`.
fn xtask(cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("the xtask binary starts")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("output is UTF-8")
}

/// An empty directory of its own for each test, below cargo's scratch directory for tests.
fn scratch(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("xtask-cli")
        .join(test);
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Writes an empty Markdown file for each name into `dir`.
fn files(dir: &Path, names: &[&str]) {
    fs::create_dir_all(dir).unwrap();
    for name in names {
        fs::write(dir.join(name), "").unwrap();
    }
}

#[test]
fn a_duplicate_adr_number_is_found() {
    let cwd = scratch("duplicate");
    files(
        &cwd.join("adr"),
        &["0001-a.md", "0002-b.md", "0002-c.md", "README.md"],
    );
    let out = xtask(&cwd, &["check-adr-numbers", "adr"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        text(&out.stderr),
        "xtask check-adr-numbers: ADR number 0002 is used by 0002-b.md, 0002-c.md\n\
         xtask check-adr-numbers: rename the ADR of your branch to the next free number, 0003: \
         its file name, its title and every link to it\n"
    );
    assert_eq!(text(&out.stdout), "");
}

#[test]
fn distinct_adr_numbers_pass() {
    let cwd = scratch("distinct");
    files(
        &cwd.join("adr"),
        &["0000-template.md", "0001-a.md", "0002-b.md", "002-c.md"],
    );
    let out = xtask(&cwd, &["check-adr-numbers", "adr"]);
    assert!(out.status.success());
    assert_eq!(
        text(&out.stdout),
        "xtask check-adr-numbers: 3 numbered files in adr, each number used once\n"
    );
    assert_eq!(text(&out.stderr), "");
}

#[test]
fn the_default_directory_is_docs_adr() {
    let cwd = scratch("default");
    files(&cwd.join("docs/adr"), &["0001-a.md", "0001-b.md"]);
    let out = xtask(&cwd, &["check-adr-numbers"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).starts_with(
            "xtask check-adr-numbers: ADR number 0001 is used by 0001-a.md, 0001-b.md\n"
        )
    );
}

#[test]
fn a_missing_directory_is_an_error() {
    let cwd = scratch("missing");
    let out = xtask(&cwd, &["check-adr-numbers", "nowhere"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).starts_with("xtask check-adr-numbers: cannot read nowhere: "),
        "{}",
        text(&out.stderr)
    );
    assert_eq!(text(&out.stdout), "");
}

#[test]
fn the_adrs_of_this_repository_have_distinct_numbers() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = xtask(&root, &["check-adr-numbers"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
}

#[test]
fn help_lists_the_commands() {
    let cwd = scratch("help");
    for spelling in ["help", "--help", "-h"] {
        let out = xtask(&cwd, &[spelling]);
        assert!(out.status.success(), "{spelling}");
        let help = text(&out.stdout);
        assert!(help.contains("Usage: xtask <COMMAND>"), "{spelling}");
        assert!(help.contains("\n  check-adr-numbers [DIR]  "), "{spelling}");
        assert_eq!(text(&out.stderr), "", "{spelling}");
    }
}

#[test]
fn a_wrong_command_line_prints_help_and_fails() {
    let cwd = scratch("usage");
    for (args, message) in [
        (&[][..], "xtask: no command given\n"),
        (&["pack"][..], "xtask: unknown command 'pack'\n"),
        (
            &["check-adr-numbers", "a", "b"][..],
            "xtask: too many arguments for 'check-adr-numbers'\n",
        ),
    ] {
        let out = xtask(&cwd, args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        let stderr = text(&out.stderr);
        assert!(stderr.starts_with(message), "{stderr}");
        assert!(stderr.contains("Usage: xtask <COMMAND>"), "{stderr}");
        assert_eq!(text(&out.stdout), "", "{args:?}");
    }
}
