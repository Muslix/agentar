//! The table "appended" of the report: the archive scenario of ADR 0001 (addendum of
//! 2026-12-06, rule 4). Every run in mode appended against the baseline file by file, with the
//! baseline as one tar and file by file from the same run for comparison, and the files each run
//! fetched one at a time. Pure.

use super::render::{base, measured, verdict, versus};
use super::speed::tier;
use crate::run::{Fetched, Files, Measured, Mode, Outcome, Run, Values, strings};
use crate::table;

/// What the columns of the table mean, for values with a run in mode appended.
pub(super) const COLUMNS: &str = "- **appended**: the archive scenario (ADR 0001, addendum of \
2026-12-06): every file appended on its own to an archive, in path order. **vs zstd file by \
file**: the ratio over the ratio of the baseline in mode per-file on the same files; with no \
failed files, the total bytes of the baseline file by file over those of the run, so 1.30 is \
1.3 times smaller. The baseline as one tar and file by file is shown for comparison. In mode \
appended, **pack s** is the time of all appends added up, **unpack s** the whole archive \
unpacked at once, **search s** one search of the archive, and **tier** compares its unpack with \
the baseline file by file. **fetch s**, **fetch peak MiB** and **bytes read**: one file fetched \
from the archive, the smallest, the median and the largest by size; **share of the archive**: \
bytes read / total bytes.\n";

/// The table of the runs in mode appended and the table of their fetched files, empty when no
/// run is in mode appended.
pub(super) fn table(values: &Values, baselines: &[(Files, &str)]) -> String {
    let appended: Vec<&Run> = values
        .runs
        .iter()
        .filter(|run| run.mode == Mode::Appended)
        .collect();
    if appended.is_empty() {
        return String::new();
    }
    // The baseline of each set of files that a run appended, as one tar and file by file.
    let comparison = baselines
        .iter()
        .filter(|(files, _)| appended.iter().any(|run| run.files == *files))
        .flat_map(|&(_, name)| {
            Mode::both()
                .into_iter()
                .filter_map(move |mode| measured(&values.runs, name, mode))
        })
        .map(|(run, _)| run);
    let rows: Vec<Vec<String>> = comparison
        .chain(appended.iter().copied())
        .map(|run| row(values, run, baselines))
        .collect();
    let header = strings([
        "tool",
        "mode",
        "files",
        "original bytes",
        "total bytes",
        "vs zstd file by file",
        "pack s",
        "unpack s",
        "search s",
        "tier",
        "bit-exact",
    ]);
    let fetched: Vec<Vec<String>> = appended
        .iter()
        .flat_map(|run| {
            let (fetched, total) = match &run.outcome {
                Outcome::Measured(measured) => (measured.fetched.as_slice(), measured.total_bytes),
                Outcome::Failed { .. } => (&[][..], 0),
            };
            fetched
                .iter()
                .map(move |file| fetched_row(run, file, total))
        })
        .collect();
    let columns = strings([
        "tool",
        "file",
        "original bytes",
        "fetch s",
        "fetch peak MiB",
        "bytes read",
        "share of the archive",
    ]);
    format!(
        "\n### appended\n\n{}\n{}",
        table::markdown(&header, &rows),
        table::markdown(&columns, &fetched)
    )
}

/// The baseline of `run` file by file: in mode per-file, on the same files.
pub(super) fn file_by_file<'a>(
    runs: &'a [Run],
    baselines: &[(Files, &str)],
    run: &Run,
) -> Option<(&'a Run, &'a Measured)> {
    let (_, name) = baselines.iter().find(|(files, _)| *files == run.files)?;
    measured(runs, name, Mode::PerFile)
}

/// One run: its size against the baseline file by file, its times and its tier, which a run in
/// mode appended takes against the baseline file by file and every other run against the
/// baseline in its own mode.
fn row(values: &Values, run: &Run, baselines: &[(Files, &str)]) -> Vec<String> {
    let mut row = vec![
        table::cell(&run.tool),
        run.mode.name().to_owned(),
        run.files.name().to_owned(),
        run.original_bytes.to_string(),
    ];
    let compared = file_by_file(&values.runs, baselines, run);
    let tier_base = if run.mode == Mode::Appended {
        compared
    } else {
        base(&values.runs, baselines, run)
    };
    match &run.outcome {
        Outcome::Measured(measured) => row.extend([
            measured.total_bytes.to_string(),
            compared.map_or_else(String::new, |(base, numbers)| {
                versus(run, measured, base, numbers)
            }),
            table::seconds(measured.pack_seconds),
            table::seconds(measured.unpack_seconds),
            measured
                .search_seconds
                .map_or_else(String::new, table::seconds),
            tier(values, run, measured, tier_base),
            verdict(run.file_count, measured),
        ]),
        Outcome::Failed { error, .. } => {
            row.extend(std::iter::repeat_n(String::new(), 6));
            row.push(format!("failed: {}", table::cell(error)));
        }
    }
    row
}

