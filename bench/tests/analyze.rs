//! `bench analyze` on the invented fixtures, run through the built binary.
//!
//! `bench/fixtures/` holds two sources in two formats: `agent-a`, transcripts in the layout of
//! Claude Code sessions (UUIDs, timestamps, tool results, a base64 image, a file read twice in
//! one session and once in an earlier one), and `agent-b`, `OpenTelemetry` `GenAI` spans (epoch
//! timestamps in nanoseconds, tool call results, a line cut off by a killed writer). The exact
//! output on these fixtures is compared with golden files in `golden.rs`.
// Cargo builds this file for tests only; the attribute tells clippy, so helpers may unwrap,
// expect, panic and index like the tests themselves (clippy.toml).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");

fn analyze(dir: &Path, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bench"))
        .arg("analyze")
        .arg(dir)
        .args(extra)
        .output()
        .expect("the bench binary starts")
}

/// Standard output of a successful run.
fn success(out: &Output) -> String {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    String::from_utf8(out.stdout.clone()).expect("output is UTF-8")
}

/// The JSON output of a successful run.
fn json(dir: &Path, extra: &[&str]) -> serde_json::Value {
    let mut args = vec!["--json"];
    args.extend_from_slice(extra);
    serde_json::from_str(&success(&analyze(dir, &args))).expect("valid JSON")
}

/// Standard error of a failed run, which printed nothing to standard output.
fn failure(out: &Output) -> String {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    String::from_utf8(out.stderr.clone()).expect("UTF-8")
}

/// A fresh directory for one test, removed again at the end.
struct Scratch(PathBuf);

impl Scratch {
    fn new(test: &str) -> Self {
        let name = format!("analyze-{}-{test}", std::process::id());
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

/// Every file below `dir`.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut all = Vec::new();
    for entry in fs::read_dir(dir).expect("a directory") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            all.extend(files(&path));
        } else {
            all.push(path);
        }
    }
    all
}

/// Every string value and number of a JSON value, as text. Keys are left out: they are the
/// field names of the format (`timestamp`), not content.
fn strings(value: &serde_json::Value, out: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(members) => {
            members.values().for_each(|member| strings(member, out));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|item| strings(item, out)),
        serde_json::Value::String(text) => out.push(text.clone()),
        serde_json::Value::Number(number) => out.push(number.to_string()),
        serde_json::Value::Bool(_) | serde_json::Value::Null => {}
    }
}

#[test]
fn output_holds_no_string_from_the_fixtures() {
    let mut found = Vec::new();
    for path in files(Path::new(FIXTURES)) {
        for line in fs::read_to_string(&path).expect("UTF-8").lines() {
            match serde_json::from_str::<serde_json::Value>(line) {
                Ok(value) => strings(&value, &mut found),
                Err(_) => found.extend(line.split('"').map(str::to_owned)),
            }
        }
    }
    // Shorter strings such as `user`, `text` or `base64` are words of the output's own
    // labels; every string of eight bytes or more is content that must never show.
    found.retain(|text| text.len() >= 8);
    assert!(found.len() > 80, "only {} strings", found.len());

    let table = success(&analyze(Path::new(FIXTURES), &[]));
    let report = json(Path::new(FIXTURES), &[]).to_string();
    for text in &found {
        assert!(!table.contains(text.as_str()), "table shows {text:?}");
        assert!(!report.contains(text.as_str()), "JSON shows {text:?}");
    }
    for name in ["session", "trace", "archive", "jsonl"] {
        assert!(!table.contains(name), "{name}");
        assert!(!report.contains(name), "{name}");
    }
}

#[test]
fn output_has_numbers_and_source_names_only() {
    let report = json(Path::new(FIXTURES), &[]);
    let rows = report["sources"].as_array().expect("a list");
    assert_eq!(rows.len(), 3);
    for row in rows.iter().chain([&report["total"]]) {
        for (key, value) in row.as_object().expect("an object") {
            match key.as_str() {
                "source" => {
                    assert!(["agent-a", "agent-b", "agent-c"].contains(&value.as_str().unwrap()));
                }
                "classes" => {
                    let classes = value.as_object().expect("an object");
                    assert_eq!(classes.len(), 9);
                    let sum: u64 = classes.values().map(|bytes| bytes.as_u64().unwrap()).sum();
                    assert_eq!(sum, row["bytes"].as_u64().unwrap(), "{row}");
                }
                "base64_images" => {
                    let images = value.as_object().expect("an object");
                    assert_eq!(images.len(), 2);
                    assert!(images.values().all(serde_json::Value::is_u64), "{row}");
                }
                _ => assert!(value.is_u64(), "{key}: {value}"),
            }
        }
    }
}

#[test]
fn the_fixtures_show_every_class() {
    let report = json(Path::new(FIXTURES), &[]);
    let total = &report["total"]["classes"];
    for (class, bytes) in total.as_object().expect("an object") {
        assert!(bytes.as_u64().unwrap() > 0, "{class}");
    }
    let agent_b = &report["sources"][1];
    assert_eq!(agent_b["lines_not_json"], 1);
    assert_eq!(agent_b["lines_without_format"], 0);
    assert_eq!(report["sources"][0]["lines_without_format"], 1);
}

