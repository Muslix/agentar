//! `bench proto` on the invented fixtures and on files that git cannot hold, run through the
//! built binary.
//!
//! `bench/fixtures/agent-c/edge-cases.jsonl` holds the lines that break other tools: Unicode
//! and control escapes, `\/`, integers beyond 64 bits, exponents, `-0.0`, duplicate keys,
//! whitespace around every token, values that are not objects, and three lines stored
//! unchanged (an empty line, a plain log line and a line cut off in the middle).
//! `bench/fixtures/agent-c/timestamps-and-uuids.jsonl` mixes the notations of UUIDs (lower and
//! upper case, digits only) and RFC 3339 timestamps (`T`, `t` or a space, `Z`, `z` or an
//! offset, from no fraction to nine digits, a step backwards) with values that look alike but
//! must stay text: UUIDs in mixed case, with braces, without hyphens or as a URN; timestamps
//! with ten digits of fraction, a leap second, 29 February of a common year, no zone or an
//! escape. The exact output on the fixtures is compared with golden files in `golden.rs`. Long
//! strings shared by files are written by the tests themselves.
// Cargo builds this file for tests only; the attribute tells clippy, so helpers may unwrap,
// expect, panic and index like the tests themselves (clippy.toml).
#![cfg(test)]

use std::fs;
use std::os::unix::ffi::OsStrExt as _;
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
    assert_eq!(total["files"], 5, "{report}");
    assert_eq!(total["files_bit_exact"], 5, "{report}");
    let fallback: Vec<(&str, u64)> = report["sources"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|row| {
            let name = row["source"].as_str().expect("a name");
            (name, row["fallback_lines"].as_u64().expect("a count"))
        })
        .collect();
    // agent-b: the line cut off at the end of its trace.
    assert_eq!(fallback, [("agent-a", 0), ("agent-b", 1), ("agent-c", 3)]);
}

#[test]
fn uuids_and_timestamps_are_coded_only_when_they_come_back_as_written() {
    let report = json(Path::new(FIXTURES));
    let coded: Vec<(&str, u64, u64)> = report["sources"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|row| {
            let count = |key: &str| row[key].as_u64().expect("a count");
            let name = row["source"].as_str().expect("a name");
            (name, count("timestamps"), count("uuids"))
        })
        .collect();
    // agent-a: the session, message and parent UUIDs and the timestamps of its 12 lines.
    // agent-c: one of each in the edge cases; 9 timestamps and 7 UUIDs of the mixed notations,
    // while 5 timestamps and 4 UUIDs that only look alike stay text.
    assert_eq!(
        coded,
        [("agent-a", 11, 32), ("agent-b", 0, 0), ("agent-c", 10, 8)]
    );
    assert_eq!(report["total"]["files_bit_exact"], 5, "{report}");
    let saved = report["total"]["code_saved_bytes"]
        .as_u64()
        .expect("a count");
    assert!(saved > 0, "{report}");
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

#[test]
fn long_strings_are_stored_once_per_source() {
    // Invented: a system prompt (74 bytes between its quotes) in every file and a tool output
    // with escapes (93 bytes), in two files of one source and in a second source.
    let prompt = "You are an example agent. Keep answers short and name every file you read.";
    let output = r"src/cart.rs:12: warning: unused variable `discount`\n  --> help: prefix it with an underscore";
    assert_eq!((prompt.len(), output.len()), (74, 93));
    let scratch = Scratch::new("dedup");
    let first =
        format!("{{\"system\":\"{prompt}\",\"n\":1}}\n{{\"system\":\"{prompt}\",\"n\":2}}\n");
    let second = format!("{{\"system\": \"{prompt}\", \"out\": [\"{output}\"]}}\n");
    scratch.file("one/a.jsonl", first.as_bytes());
    scratch.file("one/b.jsonl", second.as_bytes());
    scratch.file("two/c.jsonl", format!("[\"{prompt}\"]").as_bytes());
    let report = json(&scratch.0);
    let numbers = |row: &serde_json::Value| {
        [
            "files_bit_exact",
            "long_strings",
            "stored_strings",
            "store_bytes",
            "dedup_saved_bytes",
        ]
        .map(|key| row[key].as_i64().expect("a number"))
    };
    // Source one: the prompt three times and the output once, each stored once. A reference
    // is two bytes; an entry is the string with its quotes and a newline.
    assert_eq!(
        numbers(&report["sources"][0]),
        [2, 4, 2, 77 + 96, 74 * 3 + 93 - (77 + 96)]
    );
    // Source two has a store of its own, so its single prompt costs the reference.
    assert_eq!(numbers(&report["sources"][1]), [1, 1, 1, 77, -3]);
    assert_eq!(
        numbers(&report["total"]),
        [3, 5, 3, 77 + 96 + 77, 74 * 2 - 9]
    );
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
                assert!(value.is_i64(), "{key}: {value}");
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
            let digits = cell.strip_prefix('-').unwrap_or(cell);
            assert!(digits.chars().all(|c| c.is_ascii_digit()), "{line}");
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

/// Runs `bench proto <step> --prototype fields-zstd <args>`.
fn step(step: &str, args: &[&Path]) -> Output {
    step_of("fields-zstd", step, args)
}

/// Runs `bench proto <step> --prototype <prototype> <args>`.
fn step_of(prototype: &str, step: &str, args: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bench"))
        .args(["proto", step, "--prototype", prototype])
        .args(args)
        .output()
        .expect("the bench binary starts")
}

/// `bench proto pack` and `unpack` give every fixture back, alone and with a dictionary that
/// `bench proto train` wrote from the fixtures; they print nothing. `--streams` writes the
/// packed bytes per kind of stream, which add up to the packed size.
#[test]
fn pack_unpack_and_train_give_every_fixture_back() {
    for prototype in ["fields-zstd", "fields-delta"] {
        give_every_fixture_back(prototype);
    }
}

fn give_every_fixture_back(prototype: &str) {
    let step = |name: &str, args: &[&Path]| step_of(prototype, name, args);
    let scratch = Scratch::new(&format!("pack-{prototype}"));
    let mut fixtures = Vec::new();
    let mut dirs = vec![PathBuf::from(FIXTURES)];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                fixtures.push(path);
            }
        }
    }
    fixtures.sort();
    assert_eq!(fixtures.len(), 5);
    let samples = scratch.0.join("samples");
    fs::create_dir_all(&samples).unwrap();
    for (index, fixture) in fixtures.iter().enumerate() {
        fs::copy(fixture, samples.join(index.to_string())).unwrap();
    }
    let dict = scratch.0.join("dict");
    let out = step("train", &[&samples, &dict]);
    assert!(out.status.success() && out.stdout.is_empty(), "{out:?}");
    assert!(fs::metadata(&dict).unwrap().len() > 0);
    let (packed, back) = (scratch.0.join("packed"), scratch.0.join("back"));
    let streams = scratch.0.join("streams");
    for fixture in &fixtures {
        for with in [&[][..], &[Path::new("--dict"), &dict][..]] {
            let _ = fs::remove_file(&streams);
            let counted = [with, &[Path::new("--streams"), &streams]].concat();
            for options in [with, &counted] {
                let out = step("pack", &[options, &[fixture, &packed]].concat());
                assert!(out.status.success() && out.stdout.is_empty(), "{out:?}");
            }
            let kinds: serde_json::Value =
                serde_json::from_slice(&fs::read(&streams).unwrap()).unwrap();
            let sum: u64 = kinds
                .as_object()
                .unwrap()
                .values()
                .map(|bytes| bytes.as_u64().unwrap())
                .sum();
            assert_eq!(sum, fs::metadata(&packed).unwrap().len());
            let out = step("unpack", &[with, &[&packed, &back]].concat());
            assert!(out.status.success() && out.stdout.is_empty(), "{out:?}");
            assert_eq!(fs::read(&back).unwrap(), fs::read(fixture).unwrap());
        }
    }
}

