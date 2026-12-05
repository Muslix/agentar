//! The benchmark block of the README, `bench report --readme`: Markdown made from the values of
//! two runs of `bench run`, one on the subset and one on the whole test set, written between
//! the lines [`START`] and [`END`], with the charts it shows (see [`charts`]). Every number in
//! them is from these values. Numbers, tool names and versions only, never a file name or line
//! content; it describes and does not rate. Pure.

mod charts;
mod svg;

use std::cmp::Ordering;

use super::render::{base, baselines, versus};
use crate::run::{
    BitExact, Files, Machine, Measured, Mode, Outcome, Run, ToolInfo, Values, packed_original,
    strings,
};
use crate::table;

pub use charts::Image;

/// The line before the block.
pub const START: &str = "<!-- bench:start -->";
/// The line after the block.
pub const END: &str = "<!-- bench:end -->";

/// A tool whose pack command starts so is a prototype of agentar (`bench proto`), shown in bold.
const PROTOTYPE: &str = "bench proto ";

/// One run of `bench run`: its values and the directory they were read from, as given.
pub struct Source<'a> {
    pub values: &'a Values,
    pub dir: &'a str,
}

/// The block from the run on the subset and the run on the whole test set, the markers
/// included, and the chart files it shows; `command` is the command line that writes it, named
/// in the block.
pub fn block(command: &str, subset: &Source, whole: &Source) -> (String, Vec<Image>) {
    let subset_bases = baselines(&subset.values.tools);
    let whole_bases = baselines(&whole.values.tools);
    let (pictures, images) = charts::charts(subset.values, &subset_bases);
    let mut out = format!("{START}\n{pictures}{}", intro(command, subset, whole));
    out.push_str(&in_short(subset, &subset_bases, whole, &whole_bases));
    out.push_str("<details>\n<summary>All numbers as tables</summary>\n");
    out.push_str(&mode_table(subset.values, Mode::Tar, &subset_bases));
    out.push_str(&mode_table(subset.values, Mode::PerFile, &subset_bases));
    out.push_str(&measure_split(subset.values, &subset_bases));
    out.push_str(&whole_set(whole.values, &whole_bases));
    out.push_str("\n</details>\n");
    out.push_str(&search(subset.values));
    let block = format!(
        "{out}\nFull reports with versions, training times and every column: [subset]({}), \
         [whole set]({}).\n{END}",
        report_link(subset.dir),
        report_link(whole.dir)
    );
    (block, images)
}

/// `readme` with the lines from [`START`] to [`END`] replaced by `block`; an error when either
/// marker is missing, there more than once, or the end comes first.
pub fn splice(readme: &str, block: &str) -> Result<String, String> {
    let start = once(readme, START)?;
    let end = once(readme, END)?;
    if end < start {
        return Err(format!("{END} comes before {START}"));
    }
    let before = readme.get(..start).unwrap_or_default();
    let after = readme
        .get(end.saturating_add(END.len())..)
        .unwrap_or_default();
    Ok(format!("{before}{block}{after}"))
}

/// Where `marker` is in `readme`, if it is there exactly once.
fn once(readme: &str, marker: &str) -> Result<usize, String> {
    let mut found = readme.match_indices(marker).map(|(at, _)| at);
    match (found.next(), found.next()) {
        (Some(at), None) => Ok(at),
        (None, _) => Err(format!("no line {marker}")),
        (Some(_), Some(_)) => Err(format!("{marker} is there more than once")),
    }
}