#[test]
fn a_formats_file_replaces_the_built_in_list() {
    let scratch = Scratch::new("formats");
    let formats = scratch.file(
        "formats.json",
        br#"{"formats": [{"name": "spans", "detect": ["trace_id"],
            "tool_output": [{"field": "attributes"}]}]}"#,
    );
    let formats = formats.to_str().expect("UTF-8 path");
    let built_in = json(Path::new(FIXTURES), &[]);
    let custom = json(Path::new(FIXTURES), &["--formats", formats]);
    let (a, b) = (&custom["sources"][0], &custom["sources"][1]);
    assert_eq!(a["lines_without_format"], a["lines"]);
    assert_eq!(a["classes"]["tool_outputs"], 0);
    let tool = |report: &serde_json::Value| report["sources"][1]["classes"]["tool_outputs"].clone();
    assert!(tool(&custom).as_u64() > tool(&built_in).as_u64(), "{b}");
    assert_eq!(b["bytes"], built_in["sources"][1]["bytes"]);
}

#[test]
fn a_bad_formats_file_is_an_error() {
    let scratch = Scratch::new("bad-formats");
    let missing = scratch.0.join("missing.json");
    let stderr = failure(&analyze(
        Path::new(FIXTURES),
        &["--formats", missing.to_str().expect("UTF-8 path")],
    ));
    let expected = format!("bench analyze: {}: ", missing.display());
    assert!(stderr.starts_with(&expected), "{stderr}");

    let invalid = scratch.file(
        "invalid.json",
        br#"{"formats": [{"name": "x", "detect": [], "tool_output": []}]}"#,
    );
    let stderr = failure(&analyze(
        Path::new(FIXTURES),
        &["--formats", invalid.to_str().expect("UTF-8 path")],
    ));
    let expected = format!(
        "bench analyze: {}: format 'x': detect names no key\n",
        invalid.display()
    );
    assert_eq!(stderr, expected);
}

#[test]
fn empty_directory_has_no_shares() {
    let scratch = Scratch::new("empty");
    let table = success(&analyze(&scratch.0, &[]));
    assert!(table.starts_with("| class "), "{table}");
    assert!(table.contains("| keys and syntax "), "{table}");
    assert!(table.contains(" |     - |\n"), "{table}");
    let last: Vec<&str> = table
        .lines()
        .last()
        .unwrap()
        .split('|')
        .map(str::trim)
        .collect();
    assert_eq!(last, ["", "**base64 image share**", "-", ""]);
}

/// A source with an invented screenshot of 1200 base64 characters and one without: the bytes
/// and the share of the images per source and in total.
#[test]
fn base64_images_per_source() {
    let scratch = Scratch::new("images");
    let chars: String = "iVBORw0KGgo+/=".chars().cycle().take(1200).collect();
    let image = format!(r#"{{"type":"image","source":{{"type":"base64","data":"{chars}"}}}}"#);
    scratch.file("shots/s.jsonl", format!("{image}\n").as_bytes());
    scratch.file("text/t.jsonl", b"{\"text\":\"no image\"}\n");
    let report = json(&scratch.0, &[]);
    let images = |row: &serde_json::Value| row["base64_images"].clone();
    let found = serde_json::json!({"strings": 1, "bytes": 1200});
    let none = serde_json::json!({"strings": 0, "bytes": 0});
    assert_eq!(images(&report["sources"][0]), found);
    assert_eq!(images(&report["sources"][1]), none);
    assert_eq!(images(&report["total"]), found);
    let table = success(&analyze(&scratch.0, &[]));
    let rows: Vec<&str> = table.lines().rev().take(3).collect();
    assert_eq!(
        rows,
        [
            "| **base64 image share**                    | 95.7 % |  0.0 % | 94.2 % |",
            "| **base64 image bytes**                    |   1200 |      0 |   1200 |",
            "| **base64 images**                         |      1 |      0 |      1 |",
        ]
    );
}

#[test]
fn repeated_strings_count_across_sources_in_file_order() {
    let scratch = Scratch::new("order");
    let long = "L".repeat(64);
    let line = format!("{{\"text\":\"{long}\"}}\n");
    scratch.file("b/2.jsonl", line.as_bytes());
    scratch.file("b/1.jsonl", line.repeat(2).as_bytes());
    scratch.file("a.jsonl", line.as_bytes());
    let report = json(&scratch.0, &[]);
    let source = |index: usize, key: &str| report["sources"][index]["classes"][key].clone();
    // Read in this order: ./a.jsonl (first seen), b/1.jsonl (another file, then the same
    // file), b/2.jsonl (another file).
    assert_eq!(report["sources"][0]["source"], ".");
    assert_eq!(source(0, "other"), 64);
    assert_eq!(source(1, "repeated_other_file"), 128);
    assert_eq!(source(1, "repeated_same_file"), 64);
}

#[test]
fn missing_directory_is_an_error() {
    let scratch = Scratch::new("missing");
    let missing = scratch.0.join("missing");
    let stderr = failure(&analyze(&missing, &[]));
    let expected = format!("bench analyze: {}: ", missing.display());
    assert!(stderr.starts_with(&expected), "{stderr}");
}
