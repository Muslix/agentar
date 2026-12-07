//! Merging: the invented values of the golden report, measured as two lists, merge back into
//! them; runs that do not fit together are named.

use super::*;
use crate::run::{Images, Machine, json};

const GOLDEN: &str = include_str!("../../../tests/golden/report-values.json");

fn golden() -> Values {
    serde_json::from_str(GOLDEN).expect("the golden values read")
}

/// The golden values with only the runs of the tools and modes `keep` says, as a shorter list
/// would have measured them.
fn part(keep: impl Fn(&str, Mode) -> bool) -> Values {
    let mut values = golden();
    let runs = mem::take(&mut values.runs);
    let mut without = mem::take(&mut values.runs_without_images).into_iter();
    for run in runs {
        let partner = without.next().expect("a run without images");
        if keep(&run.tool, run.mode) {
            values.runs.push(run);
            values.runs_without_images.push(partner);
        }
    }
    for tool in &mut values.tools {
        let name = tool.name.clone();
        tool.modes.retain(|&mode| keep(&name, mode));
    }
    values.tools.retain(|tool| !tool.modes.is_empty());
    let mut opaque = values.opaque_base64.take().expect("opaque base64");
    opaque.runs.retain(|run| keep(&run.tool, run.mode));
    values.opaque_base64 = Some(opaque);
    values
}

/// The first list: zstd and xz as one tar.
fn tar(name: &str, mode: Mode) -> bool {
    mode == Mode::Tar && (name == "zstd -19 --long=31" || name == "xz -9e")
}

/// The second list: everything else, and zstd as one tar again.
fn rest(name: &str, mode: Mode) -> bool {
    !tar(name, mode) || name == "zstd -19 --long=31"
}

fn parts() -> (Part, Vec<Part>) {
    let mut later = part(rest);
    later.date = "2026-12-05".to_owned();
    later.machine = Machine {
        cpu: None,
        logical_cores: 24,
        memory_kib: None,
    };
    (
        ("run-tar".to_owned(), part(tar)),
        vec![("run-rest".to_owned(), later)],
    )
}

/// Makes the second run unfit to merge with the first.
type Spoil = Box<dyn Fn(&mut Values)>;

fn text<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string_pretty(value).expect("serializable")
}

#[test]
fn two_lists_merge_back_into_the_whole_list() {
    let (first, rest) = parts();
    let merged = merge(first, rest).expect("merged");
    let whole = golden();
    assert_eq!(text(&merged.tools), text(&whole.tools));
    assert_eq!(text(&merged.runs), text(&whole.runs));
    assert_eq!(
        text(&merged.runs_without_images),
        text(&whole.runs_without_images)
    );
    assert_eq!(text(&merged.opaque_base64), text(&whole.opaque_base64));
    assert_eq!(merged.date, "2026-12-05");
    assert_eq!(merged.machine, whole.machine);
    let names: Vec<&str> = merged.merged.iter().map(|run| run.run.as_str()).collect();
    assert_eq!(names, ["run-tar", "run-rest"]);
    assert_eq!(
        merged.merged[0].taken,
        ["zstd -19 --long=31 (tar)", "xz -9e (tar)"]
    );
    assert_eq!(merged.merged[1].date, "2026-12-05");
    assert_eq!(merged.merged[1].machine.logical_cores, 24);
    assert_eq!(merged.merged[1].taken.len(), whole.runs.len() - 2);
    assert!(
        !merged.merged[1]
            .taken
            .contains(&"zstd -19 --long=31 (tar)".to_owned())
    );
    let again: Values = serde_json::from_str(&json(&merged).expect("serializable")).expect("read");
    assert_eq!(again.merged, merged.merged);
}