/// Machine, threads, what the columns mean, and the command that writes the block.
fn intro(command: &str, subset: &Source, whole: &Source) -> String {
    let elsewhere = if whole.values.machine == subset.values.machine {
        String::new()
    } else {
        format!(
            " (the whole test set on {})",
            machine(&whole.values.machine)
        )
    };
    let tools = subset.values.tools.iter().chain(&whole.values.tools);
    format!(
        "Measured with `bench run` on {}{elsewhere}, {}. **Ratio** is original size over packed size; \
         **vs zstd** is the ratio over the ratio of `{}` on the same files, so above 1.00 means \
         smaller than zstd. agentar's prototypes (`bench proto`) are in bold. This block is \
         written by `{command}` from the `values.json` of these runs; `scripts/ci.sh` fails \
         when it differs.\n\n",
        machine(&subset.values.machine),
        threads(tools),
        baseline(subset.values),
    )
}

/// The CPU and its logical cores.
fn machine(machine: &Machine) -> String {
    format!(
        "{} ({} logical cores)",
        table::cell(machine.cpu.as_deref().unwrap_or("an unknown CPU")),
        machine.logical_cores
    )
}

/// The threads every tool ran with.
fn threads<'a>(tools: impl Iterator<Item = &'a ToolInfo>) -> String {
    let (low, high) = tools.fold((u32::MAX, 0), |(low, high), tool| {
        (low.min(tool.threads), high.max(tool.threads))
    });
    match (low, high) {
        (1, 1) => "one thread per tool".to_owned(),
        _ if low == high => format!("{low} threads per tool"),
        _ if low < high => format!("{low} to {high} threads per tool"),
        _ => "no tools".to_owned(),
    }
}

/// One sentence per prototype on all files of the subset: its ratio against the baseline in
/// each mode, on the subset and on the whole test set. Empty without a prototype measured.
fn in_short(
    subset: &Source,
    subset_bases: &[(Files, &str)],
    whole: &Source,
    whole_bases: &[(Files, &str)],
) -> String {
    let sentences: Vec<String> = subset
        .values
        .tools
        .iter()
        .filter(|tool| tool.files == Files::All && is_prototype(tool))
        .filter_map(|tool| {
            let found: Vec<String> = [
                digest(subset.values, subset_bases, &tool.name, "on the subset"),
                digest(
                    whole.values,
                    whole_bases,
                    &tool.name,
                    "on the whole test set",
                ),
            ]
            .into_iter()
            .flatten()
            .collect();
            let tool = table::cell(&tool.name);
            (!found.is_empty()).then(|| format!("**{tool}** {}", found.join(", ")))
        })
        .collect();
    if sentences.is_empty() {
        return String::new();
    }
    format!(
        "In short, against `{}` on the same files: {}.\n\n",
        baseline(subset.values),
        sentences.join("; ")
    )
}

/// The ratio of `tool` against the baseline in each mode it was measured in, then `place`:
/// `1.09 as one tar and 0.93 file by file on the subset`; `None` when it has no such ratio.
fn digest(values: &Values, bases: &[(Files, &str)], tool: &str, place: &str) -> Option<String> {
    let modes: Vec<String> = Mode::both()
        .into_iter()
        .filter_map(|mode| {
            let (run, numbers) = measured(&values.runs, tool, mode)?;
            let ratio = against(&values.runs, bases, run, numbers)?;
            Some(format!("{ratio} {}", mode_phrase(mode)))
        })
        .collect();
    (!modes.is_empty()).then(|| format!("{} {place}", modes.join(" and ")))
}

/// The name of the baseline on all files, as a cell; `none` without one.
fn baseline(values: &Values) -> String {
    table::cell(
        baselines(&values.tools)
            .first()
            .map_or("none", |&(_, name)| name),
    )
}

/// How a mode reads in a sentence and a column.
fn mode_phrase(mode: Mode) -> &'static str {
    match mode {
        Mode::Tar => "as one tar",
        Mode::PerFile => "file by file",
    }
}

