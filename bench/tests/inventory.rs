//! `bench inventory` on invented fixture directories, run through the built binary.
//!
//! `bench/fixtures/` holds three sources: `agent-a` (two transcript files, one of them in a
//! subdirectory and without a newline after its last line), `agent-b` (one trace file) and
//! `agent-c` (two files of edge cases for the field-stream prototype, see `proto.rs`).
//! Directories that git cannot hold (empty ones, symbolic links) are made per test. The exact
//! output on these fixtures is compared with golden files in `golden.rs`.
// Cargo builds this file for tests only; the attribute tells clippy, so helpers may unwrap,
// expect, panic and index like the tests themselves (clippy.toml).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");

fn inventory(dir: &Path, json: bool) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bench"));
    command.arg("inventory").arg(dir);
    if json {
        command.arg("--json");
    }
    command.output().expect("the bench binary starts")
}

/// Standard output of a successful run.
fn success(out: &Output) -> String {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    String::from_utf8(out.stdout.clone()).expect("output is UTF-8")
}

/// The JSON output of a successful run.
fn json(dir: &Path) -> serde_json::Value {
    serde_json::from_str(&success(&inventory(dir, true))).expect("valid JSON")
}

/// A fresh directory for one test, removed again at the end.
struct Scratch(PathBuf);

impl Scratch {
    fn new(test: &str) -> Self {
        let name = format!("inventory-{}-{test}", std::process::id());
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("scratch directory");
        Self(path)
    }

    fn file(&self, relative: &str, bytes: &[u8]) -> PathBuf {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().expect("a parent")).expect("parent directory");
        fs::write(&path, bytes).expect("scratch file");
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn one_file_directly_in_the_directory_is_the_source_dot() {
    let dir = Path::new(FIXTURES).join("agent-b");
    let expected = "\
| source    | files | lines | bytes | line bytes median | line bytes p99 |
| :-------- | ----: | ----: | ----: | ----------------: | -------------: |
| .         |     1 |     6 |  1892 |               353 |            458 |
| **total** |     1 |     6 |  1892 |               353 |            458 |
";
    assert_eq!(success(&inventory(&dir, false)), expected);
}

#[test]
fn empty_directory_has_only_the_total() {
    let scratch = Scratch::new("empty");
    let table = "\
| source    | files | lines | bytes | line bytes median | line bytes p99 |
| :-------- | ----: | ----: | ----: | ----------------: | -------------: |
| **total** |     0 |     0 |     0 |                 - |              - |
";
    assert_eq!(success(&inventory(&scratch.0, false)), table);
    let total = serde_json::json!({
        "files": 0, "lines": 0, "bytes": 0, "line_bytes_median": null, "line_bytes_p99": null
    });
    assert_eq!(
        json(&scratch.0),
        serde_json::json!({ "sources": [], "total": total })
    );
}

#[test]
fn last_line_without_newline_counts() {
    let scratch = Scratch::new("final-newline");
    scratch.file("with/a.jsonl", b"{}\n{\"k\":1}\n");
    scratch.file("without/a.jsonl", b"{}\n{\"k\":1}");
    let report = json(&scratch.0);
    let numbers = |index: usize| {
        let source = &report["sources"][index];
        ["lines", "bytes", "line_bytes_median", "line_bytes_p99"].map(|key| source[key].clone())
    };
    assert_eq!(report["sources"][0]["source"], "with");
    assert_eq!(numbers(0), [2, 11, 2, 7].map(serde_json::Value::from));
    assert_eq!(report["sources"][1]["source"], "without");
    assert_eq!(numbers(1), [2, 10, 2, 7].map(serde_json::Value::from));
}

#[test]
fn sources_are_read_recursively_and_empty_ones_are_listed() {
    let scratch = Scratch::new("nested");
    fs::create_dir(scratch.0.join("empty")).expect("empty source");
    scratch.file("deep/a/b/c.jsonl", b"{}\n");
    scratch.file("deep/d.jsonl", b"");
    scratch.file("top.jsonl", b"{}\n{}\n");
    let table = "\
| source    | files | lines | bytes | line bytes median | line bytes p99 |
| :-------- | ----: | ----: | ----: | ----------------: | -------------: |
| .         |     1 |     2 |     6 |                 2 |              2 |
| deep      |     2 |     1 |     3 |                 2 |              2 |
| empty     |     0 |     0 |     0 |                 - |              - |
| **total** |     3 |     3 |     9 |                 2 |              2 |
";
    assert_eq!(success(&inventory(&scratch.0, false)), table);
}

#[cfg(unix)]
#[test]
fn symbolic_links_are_not_followed() {
    use std::os::unix::fs::symlink;

    let scratch = Scratch::new("links");
    let real = scratch.file("source/real.jsonl", b"{}\n");
    symlink(&real, scratch.0.join("source/link.jsonl")).expect("file link");
    symlink(scratch.0.join("source"), scratch.0.join("linked")).expect("directory link");
    symlink(&real, scratch.0.join("top.jsonl")).expect("top-level link");
    let report = json(&scratch.0);
    let sources = report["sources"].as_array().expect("a list");
    assert_eq!(sources.len(), 1, "{report}");
    assert_eq!(sources[0]["source"], "source");
    assert_eq!(sources[0]["files"], 1);
}

#[test]
fn output_has_numbers_and_source_names_only() {
    let sources = ["agent-a", "agent-b", "agent-c"];
    let report = json(Path::new(FIXTURES));
    let rows = report["sources"].as_array().expect("a list");
    for row in rows.iter().chain([&report["total"]]) {
        for (key, value) in row.as_object().expect("an object") {
            if key == "source" {
                assert!(
                    sources.contains(&value.as_str().expect("a name")),
                    "{value}"
                );
            } else {
                assert!(value.is_u64(), "{key}: {value}");
            }
        }
    }

    let table = success(&inventory(Path::new(FIXTURES), false));
    for line in table.lines().skip(2) {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        assert!(
            sources.contains(&cells[1]) || cells[1] == "**total**",
            "{line}"
        );
        for cell in &cells[2..cells.len() - 1] {
            assert!(cell.chars().all(|c| c.is_ascii_digit()), "{line}");
        }
    }

    for name in ["session", "trace", "archive", "edge", "jsonl"] {
        assert!(!table.contains(name), "{name}");
        assert!(!report.to_string().contains(name), "{name}");
    }
}

#[test]
fn missing_directory_is_an_error() {
    let scratch = Scratch::new("missing");
    let missing = scratch.0.join("missing");
    let out = inventory(&missing, false);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stdout, b"");
    let stderr = String::from_utf8(out.stderr).expect("UTF-8");
    let expected = format!("bench inventory: {}: ", missing.display());
    assert!(stderr.starts_with(&expected), "{stderr}");
}

#[test]
fn a_file_instead_of_a_directory_is_an_error() {
    let dir = Path::new(FIXTURES).join("agent-b/trace-1.jsonl");
    let out = inventory(&dir, true);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stdout, b"");
}
