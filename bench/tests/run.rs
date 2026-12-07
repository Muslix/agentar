//! `bench run` through the built binary, with stand-ins for the tools of the benchmark image.
//!
//! Every test makes a scratch repository root with a test set in `testdata/` and a directory
//! of stand-ins first on `PATH`: `scripts/bench-image-probes/fake-tool` linked as zstd, xz,
//! brotli, bsc, 7z, zpaq, zli, clp-s, dpkg-query and GNU time packs by copying and reports a peak of 1024 KiB, so sizes are
//! known exactly. Other tests use their own list of tools made of `cp`, `cat`, `tr` and `exit`.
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
/// The built-in list of tools.
const BUILT_IN: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tools.json"));
/// Where `sh`, `bash`, `cp`, `cat`, `tr`, `mv` and `grep` are, after the stand-ins.
const SYSTEM_PATH: &str = "/usr/bin:/bin";
/// The tools of the benchmark image that the built-in list calls, as stand-ins.
const TOOLS: &[&str] = &[
    "zstd",
    "xz",
    "brotli",
    "bsc",
    "7z",
    "zpaq",
    "zli",
    "clp-s",
    "dpkg-query",
];
/// The runs of the built-in list: two per tool, one for clp-s, which runs file by file only, and
/// one for each entry that only appends.
const BUILT_IN_RUNS: usize = 49;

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

    /// The stand-ins for the tools of the image and GNU time, the bench under test, then the
    /// system.
    fn fake_path(&self) -> String {
        let bin = self.bin("bin", &[TOOLS, &["time"]].concat(), &[]);
        symlink(env!("CARGO_BIN_EXE_bench"), bin.join("bench")).unwrap();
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
const FIXTURES_TAR: u64 = 512 + 1536 + 512 + 3584 + 512 + 2048 + 512 + 1536 + 512 + 1536 + 1024;

/// The entry of `tool` in the tools of `values.json`.
fn tool_info<'a>(values: &'a Value, tool: &str) -> &'a Value {
    values["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|info| info["name"] == tool)
        .unwrap()
}

/// The packed and dictionary bytes of a run on the fixtures: known for the stand-ins, which
/// copy; only checked to be there for the prototype, which really packs.
fn fixture_sizes(tool: &str, mode: &str, run: &Value, trained: bool) -> (u64, u64) {
    if mode == "appended" {
        assert!(run.get("streams").is_none(), "{tool} {mode}");
        let packed = run["packed_bytes"].as_u64().unwrap();
        assert!(packed > 0, "{tool} {mode}");
        return (packed, 0);
    }
    let copied = match (mode, run["files"] == "all") {
        ("tar", true) => FIXTURES_TAR,
        ("tar", false) => 512 + 3584 + 1024,
        (_, true) => 8822,
        (_, false) => 3347,
    };
    if !tool.starts_with("bench proto") {
        assert!(run.get("streams").is_none(), "{tool} {mode}");
        let dictionary = if trained && !tool.contains("lz") {
            8
        } else {
            0
        };
        return (copied, dictionary);
    }
    let packed = run["packed_bytes"].as_u64().unwrap();
    let streams: u64 = run["streams"]
        .as_object()
        .unwrap()
        .values()
        .map(|bytes| bytes.as_u64().unwrap())
        .sum();
    assert_eq!(streams, packed, "{tool} {mode}");
    let dictionary = run["dictionary_bytes"].as_u64().unwrap();
    assert!(packed > 0 && packed < copied, "{tool} {mode}");
    assert_eq!(dictionary > 0, trained, "{tool} {mode}");
    (packed, dictionary)
}

/// One run on the fixtures with the stand-ins, which pack by copying: every size is known.
/// Trained zstd dictionaries hold `trained\n`; the lz profile of `zli` needs none to unpack.
fn check_fixture_run(info: &Value, mode: &str, run: &Value) {
    let tool = info["name"].as_str().unwrap();
    let all = run["files"] == "all";
    let trained = !info["train"].is_null();
    let (packed, dictionary) = fixture_sizes(tool, mode, run, trained);
    let count = if all { 5 } else { 1 };
    let expected = serde_json::json!({
        "file_count": count,
        "files_identical": count,
        "original_bytes": if all { 8822 } else { 3347 },
        "packed_bytes": packed,
        "dictionary_bytes": dictionary,
        "total_bytes": packed.saturating_add(dictionary),
        "files_json_equal": 0,
        "files_failed": 0,
        "failed_bytes": 0,
        "failure": null,
        "pack_peak_kib": 1024,
        "unpack_peak_kib": 1024,
        "threads": 1,
    });
    for (key, value) in expected.as_object().unwrap() {
        assert_eq!(&run[key], value, "{tool} {mode} {key}");
    }
    assert_eq!(run["train_peak_kib"].is_null(), !trained, "{tool} {mode}");
    assert!(run["pack_seconds"].as_f64().unwrap() > 0.0, "{tool} {mode}");
    let searched = !info["search"].is_null() || mode == "appended";
    check_fetched(mode, run);
    let peak = if searched {
        Value::from(1024)
    } else {
        Value::Null
    };
    assert_eq!(run["search_peak_kib"], peak, "{tool} {mode}");
    assert_eq!(run["search_seconds"].is_f64(), searched, "{tool} {mode}");
    // The fixtures hold no `error`.
    let count = if searched {
        Value::from(0)
    } else {
        Value::Null
    };
    assert_eq!(run["search_count"], count, "{tool} {mode}");
}

