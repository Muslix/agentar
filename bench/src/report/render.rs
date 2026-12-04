//! The report of `bench report`: Markdown made from the values of one `bench run`. Numbers,
//! tool names and versions only, never a file name or line content; it describes and does not
//! rate. Pure.

use crate::run::{
    BitExact, Files, Measured, Mode, Outcome, Run, ToolInfo, Values, machine_table,
    packed_original, ratio, strings,
};
use crate::table;

/// The paragraph under the title.
const INTRO: &str = "Made by `bench report`, which `bench run` also runs at its end, from the \
                     `values.json` next to this file. How each value is measured: \
                     `docs/measuring.md` in the agentar repository.\n";

/// What the columns of the tables mean.
const COLUMNS: &str = "\n## Columns\n\n\
- **total bytes**: the packed output plus the dictionary.\n\
- **ratio**: (original bytes - bytes of failed files) / total bytes.\n\
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same \
files; 2.00 is half the size of the baseline.\n\
- **s**: wall-clock seconds. **peak MiB**: the largest resident set (GNU time).\n\
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when \
every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed \
to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; \
the run has no numbers.\n\
- **matches**: counted by the search of each tool, which counts different things; compare \
search times within a mode, and counts only between runs of the same tool.\n";

/// The report: machine, tools, test set, sizes and times per mode against the baseline,
/// training, search, and what the columns mean.
pub fn markdown(values: &Values) -> String {
    let baselines = baselines(&values.tools);
    let mut out = format!(
        "# bench report: {}, {}\n\n{INTRO}\n## Machine\n\n{}\n## Tools\n\n{}",
        table::cell(&values.testset),
        values.date,
        machine_table(&values.machine),
        tools(&values.tools),
    );
    out.push_str(&testset(values));
    out.push_str("\n## Sizes and times\n\n");
    out.push_str(&baseline_line(&baselines));
    for mode in Mode::both() {
        out.push_str(&results(values, mode, &baselines));
    }
    out.push_str(&training(values));
    out.push_str(&search(&values.runs));
    out.push_str(COLUMNS);
    out
}

/// The baseline of each set of files: of the tools that train nothing and pack and unpack with
/// the commands of the first tool of the list (`zstd -19 --long=31` in the built-in list), the
/// first one measured on that set.
fn baselines(tools: &[ToolInfo]) -> Vec<(Files, &str)> {
    tools.first().map_or_else(Vec::new, |first| {
        [Files::All, Files::Measure]
            .into_iter()
            .filter_map(|files| {
                tools
                    .iter()
                    .find(|tool| {
                        tool.files == files
                            && tool.train.is_none()
                            && tool.pack == first.pack
                            && tool.unpack == first.unpack
                    })
                    .map(|tool| (files, tool.name.as_str()))
            })
            .collect()
    })
}

fn baseline_line(baselines: &[(Files, &str)]) -> String {
    let named: Vec<String> = baselines
        .iter()
        .map(|(files, name)| format!("`{}` (files: {})", table::cell(name), files.name()))
        .collect();
    let named = if named.is_empty() {
        "none".to_owned()
    } else {
        named.join(", ")
    };
    format!("Baseline of `vs baseline`: {named}.\n")
}

fn tools(tools: &[ToolInfo]) -> String {
    let rows: Vec<Vec<String>> = tools
        .iter()
        .map(|tool| {
            let modes: Vec<&str> = tool.modes.iter().map(|mode| mode.name()).collect();
            vec![
                table::cell(&tool.name),
                tool.version
                    .as_deref()
                    .map_or_else(String::new, table::cell),
                tool.threads.to_string(),
                tool.files.name().to_owned(),
                modes.join(", "),
                tool.bit_exact
                    .map_or_else(String::new, |verdict| verdict.name().to_owned()),
            ]
        })
        .collect();
    let header = strings(["tool", "version", "threads", "files", "modes", "bit-exact"]);
    table::markdown(&header, &rows)
}

