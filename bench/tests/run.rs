//! `bench run` through the built binary, with stand-ins for the tools of the benchmark image.
//!
//! Every test makes a scratch repository root with a test set in `testdata/` and a directory
//! of stand-ins first on `PATH`: `scripts/bench-image-probes/fake-tool` linked as zstd, xz and
//! GNU time packs by copying and reports a peak of 1024 KiB, so sizes are known exactly. Other
//! tests use their own list of tools made of `cp`, `cat` and `exit`.
// Cargo builds this file for tests only; the attribute tells clippy, so helpers may unwrap,
// expect, panic and index like the tests themselves (clippy.toml).
#![cfg(test)]

use std::fmt::Write as _;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

const FAKE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../scripts/bench-image-probes/fake-tool"
);
const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");
/// Where `sh`, `bash`, `cp` and `cat` are, after the stand-ins.
const SYSTEM_PATH: &str = "/usr/bin:/bin";

/// A scratch repository root, removed when the test ends.
struct Root(PathBuf);

impl Root {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("agentar-run-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("testdata")).unwrap();
        Self(dir)
    }

    /// A directory of stand-ins: `fakes` linked to the fake tool, `system` to the programs of
    /// the same name in /bin.
    fn bin(&self, name: &str, fakes: &[&str], system: &[&str]) -> PathBuf {
        let bin = self.0.join(name);
        fs::create_dir_all(&bin).unwrap();
        for tool in fakes {
            symlink(FAKE, bin.join(tool)).unwrap();
        }
        for tool in system {
            let real = ["/bin", "/usr/bin"]
                .iter()
                .map(|dir| Path::new(dir).join(tool))
                .find(|path| path.exists())
                .unwrap();
            symlink(real, bin.join(tool)).unwrap();
        }
        bin
    }

    /// The test set `name` made of the invented fixtures.
    fn fixtures(&self, name: &str) {
        copy(Path::new(FIXTURES), &self.0.join("testdata").join(name));
    }

    /// Runs `bench run` from the root with `path` as `PATH` and `vars` set. The rest of the
    /// environment stays: the coverage build needs its variables.
    fn run(&self, path: &str, vars: &[(&str, &str)], args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_bench"))
            .arg("run")
            .args(args)
            .current_dir(&self.0)
            .env_remove("FAKE_CHANGE")
            .env_remove("FAKE_FAIL")
            .env("PATH", path)
            .envs(vars.iter().copied())
            .output()
            .expect("the bench binary starts")
    }

    /// The stand-ins for zstd, xz and GNU time, then the system.
    fn fake_path(&self) -> String {
        let bin = self.bin("bin", &["zstd", "xz", "time"], &[]);
        format!("{}:{SYSTEM_PATH}", bin.display())
    }

