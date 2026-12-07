//! Golden files: the exact output of the built `bench` on fixed input, byte for byte.
//!
//! Every file in `tests/golden/` is the standard output of one command, run from the
//! repository root; `scripts/ci.sh acceptance` compares the release binary with the same files.
//! When an output changes on purpose, write the file again with that command and review the
//! diff in the pull request:
//!
//! ```text
//! cargo run -q -p bench -- --help > bench/tests/golden/help.stdout
//! cargo run -q -p bench -- inventory bench/fixtures/ > bench/tests/golden/inventory-table.stdout
//! cargo run -q -p bench -- inventory bench/fixtures/ --json > bench/tests/golden/inventory-json.stdout
//! cargo run -q -p bench -- proto bench/fixtures/ > bench/tests/golden/proto-table.stdout
//! cargo run -q -p bench -- proto bench/fixtures/ --json > bench/tests/golden/proto-json.stdout
//! cargo run -q -p bench -- proto bits bench/fixtures/agent-a/session-1.jsonl > bench/tests/golden/proto-bits.stdout
//! cargo run -q -p bench -- analyze bench/fixtures/ > bench/tests/golden/analyze-table.stdout
//! cargo run -q -p bench -- analyze bench/fixtures/ --json > bench/tests/golden/analyze-json.stdout
//! cargo run -q -p bench -- analyze bench/fixtures/ --near-duplicates > bench/tests/golden/analyze-near-table.stdout
//! cargo run -q -p bench -- analyze bench/fixtures/ --near-duplicates --json > bench/tests/golden/analyze-near-json.stdout
//! ```
//!
//! `run-values.md` and `run-values.json` are not command output: they are what `bench run`
//! writes for the invented values in the tests of `bench/src/run/render.rs`, which compare
//! with them (the times of a real run differ every time).
//!
//! `report-values.json` is an invented `values.json` with every case the report shows, and
//! `report.md` the report `bench report` writes for it; `report-speed-values.json` is an
//! invented run with every case of the columns `vs equally fast` and `tier`, and
//! `report-speed.md` its report; `report-appended-values.json` is an invented run with every
//! case of the table "appended" (the archive scenario), and `report-appended.md` its report.
//! `tests/report.rs`, the tests of `bench/src/report/render.rs`, `bench/src/report/speed.rs` and
//! `bench/src/report/appended.rs` and `scripts/ci.sh acceptance` compare with them. Write them
//! again with:
//!
//! ```text
//! for name in report report-speed report-appended; do
//!   dir="$(mktemp -d)" && cp "bench/tests/golden/$name-values.json" "$dir/values.json"
//!   cargo run -q -p bench -- report "$dir" > "bench/tests/golden/$name.md"
//! done
//! ```
//!
//! `readme-block.stdout` is the benchmark block `bench report --readme` writes with
//! `report-values.json`, `report-appended-values.json` and `report-speed-values.json` as runs on
//! three test sets, and `readme-img/` the charts it writes with them, those of the first;
//! `readme-block-merged.stdout` is the block with the invented later run
//! `report-values-later.json` merged into the run on the same test set. `tests/report.rs` and the
//! tests of `bench/src/report/readme.rs` compare with them. Write them again with:
//!
//! ```text
//! dir="$(mktemp -d)" && mkdir "$dir/subset" "$dir/appended" "$dir/speed" "$dir/later"
//! cp bench/tests/golden/report-values.json "$dir/subset/values.json"
//! cp bench/tests/golden/report-appended-values.json "$dir/appended/values.json"
//! cp bench/tests/golden/report-speed-values.json "$dir/speed/values.json"
//! cp bench/tests/golden/report-values-later.json "$dir/later/values.json"
//! printf '<!-- bench:start -->\n<!-- bench:end -->\n' > "$dir/README.md"
//! (cd "$dir" && cargo run -q --manifest-path "$OLDPWD/Cargo.toml" -p bench -- report \
//!   --readme README.md subset appended speed) > bench/tests/golden/readme-block.stdout
//! cp "$dir"/docs/img/bench-*.svg bench/tests/golden/readme-img/
//! (cd "$dir" && cargo run -q --manifest-path "$OLDPWD/Cargo.toml" -p bench -- report \
//!   --readme README.md subset later) > bench/tests/golden/readme-block-merged.stdout
//! ```
// Cargo builds this file for tests only; the attribute tells clippy, so helpers may unwrap,
// expect, panic and index like the tests themselves (clippy.toml).
#![cfg(test)]

use std::fs;
use std::process::Command;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden");

/// Runs `bench` with `args` from the repository root and compares its standard output with the
/// golden file `name`. The run must succeed and print nothing to standard error.
fn assert_golden(name: &str, args: &[&str]) {
    let out = Command::new(env!("CARGO_BIN_EXE_bench"))
        .args(args)
        .current_dir(ROOT)
        .output()
        .expect("the bench binary starts");
    assert!(out.status.success(), "bench {args:?}: {out:?}");
    assert!(out.stderr.is_empty(), "bench {args:?}: {out:?}");
    let expected = fs::read(format!("{GOLDEN}/{name}")).expect("the golden file exists");
    assert!(
        out.stdout == expected,
        "bench {args:?} differs from tests/golden/{name}; if that is intended, write the file \
         again (see the top of tests/golden.rs)\n--- expected\n{}\n--- actual\n{}",
        String::from_utf8_lossy(&expected),
        String::from_utf8_lossy(&out.stdout),
    );
}

#[test]
fn help() {
    assert_golden("help.stdout", &["--help"]);
}

#[test]
fn inventory_table() {
    assert_golden("inventory-table.stdout", &["inventory", "bench/fixtures/"]);
}

#[test]
fn inventory_json() {
    assert_golden(
        "inventory-json.stdout",
        &["inventory", "bench/fixtures/", "--json"],
    );
}

#[test]
fn analyze_table() {
    assert_golden("analyze-table.stdout", &["analyze", "bench/fixtures/"]);
}

#[test]
fn analyze_json() {
    assert_golden(
        "analyze-json.stdout",
        &["analyze", "bench/fixtures/", "--json"],
    );
}

#[test]
fn analyze_near_table() {
    assert_golden(
        "analyze-near-table.stdout",
        &["analyze", "bench/fixtures/", "--near-duplicates"],
    );
}

#[test]
fn analyze_near_json() {
    assert_golden(
        "analyze-near-json.stdout",
        &["analyze", "bench/fixtures/", "--near-duplicates", "--json"],
    );
}

#[test]
fn proto_table() {
    assert_golden("proto-table.stdout", &["proto", "bench/fixtures/"]);
}

#[test]
fn proto_json() {
    assert_golden("proto-json.stdout", &["proto", "bench/fixtures/", "--json"]);
}

/// The sizes of the context-mixing coder are its format: the same on every machine.
#[test]
fn proto_bits() {
    assert_golden(
        "proto-bits.stdout",
        &["proto", "bits", "bench/fixtures/agent-a/session-1.jsonl"],
    );
}
