//! The speed columns of the tables "Sizes and times" (ADR 0001, addendum of 2026-12-06): the
//! throughput of a run, `vs equally fast` and its tier. Times are compared per byte of the files
//! that came back, and only between runs measured in the same run, never across the runs merged
//! from several. Pure.

use std::cmp::Ordering;

use super::merge::label;
use super::render::{is_prototype, versus};
use crate::run::{Measured, Outcome, Run, ToolInfo, Values, packed_original};

/// A run is of the read tier when it unpacks at most this many times as long as its baseline.
const READ_TIER: f64 = 10.0;

/// `vs equally fast` (ADR 0001, addendum of 2026-12-06): the ratio of a run over the ratio of
/// the smallest other third-party tool that packed the same files in the same mode at least as
/// fast, per byte, in the same run; `-` when there is none. Like the rule, it takes every
/// third-party tool, also one that gave files back only as the same JSON or lost some: so it
/// never favours a prototype, and the column `bit-exact` shows the verdict of each.
pub(super) fn equally_fast(values: &Values, run: &Run, measured: &Measured) -> String {
    let speed = (packed_original(run, measured), measured.pack_seconds);
    values
        .runs
        .iter()
        .filter(|other| {
            other.tool != run.tool
                && other.mode == run.mode
                && other.files == run.files
                && third_party(&values.tools, &other.tool)
                && same_run(values, run, other)
        })
        .filter_map(|other| match &other.outcome {
            Outcome::Measured(numbers)
                if at_least(
                    (packed_original(other, numbers), numbers.pack_seconds),
                    1.0,
                    speed,
                ) =>
            {
                Some((other, numbers))
            }
            _ => None,
        })
        .min_by(|&(a, a_numbers), &(b, b_numbers)| smaller(a, a_numbers, b, b_numbers))
        .map_or_else(
            || "-".to_owned(),
            |(other, numbers)| versus(run, measured, other, numbers),
        )
}

/// Whether the tool of this name is in the list and not a prototype.
fn third_party(tools: &[ToolInfo], name: &str) -> bool {
    tools
        .iter()
        .any(|tool| tool.name == name && !is_prototype(tool))
}

/// Which of two runs wrote less per byte of the files it packed: `total / original`, crosswise.
fn smaller(a: &Run, a_numbers: &Measured, b: &Run, b_numbers: &Measured) -> Ordering {
    let product = |x: u64, y: u64| u128::from(x).saturating_mul(u128::from(y));
    product(a_numbers.total_bytes, packed_original(b, b_numbers)).cmp(&product(
        b_numbers.total_bytes,
        packed_original(a, a_numbers),
    ))
}

/// The tier of a run (ADR 0001, addendum of 2026-12-06): `read` when it took at most
/// [`READ_TIER`] times as long to unpack as its baseline from the same run, per byte, else
/// `archive`; `-` without such a baseline.
pub(super) fn tier(
    values: &Values,
    run: &Run,
    measured: &Measured,
    base: Option<(&Run, &Measured)>,
) -> String {
    base.filter(|(base, _)| same_run(values, run, base))
        .map_or_else(
            || "-".to_owned(),
            |(base, numbers)| {
                let own = (packed_original(run, measured), measured.unpack_seconds);
                let theirs = (packed_original(base, numbers), numbers.unpack_seconds);
                if at_least(own, READ_TIER, theirs) {
                    "read".to_owned()
                } else {
                    "archive".to_owned()
                }
            },
        )
}

/// Whether `bytes` in `seconds` of `speed`, `times` as fast, is at least as fast as `other`:
/// compared crosswise, so that a time of 0 is never divided by.
fn at_least(speed: (u64, f64), times: f64, other: (u64, f64)) -> bool {
    let (bytes, seconds) = speed;
    let (other_bytes, other_seconds) = other;
    float(bytes) * other_seconds * times >= float(other_bytes) * seconds
}

/// Whether two runs of the same values were measured in the same run: always for the values of
/// one run; for merged values, when the same run of `merged` names both.
fn same_run(values: &Values, run: &Run, other: &Run) -> bool {
    let origin = |run: &Run| {
        let taken = label(run);
        values
            .merged
            .iter()
            .position(|source| source.taken.contains(&taken))
    };
    values.merged.is_empty() || origin(run).is_some_and(|at| origin(other) == Some(at))
}

/// The bytes of the files that came back per second, in MB/s (1,000,000 bytes) with two
/// decimals as Rust's `{:.2}` rounds; `-` when the time is not above 0.
pub(super) fn throughput(run: &Run, measured: &Measured, seconds: f64) -> String {
    if seconds > 0.0 {
        format!(
            "{:.2}",
            float(packed_original(run, measured)) / seconds / 1_000_000.0
        )
    } else {
        "-".to_owned()
    }
}

/// A count as a float, exact up to 2^53.
fn float(count: u64) -> f64 {
    let bytes = count.to_be_bytes();
    let (high, low) = bytes.split_at(4);
    let half = |part: &[u8]| f64::from(u32::from_be_bytes(part.try_into().unwrap_or_default()));
    half(high) * 4_294_967_296.0 + half(low)
}