/// `bench proto pack --level` packs the zstd frames of fields-zstd and fields-delta at another
/// level; `unpack` gives the file back without being told the level. A level outside 1 to 19
/// is refused before anything is read, and fields-cm, which has no zstd frames, refuses one.
#[test]
fn pack_takes_a_zstd_level_that_unpack_does_not_need() {
    let scratch = Scratch::new("pack-level");
    let fixture = Path::new(FIXTURES).join("agent-a/session-1.jsonl");
    let (packed, back) = (scratch.0.join("packed"), scratch.0.join("back"));
    for prototype in ["fields-zstd", "fields-delta"] {
        let mut by_level = Vec::new();
        for level in ["1", "19"] {
            let options = [Path::new("--level"), Path::new(level), &fixture, &packed];
            let out = step_of(prototype, "pack", &options);
            assert!(out.status.success() && out.stdout.is_empty(), "{out:?}");
            by_level.push(fs::read(&packed).unwrap());
            let out = step_of(prototype, "unpack", &[&packed, &back]);
            assert!(out.status.success(), "{out:?}");
            assert_eq!(fs::read(&back).unwrap(), fs::read(&fixture).unwrap());
        }
        let out = step_of(prototype, "pack", &[&fixture, &packed]);
        assert!(out.status.success(), "{out:?}");
        assert_eq!(fs::read(&packed).unwrap(), by_level[1], "the default is 19");
        assert_ne!(by_level[0], by_level[1]);
    }
    for level in ["0", "20", "x"] {
        let options = [Path::new("--level"), Path::new(level), &fixture, &packed];
        let out = step("pack", &options);
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(stderr.contains("--level"), "{stderr}");
    }
    let options = [Path::new("--level"), Path::new("3"), &fixture, &back];
    let _ = fs::remove_file(&back);
    let out = step_of("fields-cm", "pack", &options);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(
        stderr.contains("prototype B takes no zstd level"),
        "{stderr}"
    );
    assert!(!back.exists());
}

