//! `bench report` through the built binary: the invented values in `tests/golden/` give exactly
//! the golden report, written next to them and printed; what it cannot read or write is an
//! error that names the file.
// Cargo builds this file for tests only; the attribute tells clippy, so helpers may unwrap,
// expect, panic and index like the tests themselves (clippy.toml).
#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden");

/// A scratch directory of one run, removed when the test ends.
struct Dir(PathBuf);

impl Dir {
    /// An empty directory, or one with `values` as its `values.json`.
    fn new(name: &str, values: Option<&str>) -> Self {
        let dir =
            std::env::temp_dir().join(format!("agentar-report-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        if let Some(values) = values {
            fs::write(dir.join("values.json"), values).unwrap();
        }
        Self(dir)
    }

    fn report(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_bench"))
            .arg("report")
            .arg(&self.0)
            .output()
            .expect("the bench binary starts")
    }

    /// Runs `bench report`, which must fail with exactly `message` after the path of `file`.
    fn fails(&self, file: &str, message: &str) {
        let out = self.report();
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        let expected = format!("bench report: {}: {message}\n", self.0.join(file).display());
        assert_eq!(String::from_utf8(out.stderr).unwrap(), expected);
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn golden(name: &str) -> String {
    fs::read_to_string(format!("{GOLDEN}/{name}")).expect("the golden file exists")
}

#[test]
fn invented_values_give_the_golden_report() {
    let dir = Dir::new("golden", Some(&golden("report-values.json")));
    let out = dir.report();
    assert!(out.status.success(), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let expected = golden("report.md");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), expected);
    assert_eq!(
        fs::read_to_string(dir.0.join("report.md")).unwrap(),
        expected
    );
}

#[test]
fn the_values_of_bench_run_give_a_report() {
    let dir = Dir::new("run", Some(&golden("run-values.json")));
    let out = dir.report();
    assert!(out.status.success(), "{out:?}");
    let report = String::from_utf8(out.stdout).unwrap();
    assert!(
        report.starts_with("# bench report: demo\\|set, 2026-12-04\n"),
        "{report}"
    );
    assert!(
        report.contains("| zstd -D | measure |           3000 |        1000 |  2.50 |"),
        "{report}"
    );
}

#[test]
fn missing_values_are_an_error() {
    let dir = Dir::new("missing", None);
    dir.fails("values.json", "No such file or directory (os error 2)");
}

#[test]
fn values_that_are_not_json_are_an_error() {
    let dir = Dir::new("not-json", Some("<values>"));
    dir.fails("values.json", "expected value at line 1 column 1");
}

#[test]
fn values_of_another_format_are_an_error() {
    let dir = Dir::new("format", Some(r#"{"format": 2}"#));
    dir.fails("values.json", "format 2, but bench report reads format 1");
}

#[test]
fn values_without_their_fields_are_an_error() {
    let dir = Dir::new("fields", Some(r#"{"format": 1}"#));
    dir.fails("values.json", "missing field `testset` at line 1 column 13");
}

#[test]
fn a_report_that_cannot_be_written_is_an_error() {
    let dir = Dir::new("unwritable", Some(&golden("report-values.json")));
    fs::create_dir(dir.0.join("report.md")).unwrap();
    dir.fails("report.md", "Is a directory (os error 21)");
}
