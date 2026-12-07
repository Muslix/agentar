//! The report of `bench report`: Markdown made from the values of one `bench run`. Numbers,
//! tool names and versions only, never a file name or line content; it describes and does not
//! rate. Pure.

use super::appended;
use super::speed::{equally_fast, same, throughput, tier};
use crate::images::Found;
use crate::proto::KINDS;
use crate::run::{
    BitExact, Files, Images, Machine, Measured, Mode, Opaque, Outcome, Run, Source, ToolInfo,
    Values, machine_table, packed_original, ratio, strings,
};
use crate::table;

/// A tool whose pack command starts so is a prototype of agentar (`bench proto`); every other
/// tool is a third-party tool.
const PROTOTYPE: &str = "bench proto ";

/// The paragraph under the title.
const INTRO: &str = "Made by `bench report`, which `bench run` also runs at its end, from the \
                     `values.json` next to this file. How each value is measured: \
                     `docs/measuring.md` in the agentar repository.\n";

/// What the columns of the tables mean.
const COLUMNS: &str = "\n## Columns\n\n\
- **total bytes**: the packed output plus the dictionary.\n\
- **ratio**: (original bytes - bytes of failed files) / total bytes.\n\
- **bits/byte**: total bytes * 8 / (original bytes - bytes of failed files), the bits spent on \
each byte of the files; lower is better.\n\
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same \
files; 2.00 is half the size of the baseline.\n\
- **vs equally fast**: the ratio over the ratio of the smallest other third-party tool (not \
`bench proto`) that packed the same files in the same mode at least as fast, per byte, in the \
same run (merged runs: on the same machine), whatever its verdict in **bit-exact**; above 1.00 \
is smaller than every such tool. `-`: no such tool.\n\
- **s**: wall-clock seconds. **MB/s**: (original bytes - bytes of failed files) / s, in \
1,000,000 bytes per second. **peak MiB**: the largest resident set (GNU time).\n\
- **tier**: `read` when the run takes at most 10 times as long to unpack as the baseline in the \
same mode on the same files, per byte, in the same run (merged runs: on the same machine); else \
`archive`. `-`: no such baseline.\n\
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when \
every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed \
to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; \
the run has no numbers.\n\
- **packed bytes per kind of stream**: what a prototype reports about its packed output: the \
skeletons of the lines, the value streams, the store of long strings, the code streams, the \
fallback lines, the tar frame and the index, each with its framing, so they add up to the \
packed bytes (the dictionary not included); their share of it in parentheses.\n\
- **matches**: counted by the search of each tool, which counts different things; compare \
search times within a mode, and counts only between runs of the same tool.\n\
- **image share**: the bytes of base64 images (runs of 1000 or more base64 characters, under any \
key, that decode to the start of a PNG, JPEG, GIF or WebP file) over all bytes of the files. \
**images in the output**: (total bytes - total bytes without images) / total bytes of the \
baseline. **without images**: the same tool on the files with every image emptied (its base64 \
characters left out), compared with the baseline on those files.\n";

/// What the columns on opaque base64 mean, for values that count it.
const OPAQUE_COLUMNS: &str = "- **opaque base64**: JSON string values of at least 64 base64 \
characters that are not images (signatures of thinking blocks, for example), as the class base64 \
of `bench analyze` takes them. **opaque base64 in the output**: (total bytes without images - \
total bytes without images or opaque base64) / total bytes of the baseline, measured on the \
baseline only.\n";

/// What the column of the line numbers means, for runs that have it.
const LINE_NUMBERS_COLUMNS: &str = "- **line_numbers**: what a prototype that takes the line \
numbers of file views out of its long strings (`--transforms line-numbers`, ADR 0041) keeps to \
put them back, part of the packed bytes per kind of stream.\n";

/// The section on images of a `values.json` written before they were counted.
const NOT_COUNTED: &str = "\n## Base64 images\n\nNot counted: this `values.json` is older than \
                           the count of images.\n";