/// The files of the test set, all and by split.
fn testset(values: &Values) -> String {
    let split = &values.split;
    let row = |name: &str, files: usize, bytes: u64| {
        vec![name.to_owned(), files.to_string(), bytes.to_string()]
    };
    let rows = [
        row(
            "all",
            split.train_files.saturating_add(split.measure_files),
            split.train_bytes.saturating_add(split.measure_bytes),
        ),
        row("measure", split.measure_files, split.measure_bytes),
        row("train", split.train_files, split.train_bytes),
    ];
    format!(
        "\n## Test set\n\n{}\nThe measure split is {} % of the files, chosen with the seed `{}`; \
         the train split trains the dictionaries. Input files changed during the run: {}.\n",
        table::markdown(&strings(["files", "count", "bytes"]), &rows),
        split.measure_percent,
        split.seed,
        values.inputs_changed
    )
}

/// The table of one mode, empty when no tool ran in it.
fn results(values: &Values, mode: Mode, baselines: &[(Files, &str)]) -> String {
    let rows: Vec<Vec<String>> = values
        .runs
        .iter()
        .filter(|run| run.mode == mode)
        .map(|run| result_row(run, base(&values.runs, baselines, run)))
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let header = strings([
        "tool",
        "files",
        "original bytes",
        "total bytes",
        "ratio",
        "vs baseline",
        "pack s",
        "unpack s",
        "pack peak MiB",
        "unpack peak MiB",
        "bit-exact",
    ]);
    format!(
        "\n### {}\n\n{}",
        mode.name(),
        table::markdown(&header, &rows)
    )
}

/// The measured run of the baseline for `run`: the same mode, the same files.
fn base<'a>(
    runs: &'a [Run],
    baselines: &[(Files, &str)],
    run: &Run,
) -> Option<(&'a Run, &'a Measured)> {
    let (_, name) = baselines.iter().find(|(files, _)| *files == run.files)?;
    runs.iter().find_map(|other| match &other.outcome {
        Outcome::Measured(measured) if other.tool == *name && other.mode == run.mode => {
            Some((other, measured))
        }
        _ => None,
    })
}

fn result_row(run: &Run, base: Option<(&Run, &Measured)>) -> Vec<String> {
    let mut row = vec![
        table::cell(&run.tool),
        run.files.name().to_owned(),
        run.original_bytes.to_string(),
    ];
    match &run.outcome {
        Outcome::Measured(measured) => row.extend([
            measured.total_bytes.to_string(),
            ratio(run, measured),
            base.map_or_else(String::new, |(base, numbers)| {
                versus(run, measured, base, numbers)
            }),
            table::seconds(measured.pack_seconds),
            table::seconds(measured.unpack_seconds),
            table::tenths(measured.pack_peak_kib, 1024),
            table::tenths(measured.unpack_peak_kib, 1024),
            verdict(run.file_count, measured),
        ]),
        Outcome::Failed { error, .. } => {
            row.extend(std::iter::repeat_n(String::new(), 7));
            row.push(format!("failed: {}", table::cell(error)));
        }
    }
    row
}

/// The ratio of a run over the ratio of its baseline run, two decimals:
/// `(original * base total) / (total * base original)`, originals less their failed bytes.
fn versus(run: &Run, measured: &Measured, base: &Run, numbers: &Measured) -> String {
    let product = |a: u64, b: u64| u128::from(a).saturating_mul(u128::from(b));
    table::hundredths(
        product(packed_original(run, measured), numbers.total_bytes),
        product(measured.total_bytes, packed_original(base, numbers)),
    )
}

/// Whether the files of one run came back, and how many failed.
fn verdict(count: usize, measured: &Measured) -> String {
    let verdict = BitExact::of_run(count, measured).name();
    if measured.files_failed == 0 {
        verdict.to_owned()
    } else {
        format!("{verdict} ({} failed)", measured.files_failed)
    }
}