/// `--transforms line-numbers` packs fields-zstd with the line numbers of file views taken out
/// of its long strings, counted as `line_numbers` in `--streams` (left out without it);
/// `unpack` of fields-zstd gives the file back without being told, fields-delta refuses the
/// file, and the other prototypes refuse the option before anything is written. It takes one
/// transform, once.
#[test]
fn pack_takes_line_numbers_out_that_unpack_puts_back() {
    let scratch = Scratch::new("transforms");
    let view: Vec<String> = (1..=20)
        .map(|line| format!("{line:>6}\\tlet step_{line} = compute({line});\\n"))
        .collect();
    scratch.file(
        "view.jsonl",
        format!("{{\"output\":\"{}\"}}\n", view.concat()).as_bytes(),
    );
    let view = scratch.0.join("view.jsonl");
    let (packed, back) = (scratch.0.join("packed"), scratch.0.join("back"));
    let (streams, flag) = (scratch.0.join("streams"), Path::new("--streams"));
    let lines = [Path::new("--transforms"), Path::new("line-numbers")];
    let mut counted = Vec::new();
    for transforms in [&[][..], &lines] {
        let out = step(
            "pack",
            &[transforms, &[flag, &streams, &view, &packed]].concat(),
        );
        assert!(out.status.success() && out.stdout.is_empty(), "{out:?}");
        let kinds: serde_json::Value =
            serde_json::from_slice(&fs::read(&streams).unwrap()).unwrap();
        counted.push(
            kinds
                .get("line_numbers")
                .and_then(serde_json::Value::as_u64),
        );
        let out = step("unpack", &[&packed, &back]);
        assert!(out.status.success(), "{out:?}");
        assert_eq!(fs::read(&back).unwrap(), fs::read(&view).unwrap());
    }
    assert_eq!(counted[0], None);
    assert!(counted[1].is_some_and(|bytes| bytes > 0), "{counted:?}");
    let _ = fs::remove_file(&back);
    let out = step_of("fields-delta", "unpack", &[&packed, &back]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    for prototype in ["fields-delta", "fields-lz", "fields-cm"] {
        let out = step_of(prototype, "pack", &[&lines[..], &[&view, &back]].concat());
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(
            stderr.contains("only prototype 1 (fields-zstd) takes transforms"),
            "{stderr}"
        );
        assert!(!back.exists());
    }
    let twice = [&lines[..], &lines[..]].concat();
    let listed = [
        Path::new("--transforms"),
        Path::new("line-numbers,line-numbers"),
    ];
    for transforms in [
        &[Path::new("--transforms"), Path::new("x")][..],
        &twice,
        &listed,
    ] {
        let out = step("pack", &[transforms, &[&view, &back]].concat());
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(!back.exists());
    }
}

/// `bench proto train --transforms line-numbers` trains the dictionary on the streams that
/// `pack --transforms line-numbers` packs, which differ from those without; pack and unpack
/// with that dictionary give the file back. Only fields-zstd takes the option, as for pack.
#[test]
fn train_takes_the_transform_that_pack_takes() {
    let scratch = Scratch::new("train-transforms");
    let samples = scratch.0.join("samples");
    fs::create_dir_all(&samples).unwrap();
    let fixtures = [
        "agent-a/session-1.jsonl",
        "agent-b/trace-1.jsonl",
        "agent-c/edge-cases.jsonl",
        "agent-c/timestamps-and-uuids.jsonl",
    ];
    for (index, fixture) in fixtures.iter().enumerate() {
        let sample = samples.join(index.to_string());
        fs::copy(Path::new(FIXTURES).join(fixture), sample).unwrap();
    }
    let view: Vec<String> = (1..=40)
        .map(|line| format!("{line}\\u2192    let step_{line} = compute({line});\\n"))
        .collect();
    scratch.file(
        "samples/view",
        format!("{{\"output\":\"{}\"}}\n", view.concat()).as_bytes(),
    );
    let lines = [Path::new("--transforms"), Path::new("line-numbers")];
    let (plain, dict) = (scratch.0.join("plain"), scratch.0.join("dict"));
    let out = step("train", &[&samples, &plain]);
    assert!(out.status.success(), "{out:?}");
    let out = step("train", &[&lines[..], &[&samples, &dict]].concat());
    assert!(out.status.success() && out.stdout.is_empty(), "{out:?}");
    let trained = fs::read(&dict).unwrap();
    assert_ne!(trained.len(), 0);
    assert_ne!(trained, fs::read(&plain).unwrap());
    let input = samples.join("view");
    let (packed, back) = (scratch.0.join("packed"), scratch.0.join("back"));
    let with = [Path::new("--dict"), &dict];
    let out = step("pack", &[&lines[..], &with, &[&input, &packed]].concat());
    assert!(out.status.success(), "{out:?}");
    let out = step("unpack", &[&with[..], &[&packed, &back]].concat());
    assert!(out.status.success(), "{out:?}");
    assert_eq!(fs::read(&back).unwrap(), fs::read(&input).unwrap());
    let refused = scratch.0.join("refused");
    let out = step_of(
        "fields-lz",
        "train",
        &[&lines[..], &[&samples, &refused]].concat(),
    );
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(
        stderr.contains("only prototype 1 (fields-zstd) takes transforms"),
        "{stderr}"
    );
    assert!(!refused.exists());
}

/// `--timings FILE` writes the time of each step of `pack` and `unpack` as JSON, numbers only,
/// every step in a fixed order and their shares adding up to 1, into a directory it creates.
#[test]
fn pack_and_unpack_write_the_time_of_each_step() {
    let scratch = Scratch::new("timings");
    let fixture = Path::new(FIXTURES).join("agent-c/timestamps-and-uuids.jsonl");
    let (packed, back) = (scratch.0.join("packed"), scratch.0.join("back"));
    let (flag, timings) = (
        Path::new("--timings"),
        scratch.0.join("raw/timings/step.json"),
    );
    let pack: &[&str] = &[
        "read", "split", "codes", "store", "checksum", "base64", "compress", "check", "write",
    ];
    let unpack: &[&str] = &[
        "read",
        "decompress",
        "base64",
        "store",
        "join",
        "codes",
        "checksum",
        "write",
    ];
    for (name, args, names) in [
        ("pack", [flag, &timings, &fixture, &packed], pack),
        ("unpack", [flag, &timings, &packed, &back], unpack),
    ] {
        let out = step(name, &args);
        assert!(out.status.success() && out.stdout.is_empty(), "{out:?}");
        let line = fs::read(&timings).unwrap();
        assert_eq!(
            line.iter().position(|&byte| byte == b'\n'),
            Some(line.len() - 1)
        );
        let written: serde_json::Value = serde_json::from_slice(&line).unwrap();
        let steps = written["steps"].as_array().unwrap();
        let listed: Vec<&str> = steps.iter().map(|s| s["step"].as_str().unwrap()).collect();
        assert_eq!(listed, names);
        let shares: f64 = steps.iter().map(|s| s["share"].as_f64().unwrap()).sum();
        assert!((shares - 1.0).abs() < 1e-9, "{written}");
        assert!(
            written["total_seconds"].as_f64().unwrap() > 0.0,
            "{written}"
        );
        assert!(written["clock_reads"].as_u64().unwrap() > 0, "{written}");
        assert!(written["clock_seconds"].as_f64().is_some(), "{written}");
    }
    assert_eq!(fs::read(&back).unwrap(), fs::read(&fixture).unwrap());
}

/// Only fields-zstd times its steps: another prototype is refused before anything is read or
/// written.
#[test]
fn only_prototype_1_times_its_steps() {
    let scratch = Scratch::new("timings-refused");
    let fixture = Path::new(FIXTURES).join("agent-c/timestamps-and-uuids.jsonl");
    let (packed, other) = (scratch.0.join("packed"), scratch.0.join("other"));
    let (flag, timings) = (Path::new("--timings"), scratch.0.join("refused"));
    for prototype in ["fields-delta", "fields-cm"] {
        for (name, args) in [
            ("pack", [flag, &timings, &fixture, &other]),
            ("unpack", [flag, &timings, &packed, &other]),
        ] {
            let out = step_of(prototype, name, &args);
            assert_eq!(out.status.code(), Some(1), "{out:?}");
            let stderr = String::from_utf8(out.stderr).unwrap();
            assert!(
                stderr.contains("only prototype 1 (fields-zstd) times its steps"),
                "{stderr}"
            );
            assert!(!timings.exists() && !other.exists());
        }
    }
}

/// A step needs the name of a known prototype.
#[test]
fn steps_name_a_known_prototype() {
    for args in [
        &["proto", "pack", "in", "out"][..],
        &["proto", "pack", "--prototype", "unknown", "in", "out"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_bench"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(stderr.contains("--prototype"), "{stderr}");
    }
}

#[test]
fn pack_unpack_and_train_fail_on_missing_or_broken_files() {
    let scratch = Scratch::new("pack-errors");
    let missing = scratch.0.join("missing");
    let file = scratch.0.join("file");
    fs::write(&file, b"not packed").unwrap();
    let out_file = scratch.0.join("out");
    let samples = scratch.0.join("samples");
    fs::create_dir_all(samples.join("dir")).unwrap();
    let cases: [(&str, &[&Path], &str); 5] = [
        ("pack", &[&missing, &out_file], "No such file"),
        (
            "pack",
            &[Path::new("--dict"), &missing, &file, &out_file],
            "No such file",
        ),
        (
            "unpack",
            &[&file, &out_file],
            "not a packed file of bench proto",
        ),
        ("train", &[&missing, &out_file], "No such file"),
        ("train", &[&samples, &out_file], "Is a directory"),
    ];
    for (name, args, error) in cases {
        let out = step(name, args);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(
            stderr.starts_with("bench proto: ") && stderr.contains(error),
            "{stderr}"
        );
        assert!(!out_file.exists());
    }
}

/// Runs `bench proto images --format <format> <dir> <out>`.
fn images(format: &str, dir: &Path, out: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bench"))
        .args(["proto", "images", "--format", format])
        .args([dir, out])
        .output()
        .expect("the bench binary starts")
}

/// `bench proto images` writes every distinct image of one format once, named by its BLAKE3,
/// byte for byte as it was encoded, also when two sources hold it; it prints numbers only and
/// refuses to write into a directory that exists.
#[test]
fn images_are_written_once_each_by_format() {
    let scratch = Scratch::new("images");
    let png = |tail: &str| format!("iVBORw0KGgoAAAAN{}", tail.repeat(16));
    let jpeg = format!("/9j/4AAQSkZJRgAB{}", "aGk1".repeat(16));
    let first = format!(
        "{{\"image\":\"data:image/png;base64,{}\"}}\n{{\"source\":{{\"data\":\"{jpeg}\"}}}}\n",
        png("aGk1")
    );
    let second = format!("{{\"a\":\"{}\",\"b\":\"{}\"}}\n", png("aGk1"), png("aGk2"));
    scratch.file("logs/one/a.jsonl", first.as_bytes());
    scratch.file("logs/two/b.jsonl", second.as_bytes());
    let logs = scratch.0.join("logs");
    let out = scratch.0.join("png");
    let run = images("png", &logs, &out);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    let table = "| format | images | bytes |\n| :--- | ---: | ---: |\n| png | 2 | 120 |\n";
    assert_eq!(String::from_utf8(run.stdout).unwrap(), table);
    let mut written: Vec<(String, Vec<u8>)> = fs::read_dir(&out)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, fs::read(&path).unwrap())
        })
        .collect();
    written.sort_by(|a, b| a.1.cmp(&b.1));
    let head = b"\x89PNG\r\n\x1a\n\0\0\0\r";
    for ((name, bytes), tail) in written.iter().zip([b"hi5", b"hi6"]) {
        assert_eq!(bytes[..12], head[..], "{name}");
        assert_eq!(bytes[12..], tail.repeat(16), "{name}");
        let (hash, extension) = name.split_once('.').unwrap();
        assert_eq!(extension, "png");
        assert_eq!(hash, blake3::hash(bytes).to_hex().as_str());
    }
    assert_eq!(written.len(), 2);
    let jpegs = images("jpeg", &logs, &scratch.0.join("jpeg"));
    assert_eq!(jpegs.status.code(), Some(0), "{jpegs:?}");
    assert!(
        String::from_utf8(jpegs.stdout)
            .unwrap()
            .ends_with("| jpeg | 1 | 60 |\n")
    );
    let again = images("png", &logs, &out);
    assert_eq!(again.status.code(), Some(1), "{again:?}");
    let stderr = String::from_utf8(again.stderr).unwrap();
    assert!(
        stderr.starts_with("bench proto: ") && stderr.contains("exists"),
        "{stderr}"
    );
    let missing = images("gif", &scratch.0.join("missing"), &scratch.0.join("gif"));
    assert_eq!(missing.status.code(), Some(1), "{missing:?}");
}