#[test]
fn runs_that_do_not_fit_together_are_named() {
    let changed = |values: &mut Values| values.inputs_changed = 2;
    let cases: Vec<(Spoil, &str)> = vec![
        (
            Box::new(changed),
            "run-rest: 2 input files changed during the run",
        ),
        (
            Box::new(|values: &mut Values| values.testset = "other".to_owned()),
            "run-rest: another test set than run-tar",
        ),
        (
            Box::new(|values: &mut Values| values.split.train_files += 1),
            "run-rest: another split than run-tar",
        ),
        (
            Box::new(|values: &mut Values| values.images = Some(Images::default())),
            "run-rest: another count of images than run-tar",
        ),
        (
            Box::new(|values: &mut Values| values.proto = Some(crate::proto::Counts::default())),
            "run-rest: another prototype count than run-tar",
        ),
        (
            Box::new(|values: &mut Values| values.tools[0].pack = "zstd -9".to_owned()),
            "run-rest: tool 'zstd -19 --long=31' is listed otherwise than in an earlier run",
        ),
        (
            Box::new(|values: &mut Values| {
                if let Outcome::Measured(measured) = &mut values.runs[0].outcome {
                    measured.total_bytes += 1;
                }
            }),
            "run-rest: tool 'zstd -19 --long=31' in mode tar has other total bytes than in an \
             earlier run",
        ),
        (
            Box::new(|values: &mut Values| {
                if let Outcome::Measured(measured) = &mut values.runs_without_images[0].outcome {
                    measured.total_bytes += 1;
                }
            }),
            "run-rest: tool 'zstd -19 --long=31' in mode tar has other total bytes than in an \
             earlier run",
        ),
    ];
    for (spoil, message) in cases {
        let (first, mut rest) = parts();
        spoil(&mut rest[0].1);
        assert_eq!(merge(first, rest).expect_err(message), message);
    }
    let (mut first, rest) = parts();
    first.1.inputs_changed = 1;
    assert_eq!(
        merge(first, rest).expect_err("changed"),
        "run-tar: 1 input files changed during the run"
    );
}

#[test]
fn opaque_base64_that_does_not_fit_is_named() {
    let cases: Vec<(Spoil, &str)> = vec![
        (
            Box::new(|values: &mut Values| values.opaque_base64 = None),
            "run-rest: another count of opaque base64 than run-tar",
        ),
        (
            Box::new(|values: &mut Values| {
                let opaque = values.opaque_base64.as_mut().expect("opaque base64");
                if let Outcome::Measured(measured) = &mut opaque.runs[0].outcome {
                    measured.total_bytes += 1;
                }
            }),
            "run-rest: tool 'zstd -19 --long=31' in mode tar has other total bytes without images \
             and opaque base64 than in an earlier run",
        ),
    ];
    for (spoil, message) in cases {
        let (first, mut rest) = parts();
        spoil(&mut rest[0].1);
        assert_eq!(merge(first, rest).expect_err(message), message);
    }
}

/// Values written before opaque base64 was counted merge without it.
#[test]
fn values_without_opaque_base64_merge_without_it() {
    let (mut first, mut rest) = parts();
    first.1.opaque_base64 = None;
    rest[0].1.opaque_base64 = None;
    let merged = merge(first, rest).expect("merged");
    assert!(merged.opaque_base64.is_none());
    assert_eq!(text(&merged.runs), text(&golden().runs));
}

#[test]
fn merged_values_are_not_merged_again() {
    let (first, rest) = parts();
    let merged = merge(first, rest).expect("merged");
    let (other, _) = parts();
    assert_eq!(
        merge(other, vec![("merged".to_owned(), merged)]).expect_err("merged already"),
        "merged: merged already, merge the runs it names"
    );
}

#[test]
fn a_failed_run_twice_does_not_agree() {
    let both = |name: &str, _: Mode| name == "zli --profile lz (trained)";
    let first = ("a".to_owned(), part(both));
    let rest = vec![("b".to_owned(), part(both))];
    assert_eq!(
        merge(first, rest).expect_err("failed twice"),
        "b: tool 'zli --profile lz (trained)' in mode tar has other total bytes than in an \
         earlier run"
    );
}

#[test]
fn the_verdict_is_that_of_the_runs_taken() {
    // The tar run of zstd comes from the first list; the second one agrees in its bytes but
    // gave a file back only as the same JSON, which its own verdict counts.
    let (first, mut rest) = parts();
    let later = &mut rest[0].1;
    if let Outcome::Measured(measured) = &mut later.runs[0].outcome {
        measured.files_identical -= 1;
        measured.files_json_equal += 1;
    }
    later.tools[0].bit_exact = Some(BitExact::JsonEqual);
    // xz failed to pack file by file in the second list.
    let xz = later.runs.iter_mut().find(|run| run.tool == "xz -9e");
    xz.expect("xz per file").outcome = Outcome::Failed {
        error: "pack: ended with exit status: 1".to_owned(),
        lost: true,
    };
    let merged = merge(first, rest).expect("merged");
    let verdict = |name: &str| {
        let tool = merged.tools.iter().find(|tool| tool.name == name);
        tool.expect(name).bit_exact
    };
    assert_eq!(verdict("zstd -19 --long=31"), Some(BitExact::Yes));
    assert_eq!(verdict("xz -9e"), Some(BitExact::No));
    assert_eq!(verdict("zli --profile lz (trained)"), None);
}