/// The report: machine, tools, test set, sizes and times per mode against the baseline,
/// training, search, and what the columns mean.
pub fn markdown(values: &Values) -> String {
    let baselines = baselines(&values.tools);
    let mut out = format!(
        "# bench report: {}, {}\n\n{INTRO}\n## Machine\n\n{}\n## Tools\n\n{}",
        table::cell(&values.testset),
        values.date,
        machine(values),
        tools(&values.tools),
    );
    out.push_str(&testset(values));
    out.push_str("\n## Sizes and times\n\n");
    out.push_str(&baseline_line(&baselines));
    for mode in Mode::both() {
        out.push_str(&results(values, mode, &baselines));
    }
    out.push_str(&appended::table(values, &baselines));
    out.push_str(&values.images.map_or_else(
        || NOT_COUNTED.to_owned(),
        |found| images(values, found, &baselines),
    ));
    out.push_str(&streams(&values.runs));
    out.push_str(&training(values));
    out.push_str(&search(&values.runs));
    out.push_str(COLUMNS);
    if values.opaque_base64.is_some() {
        out.push_str(OPAQUE_COLUMNS);
    }
    if line_numbers(&values.runs) {
        out.push_str(LINE_NUMBERS_COLUMNS);
    }
    if values.runs.iter().any(|run| run.mode == Mode::Appended) {
        out.push_str(appended::COLUMNS);
    }
    out
}

/// Whether a measured run has packed bytes of line numbers: only then does the report show
/// them, so that reports of runs before them stay as they were.
fn line_numbers(runs: &[Run]) -> bool {
    runs.iter().any(|run| match &run.outcome {
        Outcome::Measured(measured) => measured
            .streams
            .as_deref()
            .is_some_and(|streams| streams.line_numbers > 0),
        Outcome::Failed { .. } => false,
    })
}

/// The machine of the run; for merged values, every run they come from with its machine, and
/// which runs share a machine and so are compared in speed.
fn machine(values: &Values) -> String {
    if values.merged.is_empty() {
        return machine_table(&values.machine);
    }
    let numbers = machine_numbers(&values.merged);
    let rows: Vec<Vec<String>> = values
        .merged
        .iter()
        .zip(numbers)
        .map(|(source, number)| merged_row(source, number))
        .collect();
    let head = strings([
        "run",
        "date",
        "machine",
        "CPU",
        "logical cores",
        "memory GiB",
        "runs taken",
    ]);
    format!(
        "Merged by `bench report --merge` from these runs, in this order; each tool and mode is \
         from the first run that has it, so its times are those of that run's machine. Runs with \
         the same number under **machine** ran on the same machine: the same CPU, logical cores and \
         memory, the CPU and the memory known. `vs equally fast` and **tier** compare only runs \
         of the same machine. `values.json` does not show whether a machine had other load while \
         a run measured.\n\n{}",
        table::markdown(&head, &rows)
    )
}

/// The number of the machine of each run merged, from 1 in the order the machines first
/// appear; runs of the same machine share it.
fn machine_numbers(sources: &[Source]) -> Vec<usize> {
    let mut machines: Vec<&Machine> = Vec::new();
    sources
        .iter()
        .map(|source| {
            let known = machines
                .iter()
                .position(|&machine| same(machine, &source.machine));
            if let Some(at) = known {
                at.saturating_add(1)
            } else {
                machines.push(&source.machine);
                machines.len()
            }
        })
        .collect()
}

fn merged_row(source: &Source, number: usize) -> Vec<String> {
    let unknown = || "unknown".to_owned();
    vec![
        table::cell(&source.run),
        source.date.clone(),
        number.to_string(),
        source
            .machine
            .cpu
            .as_deref()
            .map_or_else(unknown, table::cell),
        source.machine.logical_cores.to_string(),
        source
            .machine
            .memory_kib
            .map_or_else(unknown, |kib| table::tenths(kib, 1_048_576)),
        table::cell(&source.taken.join(", ")),
    ]
}

/// The baseline of each set of files: of the tools that train nothing and pack and unpack with
/// the commands of the first tool of the list (`zstd -19 --long=31` in the built-in list), the
/// first one measured on that set.
pub fn baselines(tools: &[ToolInfo]) -> Vec<(Files, &str)> {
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
        .map(|run| result_row(values, run, base(&values.runs, baselines, run)))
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
        "bits/byte",
        "vs baseline",
        "vs equally fast",
        "pack s",
        "unpack s",
        "pack MB/s",
        "unpack MB/s",
        "tier",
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
pub(super) fn base<'a>(
    runs: &'a [Run],
    baselines: &[(Files, &str)],
    run: &Run,
) -> Option<(&'a Run, &'a Measured)> {
    let (_, name) = baselines.iter().find(|(files, _)| *files == run.files)?;
    measured(runs, name, run.mode)
}