/// The files of the fixtures fetched from the archive in mode appended, by size: the archived
/// session of agent-a, the edge cases of agent-c (the third of five) and the second session of
/// agent-a.
const FETCHED: [(&str, u64); 3] = [("smallest", 1124), ("median", 1330), ("largest", 3347)];

/// The files fetched from the archive of a run on the fixtures in mode appended; none in the
/// other modes.
fn check_fetched(mode: &str, run: &Value) {
    let Some(fetched) = run.get("fetched") else {
        assert_ne!(mode, "appended");
        return;
    };
    let picks: Vec<(&str, u64)> = fetched
        .as_array()
        .unwrap()
        .iter()
        .map(|fetched| {
            assert_eq!(fetched["peak_kib"], 1024, "{fetched}");
            assert!(fetched["seconds"].as_f64().unwrap() > 0.0, "{fetched}");
            let read = fetched["read_bytes"].as_u64().unwrap();
            assert!(read > 0, "{fetched}");
            let name = fetched["file"].as_str().unwrap();
            (name, fetched["original_bytes"].as_u64().unwrap())
        })
        .collect();
    assert_eq!(picks, FETCHED, "{run}");
}

/// Numbers only: no file name and no line content of the fixtures in the results. The
/// analysis names its sources, the directories of the test set, as `bench analyze` does.
fn assert_numbers_only(results: &Path) {
    let files = [
        "values.json",
        "values.md",
        "report.md",
        "analysis.json",
        "analysis.md",
    ];
    for file in files {
        let text = fs::read_to_string(results.join(file)).unwrap();
        // The fixture directory `archive/`, not the option `--single-file-archive` of clp-s.
        let sources: &[&str] = if file.starts_with("analysis") {
            &[]
        } else {
            &["agent-a", "agent-b"]
        };
        let names = ["session-0", "session-1", "trace-1", "archive/", "\"type\""];
        for secret in sources.iter().chain(&names) {
            assert!(!text.contains(secret), "{secret} in {file}");
        }
    }
}

/// The analysis is that of `bench analyze` on the fixtures, and the report that of
/// `bench report` on the values.
fn assert_analysis_and_report(root: &Root, results: &Path) {
    let analysis = |file: &str| fs::read_to_string(results.join(file)).unwrap();
    assert_eq!(
        analysis("analysis.md"),
        include_str!("golden/analyze-table.stdout")
    );
    assert_eq!(
        analysis("analysis.json"),
        include_str!("golden/analyze-json.stdout")
    );
    let written = analysis("report.md");
    let out = Command::new(env!("CARGO_BIN_EXE_bench"))
        .arg("report")
        .arg(results)
        .current_dir(&root.0)
        .output()
        .expect("the bench binary starts");
    assert!(out.status.success(), "{out:?}");
    assert_eq!(text(&out.stdout), written);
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
    assert_analysis_and_report(&root, &results);

    let values = root.values("fixtures");
    assert_eq!(values["format"], 1);
    assert_eq!(values["testset"], "fixtures");
    assert!(values["machine"]["logical_cores"].as_u64().unwrap() >= 1);
    let split = serde_json::json!({
        "seed": "agentar-split-1",
        "measure_percent": 20,
        "train_files": 4,
        "train_bytes": 5475,
        "measure_files": 1,
        "measure_bytes": 3347,
    });
    assert_eq!(values["split"], split);
    assert_eq!(values["inputs_changed"], 0);
    check_fixture_tools(&values);
    check_fixture_proto(&values);
    check_fixture_images(&values, &results);
    check_fixture_opaque(&values, &results);
    let runs = runs(&values);
    assert_eq!(runs.len(), BUILT_IN_RUNS);
    for (tool, mode, run) in &runs {
        check_fixture_run(tool_info(&values, tool), mode, run);
    }
    let clp: Vec<&String> = runs
        .iter()
        .filter(|(tool, _, _)| tool.starts_with("clp-s"))
        .map(|(_, mode, _)| mode)
        .collect();
    assert_eq!(clp, ["per-file"]);
}

/// The fixtures hold no base64 image: the report says so, and nothing is measured twice.
fn check_fixture_images(values: &Value, results: &Path) {
    let none = serde_json::json!({"strings": 0, "bytes": 0});
    assert_eq!(
        values["images"],
        serde_json::json!({"all": none, "measure": none})
    );
    assert!(values.get("runs_without_images").is_none());
    let report = fs::read_to_string(results.join("report.md")).unwrap();
    assert!(report.contains("| all     |      0 |           0 |  8822 |       0.0 % |"));
    assert!(report.contains("The files hold no image"), "{report}");
}

/// The fixtures hold one opaque base64 string, 120 characters in the file of the measure split:
/// both baselines are measured again in both modes on the files without it, every file back,
/// and the report shows its share of their output.
fn check_fixture_opaque(values: &Value, results: &Path) {
    let one = serde_json::json!({"strings": 1, "bytes": 120});
    let opaque = &values["opaque_base64"];
    assert_eq!((&opaque["all"], &opaque["measure"]), (&one, &one));
    let again = opaque["runs"].as_array().unwrap();
    let named: Vec<(&str, &str, u64)> = again
        .iter()
        .map(|run| {
            let name = |key: &str| run[key].as_str().unwrap();
            (
                name("tool"),
                name("mode"),
                run["original_bytes"].as_u64().unwrap(),
            )
        })
        .collect();
    let all = "zstd -19 --long=31";
    let measure = "zstd -19 --long=31 (measure split)";
    assert_eq!(
        named,
        [
            (all, "tar", 8702),
            (all, "per-file", 8702),
            (measure, "tar", 3227),
            (measure, "per-file", 3227),
        ]
    );
    for run in again {
        assert_eq!(run["files_identical"], run["file_count"], "{run}");
    }
    let report = fs::read_to_string(results.join("report.md")).unwrap();
    let share =
        "| all     |                     1 |                 120 |  8822 |               1.4 % |";
    assert!(report.contains(share), "{report}");
    assert!(
        report.contains("| opaque base64 in the output |"),
        "{report}"
    );
}