/// A stand-in for bsc in `<dir>/bin`: it appends its step and options to `<dir>/calls` and runs
/// `body`, a shell command on `$1` (the step), `$2` (input) and `$3` (output). Returns the PATH
/// that finds it before the system tools (`gzip` for [`GZIP`]).
fn stand_in_bsc(dir: &Path, body: &str) -> String {
    use std::os::unix::fs::PermissionsExt as _;
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let calls = dir.join("calls");
    let script = format!(
        "#!/bin/sh\necho \"$1 $4 $5\" >> '{}'\n{body}\n",
        calls.display()
    );
    let path = bin.join("bsc");
    fs::write(&path, script).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    format!("{}:/usr/bin:/bin", bin.display())
}

/// Runs `bench proto <step> --prototype <prototype> <args>` with `path` as the PATH.
fn step_on_path(path: &str, prototype: &str, step: &str, args: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bench"))
        .args(["proto", step, "--prototype", prototype])
        .args(args)
        .env("PATH", path)
        .output()
        .expect("the bench binary starts")
}

/// gzip in place of bsc: it codes and decodes, so the store goes through it.
const GZIP: &str =
    "case \"$1\" in e) gzip -n -c < \"$2\" > \"$3\" ;; d) gzip -d -c < \"$2\" > \"$3\" ;; esac";