#[cfg(test)]
mod tests {
    use super::super::render::markdown;
    use super::*;
    use crate::run::Source;

    /// Invented values of one run with the three cases of `vs equally fast`: a prototype that
    /// packs faster than a third-party tool and smaller (`bench proto deltas`), one slower than
    /// every tool (`bench proto cm`), one that a third-party tool beats in size and speed
    /// (`bench proto lz`); and one faster than every tool, a third-party tool that gave the files
    /// back only as the same JSON (it counts like any other), and the report made from them. When
    /// the report changes on purpose, write `report-speed.md` again (see `tests/golden.rs`) and
    /// review the diff.
    const SPEED_VALUES: &str = include_str!("../../tests/golden/report-speed-values.json");
    const SPEED_REPORT: &str = include_str!("../../tests/golden/report-speed.md");

    fn values() -> Values {
        serde_json::from_str(SPEED_VALUES).expect("the speed values read")
    }

    /// The cells of the row of `tool` in the table of sizes and times.
    fn row<'a>(report: &'a str, tool: &str) -> Vec<&'a str> {
        report
            .lines()
            .map(|line| {
                line.split(" | ")
                    .map(|cell| cell.trim_matches(['|', ' ']))
                    .collect::<Vec<_>>()
            })
            .find(|cells| cells.len() == 16 && cells.first() == Some(&tool))
            .unwrap_or_default()
    }

    /// `vs equally fast` and the tier of `tool`.
    fn rated<'a>(report: &'a str, tool: &str) -> (&'a str, &'a str) {
        let cells = row(report, tool);
        (cells[7], cells[12])
    }

    #[test]
    fn the_report_rates_each_run_against_tools_as_fast() {
        let report = markdown(&values());
        assert_eq!(report, SPEED_REPORT);
        let faster_and_smaller = rated(&report, "bench proto deltas, zstd -19 per stream");
        assert_eq!(faster_and_smaller, ("1.26", "read"));
        let slower_than_all = rated(&report, "bench proto cm, context mixing per kind of stream");
        // Against the JSON-equal `zli`, 80000 bytes: it counts like any other tool.
        assert_eq!(slower_than_all, ("1.33", "archive"));
        let beaten = rated(
            &report,
            "bench proto lz, best of zstd, LZMA2, brotli per stream",
        );
        assert_eq!(beaten, ("0.73", "read"));
        let fastest = rated(&report, "bench proto, zstd -19 per stream");
        assert_eq!(fastest, ("-", "read"));
    }

    #[test]
    fn merged_values_compare_only_runs_of_the_same_run() {
        let mut values = values();
        let source = |run: &str, tools: &[&str]| Source {
            run: run.to_owned(),
            date: values.date.clone(),
            machine: values.machine.clone(),
            taken: tools.iter().map(|tool| format!("{tool} (tar)")).collect(),
        };
        let merged = vec![
            source(
                "run-a",
                &[
                    "zstd -19 --long=31",
                    "zstd -3 --long=31",
                    "bench proto deltas, zstd -19 per stream",
                    "bench proto cm, context mixing per kind of stream",
                ],
            ),
            source(
                "run-b",
                &[
                    "zstd -9 --long=31",
                    "bsc -b1024 -e2",
                    "zli --profile serial -l 9",
                    "bench proto lz, best of zstd, LZMA2, brotli per stream",
                ],
            ),
        ];
        values.merged = merged;
        let report = markdown(&values);
        let expected = [
            ("zstd -19 --long=31", ("1.40", "read")),
            ("zstd -3 --long=31", ("-", "read")),
            ("bench proto deltas, zstd -19 per stream", ("1.47", "read")),
            (
                "bench proto cm, context mixing per kind of stream",
                ("1.67", "archive"),
            ),
            ("zstd -9 --long=31", ("-", "-")),
            ("bsc -b1024 -e2", ("0.89", "-")),
            (
                "bench proto lz, best of zstd, LZMA2, brotli per stream",
                ("0.73", "-"),
            ),
            ("bench proto, zstd -19 per stream", ("-", "-")),
        ];
        for (tool, cells) in expected {
            assert_eq!(rated(&report, tool), cells, "{tool}: {report}");
        }
    }

    #[test]
    fn a_time_of_0_has_no_throughput_and_is_as_fast_as_any() {
        let mut json: serde_json::Value = serde_json::from_str(SPEED_VALUES).unwrap();
        for run in json["runs"].as_array_mut().unwrap() {
            run["pack_seconds"] = 0.0.into();
            run["unpack_seconds"] = 0.0.into();
        }
        let report = markdown(&serde_json::from_value(json).unwrap());
        let cells = row(&report, "bench proto deltas, zstd -19 per stream");
        assert_eq!(cells[7..13], ["0.84", "0.000", "0.000", "-", "-", "read"]);
    }

    #[test]
    fn counts_above_32_bits_are_floats_too() {
        assert_eq!(format!("{}", float(4_294_967_297)), "4294967297");
        assert_eq!(format!("{}", float(1_000_000)), "1000000");
    }
}