/// Every run on all files of the subset in one mode, best ratio first, the failed ones last:
/// size, ratio, against the baseline, times, memory and whether every file came back.
fn mode_table(values: &Values, mode: Mode, bases: &[(Files, &str)]) -> String {
    let runs: Vec<&Run> = values
        .runs
        .iter()
        .filter(|run| run.mode == mode && run.files == Files::All)
        .collect();
    if runs.is_empty() {
        return String::new();
    }
    let mut rows: Vec<Vec<String>> = by_ratio(&runs)
        .iter()
        .map(|&(run, numbers)| {
            vec![
                name(values, &run.tool),
                format!(
                    "{} MB",
                    table::hundredths(u128::from(numbers.total_bytes), 1_000_000)
                ),
                ratio(run, numbers),
                against(&values.runs, bases, run, numbers).unwrap_or_default(),
                duration(numbers.pack_seconds),
                duration(numbers.unpack_seconds),
                mib(numbers.pack_peak_kib),
                same_bytes(run, numbers),
            ]
        })
        .collect();
    rows.extend(
        failed(&runs)
            .iter()
            .map(|&(run, error)| failed_row(values, run, error, 8)),
    );
    let heading = match mode {
        Mode::Tar => format!(
            "Subset `{}` ({}): {}, packed as one tar",
            table::cell(&values.testset),
            values.date,
            files(values)
        ),
        Mode::PerFile => "Subset, file by file".to_owned(),
    };
    let header = strings([
        "Tool",
        "Packed",
        "Ratio",
        "vs zstd",
        "Pack",
        "Unpack",
        "Peak memory",
        "Same bytes",
    ]);
    format!("\n**{heading}**\n\n{}", table::markdown(&header, &rows))
}

/// The runs that were measured, best ratio first.
fn by_ratio<'a>(runs: &[&'a Run]) -> Vec<(&'a Run, &'a Measured)> {
    let mut measured: Vec<(&Run, &Measured)> = runs
        .iter()
        .filter_map(|&run| match &run.outcome {
            Outcome::Measured(numbers) => Some((run, numbers)),
            Outcome::Failed { .. } => None,
        })
        .collect();
    measured.sort_by(|&(a, x), &(b, y)| better(a, x, b, y));
    measured
}

/// The runs that failed, in their order, with the step that failed.
fn failed<'a>(runs: &[&'a Run]) -> Vec<(&'a Run, &'a str)> {
    runs.iter()
        .filter_map(|&run| match &run.outcome {
            Outcome::Failed { error, .. } => Some((run, error.as_str())),
            Outcome::Measured(_) => None,
        })
        .collect()
}

/// `Less` when run `a` has the larger ratio: `original a / total a > original b / total b`.
fn better(a: &Run, x: &Measured, b: &Run, y: &Measured) -> Ordering {
    let product = |left: u64, right: u64| u128::from(left).saturating_mul(u128::from(right));
    product(packed_original(b, y), x.total_bytes)
        .cmp(&product(packed_original(a, x), y.total_bytes))
}

/// The tools that train, measured on the measure split of the subset: ratio and ratio against
/// the baseline in each mode, and the training time.
fn measure_split(values: &Values, bases: &[(Files, &str)]) -> String {
    let split = &values.split;
    let table = by_tool(values, Files::Measure, bases);
    if table.is_empty() {
        return String::new();
    }
    format!(
        "\n**Trained dictionaries (measure split of the subset)**\n\nTools that train are trained \
         on {} files of the subset ({} MB) and measured on the other {} files ({} MB); the \
         dictionary counts in the size.\n\n{table}",
        split.train_files,
        table::tenths(split.train_bytes, 1_000_000),
        split.measure_files,
        table::tenths(split.measure_bytes, 1_000_000),
    )
}

/// Every tool on all files of the whole test set: ratio and ratio against the baseline in each
/// mode.
fn whole_set(values: &Values, bases: &[(Files, &str)]) -> String {
    let table = by_tool(values, Files::All, bases);
    if table.is_empty() {
        return String::new();
    }
    format!(
        "\n**Whole test set `{}` ({}): {}**\n\n{table}",
        table::cell(&values.testset),
        values.date,
        files(values)
    )
}