/// `--store-coder bsc` packs the store of fields-zstd with the tool bsc on the PATH, here a
/// stand-in: `bsc e IN OUT -b1024 -e2` for each frame of the store, `bsc d IN OUT` to check and
/// to unpack, which needs no option. The packed file has a magic of its own, with and without
/// `--transforms line-numbers`, and no scratch file stays behind. The other prototypes refuse
/// the option before anything is written.
#[test]
fn pack_codes_the_store_with_bsc_that_unpack_runs_again() {
    let scratch = Scratch::new("store-coder");
    let path = stand_in_bsc(&scratch.0, GZIP);
    let fixture = Path::new(FIXTURES).join("agent-a/session-1.jsonl");
    let out_dir = scratch.0.join("out");
    fs::create_dir_all(&out_dir).unwrap();
    let (packed, back) = (out_dir.join("packed"), out_dir.join("back"));
    let bsc = [Path::new("--store-coder"), Path::new("bsc")];
    let lines = [Path::new("--transforms"), Path::new("line-numbers")];
    for (options, magic) in [
        (&bsc[..], &b"agentar-bsc-1\n"[..]),
        (&[&lines[..], &bsc].concat(), b"agentar-lines-bsc-1\n"),
    ] {
        let _ = fs::remove_file(scratch.0.join("calls"));
        let args = [options, &[&fixture, &packed]].concat();
        let out = step_on_path(&path, "fields-zstd", "pack", &args);
        assert!(out.status.success() && out.stdout.is_empty(), "{out:?}");
        assert!(fs::read(&packed).unwrap().starts_with(magic));
        let out = step_on_path(&path, "fields-zstd", "unpack", &[&packed, &back]);
        assert!(out.status.success() && out.stdout.is_empty(), "{out:?}");
        assert_eq!(fs::read(&back).unwrap(), fs::read(&fixture).unwrap());
        // Pack codes the text and the binary of the store and decodes the text to check,
        // unpack decodes it again; the binary is empty, its frame stored as it is.
        let calls = fs::read_to_string(scratch.0.join("calls")).unwrap();
        let expected = ["e -b1024 -e2", "e -b1024 -e2", "d  ", "d  "];
        assert_eq!(calls.lines().collect::<Vec<_>>(), expected);
        let mut left: Vec<_> = fs::read_dir(&out_dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        left.sort();
        assert_eq!(left, ["back", "packed"]);
    }
    for prototype in ["fields-delta", "fields-lz", "fields-cm"] {
        let _ = fs::remove_file(&back);
        let out = step_on_path(
            &path,
            prototype,
            "pack",
            &[&bsc[..], &[&fixture, &back]].concat(),
        );
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(
            stderr.contains("only prototype 1 (fields-zstd) takes a store coder"),
            "{stderr}"
        );
        assert!(!back.exists());
    }
    let out = step_on_path(
        &path,
        "fields-zstd",
        "pack",
        &[Path::new("--store-coder"), Path::new("x"), &fixture, &back],
    );
    assert_eq!(out.status.code(), Some(2), "{out:?}");
}

/// Without bsc on the PATH, or when bsc fails while coding or decoding, `pack` and `unpack`
/// fail with an error that says so, write no output and leave no scratch file behind.
#[test]
fn a_missing_or_failing_bsc_fails_pack_and_unpack() {
    let scratch = Scratch::new("store-coder-fails");
    let fixture = Path::new(FIXTURES).join("agent-a/session-1.jsonl");
    let out_dir = scratch.0.join("out");
    fs::create_dir_all(&out_dir).unwrap();
    let (packed, back) = (out_dir.join("packed"), out_dir.join("back"));
    let bsc = [
        Path::new("--store-coder"),
        Path::new("bsc"),
        &fixture,
        &packed,
    ];
    let working = stand_in_bsc(&scratch.0.join("working"), GZIP);
    let out = step_on_path(&working, "fields-zstd", "pack", &bsc);
    assert!(out.status.success(), "{out:?}");
    let missing = scratch.0.join("empty");
    fs::create_dir_all(&missing).unwrap();
    let missing = missing.display().to_string();
    let failing = stand_in_bsc(&scratch.0.join("failing"), "exit 3");
    let decode_fails = stand_in_bsc(
        &scratch.0.join("decode-fails"),
        "case \"$1\" in e) gzip -n -c < \"$2\" > \"$3\" ;; d) exit 4 ;; esac",
    );
    let cases = [
        (&missing, "pack", "cannot run bsc ("),
        (&missing, "unpack", "cannot run bsc ("),
        (&failing, "pack", "bsc e failed: exit status: 3"),
        (&failing, "unpack", "bsc d failed: exit status: 3"),
        (&decode_fails, "pack", "bsc d failed: exit status: 4"),
    ];
    for (path, name, error) in cases {
        let out = if name == "pack" {
            let output = scratch.0.join("out/repacked");
            step_on_path(path, "fields-zstd", name, &[&bsc[..3], &[&output]].concat())
        } else {
            step_on_path(path, "fields-zstd", name, &[&packed, &back])
        };
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(
            stderr.starts_with("bench proto: ") && stderr.contains(error),
            "{stderr}"
        );
        if path == &missing {
            assert!(
                stderr.contains("needs the tool bsc on the PATH"),
                "{stderr}"
            );
        }
        let left: Vec<_> = fs::read_dir(&out_dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(left, ["packed"], "{name}");
    }
}

/// The paths of the fixtures relative to their directory, in path order.
const FIXTURE_PATHS: [&str; 5] = [
    "agent-a/archive/session-0.jsonl",
    "agent-a/session-1.jsonl",
    "agent-b/trace-1.jsonl",
    "agent-c/edge-cases.jsonl",
    "agent-c/timestamps-and-uuids.jsonl",
];

/// Runs `bench proto <args>` in `dir`.
fn proto_in(dir: &Path, args: &[&std::ffi::OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bench"))
        .current_dir(dir)
        .arg("proto")
        .args(args)
        .output()
        .expect("the bench binary starts")
}

/// Runs `bench proto append --prototype <prototype> <archive> <files>` in `dir`.
fn append(dir: &Path, prototype: &str, archive: &str, files: &[&str]) -> Output {
    let mut args = vec!["append", "--prototype", prototype, archive];
    args.extend_from_slice(files);
    let args: Vec<&std::ffi::OsStr> = args.iter().map(std::ffi::OsStr::new).collect();
    proto_in(dir, &args)
}

/// Runs `bench proto unpack-archive <archive> <out>` in `dir`.
fn unpack_archive(dir: &Path, archive: &str, out: &str) -> Output {
    let args = ["unpack-archive", archive, out].map(std::ffi::OsStr::new);
    proto_in(dir, &args)
}

/// The names and bytes of the files in `dir`, in path order.
fn files_in(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            (name, fs::read(path).unwrap())
        })
        .collect();
    files.sort();
    files
}

/// The fixtures copied to `in/` of `scratch`, and their paths from there as `append` names
/// them.
fn copied_fixtures(scratch: &Scratch) -> Vec<String> {
    FIXTURE_PATHS
        .iter()
        .map(|path| {
            scratch.file(
                &format!("in/{path}"),
                &fs::read(Path::new(FIXTURES).join(path)).unwrap(),
            );
            format!("in/{path}")
        })
        .collect()
}

/// `bench proto append` writes one segment per fixture, the same in one call as in several,
/// and prints the segments and bytes of the archive; `unpack-archive` gives every fixture back
/// under its name and prints nothing.
#[test]
fn append_and_unpack_archive_give_every_fixture_back() {
    let scratch = Scratch::new("append");
    let names = copied_fixtures(&scratch);
    let all: Vec<&str> = names.iter().map(String::as_str).collect();
    let out = append(&scratch.0, "fields-zstd", "one", &all);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let segments = files_in(&scratch.0.join("one"));
    let bytes: usize = segments.iter().map(|(_, segment)| segment.len()).sum();
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!("| segments | bytes |\n| ---: | ---: |\n| 5 | {bytes} |\n")
    );
    let numbered: Vec<String> = (0..5).map(|number| format!("{number:08}.seg")).collect();
    let names_of: Vec<&String> = segments.iter().map(|(name, _)| name).collect();
    assert_eq!(names_of, numbered.iter().collect::<Vec<_>>());
    for calls in [&all[..1], &all[1..3], &all[3..]] {
        let out = append(&scratch.0, "fields-zstd", "several", calls);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
    }
    assert_eq!(files_in(&scratch.0.join("several")), segments);
    let out = unpack_archive(&scratch.0, "several", "back");
    assert!(out.status.success() && out.stdout.is_empty(), "{out:?}");
    for name in &names {
        let back = fs::read(scratch.0.join("back").join(name)).unwrap();
        assert_eq!(back, fs::read(scratch.0.join(name)).unwrap(), "{name}");
    }
}