/// The prototype numbers of a run on the fixtures: the `total` row of `bench proto --json`.
fn check_fixture_proto(values: &Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_bench"))
        .args(["proto", FIXTURES, "--json"])
        .output()
        .expect("the bench binary starts");
    assert!(out.status.success(), "{out:?}");
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    let proto = &values["proto"];
    assert_eq!(proto, &report["total"]);
    let counts = [
        ("files", 5),
        ("files_bit_exact", 5),
        ("fallback_lines", 4),
        ("base64_bytes", 120),
        ("base64_binary_bytes", 90),
    ];
    for (name, count) in counts {
        assert_eq!(proto[name], count, "{name}");
    }
}

/// The tools of a run on the fixtures with the stand-ins: their versions, every file back.
fn check_fixture_tools(values: &Value) {
    let versions: Vec<&Value> = values["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| &tool["version"])
        .collect();
    let (zstd, xz, zli) = ("zstd fake v0.0.0", "xz fake v0.0.0", "zli fake v0.0.0");
    let (brotli, bsc, package) = ("brotli fake v0.0.0", "bsc fake v0.0.0", "0.0-fake");
    let bench = concat!("bench ", env!("CARGO_PKG_VERSION"));
    assert_eq!(
        versions,
        [
            zstd, zstd, zstd, xz, brotli, bsc, package, package, zstd, zstd, zstd, zli, zli,
            package, bench, bench, bench, bench, bench, bench, bench, bench, bench, bench, bench,
            bench
        ]
    );
    for info in values["tools"].as_array().unwrap() {
        assert_eq!(info["bit_exact"], "yes", "{info}");
    }
}

/// The stand-in that changes bytes adds a newline to what it unpacks: each file still holds the
/// same JSON records, but a tar archive no longer ends where it should.
#[test]
fn files_that_come_back_different_are_counted() {
    let root = Root::new("differs");
    root.fixtures("fixtures");
    let path = root.fake_path();
    for (changed, name) in [("xz", "xz -9e"), ("clp-s", "clp-s --compression-level 19")] {
        let out = root.run(&path, &[("FAKE_CHANGE", changed)], &["fixtures"]);
        assert!(out.status.success(), "{out:?}");
        let values = root.values("fixtures");
        for (tool, mode, run) in runs(&values) {
            let count = run["file_count"].as_u64().unwrap();
            let (identical, json_equal) = match (tool == name, mode.as_str()) {
                (false, _) => (count, 0),
                (true, "tar") => (0, 0),
                (true, _) => (0, count),
            };
            assert_eq!(run["files_identical"], identical, "{tool} {mode}");
            assert_eq!(run["files_json_equal"], json_equal, "{tool} {mode}");
        }
        let verdict = if changed == "xz" { "no" } else { "json-equal" };
        assert_eq!(tool_info(&values, name)["bit_exact"], verdict);
        assert_eq!(tool_info(&values, "zstd -19 --long=31")["bit_exact"], "yes");
    }
}

#[test]
fn a_failing_tool_fails_the_run_and_the_results_stay() {
    let root = Root::new("fails");
    root.fixtures("fixtures");
    let out = root.run(&root.fake_path(), &[("FAKE_FAIL", "zstd")], &["fixtures"]);
    assert_eq!(out.status.code(), Some(1));
    let stderr = text(&out.stderr);
    let results = root.results("fixtures");
    // Each zstd run, and the runs of both baselines without opaque base64.
    let summary = format!(
        "bench run: 16 of {} runs failed, see {}\n",
        BUILT_IN_RUNS + 4,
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
    assert_numbers_only(&results);
    let values = root.values("fixtures");
    for (tool, mode, run) in runs(&values) {
        if tool.starts_with("zstd") {
            assert_eq!(
                run["error"], "unpack: ended with exit status: 1",
                "{tool} {mode}"
            );
            assert!(run.get("total_bytes").is_none());
            // Unpacking failed: the files did not come back.
            assert_eq!(tool_info(&values, &tool)["bit_exact"], "no");
        } else {
            assert_eq!(run["files_identical"], run["file_count"], "{tool} {mode}");
        }
    }
}

#[test]
fn gnu_time_must_be_there_and_report_the_peak() {
    let root = Root::new("time");
    root.fixtures("fixtures");
    let bin = root.bin("no-time", TOOLS, &["sh", "bash"]);
    symlink(env!("CARGO_BIN_EXE_bench"), bin.join("bench")).unwrap();
    let out = root.run(&bin.display().to_string(), &[], &["fixtures"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let first_step = |values: &Value, tool: &str| {
        let info = tool_info(values, tool);
        if !info["train"].is_null() {
            "train"
        } else if info["pack"] == "" {
            "append"
        } else {
            "pack"
        }
    };
    let values = root.values("fixtures");
    for (tool, mode, run) in runs(&values) {
        let step = first_step(&values, &tool);
        let error =
            format!("{step}: GNU time did not start: No such file or directory (os error 2)");
        assert_eq!(run["error"], error.as_str(), "{tool} {mode}");
    }

    let out = root.run(&root.fake_path(), &[("FAKE_CHANGE", "time")], &["fixtures"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let values = root.values("fixtures");
    for (tool, mode, run) in runs(&values) {
        let step = first_step(&values, &tool);
        let error = format!("{step}: GNU time reported no peak memory");
        assert_eq!(run["error"], error.as_str(), "{tool} {mode}");
    }
}

/// The test set `generated`: five invented files of about 100 KB, so training files are cut
/// into several samples.
fn generated(root: &Root) {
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
}

/// The verdict of each tool, as `name: verdict`.
fn verdicts(values: &Value) -> Vec<String> {
    values["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|info| format!("{}: {}", info["name"].as_str().unwrap(), info["bit_exact"]))
        .collect()
}

#[test]
fn training_samples_and_every_failing_step() {
    let root = Root::new("steps");
    generated(&root);
    let list = tools(&[
        copy_tool("copy", "measure", true, None),
        copy_tool("no version", "all", false, Some(("version", "exit 3"))),
        copy_tool("no training", "measure", true, Some(("train", "exit 4"))),
        copy_tool("no dictionary", "measure", true, Some(("train", "true"))),
        copy_tool("no pack", "all", false, Some(("pack", "exit 5"))),
        copy_tool("no output", "all", false, Some(("pack", "true"))),
        copy_tool("no unpack", "all", false, Some(("unpack", "exit 6"))),
        copy_tool("no search", "all", false, Some(("search", "exit 7"))),
        copy_tool("no count", "all", false, Some(("search", "true"))),
    ]);
    let tools_file = root.write_tools(&list);
    let bin = root.bin("bin", &["time"], &[]);
    let path = format!("{}:{SYSTEM_PATH}", bin.display());
    let out = root.run(&path, &[], &["generated", "--tools", &tools_file]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(text(&out.stderr).contains("bench run: 16 of 18 runs failed"));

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
            "no unpack" => "unpack: ended with exit status: 6".to_owned(),
            "no search" => "search: ended with exit status: 7".to_owned(),
            _ => "search: no count of matches in $OUT".to_owned(),
        };
        assert_eq!(run["error"], error.as_str(), "{tool} {mode}");
    }
    assert!(values["tools"][1]["version"].is_null());
    assert_eq!(values["tools"][0]["version"], "copy 1.0");
    // Only a failed pack or unpack loses the files; the other steps tell nothing about them.
    let expected = [
        "copy: \"yes\"",
        "no version: null",
        "no training: null",
        "no dictionary: null",
        "no pack: \"no\"",
        "no output: \"no\"",
        "no unpack: \"no\"",
        "no search: null",
        "no count: null",
    ];
    assert_eq!(verdicts(&values), expected);
}

/// A tool of a list for `--tools` that only appends: its archive is a directory with a copy of
/// each file under its name, with one command replaced by `field: command`.
fn archive_tool(name: &str, change: Option<(&str, &str)>) -> String {
    let mut tool = serde_json::json!({
        "name": name,
        "version": "echo archive 1.0",
        "threads": 1,
        "files": "all",
        "append": "cd \"$ROOT\" && mkdir -p \"$ARCHIVE/$(dirname \"$NAME\")\" && cp \"$NAME\" \"$ARCHIVE/$NAME\"",
        "unpack_archive": "cp -R \"$ARCHIVE\" \"$OUT\"",
        "fetch": "cp \"$ARCHIVE/$NAME\" \"$OUT\" && wc -c < \"$OUT\" > \"$READ\"",
        "search_archive": "find \"$ARCHIVE\" -type f -exec grep -h -c '{' {} + | awk '{ n += $1 } END { print n }' > \"$OUT\"",
    });
    if let Some((field, command)) = change {
        tool[field] = command.into();
    }
    tool.to_string()
}

/// The mode appended with a tool that copies: the archive is as large as the files, every file
/// comes back, the smallest, the median and the largest are fetched, and each of its steps that
/// fails ends the run with its error. Only a failed append, unpack or fetch, or a fetched file
/// with other bytes, loses the files.
#[test]
fn appended_runs_and_every_failing_step() {
    let root = Root::new("appended");
    root.fixtures("fixtures");
    let changed = "cp -R \"$ARCHIVE\" \"$OUT\" && find \"$OUT\" -type f -exec sh -c 'echo >> \"$1\"' _ {} \\;";
    let list = tools(&[
        archive_tool("archive", None),
        archive_tool("no append", Some(("append", "exit 3"))),
        archive_tool("no archive", Some(("append", "true"))),
        archive_tool("no unpack", Some(("unpack_archive", "exit 4"))),
        archive_tool("changed", Some(("unpack_archive", changed))),
        archive_tool("no fetch", Some(("fetch", "exit 5"))),
        archive_tool(
            "other bytes",
            Some(("fetch", "printf x > \"$OUT\"; echo 1 > \"$READ\"")),
        ),
        archive_tool("no read", Some(("fetch", "cp \"$ARCHIVE/$NAME\" \"$OUT\""))),
        archive_tool("no search", Some(("search_archive", "exit 7"))),
        archive_tool("no count", Some(("search_archive", "true"))),
    ]);
    let tools_file = root.write_tools(&list);
    let bin = root.bin("bin", &["time"], &[]);
    let path = format!("{}:{SYSTEM_PATH}", bin.display());
    let out = root.run(&path, &[], &["fixtures", "--tools", &tools_file]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    // The first tool is the baseline: measured again without the opaque base64 of the fixtures.
    let stderr = text(&out.stderr);
    assert!(
        stderr.contains("bench run: 8 of 11 runs failed"),
        "{stderr}"
    );
    let values = root.values("fixtures");
    let runs = runs(&values);
    assert!(runs.iter().all(|(_, mode, _)| mode == "appended"));
    let (_, _, copied) = &runs[0];
    check_copied_archive(copied);
    check_failed_steps(&runs);
    let expected = [
        "archive: \"yes\"",
        "no append: \"no\"",
        "no archive: \"no\"",
        "no unpack: \"no\"",
        "changed: \"json-equal\"",
        "no fetch: \"no\"",
        "other bytes: \"no\"",
        "no read: null",
        "no search: null",
        "no count: null",
    ];
    assert_eq!(verdicts(&values), expected);
    let info = tool_info(&values, "archive");
    assert_eq!(
        (&info["pack"], &info["modes"]),
        (&"".into(), &serde_json::json!(["appended"]))
    );
    assert!(info["fetch"].as_str().unwrap().contains("$READ"));
    assert_numbers_only(&root.results("fixtures"));
}

/// The runs after the first of `appended_runs_and_every_failing_step`: the unpack that adds a
/// newline to every file gives each back JSON-equal, every other run failed in its step.
fn check_failed_steps(runs: &[(String, String, Value)]) {
    let (_, _, changed) = &runs[4];
    assert_eq!(
        (&changed["files_identical"], &changed["files_json_equal"]),
        (&0.into(), &5.into())
    );
    let missing = "No such file or directory (os error 2)";
    let errors: Vec<String> = runs[1..]
        .iter()
        .filter(|(tool, _, _)| tool != "changed")
        .map(|(_, _, run)| run["error"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        errors,
        [
            "append: ended with exit status: 3".to_owned(),
            format!("append: {missing}"),
            "unpack_archive: ended with exit status: 4".to_owned(),
            "fetch: ended with exit status: 5".to_owned(),
            "fetch: the smallest file did not come back byte for byte".to_owned(),
            "fetch: no count of bytes read in $READ".to_owned(),
            "search_archive: ended with exit status: 7".to_owned(),
            "search_archive: no count of matches in $OUT".to_owned(),
        ]
    );
}

/// The run of the archive that copies the fixtures: as large as they are, every file back, the
/// bytes read those of the fetched file, the lines with `{` counted file by file and added up
/// (so the order in which `find` lists the files does not matter).
fn check_copied_archive(run: &Value) {
    assert_eq!(run["packed_bytes"], 8822);
    assert_eq!(run["total_bytes"], 8822);
    assert_eq!(run["files_identical"], 5);
    assert_eq!(run["search_count"], 39);
    assert_eq!(run["pack_peak_kib"], 1024);
    let fetched = run["fetched"].as_array().unwrap();
    let read: Vec<(&Value, &Value)> = fetched
        .iter()
        .map(|one| (&one["read_bytes"], &one["original_bytes"]))
        .collect();
    assert!(
        read.iter().all(|(read, original)| read == original),
        "{run}"
    );
    let picks: Vec<(&str, u64)> = fetched
        .iter()
        .map(|one| {
            (
                one["file"].as_str().unwrap(),
                one["original_bytes"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(picks, FETCHED);
}

/// A test set of five files with seven lines each that hold `error`, all ending in a newline.
fn errors(root: &Root) {
    let set = root.0.join("testdata/errors");
    fs::create_dir_all(&set).unwrap();
    for file in 0..5 {
        let mut lines = String::new();
        for n in 0..20 {
            let text = if n % 3 == 0 { "an error" } else { "fine" };
            writeln!(lines, "{{\"file\":{file},\"n\":{n},\"text\":\"{text}\"}}").unwrap();
        }
        fs::write(set.join(format!("e{file}.jsonl")), lines).unwrap();
    }
}

/// The searches of the built-in list count every match, with the real grep and awk, also when
/// standard output goes nowhere; a zstd that fails while searching fails the search.
#[test]
fn searches_count_every_match() {
    let root = Root::new("search");
    errors(&root);
    let path = root.fake_path();
    let out = root.run(&path, &[], &["errors"]);
    assert!(out.status.success(), "{out:?}");
    let counts: Vec<String> = runs(&root.values("errors"))
        .iter()
        .filter(|(_, _, run)| !run["search_count"].is_null())
        .map(|(tool, mode, run)| format!("{tool} {mode}: {}", run["search_count"]))
        .collect();
    assert_eq!(
        counts,
        [
            "zstd -19 --long=31 tar: 35",
            "zstd -19 --long=31 per-file: 35",
            "clp-s --compression-level 19 per-file: 35",
            "bench proto archive, zstd -19 per stream appended: 35",
            "bench proto archive, zstd -9 per stream appended: 35",
        ]
    );

    let built_in: Value = serde_json::from_str(BUILT_IN).unwrap();
    let search = built_in["tools"][0]["search"].as_str().unwrap();
    let list = tools(&[copy_tool("zstd", "all", false, Some(("search", search)))]);
    let tools_file = root.write_tools(&list);
    let out = root.run(
        &path,
        &[("FAKE_FAIL", "zstd")],
        &["errors", "--tools", &tools_file],
    );
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    for (tool, mode, run) in runs(&root.values("errors")) {
        let error = "search: ended with exit status: 1";
        assert_eq!(run["error"], error, "{tool} {mode}");
    }
}

/// A test set whose files hold tabs between JSON tokens, and a list of tools for it: `tabs`
/// unpacks tabs as spaces (tar headers hold no tab, so they stay intact), `breaks` adds a byte
/// that is not JSON, `searches` copies and counts lines, file by file only, `fails` has no
/// version, and `one fails` cannot pack `b.jsonl` on its own.
fn tabs(root: &Root) -> String {
    let set = root.0.join("testdata/tabs");
    fs::create_dir_all(&set).unwrap();
    fs::write(set.join("a.jsonl"), "{\"a\":\t1}\n{\"b\":\t[1,\t2]}\n").unwrap();
    fs::write(set.join("b.jsonl"), "{\"c\":\t\"x\"}").unwrap();
    fs::write(set.join("c.jsonl"), "{\"d\":3}\n").unwrap();
    let tabs = "tr '\\t' ' ' < \"$IN\" > \"$OUT\"";
    let breaks = "cp \"$IN\" \"$OUT\" && printf x >> \"$OUT\"";
    let one_fails = "case \"$IN\" in *b.jsonl) exit 9 ;; esac; cp \"$IN\" \"$OUT\"";
    let list = tools(&[
        copy_tool("tabs", "all", false, Some(("unpack", tabs))),
        copy_tool("breaks", "all", false, Some(("unpack", breaks))),
        copy_tool(
            "searches",
            "all",
            false,
            Some(("search", "wc -l < \"$IN\" > \"$OUT\"")),
        ),
        copy_tool("fails", "all", false, Some(("version", "exit 3"))),
        copy_tool("one fails", "all", false, Some(("pack", one_fails))),
    ]);
    let mut list: Value = serde_json::from_str(&list).unwrap();
    list["tools"][2]["modes"] = serde_json::json!(["per-file"]);
    root.write_tools(&list.to_string())
}

/// Files that come back with the same JSON records but other bytes, in both modes, a file that
/// fails on its own, and the verdict of each tool: `yes`, `json-equal`, `no`, or none when no
/// run tells anything.
#[test]
fn json_equal_files_and_the_verdict_of_each_tool() {
    let root = Root::new("json");
    let tools_file = tabs(&root);
    let bin = root.bin("bin", &["time"], &[]);
    let path = format!("{}:{SYSTEM_PATH}", bin.display());
    let out = root.run(&path, &[], &["tabs", "--tools", &tools_file]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(text(&out.stderr).contains("bench run: 2 of 9 runs failed"));

    let values = root.values("tabs");
    let expected = [
        "tabs: \"json-equal\"",
        "breaks: \"no\"",
        "searches: \"yes\"",
        "fails: null",
        "one fails: \"no\"",
    ];
    assert_eq!(verdicts(&values), expected);
    let back: Vec<String> = runs(&values)
        .iter()
        .map(|(tool, mode, run)| {
            let (identical, json_equal) = (&run["files_identical"], &run["files_json_equal"]);
            let failed = &run["files_failed"];
            format!(
                "{tool} {mode}: {identical} identical, {json_equal} JSON-equal, {failed} failed"
            )
        })
        .collect();
    assert_eq!(
        back,
        [
            "tabs tar: 1 identical, 2 JSON-equal, 0 failed",
            "tabs per-file: 1 identical, 2 JSON-equal, 0 failed",
            "breaks tar: 0 identical, 0 JSON-equal, 0 failed",
            "breaks per-file: 0 identical, 0 JSON-equal, 0 failed",
            "searches per-file: 3 identical, 0 JSON-equal, 0 failed",
            "fails tar: null identical, null JSON-equal, null failed",
            "fails per-file: null identical, null JSON-equal, null failed",
            "one fails tar: 3 identical, 0 JSON-equal, 0 failed",
            "one fails per-file: 2 identical, 0 JSON-equal, 1 failed",
        ]
    );
    let runs = runs(&values);
    let searched = &runs[4].2;
    assert_eq!(searched["search_peak_kib"], 1024);
    assert_eq!(searched["search_count"], 3, "lines of the three files");
    assert!(searched["search_seconds"].as_f64().unwrap() > 0.0);
    // The sizes of the run that lost a file leave it out.
    let one_fails = &runs[8].2;
    let b = fs::metadata(root.0.join("testdata/tabs/b.jsonl"))
        .unwrap()
        .len();
    assert_eq!(one_fails["failed_bytes"], b);
    assert_eq!(one_fails["failure"], "pack: ended with exit status: 9");
    let rest = one_fails["original_bytes"].as_u64().unwrap() - b;
    assert_eq!(one_fails["packed_bytes"], rest);
    let table = text(&out.stdout);
    assert!(table.contains("| json-equal |"), "{table}");
    assert!(
        table.contains("| 1 (pack: ended with exit status: 9) |"),
        "{table}"
    );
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
        stderr.contains("bench run: 5 of 5 input files changed during the run, fetch the test set again, see results/"),
        "{stderr}"
    );
    let values = root.values("fixtures");
    assert_eq!(values["inputs_changed"], 5);
    assert!(text(&out.stdout).contains("Input files changed during the run: 5."));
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

/// `count` invented base64 characters.
fn base64(count: usize) -> String {
    "iVBORw0KGgoAAAANSUhEUgAA+/="
        .chars()
        .cycle()
        .take(count)
        .collect()
}

/// A line of an invented session with a screenshot of `count` base64 characters, or `chars`
/// left out when `None`.
fn screenshot(count: Option<usize>) -> String {
    let chars = count.map_or_else(String::new, base64);
    format!(
        r#"{{"sessionId":"s","message":{{"content":[{{"type":"image","source":{{"type":"base64","media_type":"image/png","data":"{chars}"}}}}]}}}}"#
    )
}

/// The file with two screenshots and text, with the given numbers of base64 characters.
fn with_images(images: [Option<usize>; 2]) -> String {
    format!(
        "{}\n{{\"text\":\"{}\"}}\n{}\n",
        screenshot(images[0]),
        "words ".repeat(50),
        screenshot(images[1])
    )
}

/// The test set `images`: `a.jsonl` with two screenshots and text, `b.jsonl` with a string of
/// 999 base64 characters, one too few for an image. Returns `b.jsonl`.
fn image_set(root: &Root) -> String {
    let set = root.0.join("testdata/images");
    fs::create_dir_all(&set).unwrap();
    fs::write(set.join("a.jsonl"), with_images([Some(1500), Some(3000)])).unwrap();
    let plain = format!("{}\n", screenshot(Some(999)));
    fs::write(set.join("b.jsonl"), &plain).unwrap();
    plain
}

/// The images and the runs without them in `values.json` of the test set `images`.
fn check_image_values(values: &Value, plain: &str, total: usize) {
    let (strings, bytes) = if values["split"]["measure_bytes"] == plain.len() {
        (0, 0)
    } else {
        (2, 4500)
    };
    assert_eq!(
        values["images"],
        serde_json::json!({
            "all": {"strings": 2, "bytes": 4500},
            "measure": {"strings": strings, "bytes": bytes},
        })
    );
    let without = values["runs_without_images"].as_array().unwrap();
    assert_eq!(without.len(), 2);
    for run in without {
        assert_eq!(run["original_bytes"], total.saturating_sub(4500));
        // The copy of the tar archive has its headers too.
        if run["mode"] == "per-file" {
            assert_eq!(run["total_bytes"], run["original_bytes"]);
        }
        assert_eq!(run["files_identical"], 2);
    }
}

/// A tool that copies and keeps what it packs in `$KEEP`, numbered in the order of the calls:
/// the files without images differ from the files only in the emptied strings, and every
/// result names the images.
#[test]
fn runs_again_without_the_images() {
    let root = Root::new("images");
    let plain = image_set(&root);
    let keep = root.0.join("keep");
    fs::create_dir_all(&keep).unwrap();
    let pack = "cp \"$IN\" \"$OUT\" && cp \"$IN\" \"$KEEP/$(ls \"$KEEP\" | wc -l)\"";
    let list = root.write_tools(&tools(&[copy_tool(
        "copy",
        "all",
        false,
        Some(("pack", pack)),
    )]));
    let keep_var = keep.display().to_string();
    let out = root.run(
        &root.fake_path(),
        &[("KEEP", &keep_var)],
        &["images", "--tools", &list],
    );
    assert!(out.status.success(), "{out:?}");

    let original = with_images([Some(1500), Some(3000)]);
    let stripped = with_images([Some(0), Some(0)]);
    assert_eq!(original.len().checked_sub(stripped.len()), Some(4500));
    // tar, then a and b with images; then the same without them.
    let kept = |call: usize| fs::read_to_string(keep.join(call.to_string())).unwrap();
    assert_eq!(kept(1), original);
    assert_eq!(kept(4), stripped);
    assert_eq!(kept(5), plain);
    assert!(kept(3).contains(&stripped) && !kept(3).contains(&base64(1000)));

    let total = original.len().saturating_add(plain.len());
    check_image_values(&root.values("images"), &plain, total);
    let results = root.results("images");
    let report = fs::read_to_string(results.join("report.md")).unwrap();
    let share = format!("| all     |      2 |        4500 | {total:>5} |");
    assert!(report.contains(&share), "{report}");
    assert!(report.contains("every image emptied"), "{report}");
    let modes = "### per-file with and without images";
    assert!(report.contains(modes), "{report}");
    let table = fs::read_to_string(results.join("values.md")).unwrap();
    assert!(table.contains("## Runs without images"), "{table}");
    assert_numbers_only(&results);
}

/// A line of an invented session with a thinking block signed with `count` invented base64
/// characters.
fn thinking(count: usize) -> String {
    let signature: String = "EqQBCkYIBRgCKkBm9n+Zx3/0aT7Lw1Q"
        .chars()
        .cycle()
        .take(count)
        .collect();
    format!(
        r#"{{"type":"assistant","message":{{"content":[{{"type":"thinking","thinking":"Sum the cart.","signature":"{signature}"}}]}}}}"#
    )
}

/// A file with a thinking block signed with `sizes[0]` characters (none when `None`), a
/// screenshot of `sizes[1]` characters and text.
fn signed(sizes: [Option<usize>; 2]) -> String {
    let block = sizes[0].map_or_else(|| thinking(0), thinking);
    format!("{block}\n{}\n{{\"text\":\"done\"}}\n", screenshot(sizes[1]))
}

/// The test set `opaque`: `a.jsonl` with a signed thinking block, a screenshot and text, and
/// `b.jsonl` with another signed thinking block. A copy tool that keeps what it packs, the
/// baseline, and one that packs otherwise: only the baseline is measured again on the files
/// without images and opaque base64, and only those strings are emptied.
#[test]
fn runs_the_baseline_again_without_opaque_base64() {
    let root = Root::new("opaque");
    let set = root.0.join("testdata/opaque");
    fs::create_dir_all(&set).unwrap();
    let a = signed([Some(400), Some(1500)]);
    let b = format!("{}\n", thinking(200));
    fs::write(set.join("a.jsonl"), &a).unwrap();
    fs::write(set.join("b.jsonl"), &b).unwrap();
    let keep = root.0.join("keep");
    fs::create_dir_all(&keep).unwrap();
    let pack = "cp \"$IN\" \"$OUT\" && cp \"$IN\" \"$KEEP/$(ls \"$KEEP\" | wc -l)\"";
    let other = "cat \"$IN\" > \"$OUT\"";
    let list = root.write_tools(&tools(&[
        copy_tool("copy", "all", false, Some(("pack", pack))),
        copy_tool("other", "all", false, Some(("pack", other))),
    ]));
    let keep_var = keep.display().to_string();
    let out = root.run(
        &root.fake_path(),
        &[("KEEP", &keep_var)],
        &["opaque", "--tools", &list],
    );
    assert!(out.status.success(), "{out:?}");

    // tar, a and b; the same without images; the same without images and opaque base64.
    let kept = |call: usize| fs::read_to_string(keep.join(call.to_string())).unwrap();
    assert_eq!(kept(4), signed([Some(400), Some(0)]));
    assert_eq!(kept(7), signed([None, Some(0)]));
    assert_eq!(kept(8), format!("{}\n", thinking(0)));
    assert!(!keep.join("9").exists());

    let total = a.len().saturating_add(b.len());
    check_opaque_values(&root.values("opaque"), total.saturating_sub(1500 + 600));
    let results = root.results("opaque");
    let report = fs::read_to_string(results.join("report.md")).unwrap();
    for part in [
        "| opaque base64 in the output |",
        "every opaque base64 string emptied",
    ] {
        assert!(report.contains(part), "{report}");
    }
    let table = fs::read_to_string(results.join("values.md")).unwrap();
    assert!(table.contains("## Runs of the baseline without images and opaque base64"));
    assert_numbers_only(&results);
}

/// The opaque base64 of the test set `opaque` and the runs of the baseline `copy` without it, on
/// `left` bytes; the runs of both tools without images.
fn check_opaque_values(values: &Value, left: usize) {
    let opaque = &values["opaque_base64"];
    assert_eq!(
        opaque["all"],
        serde_json::json!({"strings": 2, "bytes": 600})
    );
    let again = opaque["runs"].as_array().unwrap();
    let tools: Vec<(&str, &str)> = again
        .iter()
        .map(|run| (run["tool"].as_str().unwrap(), run["mode"].as_str().unwrap()))
        .collect();
    assert_eq!(tools, [("copy", "tar"), ("copy", "per-file")]);
    for run in again {
        assert_eq!(run["original_bytes"], left);
        assert_eq!(run["files_identical"], 2);
    }
    assert_eq!(values["runs_without_images"].as_array().unwrap().len(), 4);
}

/// A pack that writes its bytes per kind of stream to `$STREAMS` gets them in `values.json`,
/// added up file by file; bytes that do not read or do not add up to the packed size fail the
/// run.
#[test]
fn stream_sizes_are_kept_when_they_add_up() {
    let root = Root::new("streams");
    root.fixtures("streams");
    let kinds = "\"values\":0,\"store\":0,\"codes\":0,\"fallback\":0,\"tar\":0,\"index\":0";
    let counted = format!(
        "cp \"$IN\" \"$OUT\" && printf '{{\"skeleton\":%d,{kinds}}}' $(( $(wc -c < \"$OUT\") )) > \"$STREAMS\""
    );
    let wrong =
        format!("cp \"$IN\" \"$OUT\" && printf '{{\"skeleton\":1,{kinds}}}' > \"$STREAMS\"");
    let junk = "cp \"$IN\" \"$OUT\" && echo junk > \"$STREAMS\"";
    let list = tools(&[
        copy_tool("counted", "all", false, Some(("pack", &counted))),
        copy_tool("wrong", "all", false, Some(("pack", &wrong))),
        copy_tool("junk", "all", false, Some(("pack", junk))),
    ]);
    let tools_file = root.write_tools(&list);
    let bin = root.bin("bin", &["time"], &[]);
    let path = format!("{}:{SYSTEM_PATH}", bin.display());
    let out = root.run(&path, &[], &["streams", "--tools", &tools_file]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let runs = runs(&root.values("streams"));
    for (_, mode, run) in &runs[..2] {
        let packed = run["packed_bytes"].as_u64().unwrap();
        assert_eq!(run["streams"]["skeleton"], packed, "{mode}");
        assert_eq!(run["streams"]["index"], 0, "{mode}");
    }
    let tar = format!("pack: $STREAMS adds up to 1 bytes, the output has {FIXTURES_TAR}");
    assert_eq!(runs[2].2["error"], tar.as_str());
    let first = runs[3].2["error"].as_str().unwrap();
    assert!(
        first.starts_with("pack: $STREAMS adds up to 1 bytes, the output has "),
        "{first}"
    );
    for (_, mode, run) in &runs[4..] {
        let error = run["error"].as_str().unwrap();
        assert!(
            error.starts_with("pack: $STREAMS: expected value"),
            "{mode}: {error}"
        );
    }
}