/// The run of `tool` in `mode`, if it was measured.
pub(super) fn measured<'a>(
    runs: &'a [Run],
    tool: &str,
    mode: Mode,
) -> Option<(&'a Run, &'a Measured)> {
    runs.iter().find_map(|run| match &run.outcome {
        Outcome::Measured(measured) if run.tool == tool && run.mode == mode => {
            Some((run, measured))
        }
        _ => None,
    })
}

/// The base64 images: their share of the files and of the output of the baseline, and every
/// ratio with and without them. Without images, the files are the files themselves when they
/// hold no image.
fn images(values: &Values, images: Images, baselines: &[(Files, &str)]) -> String {
    let split = &values.split;
    let row = |name: &str, found: Found, bytes: u64| {
        vec![
            name.to_owned(),
            found.strings.to_string(),
            found.bytes.to_string(),
            bytes.to_string(),
            table::percent(found.bytes, bytes),
        ]
    };
    let rows = [
        row(
            "all",
            images.all,
            split.train_bytes.saturating_add(split.measure_bytes),
        ),
        row("measure", images.measure, split.measure_bytes),
    ];
    let header = strings(["files", "images", "image bytes", "bytes", "image share"]);
    let (without, how): (&[Run], &str) = if images.all.bytes == 0 {
        (
            &values.runs,
            "The files hold no image, so without images they are the same files and were not \
             measured again: the numbers without images are those with them.",
        )
    } else {
        (
            &values.runs_without_images,
            "Every tool was measured again on the files with every image emptied: its base64 \
             characters left out, so `\"data\":\"...\"` became `\"data\":\"\"`.",
        )
    };
    let mut out = format!(
        "\n## Base64 images\n\n{}\n{how}\n",
        table::markdown(&header, &rows)
    );
    let opaque = values.opaque_base64.as_ref();
    out.push_str(&opaque.map_or_else(String::new, |opaque| opaque_base64(values, opaque)));
    // Without opaque base64, the files without images or opaque base64 are those without images.
    let least = opaque.map(|opaque| {
        if opaque.all.bytes == 0 {
            without
        } else {
            opaque.runs.as_slice()
        }
    });
    out.push_str(&in_the_output(&values.runs, without, least, baselines));
    for mode in Mode::both() {
        out.push_str(&with_and_without(&values.runs, without, mode, baselines));
    }
    out
}

/// The opaque base64 of all files and of the measure split, and how the baseline was measured
/// without it.
fn opaque_base64(values: &Values, opaque: &Opaque) -> String {
    let split = &values.split;
    let row = |name: &str, found: Found, bytes: u64| {
        vec![
            name.to_owned(),
            found.strings.to_string(),
            found.bytes.to_string(),
            bytes.to_string(),
            table::percent(found.bytes, bytes),
        ]
    };
    let rows = [
        row(
            "all",
            opaque.all,
            split.train_bytes.saturating_add(split.measure_bytes),
        ),
        row("measure", opaque.measure, split.measure_bytes),
    ];
    let header = strings([
        "files",
        "opaque base64 strings",
        "opaque base64 bytes",
        "bytes",
        "opaque base64 share",
    ]);
    let how = if opaque.all.bytes == 0 {
        "The files hold no opaque base64, so without images or opaque base64 they are the files \
         without images: opaque base64 is none of the output."
    } else {
        "The baseline was measured again on the files with every image and every opaque base64 \
         string emptied, so `\"signature\":\"...\"` became `\"signature\":\"\"`."
    };
    format!("\n{}\n{how}\n", table::markdown(&header, &rows))
}

