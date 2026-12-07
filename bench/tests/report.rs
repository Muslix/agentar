//! `bench report` through the built binary: the invented values in `tests/golden/` give exactly
//! the golden report, written next to them and printed; what it cannot read or write is an
//! error that names the file.
// Cargo builds this file for tests only; the attribute tells clippy, so helpers may unwrap,
// expect, panic and index like the tests themselves (clippy.toml).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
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
    for name in ["report", "report-speed", "report-appended"] {
        let values = golden(&format!("{name}-values.json"));
        let dir = Dir::new(&format!("golden-{name}"), Some(&values));
        let out = dir.report();
        assert!(out.status.success(), "{out:?}");
        assert!(out.stderr.is_empty(), "{out:?}");
        let expected = golden(&format!("{name}.md"));
        assert_eq!(String::from_utf8(out.stdout).unwrap(), expected);
        assert_eq!(
            fs::read_to_string(dir.0.join("report.md")).unwrap(),
            expected
        );
    }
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

/// The README of the `--readme` tests, the block in the middle.
const README: &str = "# Demo\n\n<!-- bench:start -->\nold\n<!-- bench:end -->\n\nAfter.\n";

/// A scratch directory with `readme` as its `README.md` (none for `None`) and the `runs` below
/// it: `appended` with the invented values of the archive scenario, `speed` with those of the
/// speed columns, every other run with the invented values of the golden report.
fn readme_dir(name: &str, readme: Option<&str>, runs: &[&str]) -> Dir {
    let dir = Dir::new(name, None);
    if let Some(readme) = readme {
        fs::write(dir.0.join("README.md"), readme).unwrap();
    }
    for &run in runs {
        let values = match run {
            "appended" => "report-appended-values.json",
            "speed" => "report-speed-values.json",
            _ => "report-values.json",
        };
        fs::create_dir(dir.0.join(run)).unwrap();
        fs::write(dir.0.join(run).join("values.json"), golden(values)).unwrap();
    }
    dir
}

/// The runs of the golden block, each on its own test set.
const RUNS: [&str; 3] = ["subset", "appended", "speed"];

/// Runs `bench report` with `args` from `dir`.
fn report_in(dir: &Dir, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bench"))
        .arg("report")
        .args(args)
        .current_dir(&dir.0)
        .output()
        .expect("the bench binary starts")
}

const README_ARGS: [&str; 5] = ["--readme", "README.md", "subset", "appended", "speed"];

#[test]
fn invented_values_give_the_golden_readme_block() {
    let dir = readme_dir("readme", Some(README), &RUNS);
    let out = report_in(&dir, &README_ARGS);
    assert!(out.status.success(), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let block = golden("readme-block.stdout");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), block);
    let expected = format!("# Demo\n\n{}\n\nAfter.\n", block.trim_end_matches('\n'));
    assert_eq!(
        fs::read_to_string(dir.0.join("README.md")).unwrap(),
        expected
    );
    assert_golden_charts(&dir);
    // The reports of the runs stay as they are.
    assert!(!dir.0.join("subset/report.md").exists());
    assert!(!dir.0.join("appended/report.md").exists());
    // Written again, the README stays the same.
    assert!(report_in(&dir, &README_ARGS).status.success());
    assert_eq!(
        fs::read_to_string(dir.0.join("README.md")).unwrap(),
        expected
    );
}

/// The file names in `dir`, sorted.
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// The charts below `dir` are exactly the golden ones, `tests/golden/readme-img/`.
fn assert_golden_charts(dir: &Dir) {
    let written = dir.0.join("docs/img");
    let golden = Path::new(GOLDEN).join("readme-img");
    assert_eq!(names(&written), names(&golden));
    for name in names(&golden) {
        assert_eq!(
            fs::read_to_string(written.join(&name)).unwrap(),
            fs::read_to_string(golden.join(&name)).unwrap(),
            "{name}"
        );
    }
}