/// One row per tool whose dictionary was trained, from its first measured run; empty when
/// none was.
fn training(values: &Values) -> String {
    let rows: Vec<Vec<String>> = values
        .tools
        .iter()
        .filter(|tool| tool.train.is_some())
        .filter_map(|tool| {
            values.runs.iter().find_map(|run| match &run.outcome {
                Outcome::Measured(measured) if run.tool == tool.name => {
                    let seconds = measured.train_seconds?;
                    Some(vec![
                        table::cell(&tool.name),
                        table::seconds(seconds),
                        measured
                            .train_peak_kib
                            .map_or_else(String::new, |kib| table::tenths(kib, 1024)),
                        measured.dictionary_bytes.to_string(),
                    ])
                }
                _ => None,
            })
        })
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let header = strings(["tool", "train s", "train peak MiB", "dictionary bytes"]);
    format!("\n## Training\n\n{}", table::markdown(&header, &rows))
}

/// One row per measured run with a search; empty when there is none.
fn search(runs: &[Run]) -> String {
    let rows: Vec<Vec<String>> = runs
        .iter()
        .filter_map(|run| match &run.outcome {
            Outcome::Measured(measured) => measured.search_seconds.map(|seconds| {
                vec![
                    table::cell(&run.tool),
                    run.mode.name().to_owned(),
                    run.files.name().to_owned(),
                    table::seconds(seconds),
                    measured
                        .search_peak_kib
                        .map_or_else(String::new, |kib| table::tenths(kib, 1024)),
                    measured
                        .search_count
                        .map_or_else(String::new, |count| count.to_string()),
                ]
            }),
            Outcome::Failed { .. } => None,
        })
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let header = strings([
        "tool",
        "mode",
        "files",
        "search s",
        "search peak MiB",
        "matches",
    ]);
    format!("\n## Search\n\n{}", table::markdown(&header, &rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An invented `values.json` with every case the report shows, and the report made from it
    /// (ADR 0005). When the report changes on purpose, write `report.md` again from the actual
    /// value of the failing test and review the diff.
    const GOLDEN_VALUES: &str = include_str!("../../tests/golden/report-values.json");
    const GOLDEN_REPORT: &str = include_str!("../../tests/golden/report.md");

    fn values() -> Values {
        serde_json::from_str(GOLDEN_VALUES).expect("the golden values read")
    }

    #[test]
    fn the_report_holds_every_number() {
        assert_eq!(markdown(&values()), GOLDEN_REPORT);
    }

    #[test]
    fn without_a_baseline_training_or_search() {
        let mut values = values();
        for tool in &mut values.tools {
            tool.train = Some("train".to_owned());
        }
        values.runs.retain(|run| run.mode == Mode::Tar);
        for run in &mut values.runs {
            if let Outcome::Measured(measured) = &mut run.outcome {
                measured.train_seconds = None;
                measured.search_seconds = None;
            }
        }
        let report = markdown(&values);
        assert!(
            report.contains("Baseline of `vs baseline`: none.\n"),
            "{report}"
        );
        assert!(report.contains("\n### tar\n"), "{report}");
        for gone in ["### per-file", "## Training", "## Search"] {
            assert!(!report.contains(gone), "{gone}: {report}");
        }
    }

    #[test]
    fn an_empty_list_has_no_baseline() {
        assert_eq!(baselines(&[]), Vec::<(Files, &str)>::new());
    }

    #[test]
    fn missing_peaks_and_counts_are_empty_cells() {
        let mut values = values();
        for run in &mut values.runs {
            if let Outcome::Measured(measured) = &mut run.outcome {
                measured.train_peak_kib = None;
                measured.search_peak_kib = None;
                measured.search_count = None;
            }
        }
        let report = markdown(&values);
        assert!(
            report.contains("| zstd -19 --long=31 -D 110 KiB |  12.500 |                |"),
            "{report}"
        );
        assert!(
            report.contains("|      tar |   all |    0.250 |                 |         |"),
            "{report}"
        );
    }
}