/// The text `bench proto` wrote to stderr.
fn stderr(out: Output) -> String {
    String::from_utf8(out.stderr).unwrap()
}

/// `append` refuses another prototype, a path that is absolute, leads out with `..` or is not
/// UTF-8, and a name the archive holds, before it reads the file.
#[test]
fn append_refuses_what_it_cannot_keep() {
    let scratch = Scratch::new("append-errors");
    let names = copied_fixtures(&scratch);
    let first = names[0].as_str();
    let absolute = scratch.0.join(first);
    let cases: [(&str, &[&str], &str); 5] = [
        (
            "fields-delta",
            &[first],
            "only prototype 1 (fields-zstd) appends",
        ),
        (
            "fields-zstd",
            &[absolute.to_str().unwrap()],
            "needs a relative path",
        ),
        ("fields-zstd", &["../x.jsonl"], "needs a relative path"),
        ("fields-zstd", &[first, first], "holds a file of this name"),
        ("fields-zstd", &["in/missing.jsonl"], "No such file"),
    ];
    for (prototype, files, error) in cases {
        let out = append(&scratch.0, prototype, "archive", files);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let stderr = stderr(out);
        assert!(
            stderr.starts_with("bench proto: ") && stderr.contains(error),
            "{stderr}"
        );
    }
    // The second name came after the first was appended: the archive holds one segment, and
    // appending the first file again in another call is refused just as well.
    assert_eq!(files_in(&scratch.0.join("archive")).len(), 1);
    let again = append(&scratch.0, "fields-zstd", "archive", &[first]);
    assert!(stderr(again).contains("holds a file of this name"));
    let args = ["append", "--prototype", "fields-zstd", "archive"].map(std::ffi::OsStr::new);
    let odd = std::ffi::OsStr::from_bytes(b"in/\xff.jsonl");
    let out = proto_in(&scratch.0, &[&args[..], &[odd]].concat());
    assert!(stderr(out).contains("not UTF-8"));
}