#[test]
fn charts_that_cannot_be_written_are_an_error_and_the_readme_stays() {
    let dir = readme_dir("readme-charts", Some(README), &RUNS);
    fs::write(dir.0.join("docs"), "not a directory").unwrap();
    readme_fails(&dir, "docs/img: Not a directory (os error 20)");
    assert_eq!(fs::read_to_string(dir.0.join("README.md")).unwrap(), README);
}

/// Runs `bench report --readme README.md subset appended speed` in `dir`, which must fail with exactly
/// `message`.
fn readme_fails(dir: &Dir, message: &str) {
    let out = report_in(dir, &README_ARGS);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        format!("bench report: {message}\n")
    );
}

#[test]
fn a_readme_without_the_markers_is_an_error_and_stays() {
    let dir = readme_dir("readme-markers", Some("# Demo\n"), &RUNS);
    readme_fails(&dir, "README.md: no line <!-- bench:start -->");
    assert_eq!(
        fs::read_to_string(dir.0.join("README.md")).unwrap(),
        "# Demo\n"
    );
}

#[test]
fn a_missing_readme_is_an_error() {
    let dir = readme_dir("readme-missing", None, &RUNS);
    readme_fails(&dir, "README.md: No such file or directory (os error 2)");
}

#[test]
fn missing_values_of_a_run_are_an_error() {
    let dir = readme_dir("readme-missing-run", Some(README), &["subset", "appended"]);
    readme_fails(
        &dir,
        "speed/values.json: No such file or directory (os error 2)",
    );
    assert_eq!(fs::read_to_string(dir.0.join("README.md")).unwrap(), README);
}

#[test]
fn more_runs_need_readme_and_readme_needs_a_run() {
    let dir = readme_dir("readme-args", Some(README), &RUNS);
    for args in [&["--readme", "README.md"][..], &["subset", "appended"]] {
        let out = report_in(&dir, args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(
            stderr.contains("the following required arguments were not provided"),
            "{args:?}: {stderr}"
        );
    }
    assert_eq!(fs::read_to_string(dir.0.join("README.md")).unwrap(), README);
}

/// Two runs: the golden values as one, and the same values with only the first run of zstd.
fn merge_dirs(name: &str) -> (Dir, Dir, Dir) {
    let whole = golden("report-values.json");
    let mut values: serde_json::Value = serde_json::from_str(&whole).unwrap();
    values["tools"] = serde_json::json!([values["tools"][0].clone()]);
    values["tools"][0]["modes"] = serde_json::json!(["tar"]);
    values["runs"] = serde_json::json!([values["runs"][0].clone()]);
    values["runs_without_images"] = serde_json::json!([values["runs_without_images"][0].clone()]);
    let part = Dir::new(&format!("{name}-zstd"), Some(&values.to_string()));
    let all = Dir::new(&format!("{name}-all"), Some(&whole));
    let out = Dir::new(&format!("{name}-out"), None);
    (part, all, out)
}

#[test]
fn merged_runs_give_one_values_json_and_its_report() {
    let (part, all, out) = merge_dirs("merge");
    let target = out.0.join("merged");
    let result = report_in(
        &out,
        &[
            target.to_str().unwrap(),
            "--merge",
            part.0.to_str().unwrap(),
            all.0.to_str().unwrap(),
        ],
    );
    assert!(result.status.success(), "{result:?}");
    let report = String::from_utf8(result.stdout).unwrap();
    assert_eq!(
        fs::read_to_string(target.join("report.md")).unwrap(),
        report
    );
    let values: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(target.join("values.json")).unwrap()).unwrap();
    let taken = &values["merged"][0]["taken"];
    assert_eq!(taken, &serde_json::json!(["zstd -19 --long=31 (tar)"]));
    assert_eq!(values["runs"].as_array().unwrap().len(), 15);
    assert!(
        report.contains("Merged by `bench report --merge`"),
        "{report}"
    );
}

/// Adds the run `name` with the invented values of a later run on the same test set to `dir`.
fn later_run(dir: &Dir, name: &str) {
    fs::create_dir(dir.0.join(name)).unwrap();
    fs::write(
        dir.0.join(name).join("values.json"),
        golden("report-values-later.json"),
    )
    .unwrap();
}