    /// The directory of the results of `testset`.
    fn results(&self, testset: &str) -> PathBuf {
        let suffix = format!("-{testset}");
        fs::read_dir(self.0.join("results"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| path.to_string_lossy().ends_with(&suffix))
            .unwrap()
    }

    fn values(&self, testset: &str) -> Value {
        let text = fs::read_to_string(self.results(testset).join("values.json")).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    fn write_tools(&self, tools: &str) -> String {
        let path = self.0.join("tools.json");
        fs::write(&path, tools).unwrap();
        path.display().to_string()
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &to.join(entry.file_name()));
        } else {
            fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// The runs of `values.json` as (tool, mode) and the run.
fn runs(values: &Value) -> Vec<(String, String, Value)> {
    values["runs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|run| {
            (
                run["tool"].as_str().unwrap().to_owned(),
                run["mode"].as_str().unwrap().to_owned(),
                run.clone(),
            )
        })
        .collect()
}

/// A tool of a list for `--tools`: copies, trains by concatenating the samples, with one
/// command replaced by `field: command`.
fn copy_tool(name: &str, files: &str, train: bool, change: Option<(&str, &str)>) -> String {
    let mut tool = serde_json::json!({
        "name": name,
        "version": "echo copy 1.0",
        "threads": 2,
        "files": files,
        "pack": "cp \"$IN\" \"$OUT\"",
        "unpack": "cp \"$IN\" \"$OUT\"",
    });
    if train {
        tool["train"] = "cat \"$SAMPLES\"/* > \"$DICT\"".into();
    }
    if let Some((field, command)) = change {
        tool[field] = command.into();
    }
    tool.to_string()
}

fn tools(list: &[String]) -> String {
    format!("{{\"tools\": [{}]}}", list.join(","))
}

/// Size of the tar archive of the fixtures: a header and the padded content per file, then
/// two zero blocks.
const FIXTURES_TAR: u64 = 512 + 1536 + 512 + 3584 + 512 + 2048 + 1024;

/// One run on the fixtures with the stand-ins, which pack by copying: every size is known.
fn check_fixture_run(tool: &str, mode: &str, run: &Value) {
    let all = run["files"] == "all";
    let trained = tool.contains("-D");
    let packed = match (mode, all) {
        ("tar", true) => FIXTURES_TAR,
        ("tar", false) => 512 + 3584 + 1024,
        (_, true) => 6363,
        (_, false) => 3347,
    };
    let dictionary = if trained { 8 } else { 0 };
    let count = if all { 3 } else { 1 };
    let expected = serde_json::json!({
        "file_count": count,
        "files_identical": count,
        "original_bytes": if all { 6363 } else { 3347 },
        "packed_bytes": packed,
        "dictionary_bytes": dictionary,
        "total_bytes": packed.saturating_add(dictionary),
        "pack_peak_kib": 1024,
        "unpack_peak_kib": 1024,
        "threads": 1,
    });
    for (key, value) in expected.as_object().unwrap() {
        assert_eq!(&run[key], value, "{tool} {mode} {key}");
    }
    assert_eq!(run["train_peak_kib"].is_null(), !trained, "{tool} {mode}");
    assert!(run["pack_seconds"].as_f64().unwrap() > 0.0, "{tool} {mode}");
}

/// Numbers only: no file name and no line content of the fixtures in the results.
fn assert_numbers_only(results: &Path) {
    for file in ["values.json", "values.md"] {
        let text = fs::read_to_string(results.join(file)).unwrap();
        for secret in ["agent-a", "session-1", "trace-1", "archive", "\"type\""] {
            assert!(!text.contains(secret), "{secret} in {file}");
        }
    }
}

#[test]
fn fixtures_with_the_built_in_tools() {
    let root = Root::new("fixtures");
    root.fixtures("fixtures");
    let out = root.run(&root.fake_path(), &[], &["fixtures"]);
    assert!(out.status.success(), "{out:?}");
    assert!(out.stderr.is_empty(), "{}", text(&out.stderr));
    let results = root.results("fixtures");
    let table = fs::read_to_string(results.join("values.md")).unwrap();
    assert_eq!(text(&out.stdout), table);
    let work = root
        .0
        .join("results/raw")
        .join(results.file_name().unwrap());
    assert!(!work.exists(), "the scratch directory is removed");
    assert_numbers_only(&results);

    let values = root.values("fixtures");
    assert_eq!(values["format"], 1);
    assert_eq!(values["testset"], "fixtures");
    assert!(values["machine"]["logical_cores"].as_u64().unwrap() >= 1);
    let split = serde_json::json!({
        "seed": "agentar-split-1",
        "measure_percent": 20,
        "train_files": 2,
        "train_bytes": 3016,
        "measure_files": 1,
        "measure_bytes": 3347,
    });
    assert_eq!(values["split"], split);
    assert_eq!(values["inputs_changed"], 0);
    let versions: Vec<&Value> = values["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| &tool["version"])
        .collect();
    let (zstd, xz) = ("zstd fake v0.0.0", "xz fake v0.0.0");
    assert_eq!(versions, [zstd, xz, zstd, zstd, zstd]);
    let runs = runs(&values);
    assert_eq!(runs.len(), 10);
    for (tool, mode, run) in &runs {
        check_fixture_run(tool, mode, run);
    }
}

#[test]
fn files_that_come_back_different_are_counted() {
    let root = Root::new("differs");
    root.fixtures("fixtures");
    let out = root.run(&root.fake_path(), &[("FAKE_CHANGE", "xz")], &["fixtures"]);
    assert!(out.status.success(), "{out:?}");
    for (tool, mode, run) in runs(&root.values("fixtures")) {
        let identical = if tool == "xz -9e" {
            0
        } else {
            run["file_count"].as_u64().unwrap()
        };
        assert_eq!(run["files_identical"], identical, "{tool} {mode}");
    }
    assert!(text(&out.stdout).contains("| xz -9e                             | per-file |"));
}

#[test]
fn a_failing_tool_fails_the_run_and_the_results_stay() {
    let root = Root::new("fails");
    root.fixtures("fixtures");
    let out = root.run(&root.fake_path(), &[("FAKE_FAIL", "zstd")], &["fixtures"]);
    assert_eq!(out.status.code(), Some(1));
    let stderr = text(&out.stderr);
    let results = root.results("fixtures");
    let summary = format!(
        "bench run: 8 of 10 runs failed, see {}\n",
        Path::new("results")
            .join(results.file_name().unwrap())
            .join("values.json")
            .display()
    );
    assert!(stderr.ends_with(&summary), "{stderr}");
    assert_eq!(
        text(&out.stdout),
        fs::read_to_string(results.join("values.md")).unwrap()
    );
    for (tool, mode, run) in runs(&root.values("fixtures")) {
        if tool == "xz -9e" {
            assert_eq!(run["files_identical"], 3, "{mode}");
        } else {
            assert_eq!(
                run["error"], "unpack: ended with exit status: 1",
                "{tool} {mode}"
            );
            assert!(run.get("total_bytes").is_none());
        }
    }
}

#[test]
fn gnu_time_must_be_there_and_report_the_peak() {
    let root = Root::new("time");
    root.fixtures("fixtures");
    let bin = root.bin("no-time", &["zstd", "xz"], &["sh", "bash"]);
    let out = root.run(&bin.display().to_string(), &[], &["fixtures"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    for (tool, mode, run) in runs(&root.values("fixtures")) {
        let step = if tool.contains("-D") { "train" } else { "pack" };
        let error =
            format!("{step}: GNU time did not start: No such file or directory (os error 2)");
        assert_eq!(run["error"], error.as_str(), "{tool} {mode}");
    }

    let out = root.run(&root.fake_path(), &[("FAKE_CHANGE", "time")], &["fixtures"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    for (tool, mode, run) in runs(&root.values("fixtures")) {
        let step = if tool.contains("-D") { "train" } else { "pack" };
        let error = format!("{step}: GNU time reported no peak memory");
        assert_eq!(run["error"], error.as_str(), "{tool} {mode}");
    }
}

#[test]
fn training_samples_and_every_failing_step() {
    let root = Root::new("steps");
    // Five invented files of about 100 KB, so training files are cut into several samples.
    let set = root.0.join("testdata/generated");
    fs::create_dir_all(&set).unwrap();
    for file in 0..5 {
        let mut lines = String::new();
        for n in 0..1000 {
            let text = "x".repeat(70);
            writeln!(lines, "{{\"file\":{file},\"n\":{n},\"text\":\"{text}\"}}").unwrap();
        }
        fs::write(set.join(format!("s{file}.jsonl")), lines).unwrap();
    }
    let list = tools(&[
        copy_tool("copy", "measure", true, None),
        copy_tool("no version", "all", false, Some(("version", "exit 3"))),
        copy_tool("no training", "measure", true, Some(("train", "exit 4"))),
        copy_tool("no dictionary", "measure", true, Some(("train", "true"))),
        copy_tool("no pack", "all", false, Some(("pack", "exit 5"))),
        copy_tool("no output", "all", false, Some(("pack", "true"))),
        copy_tool("no unpack", "all", false, Some(("unpack", "exit 6"))),
    ]);
    let tools_file = root.write_tools(&list);
    let bin = root.bin("bin", &["time"], &[]);
    let path = format!("{}:{SYSTEM_PATH}", bin.display());
    let out = root.run(&path, &[], &["generated", "--tools", &tools_file]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(text(&out.stderr).contains("bench run: 12 of 14 runs failed"));

    let values = root.values("generated");
    let train_bytes = values["split"]["train_bytes"].as_u64().unwrap();
    assert_eq!(values["split"]["train_files"], 4);
    let missing = "No such file or directory (os error 2)";
    for (tool, mode, run) in runs(&values) {
        let error = match tool.as_str() {
            "copy" => {
                // The samples hold every byte of the training files, once.
                assert_eq!(run["dictionary_bytes"], train_bytes, "{mode}");
                assert_eq!(run["threads"], 2);
                assert_eq!(run["files_identical"], 1, "{mode}");
                continue;
            }
            "no version" => "version: ended with exit status: 3".to_owned(),
            "no training" => "train: ended with exit status: 4".to_owned(),
            "no dictionary" => format!("train: {missing}"),
            "no pack" => "pack: ended with exit status: 5".to_owned(),
            "no output" => format!("pack: no output: {missing}"),
            _ => "unpack: ended with exit status: 6".to_owned(),
        };
        assert_eq!(run["error"], error.as_str(), "{tool} {mode}");
    }
    assert!(values["tools"][1]["version"].is_null());
    assert_eq!(values["tools"][0]["version"], "copy 1.0");
}

#[test]
fn a_tool_that_changes_its_input_spoils_the_run() {
    let root = Root::new("input");
    root.fixtures("fixtures");
    let list = tools(&[copy_tool(
        "appends",
        "all",
        false,
        Some(("pack", "cp \"$IN\" \"$OUT\" && printf x >> \"$IN\"")),
    )]);
    let tools_file = root.write_tools(&list);
    let bin = root.bin("bin", &["time"], &[]);
    let path = format!("{}:{SYSTEM_PATH}", bin.display());
    let out = root.run(&path, &[], &["fixtures", "--tools", &tools_file]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let stderr = text(&out.stderr);
    assert!(
        stderr.contains("bench run: 3 of 3 input files changed during the run, fetch the test set again, see results/"),
        "{stderr}"
    );
    let values = root.values("fixtures");
    assert_eq!(values["inputs_changed"], 3);
    assert!(text(&out.stdout).contains("Input files changed during the run: 3."));
}

#[test]
fn a_set_of_one_file_has_nothing_to_train_on() {
    let root = Root::new("one");
    let set = root.0.join("testdata/one");
    fs::create_dir_all(&set).unwrap();
    // A name of 120 bytes without a directory does not fit a tar header.
    fs::write(set.join(format!("{}.jsonl", "n".repeat(114))), "{}\n").unwrap();
    let list = tools(&[
        copy_tool("trained", "measure", true, None),
        copy_tool("plain", "all", false, None),
    ]);
    let tools_file = root.write_tools(&list);
    let bin = root.bin("bin", &["time"], &[]);
    let path = format!("{}:{SYSTEM_PATH}", bin.display());
    let out = root.run(&path, &[], &["one", "--tools", &tools_file]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let runs = runs(&root.values("one"));
    assert_eq!(runs[0].2["error"], "train: no file to train on");
    assert_eq!(runs[1].2["error"], "train: no file to train on");
    assert_eq!(
        runs[2].2["error"],
        "tar: a path of 120 bytes does not fit a tar header"
    );
    assert_eq!(runs[3].2["files_identical"], 1);
}

#[test]
fn wrong_arguments_are_named() {
    let root = Root::new("arguments");
    fs::create_dir_all(root.0.join("testdata/empty")).unwrap();
    let path = root.fake_path();
    let missing_tools = root.0.join("missing.json").display().to_string();
    let empty_tools = root.write_tools("{\"tools\": []}");
    let cases: [(&[&str], String); 5] = [
        (
            &["Bad_Name"],
            "test set name 'Bad_Name' must be lowercase letters, digits and '-'".to_owned(),
        ),
        (
            &["missing"],
            "testdata/missing: No such file or directory (os error 2)".to_owned(),
        ),
        (&["empty"], "testdata/empty: no files to measure".to_owned()),
        (
            &["empty", "--tools", &missing_tools],
            format!("{missing_tools}: No such file or directory (os error 2)"),
        ),
        (
            &["empty", "--tools", &empty_tools],
            format!("{empty_tools}: the list names no tool"),
        ),
    ];
    for (args, message) in cases {
        let out = root.run(&path, &[], args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert_eq!(
            text(&out.stderr),
            format!("bench run: {message}\n"),
            "{args:?}"
        );
        assert!(out.stdout.is_empty(), "{args:?}");
    }
    assert!(!root.0.join("results").exists());
}