/// `unpack-archive` refuses a missing archive and a file that is there already; neither it nor
/// `append` goes on past a segment it cannot read.
#[test]
fn unpack_archive_refuses_what_it_cannot_write() {
    let scratch = Scratch::new("unpack-archive-errors");
    let names = copied_fixtures(&scratch);
    let out = append(&scratch.0, "fields-zstd", "archive", &[names[0].as_str()]);
    assert!(out.status.success(), "{out:?}");
    let refused = [
        ("missing", "no segment 00000000.seg"),
        ("archive", ""),
        ("archive", "File exists"),
    ];
    for (archive, error) in refused {
        let out = unpack_archive(&scratch.0, archive, "back");
        let success = out.status.success();
        let stderr = stderr(out);
        assert_eq!(success, error.is_empty(), "{stderr}");
        assert!(stderr.contains(error), "{stderr}");
    }
    let second = scratch.0.join("archive/00000001.seg");
    let next = [names[1].as_str()];
    fs::write(&second, b"agentar-proto-2\n").unwrap();
    for out in [
        unpack_archive(&scratch.0, "archive", "back-2"),
        append(&scratch.0, "fields-zstd", "archive", &next),
    ] {
        assert!(stderr(out).contains("not a segment of bench proto append"));
    }
    fs::remove_file(&second).unwrap();
    fs::create_dir(&second).unwrap();
    for out in [
        unpack_archive(&scratch.0, "archive", "back-3"),
        append(&scratch.0, "fields-zstd", "archive", &next),
    ] {
        assert!(stderr(out).contains("Is a directory"));
    }
}

/// Runs `bench proto fetch <archive> <path> <out>` in `dir`.
fn fetch(dir: &Path, archive: &str, path: &str, out: &str) -> Output {
    let args = ["fetch", archive, path, out].map(std::ffi::OsStr::new);
    proto_in(dir, &args)
}

/// The cells of the last row of the Markdown table `bench proto` printed.
fn last_row(out: &Output) -> Vec<String> {
    let text = String::from_utf8(out.stdout.clone()).unwrap();
    let row = text.lines().last().unwrap();
    row.trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect()
}

/// `bench proto fetch` gives every file of an archive back on its own and prints what it read:
/// the heads up to the segment of the file, the segment, and the store frames of only the
/// earlier segments it refers to. A copy of a fixture appended last refers to the long strings
/// of the fixture's segment.
#[test]
fn fetch_gives_each_file_back_and_counts_what_it_read() {
    let scratch = Scratch::new("fetch");
    let mut names = copied_fixtures(&scratch);
    scratch.file(
        "in/copy.jsonl",
        &fs::read(scratch.0.join(&names[1])).unwrap(),
    );
    names.push("in/copy.jsonl".to_owned());
    let all: Vec<&str> = names.iter().map(String::as_str).collect();
    let out = append(&scratch.0, "fields-zstd", "archive", &all);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let segments = files_in(&scratch.0.join("archive"));
    let sizes: Vec<usize> = segments.iter().map(|(_, segment)| segment.len()).collect();
    let total: usize = sizes.iter().sum();
    let header = "| heads read | segments read | bytes read | archive bytes | share |\n\
                  | ---: | ---: | ---: | ---: | ---: |\n";
    for (number, name) in names.iter().enumerate() {
        let back = format!("back-{number}");
        let out = fetch(&scratch.0, "archive", name, &back);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert!(
            String::from_utf8(out.stdout.clone())
                .unwrap()
                .starts_with(header)
        );
        let file = fs::read(scratch.0.join(back)).unwrap();
        assert_eq!(file, fs::read(scratch.0.join(name)).unwrap(), "{name}");
        let row = last_row(&out);
        assert_eq!(row[0], number.saturating_add(1).to_string(), "{row:?}");
        assert_eq!(row[3], total.to_string(), "{row:?}");
        let read: usize = row[2].parse().unwrap();
        assert!(read >= sizes[number] && read < total, "{row:?}");
        if number == 0 {
            let tenths = (sizes[0].saturating_mul(1000))
                .saturating_add(total.div_euclid(2))
                .div_euclid(total);
            let share = format!("{}.{} %", tenths.div_euclid(10), tenths.rem_euclid(10));
            assert_eq!(
                row,
                ["1", "1", &sizes[0].to_string(), &total.to_string(), &share]
            );
        }
    }
    let copy = last_row(&fetch(&scratch.0, "archive", "in/copy.jsonl", "back-copy"));
    let segments_read: usize = copy[1].parse().unwrap();
    assert!(segments_read >= 2, "{copy:?}");
}