/// One file fetched from the archive of `run`, whose total bytes are `total`.
fn fetched_row(run: &Run, fetched: &Fetched, total: u64) -> Vec<String> {
    vec![
        table::cell(&run.tool),
        fetched.file.name().to_owned(),
        fetched.original_bytes.to_string(),
        table::seconds(fetched.seconds),
        table::tenths(fetched.peak_kib, 1024),
        fetched.read_bytes.to_string(),
        table::percent(fetched.read_bytes, total),
    ]
}

#[cfg(test)]
mod tests {
    use super::super::render::markdown;
    use super::*;

    /// Invented values of one run with the baseline as one tar and file by file, on all files
    /// and on the measure split, and four runs in mode appended: one smaller than the baseline
    /// file by file, one larger, one of the archive tier and one that failed; and the report made
    /// from them. When the report changes on purpose, write `report-appended.md` again (see
    /// `tests/golden.rs`) and review the diff.
    const APPENDED_VALUES: &str = include_str!("../../tests/golden/report-appended-values.json");
    const APPENDED_REPORT: &str = include_str!("../../tests/golden/report-appended.md");

    fn values() -> Values {
        serde_json::from_str(APPENDED_VALUES).expect("the appended values read")
    }

    /// The cells of the row in a table of `width` columns that starts with `first`.
    fn row<'a>(report: &'a str, width: usize, first: [&str; 2]) -> Vec<&'a str> {
        report
            .lines()
            .map(|line| {
                line.split(" | ")
                    .map(|cell| cell.trim_matches(['|', ' ']))
                    .collect::<Vec<_>>()
            })
            .find(|cells| cells.len() == width && cells[..2] == first)
            .unwrap_or_default()
    }

    /// The cells of the row of `tool` in `mode` in the table of the runs.
    fn run<'a>(report: &'a str, tool: &str, mode: &str) -> Vec<&'a str> {
        row(report, 11, [tool, mode])
    }

    const ARCHIVE: &str = "bench proto archive, zstd -19 per stream";

    #[test]
    fn the_report_compares_the_archive_with_zstd_file_by_file() {
        let report = markdown(&values());
        assert_eq!(report, APPENDED_REPORT);
        let archive = run(&report, ARCHIVE, "appended");
        let cells = ["97500", "1.33", "3.000", "0.300", "0.250", "read", "yes"];
        assert_eq!(archive[4..], cells);
        let larger = run(
            &report,
            "bench proto archive, zstd -9 per stream",
            "appended",
        );
        assert_eq!(larger[5], "0.95");
        let slow = run(&report, "bench proto archive, cm per stream", "appended");
        assert_eq!(slow[5..10], ["1.63", "40.000", "4.500", "3.000", "archive"]);
        let tar = run(&report, "zstd -19 --long=31", "tar");
        let cells = ["100000", "1.30", "2.000", "0.050", "0.040", "read", "yes"];
        assert_eq!(tar[4..], cells);
        assert_eq!(run(&report, "zstd -19 --long=31", "per-file")[5], "1.00");
        let measure = "zstd -19 --long=31 (measure split)";
        assert!(run(&report, measure, "tar").is_empty(), "{report}");
        let largest = row(&report, 7, [ARCHIVE, "largest"]);
        assert_eq!(largest[2..], ["400000", "0.250", "40.0", "60000", "61.5 %"]);
        assert!(report.ends_with(COLUMNS), "{report}");
    }

    #[test]
    fn without_the_baseline_file_by_file_size_and_tier_stay_open() {
        let mut values = values();
        values.runs.retain(|run| run.mode != Mode::PerFile);
        let report = markdown(&values);
        let archive = run(&report, ARCHIVE, "appended");
        assert_eq!(
            archive[4..],
            ["97500", "", "3.000", "0.300", "0.250", "-", "yes"]
        );
        let tar = run(&report, "zstd -19 --long=31", "tar");
        assert_eq!(tar[5..10], ["", "2.000", "0.050", "0.040", "read"]);
    }

    #[test]
    fn without_a_run_in_mode_appended_there_is_no_table() {
        let mut values = values();
        values.runs.retain(|run| run.mode != Mode::Appended);
        let report = markdown(&values);
        assert!(!report.contains("### appended"), "{report}");
        assert!(!report.contains("**appended**"), "{report}");
    }
}