/// One row per tool measured on `files`: the tools measured as one tar by their ratio there,
/// best first, then those measured file by file only, then those without numbers: ratio and
/// ratio against the baseline per mode, and the training time when a tool of the table trains.
/// Empty when no tool ran on these files.
fn by_tool(values: &Values, files: Files, bases: &[(Files, &str)]) -> String {
    let tools: Vec<&ToolInfo> = values
        .tools
        .iter()
        .filter(|tool| tool.files == files)
        .collect();
    if tools.is_empty() {
        return String::new();
    }
    let trains = tools.iter().any(|tool| tool.train.is_some());
    let first = |tool: &ToolInfo| {
        Mode::both()
            .into_iter()
            .find_map(|mode| measured(&values.runs, &tool.name, mode))
    };
    let mut ranked: Vec<(&ToolInfo, (&Run, &Measured))> = tools
        .iter()
        .filter_map(|&tool| first(tool).map(|found| (tool, found)))
        .collect();
    // Tools measured as one tar first, so that ratios of different modes are not compared.
    ranked.sort_by(|&(_, (a, x)), &(_, (b, y))| {
        (a.mode == Mode::PerFile)
            .cmp(&(b.mode == Mode::PerFile))
            .then_with(|| better(a, x, b, y))
    });
    let unranked = tools.iter().copied().filter(|&tool| first(tool).is_none());
    let rows: Vec<Vec<String>> = ranked
        .into_iter()
        .map(|(tool, _)| tool)
        .chain(unranked)
        .map(|tool| tool_row(values, tool, bases, trains))
        .collect();
    let mut header = strings(["Tool", "One tar", "vs zstd", "File by file", "vs zstd"]);
    if trains {
        header.push("Training".to_owned());
    }
    table::markdown(&header, &rows)
}

/// The cells of one tool in [`by_tool`]: per mode its ratio and its ratio against the baseline,
/// `failed` for a run without numbers; then the training time if `trains`.
fn tool_row(
    values: &Values,
    tool: &ToolInfo,
    bases: &[(Files, &str)],
    trains: bool,
) -> Vec<String> {
    let mut row = vec![name(values, &tool.name)];
    for mode in Mode::both() {
        let run = values
            .runs
            .iter()
            .find(|run| run.tool == tool.name && run.mode == mode);
        let cells = match run.map(|run| (run, &run.outcome)) {
            Some((run, Outcome::Measured(numbers))) => [
                ratio(run, numbers),
                against(&values.runs, bases, run, numbers).unwrap_or_default(),
            ],
            Some((_, Outcome::Failed { .. })) => ["failed".to_owned(), String::new()],
            None => Default::default(),
        };
        row.extend(cells);
    }
    if trains {
        let seconds = values.runs.iter().find_map(|run| match &run.outcome {
            Outcome::Measured(numbers) if run.tool == tool.name => numbers.train_seconds,
            _ => None,
        });
        row.push(seconds.map_or_else(String::new, duration));
    }
    row
}

/// The search time of every tool with a search on all files of the subset, per mode. Empty when
/// no tool searched.
fn search(values: &Values) -> String {
    let rows: Vec<Vec<String>> = values
        .tools
        .iter()
        .filter(|tool| tool.files == Files::All)
        .filter_map(|tool| {
            let cells: Vec<Option<f64>> = Mode::both()
                .into_iter()
                .map(|mode| {
                    measured(&values.runs, &tool.name, mode)
                        .and_then(|(_, numbers)| numbers.search_seconds)
                })
                .collect();
            cells.iter().any(Option::is_some).then(|| {
                let mut row = vec![name(values, &tool.name)];
                row.extend(
                    cells
                        .into_iter()
                        .map(|seconds| seconds.map_or_else(String::new, duration)),
                );
                row
            })
        })
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    format!(
        "\nSearch on the packed subset, the same pattern with every tool that searches (its \
         command is in the report):\n\n{}",
        table::markdown(&strings(["Tool", "One tar", "File by file"]), &rows)
    )
}