/// The block in the README of `dir`, the line with the command left out.
fn without_command(dir: &Dir) -> String {
    fs::read_to_string(dir.0.join("README.md"))
        .unwrap()
        .lines()
        .filter(|line| !line.contains("This block is written by"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn runs_on_one_test_set_are_merged_and_the_newest_wins_whatever_the_order() {
    let dir = readme_dir("readme-merged", Some(README), &["subset"]);
    later_run(&dir, "later");
    let out = report_in(&dir, &["--readme", "README.md", "subset", "later"]);
    assert!(out.status.success(), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let block = golden("readme-block-merged.stdout");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), block);
    let merged = without_command(&dir);
    // The later run named first: the same block but for the command.
    let out = report_in(&dir, &["--readme", "README.md", "later", "subset"]);
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.contains("`bench report --readme README.md later subset`"),
        "{stdout}"
    );
    assert_eq!(without_command(&dir), merged);
    // xz -9e is in both runs: the numbers of the later one.
    assert!(
        merged.contains("| xz -9e   ") && merged.contains("| 0.08 MB | 12.8× |    1.26 |"),
        "{merged}"
    );
}

#[test]
fn runs_on_another_machine_are_not_merged_and_the_readme_stays() {
    let dir = readme_dir("readme-machine", Some(README), &["subset"]);
    later_run(&dir, "later");
    let values =
        golden("report-values-later.json").replace("\"logical_cores\": 4", "\"logical_cores\": 8");
    fs::write(dir.0.join("later/values.json"), values).unwrap();
    let out = report_in(&dir, &["--readme", "README.md", "subset", "later"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        "bench report: later: another machine than subset; only runs on the same test set, \
         machine and split are merged\n"
    );
    assert_eq!(fs::read_to_string(dir.0.join("README.md")).unwrap(), README);
    assert!(!dir.0.join("docs").exists());
}

#[test]
fn missing_values_of_a_further_run_on_a_test_set_are_an_error() {
    let dir = readme_dir("readme-further", Some(README), &["subset"]);
    let out = report_in(&dir, &["--readme", "README.md", "subset", "gone"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        "bench report: gone/values.json: No such file or directory (os error 2)\n"
    );
    assert_eq!(fs::read_to_string(dir.0.join("README.md")).unwrap(), README);
}

#[test]
fn runs_of_the_same_day_are_not_merged_and_the_readme_stays() {
    let dir = readme_dir("readme-same-day", Some(README), &["subset", "again"]);
    let out = report_in(&dir, &["--readme", "README.md", "subset", "again"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        "bench report: again: measured on the same day as subset (2026-12-04); which run is \
         newer is unknown, so only runs of different days are merged\n"
    );
    assert_eq!(fs::read_to_string(dir.0.join("README.md")).unwrap(), README);
    assert!(!dir.0.join("docs").exists());
}

#[test]
fn runs_that_cannot_be_merged_are_an_error() {
    let (part, all, out) = merge_dirs("unmerged");
    let result = report_in(
        &out,
        &[
            out.0.to_str().unwrap(),
            "--merge",
            part.0.to_str().unwrap(),
            out.0.to_str().unwrap(),
        ],
    );
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let expected = format!(
        "bench report: {}: No such file or directory (os error 2)\n",
        out.0.join("values.json").display()
    );
    assert_eq!(String::from_utf8(result.stderr).unwrap(), expected);
    fs::write(all.0.join("values.json"), golden("run-values.json")).unwrap();
    let result = report_in(
        &out,
        &[
            out.0.to_str().unwrap(),
            "--merge",
            part.0.to_str().unwrap(),
            all.0.to_str().unwrap(),
        ],
    );
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let stderr = String::from_utf8(result.stderr).unwrap();
    assert!(stderr.contains("another test set than"), "{stderr}");
    let file = out.0.join("file");
    fs::write(&file, "").unwrap();
    let result = report_in(
        &out,
        &[
            file.join("merged").to_str().unwrap(),
            "--merge",
            part.0.to_str().unwrap(),
            part.0.to_str().unwrap(),
        ],
    );
    assert_eq!(result.status.code(), Some(1), "{result:?}");
}