/// What the images are of the output of each baseline, per mode: its total bytes with and
/// without them; with `opaque`, the runs without images and opaque base64, also what the opaque
/// base64 is of it. Empty without a baseline measured both ways.
fn in_the_output(
    runs: &[Run],
    without: &[Run],
    opaque: Option<&[Run]>,
    baselines: &[(Files, &str)],
) -> String {
    let rows: Vec<Vec<String>> = Mode::both()
        .into_iter()
        .flat_map(|mode| {
            baselines.iter().filter_map(move |&(files, name)| {
                let (_, with) = measured(runs, name, mode)?;
                let (_, less) = measured(without, name, mode)?;
                let mut row = vec![
                    table::cell(name),
                    mode.name().to_owned(),
                    files.name().to_owned(),
                    with.total_bytes.to_string(),
                    less.total_bytes.to_string(),
                    output_share(with.total_bytes, less.total_bytes, with.total_bytes),
                ];
                if let Some(opaque) = opaque {
                    row.extend(opaque_cells(opaque, name, mode, with, less));
                }
                Some(row)
            })
        })
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let mut header = strings([
        "baseline",
        "mode",
        "files",
        "total bytes",
        "total bytes without images",
        "images in the output",
    ]);
    if opaque.is_some() {
        header.extend(strings([
            "total bytes without images or opaque base64",
            "opaque base64 in the output",
        ]));
    }
    format!("\n{}", table::markdown(&header, &rows))
}

/// The total bytes of the baseline `name` in `mode` without images and opaque base64, and what
/// the opaque base64 is of its output `with`; empty when it was not measured so.
fn opaque_cells(
    opaque: &[Run],
    name: &str,
    mode: Mode,
    with: &Measured,
    less: &Measured,
) -> [String; 2] {
    measured(opaque, name, mode).map_or_else(Default::default, |(_, least)| {
        [
            least.total_bytes.to_string(),
            output_share(less.total_bytes, least.total_bytes, with.total_bytes),
        ]
    })
}

/// `with - without` over `of` in percent; negative when the output without is larger.
fn output_share(with: u64, without: u64, of: u64) -> String {
    with.checked_sub(without).map_or_else(
        || format!("-{}", table::percent(without.saturating_sub(with), of)),
        |less| table::percent(less, of),
    )
}

/// Every run of one mode with and without images, empty when no tool ran in it.
fn with_and_without(
    runs: &[Run],
    without: &[Run],
    mode: Mode,
    baselines: &[(Files, &str)],
) -> String {
    let rows: Vec<Vec<String>> = runs
        .iter()
        .filter(|run| run.mode == mode)
        .map(|run| {
            let less = without
                .iter()
                .find(|other| other.tool == run.tool && other.mode == mode);
            let numbers = sizes(run, base(runs, baselines, run));
            let fewer = less.map_or_else(Default::default, |less| {
                sizes(less, base(without, baselines, less))
            });
            let [total, ratio, versus] = numbers;
            let [fewer_total, fewer_ratio, fewer_versus] = fewer;
            vec![
                table::cell(&run.tool),
                run.files.name().to_owned(),
                total,
                fewer_total,
                ratio,
                fewer_ratio,
                versus,
                fewer_versus,
                less.map_or_else(String::new, outcome),
            ]
        })
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let header = strings([
        "tool",
        "files",
        "total bytes",
        "without images",
        "ratio",
        "ratio without images",
        "vs baseline",
        "vs baseline without images",
        "bit-exact without images",
    ]);
    format!(
        "\n### {} with and without images\n\n{}",
        mode.name(),
        table::markdown(&header, &rows)
    )
}

/// The total bytes, the ratio and the ratio against the baseline of a run; empty when it failed.
fn sizes(run: &Run, base: Option<(&Run, &Measured)>) -> [String; 3] {
    match &run.outcome {
        Outcome::Measured(measured) => [
            measured.total_bytes.to_string(),
            ratio(run, measured),
            base.map_or_else(String::new, |(base, numbers)| {
                versus(run, measured, base, numbers)
            }),
        ],
        Outcome::Failed { .. } => Default::default(),
    }
}

/// Whether the files of a run came back, or why it failed.
fn outcome(run: &Run) -> String {
    match &run.outcome {
        Outcome::Measured(measured) => verdict(run.file_count, measured),
        Outcome::Failed { error, .. } => format!("failed: {}", table::cell(error)),
    }
}

fn result_row(values: &Values, run: &Run, base: Option<(&Run, &Measured)>) -> Vec<String> {
    let mut row = vec![
        table::cell(&run.tool),
        run.files.name().to_owned(),
        run.original_bytes.to_string(),
    ];
    match &run.outcome {
        Outcome::Measured(measured) => row.extend([
            measured.total_bytes.to_string(),
            ratio(run, measured),
            bits_per_byte(run, measured),
            base.map_or_else(String::new, |(base, numbers)| {
                versus(run, measured, base, numbers)
            }),
            equally_fast(values, run, measured),
            table::seconds(measured.pack_seconds),
            table::seconds(measured.unpack_seconds),
            throughput(run, measured, measured.pack_seconds),
            throughput(run, measured, measured.unpack_seconds),
            tier(values, run, measured, base),
            table::tenths(measured.pack_peak_kib, 1024),
            table::tenths(measured.unpack_peak_kib, 1024),
            verdict(run.file_count, measured),
        ]),
        Outcome::Failed { error, .. } => {
            row.extend(std::iter::repeat_n(String::new(), 12));
            row.push(format!("failed: {}", table::cell(error)));
        }
    }
    row
}