/// The measured run of `tool` in `mode`, if there is one.
fn measured<'a>(runs: &'a [Run], tool: &str, mode: Mode) -> Option<(&'a Run, &'a Measured)> {
    runs.iter().find_map(|run| match &run.outcome {
        Outcome::Measured(numbers) if run.tool == tool && run.mode == mode => Some((run, numbers)),
        _ => None,
    })
}

/// The ratio of a run against its baseline, two decimals; `None` without a measured baseline.
fn against(runs: &[Run], bases: &[(Files, &str)], run: &Run, numbers: &Measured) -> Option<String> {
    base(runs, bases, run).map(|(base, base_numbers)| versus(run, numbers, base, base_numbers))
}

/// Whether a tool is a prototype of agentar.
fn is_prototype(tool: &ToolInfo) -> bool {
    tool.pack.starts_with(PROTOTYPE)
}

/// The name of a tool as a cell, in bold for a prototype.
fn name(values: &Values, tool: &str) -> String {
    let cell = table::cell(tool);
    if charts::prototype(values, tool) {
        format!("**{cell}**")
    } else {
        cell
    }
}

/// The files of the test set and their size: `499 files, 100.0 MB`.
fn files(values: &Values) -> String {
    let split = &values.split;
    format!(
        "{} files, {} MB",
        split.train_files.saturating_add(split.measure_files),
        table::tenths(
            split.train_bytes.saturating_add(split.measure_bytes),
            1_000_000
        )
    )
}

/// `(original bytes - failed bytes) / total bytes` with one decimal: `22.2×`.
fn ratio(run: &Run, numbers: &Measured) -> String {
    format!(
        "{}×",
        table::tenths(packed_original(run, numbers), numbers.total_bytes)
    )
}

/// Seconds with two decimals below one second, else with one.
fn duration(seconds: f64) -> String {
    if seconds < 1.0 {
        format!("{seconds:.2} s")
    } else {
        format!("{seconds:.1} s")
    }
}

/// KiB as whole MiB, rounded half up.
fn mib(kib: u64) -> String {
    let rounded = kib
        .saturating_add(512)
        .checked_div(1024)
        .unwrap_or_default();
    format!("{rounded} MiB")
}

/// Whether every file of a run came back byte for byte, only as the same JSON, or not, and how
/// many failed.
fn same_bytes(run: &Run, numbers: &Measured) -> String {
    let verdict = match BitExact::of_run(run.file_count, numbers) {
        BitExact::Yes => "✅",
        BitExact::JsonEqual => "❌ same JSON only",
        BitExact::No => "❌",
    };
    if numbers.files_failed == 0 {
        verdict.to_owned()
    } else {
        format!("{verdict} ({} failed)", numbers.files_failed)
    }
}

/// A run without numbers: its tool, `cells - 2` empty cells and the step that failed.
fn failed_row(values: &Values, run: &Run, error: &str, cells: usize) -> Vec<String> {
    let mut row = vec![name(values, &run.tool)];
    row.extend(std::iter::repeat_n(String::new(), cells.saturating_sub(2)));
    row.push(format!("failed: {}", table::cell(error)));
    row
}

