//! `bench proto` on the invented fixtures and on files that git cannot hold, run through the
//! built binary.
//!
//! `bench/fixtures/agent-c/edge-cases.jsonl` holds the lines that break other tools: Unicode
//! and control escapes, `\/`, integers beyond 64 bits, exponents, `-0.0`, duplicate keys,
//! whitespace around every token, values that are not objects, and three lines stored
//! unchanged (an empty line, a plain log line and a line cut off in the middle). The exact
//! output on the fixtures is compared with golden files in `golden.rs`.
// Cargo builds this file for tests only; the attribute tells clippy, so helpers may unwrap,
// expect, panic and index like the tests themselves (clippy.toml).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");

fn proto(dir: &Path, json: bool) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bench"));
    command.arg("proto").arg(dir);
    if json {
        command.arg("--json");
    }
    command.output().expect("the bench binary starts")
}

/// The JSON output of a successful run.
fn json(dir: &Path) -> serde_json::Value {
    let out = proto(dir, true);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    serde_json::from_slice(&out.stdout).expect("valid JSON")
}

/// A fresh directory for one test, removed again at the end.
struct Scratch(PathBuf);

impl Scratch {
    fn new(test: &str) -> Self {
        let name = format!("proto-{}-{test}", std::process::id());
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("scratch directory");
        Self(path)
    }

    fn file(&self, relative: &str, bytes: &[u8]) {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().expect("a parent")).expect("parent directory");
        fs::write(&path, bytes).expect("scratch file");
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn every_fixture_comes_back_bit_for_bit() {
    let report = json(Path::new(FIXTURES));
    let total = &report["total"];
    assert_eq!(total["files"], 4, "{report}");
    assert_eq!(total["files_bit_exact"], 4, "{report}");
    let fallback: Vec<(&str, u64)> = report["sources"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|row| {
            let name = row["source"].as_str().expect("a name");
            (name, row["fallback_lines"].as_u64().expect("a count"))
        })
        .collect();
    assert_eq!(fallback, [("agent-a", 0), ("agent-b", 0), ("agent-c", 3)]);
}

#[test]
fn files_that_git_cannot_hold_come_back_too() {
    let scratch = Scratch::new("bytes");
    // CRLF line ends, bytes that are not UTF-8, a byte order mark, no newline at the end.
    scratch.file("crlf/a.jsonl", b"{\"a\": 1}\r\n[\"x\", 2]\r\n");
    scratch.file("latin1/b.jsonl", b"{\"name\":\"caf\xe9\"}\n\xff\xfe\n");
    scratch.file("bom/c.jsonl", b"\xef\xbb\xbf{\"a\":1}\n{\"a\":2}");
    scratch.file("empty/d.jsonl", b"");
    let report = json(&scratch.0);
    let total = &report["total"];
    assert_eq!(total["files"], 4, "{report}");
    assert_eq!(total["files_bit_exact"], 4, "{report}");
    assert_eq!(total["lines"], 6, "{report}");
    // The line that is not JSON and the line with the byte order mark.
    assert_eq!(total["fallback_lines"], 2, "{report}");
}

#[cfg(unix)]
#[test]
fn files_in_the_directory_itself_are_the_source_dot_and_links_are_not_followed() {
    use std::os::unix::fs::symlink;

    let scratch = Scratch::new("layout");
    scratch.file("top.jsonl", b"{}\n");
    scratch.file("source/deeper/real.jsonl", b"{\"a\":1}\n");
    symlink(scratch.0.join("top.jsonl"), scratch.0.join("link.jsonl")).expect("top-level link");
    symlink(
        scratch.0.join("top.jsonl"),
        scratch.0.join("source/link.jsonl"),
    )
    .expect("file link");
    let report = json(&scratch.0);
    let files: Vec<(&str, u64)> = report["sources"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|row| {
            (
                row["source"].as_str().expect("a name"),
                row["files"].as_u64().expect("a count"),
            )
        })
        .collect();
    assert_eq!(files, [(".", 1), ("source", 1)]);
}

#[test]
fn output_has_numbers_and_source_names_only() {
    let report = json(Path::new(FIXTURES));
    let sources = ["agent-a", "agent-b", "agent-c"];
    let rows = report["sources"].as_array().expect("a list");
    for row in rows.iter().chain([&report["total"]]) {
        for (key, value) in row.as_object().expect("an object") {
            if key == "source" {
                assert!(sources.contains(&value.as_str().expect("a name")));
            } else {
                assert!(value.is_u64(), "{key}: {value}");
            }
        }
    }
    let out = proto(Path::new(FIXTURES), false);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let table = String::from_utf8(out.stdout).expect("UTF-8");
    for line in table.lines().skip(2) {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        assert!(sources.contains(&cells[1]) || cells[1] == "**total**");
        for cell in &cells[2..cells.len() - 1] {
            assert!(cell.chars().all(|c| c.is_ascii_digit()), "{line}");
        }
    }
    for text in [table, report.to_string()] {
        for name in ["session", "trace", "edge", "jsonl", "type", "assistant"] {
            assert!(!text.contains(name), "{name}");
        }
    }
}

#[test]
fn missing_directory_is_an_error() {
    let scratch = Scratch::new("missing");
    let missing = scratch.0.join("missing");
    let out = proto(&missing, false);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stdout, b"");
    let stderr = String::from_utf8(out.stderr).expect("UTF-8");
    let expected = format!("bench proto: {}: ", missing.display());
    assert!(stderr.starts_with(&expected), "{stderr}");
}