/// Whether a tool is a prototype of agentar: it packs with `bench proto`, or, in mode appended,
/// appends with it, as the last command of its `append` (`cd "$ROOT" && bench proto append …`).
pub(super) fn is_prototype(tool: &ToolInfo) -> bool {
    let appends = tool.append.as_deref().is_some_and(|append| {
        append
            .rsplit("&& ")
            .next()
            .is_some_and(|last| last.starts_with(PROTOTYPE))
    });
    tool.pack.starts_with(PROTOTYPE) || appends
}

/// The bits a run spends per byte of its files, three decimals: `total * 8 / original`, the
/// original less its failed bytes.
fn bits_per_byte(run: &Run, measured: &Measured) -> String {
    table::thousandths(
        u128::from(measured.total_bytes).saturating_mul(8),
        u128::from(packed_original(run, measured)),
    )
}

/// The ratio of a run over the ratio of its baseline run, two decimals:
/// `(original * base total) / (total * base original)`, originals less their failed bytes.
pub(super) fn versus(run: &Run, measured: &Measured, base: &Run, numbers: &Measured) -> String {
    let product = |a: u64, b: u64| u128::from(a).saturating_mul(u128::from(b));
    table::hundredths(
        product(packed_original(run, measured), numbers.total_bytes),
        product(measured.total_bytes, packed_original(base, numbers)),
    )
}

/// Whether the files of one run came back, and how many failed.
pub(super) fn verdict(count: usize, measured: &Measured) -> String {
    let verdict = BitExact::of_run(count, measured).name();
    if measured.files_failed == 0 {
        verdict.to_owned()
    } else {
        format!("{verdict} ({} failed)", measured.files_failed)
    }
}