/// `fetch` refuses a name the archive does not hold, an output that is there already, and a
/// segment that is broken or ends too early.
#[test]
fn fetch_refuses_what_it_cannot_read_or_write() {
    let scratch = Scratch::new("fetch-errors");
    let names = copied_fixtures(&scratch);
    let first = [names[0].as_str(), names[1].as_str()];
    let out = append(&scratch.0, "fields-zstd", "archive", &first);
    assert!(out.status.success(), "{out:?}");
    scratch.file("there", b"");
    let second = names[1].as_str();
    let refused = [
        (
            "in/missing.jsonl",
            "back",
            "archive: no file in/missing.jsonl",
        ),
        (second, "there", "File exists"),
    ];
    for (name, out, error) in refused {
        let out = fetch(&scratch.0, "archive", name, out);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let stderr = stderr(out);
        assert!(
            stderr.starts_with("bench proto: ") && stderr.contains(error),
            "{stderr}"
        );
    }
    let segment = scratch.0.join("archive/00000000.seg");
    let whole = fs::read(&segment).unwrap();
    let broken: [(&[u8], &str); 3] = [
        (&whole[..30], "ends too early"),
        (
            b"not-a-segment-head\0\0\0",
            "not a segment of bench proto append",
        ),
        (
            &[&b"agentar-segment-1\n"[..], &[0xff; 21]].concat(),
            "not a segment",
        ),
    ];
    for (bytes, error) in broken {
        fs::write(&segment, bytes).unwrap();
        let stderr = stderr(fetch(&scratch.0, "archive", second, "back"));
        assert!(stderr.contains(error), "{stderr}");
    }
}

/// Runs `bench proto search <archive> <text>` in `dir`.
fn search(dir: &Path, archive: &str, text: &str) -> Output {
    let args = ["search", archive, text].map(std::ffi::OsStr::new);
    proto_in(dir, &args)
}

/// `bench proto search` counts the lines of an archive with the text in a string value and
/// prints the segments, the lines, the long strings and the lines with the text.
#[test]
fn search_counts_the_lines_with_the_text_in_a_string_value() {
    let scratch = Scratch::new("search");
    let names = copied_fixtures(&scratch);
    let all: Vec<&str> = names.iter().map(String::as_str).collect();
    let out = append(&scratch.0, "fields-zstd", "archive", &all);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let header = "| segments | lines | long strings | lines with the text |\n\
                  | ---: | ---: | ---: | ---: |\n";
    // `grep -c` counts 21, 19, 7 and 0 lines: keys and whole lines count there.
    let counts = [
        ("type", "1"),
        ("2026-11-0", "19"),
        ("result", "6"),
        ("no such text", "0"),
    ];
    for (text, matching) in counts {
        let out = search(&scratch.0, "archive", text);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert!(
            String::from_utf8(out.stdout.clone())
                .unwrap()
                .starts_with(header)
        );
        assert_eq!(last_row(&out), ["5", "42", "8", matching], "{text}");
    }
}

/// For `bench run`: `append --level` packs the new segments at that zstd level, which reads back
/// as the same files; `fetch --read` writes the bytes it read to a file and `search --count` the
/// lines with the text, the numbers of the rows they print.
#[test]
fn append_at_a_level_and_numbers_in_files() {
    let scratch = Scratch::new("level");
    let names = copied_fixtures(&scratch);
    let all: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut args = vec![
        "append",
        "--prototype",
        "fields-zstd",
        "--level",
        "1",
        "fast",
    ];
    args.extend_from_slice(&all);
    let args: Vec<&std::ffi::OsStr> = args.iter().map(std::ffi::OsStr::new).collect();
    let out = proto_in(&scratch.0, &args);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(
        append(&scratch.0, "fields-zstd", "best", &all)
            .status
            .success()
    );
    let bytes = |archive: &str| -> usize {
        let segments = files_in(&scratch.0.join(archive));
        segments.iter().map(|(_, segment)| segment.len()).sum()
    };
    assert!(
        bytes("fast") > bytes("best"),
        "{} {}",
        bytes("fast"),
        bytes("best")
    );
    assert!(unpack_archive(&scratch.0, "fast", "back").status.success());
    for name in &names {
        let back = fs::read(scratch.0.join("back").join(name)).unwrap();
        assert_eq!(back, fs::read(scratch.0.join(name)).unwrap(), "{name}");
    }
    let args = ["fetch", "--read", "read", "fast", &names[1], "one"].map(std::ffi::OsStr::new);
    let out = proto_in(&scratch.0, &args);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let read = fs::read_to_string(scratch.0.join("read")).unwrap();
    assert_eq!(read, format!("{}\n", last_row(&out)[2]));
    let args = ["search", "--count", "count", "fast", "2026-11-0"].map(std::ffi::OsStr::new);
    let out = proto_in(&scratch.0, &args);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(fs::read_to_string(scratch.0.join("count")).unwrap(), "19\n");
    assert_eq!(last_row(&out)[3], "19");
}

/// `search` refuses an archive without a segment and a segment that is broken.
#[test]
fn search_refuses_what_it_cannot_read() {
    let scratch = Scratch::new("search-errors");
    let names = copied_fixtures(&scratch);
    let out = append(&scratch.0, "fields-zstd", "archive", &[names[0].as_str()]);
    assert!(out.status.success(), "{out:?}");
    let missing = stderr(search(&scratch.0, "missing", "a"));
    assert!(
        missing.contains("missing: no segment 00000000.seg"),
        "{missing}"
    );
    fs::write(scratch.0.join("archive/00000001.seg"), b"agentar-proto-2\n").unwrap();
    let out = search(&scratch.0, "archive", "a");
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(stderr(out).contains("not a segment of bench proto append"));
}