/// The report next to the values in `dir`.
fn report_link(dir: &str) -> String {
    format!("{}/report.md", dir.trim_end_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The invented values of the golden report, as the run on the subset and on the whole test
    /// set, and the block made from them (ADR 0005). When the block changes on purpose, write
    /// `readme-block.stdout` again (see the top of `tests/golden.rs`) and review the diff.
    const GOLDEN_VALUES: &str = include_str!("../../tests/golden/report-values.json");
    const GOLDEN_BLOCK: &str = include_str!("../../tests/golden/readme-block.stdout");
    const COMMAND: &str = "bench report --readme README.md subset whole";

    fn values() -> Values {
        serde_json::from_str(GOLDEN_VALUES).expect("the golden values read")
    }

    fn render(subset: &Values, whole: &Values) -> String {
        draw(subset, whole).0
    }

    fn draw(subset: &Values, whole: &Values) -> (String, Vec<Image>) {
        block(
            COMMAND,
            &Source {
                values: subset,
                dir: "subset",
            },
            &Source {
                values: whole,
                dir: "whole/",
            },
        )
    }

    #[test]
    fn the_block_holds_every_number() {
        let values = values();
        assert_eq!(format!("{}\n", render(&values, &values)), GOLDEN_BLOCK);
    }

    #[test]
    fn the_charts_are_the_golden_ones() {
        let golden = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/readme-img");
        let values = values();
        let (block, images) = draw(&values, &values);
        let paths: Vec<&str> = images.iter().map(|image| image.path.as_str()).collect();
        let charts = [
            "bench-size-tar",
            "bench-size-files",
            "bench-pack-time",
            "bench-pack-memory",
        ];
        let expected: Vec<String> = charts
            .iter()
            .flat_map(|chart| {
                ["light", "dark"].map(|theme| format!("docs/img/{chart}-{theme}.svg"))
            })
            .collect();
        assert_eq!(paths, expected);
        for image in &images {
            let file = image.path.trim_start_matches("docs/img/");
            let wanted = std::fs::read_to_string(format!("{golden}/{file}")).unwrap();
            assert_eq!(image.svg, wanted, "{file}");
            assert!(block.contains(&format!("\"{}\"", image.path)), "{file}");
        }
    }

    #[test]
    fn the_block_replaces_the_lines_between_the_markers() {
        let readme = format!("# Title\n\n{START}\nold\n{END}\n\nAfter.\n");
        assert_eq!(
            splice(&readme, "new").as_deref(),
            Ok("# Title\n\nnew\n\nAfter.\n")
        );
    }

    #[test]
    fn markers_missing_twice_or_in_the_wrong_order_are_an_error() {
        let cases = [
            (format!("{END}\n"), format!("no line {START}")),
            (format!("{START}\n"), format!("no line {END}")),
            (
                format!("{START}\n{START}\n{END}\n"),
                format!("{START} is there more than once"),
            ),
            (
                format!("{START}\n{END}\n{END}\n"),
                format!("{END} is there more than once"),
            ),
            (
                format!("{END}\n{START}\n"),
                format!("{END} comes before {START}"),
            ),
        ];
        for (readme, error) in cases {
            assert_eq!(splice(&readme, "new"), Err(error), "{readme}");
        }
    }

    #[test]
    fn threads_are_named_as_they_were() {
        let mut values = values();
        let named = |values: &Values| threads(values.tools.iter());
        assert_eq!(named(&values), "one thread per tool");
        for tool in &mut values.tools {
            tool.threads = 4;
        }
        assert_eq!(named(&values), "4 threads per tool");
        values.tools[0].threads = 1;
        assert_eq!(named(&values), "1 to 4 threads per tool");
        values.tools.clear();
        assert_eq!(named(&values), "no tools");
    }

    #[test]
    fn another_machine_for_the_whole_test_set_is_named() {
        let subset = values();
        let mut whole = values();
        whole.machine.cpu = None;
        whole.machine.logical_cores = 2;
        let block = render(&subset, &whole);
        assert!(
            block.contains(
                "on Invented CPU @ 2.0 GHz (4 logical cores) (the whole test set on an unknown \
                 CPU (2 logical cores)), one thread per tool."
            ),
            "{block}"
        );
    }

    /// The cells of every table line in `block`, trimmed.
    fn rows(block: &str) -> Vec<Vec<&str>> {
        block
            .lines()
            .filter(|line| line.starts_with('|'))
            .map(|line| {
                line.trim_matches('|')
                    .split(" | ")
                    .map(|cell| cell.trim_matches(['|', ' ']))
                    .collect()
            })
            .collect()
    }

    #[test]
    fn a_failed_run_on_all_files_is_listed_last() {
        let mut values = values();
        for run in &mut values.runs {
            if run.tool == "xz -9e" {
                run.outcome = Outcome::Failed {
                    error: "pack: ended with exit status: 1".to_owned(),
                    lost: false,
                };
            }
        }
        let block = render(&values, &values);
        let failed = [
            "xz -9e",
            "",
            "",
            "",
            "",
            "",
            "",
            "failed: pack: ended with exit status: 1",
        ];
        let found = rows(&block);
        assert_eq!(
            found.iter().filter(|row| **row == failed).count(),
            2,
            "{block}"
        );
        assert!(
            block.contains("| failed: pack: ended with exit status: 1 |\n\n"),
            "not last: {block}"
        );
        let whole = ["xz -9e", "failed", "", "failed", ""];
        assert!(found.contains(&whole.to_vec()), "{block}");
        assert!(
            block.contains(" failed |         |\n\n</details>"),
            "not last: {block}"
        );
        // A run without numbers has no bar.
        let (_, images) = draw(&values, &values);
        assert_eq!(images.len(), 8);
        for image in images {
            assert!(!image.svg.contains("xz -9e"), "{}", image.path);
        }
    }

    #[test]
    fn without_a_measured_baseline_the_comparison_is_empty() {
        let mut values = values();
        values.runs.retain(|run| run.tool != "zstd -19 --long=31");
        let (block, images) = draw(&values, &values);
        assert!(!block.contains("In short"), "{block}");
        // Without a baseline, no size chart; time and memory stay.
        let paths: Vec<&str> = images.iter().map(|image| image.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "docs/img/bench-pack-time-light.svg",
                "docs/img/bench-pack-time-dark.svg",
                "docs/img/bench-pack-memory-light.svg",
                "docs/img/bench-pack-memory-dark.svg",
            ]
        );
        assert!(!block.contains("bench-size"), "{block}");
        assert!(
            block.contains("src=\"docs/img/bench-pack-time-light.svg\" width=\"49%\""),
            "{block}"
        );
        let xz = [
            "xz -9e", "0.10 MB", "10.5×", "", "31.5 s", "1.8 s", "47 MiB", "✅",
        ];
        assert!(rows(&block).contains(&xz.to_vec()), "{block}");
    }

    #[test]
    fn without_tools_or_runs_the_parts_are_left_out() {
        let mut values = values();
        values.tools.clear();
        values.runs.clear();
        let (block, images) = draw(&values, &values);
        assert_eq!(images, []);
        assert!(
            block.contains("the ratio of `none` on the same files"),
            "{block}"
        );
        for gone in [
            "The charts show",
            "<picture>",
            "In short",
            "Subset",
            "Trained dictionaries",
            "Whole test set",
            "Search on the packed subset",
        ] {
            assert!(!block.contains(gone), "{gone}: {block}");
        }
    }

    #[test]
    fn a_prototype_without_numbers_has_no_sentence() {
        let mut values = values();
        values
            .runs
            .retain(|run| run.tool != "bench proto, zstd -19 per stream");
        assert!(!render(&values, &values).contains("In short"));
    }

    #[test]
    fn times_and_memory_are_rounded_for_reading() {
        const MOST: u64 = u64::MAX / 1024;
        assert_eq!(duration(0.125), "0.12 s");
        assert_eq!(duration(0.999), "1.00 s");
        assert_eq!(duration(1.0), "1.0 s");
        assert_eq!(duration(186.55), "186.6 s");
        assert_eq!(mib(511), "0 MiB");
        assert_eq!(mib(512), "1 MiB");
        assert_eq!(mib(466_028), "455 MiB");
        assert_eq!(mib(u64::MAX), format!("{MOST} MiB"));
    }
}