/// One row per measured run whose pack reported its bytes per kind of stream: each kind with
/// its share of the packed bytes, the line numbers only when a run has some; empty when no run
/// did.
fn streams(runs: &[Run]) -> String {
    let kinds = KINDS.len().saturating_sub(usize::from(!line_numbers(runs)));
    let rows: Vec<Vec<String>> = runs
        .iter()
        .filter_map(|run| match &run.outcome {
            Outcome::Measured(measured) => measured.streams.as_deref().map(|streams| {
                let packed = measured.packed_bytes;
                let mut row = vec![
                    table::cell(&run.tool),
                    run.mode.name().to_owned(),
                    run.files.name().to_owned(),
                ];
                row.extend(
                    streams
                        .list()
                        .into_iter()
                        .take(kinds)
                        .map(|bytes| format!("{bytes} ({})", table::percent(bytes, packed))),
                );
                row.push(packed.to_string());
                row
            }),
            Outcome::Failed { .. } => None,
        })
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let mut header = strings(["tool", "mode", "files"]);
    header.extend(KINDS.into_iter().take(kinds).map(str::to_owned));
    header.push("packed bytes".to_owned());
    format!(
        "\n## Packed bytes per kind of stream\n\n{}",
        table::markdown(&header, &rows)
    )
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
    use crate::run::Machine;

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
    fn a_tool_that_packs_or_appends_with_bench_proto_is_a_prototype() {
        let mut tool = values().tools.remove(0);
        assert!(!is_prototype(&tool), "{}", tool.pack);
        tool.append = Some("cd \"$ROOT\" && zstd -q \"$NAME\"".to_owned());
        assert!(!is_prototype(&tool));
        tool.append = Some("cd \"$ROOT\" && bench proto append \"$ARCHIVE\" \"$NAME\"".to_owned());
        assert!(is_prototype(&tool));
        tool.append = Some("bench proto append \"$ARCHIVE\" \"$NAME\"".to_owned());
        assert!(is_prototype(&tool));
        tool.append = None;
        tool.pack = "bench proto pack \"$IN\" \"$OUT\"".to_owned();
        assert!(is_prototype(&tool));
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
    fn without_images_the_numbers_are_those_with_them() {
        let mut values = values();
        values.images = Some(Images::default());
        values.runs_without_images.clear();
        let report = markdown(&values);
        let row = |cells: &[&str]| {
            report.lines().any(|line| {
                let found: Vec<&str> = line
                    .split(" | ")
                    .map(|cell| cell.trim_matches(['|', ' ']))
                    .collect();
                found == cells
            })
        };
        assert!(row(&["all", "0", "0", "1000000", "0.0 %"]), "{report}");
        assert!(report.contains("The files hold no image, so without images"));
        let zstd = [
            "zstd -19 --long=31",
            "tar",
            "all",
            "100000",
            "100000",
            "0.0 %",
            "47000",
            "53.0 %",
        ];
        assert!(row(&zstd), "{report}");
        let xz = [
            "xz -9e", "all", "80000", "80000", "12.50", "12.50", "1.25", "1.25", "yes",
        ];
        assert!(row(&xz), "{report}");
        values.images = None;
        let report = markdown(&values);
        assert!(report.contains(NOT_COUNTED), "{report}");
        assert!(!report.contains("with and without images"), "{report}");
    }

    /// Values written before opaque base64 was counted: the report shows none of it, and the
    /// images as before.
    #[test]
    fn without_a_count_of_opaque_base64_the_report_shows_none() {
        let mut values = values();
        values.opaque_base64 = None;
        let report = markdown(&values);
        assert!(!report.contains("opaque base64"), "{report}");
        assert!(report.contains(" images in the output |\n"), "{report}");
    }

    /// The packed bytes of line numbers show as a column, with what it means, only when a
    /// run has some.
    #[test]
    fn line_numbers_show_only_when_a_run_has_some() {
        let mut values = values();
        assert!(!markdown(&values).contains("line_numbers"));
        for run in &mut values.runs {
            if let Outcome::Measured(measured) = &mut run.outcome {
                measured.streams = measured.streams.take().map(|mut streams| {
                    streams.line_numbers = 900;
                    streams
                });
            }
        }
        let report = markdown(&values);
        assert!(
            report.contains("|       index | line_numbers | packed bytes |\n"),
            "{report}"
        );
        assert!(
            report.contains("| 100 (0.1 %) |  900 (1.0 %) |        90000 |\n"),
            "{report}"
        );
        assert!(report.ends_with(LINE_NUMBERS_COLUMNS), "{report}");
    }

    #[test]
    fn merged_values_name_every_run_with_its_machine() {
        let mut values = values();
        let taken = ["zstd -19 --long=31 (tar)", "xz -9e (tar)"];
        values.merged = vec![
            Source {
                run: "run|a".to_owned(),
                date: "2026-12-04".to_owned(),
                machine: values.machine.clone(),
                taken: taken.map(str::to_owned).to_vec(),
            },
            Source {
                run: "run-b".to_owned(),
                date: "2026-12-05".to_owned(),
                machine: Machine {
                    cpu: None,
                    logical_cores: 24,
                    memory_kib: None,
                },
                taken: Vec::new(),
            },
        ];
        let report = markdown(&values);
        let rows: Vec<Vec<&str>> = report
            .lines()
            .map(|line| {
                line.split(" | ")
                    .map(|cell| cell.trim_matches(['|', ' ']))
                    .collect()
            })
            .collect();
        let first = [
            "run\\|a",
            "2026-12-04",
            "1",
            "Invented CPU @ 2.0 GHz",
            "4",
            "7.8",
            "zstd -19 --long=31 (tar), xz -9e (tar)",
        ];
        assert!(rows.contains(&first.to_vec()), "{report}");
        let second = ["run-b", "2026-12-05", "2", "unknown", "24", "unknown", ""];
        assert!(rows.contains(&second.to_vec()), "{report}");
        assert!(
            report.contains("Merged by `bench report --merge` from these runs"),
            "{report}"
        );
        assert!(!report.contains("| logical cores |   "), "{report}");
    }

    #[test]
    fn images_in_the_output_of_the_baseline() {
        assert_eq!(output_share(1000, 400, 1000), "60.0 %");
        assert_eq!(output_share(1000, 1100, 1000), "-10.0 %");
        assert_eq!(output_share(0, 0, 0), "-");
        assert_eq!(output_share(400, 300, 1000), "10.0 %");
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
