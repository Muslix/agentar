//! Output of `bench run`: `values.json` and the Markdown table. Numbers, tool names and
//! commands only, never a file name or line content: pure. `bench report` reads `values.json`
//! back with the same types.

use serde::{Deserialize, Serialize};

use super::split;
use super::tools::{Files, Mode};
use crate::images::Found;
use crate::proto::{Counts, StreamBytes};
use crate::table;

/// Version of the layout of `values.json`; raised when a field changes its meaning or goes.
pub const FORMAT: u32 = 1;

/// Everything one `bench run` measured: `values.json`.
#[derive(Debug, Deserialize, Serialize)]
pub struct Values {
    pub format: u32,
    pub testset: String,
    pub date: String,
    pub machine: Machine,
    pub split: SplitInfo,
    /// Input files whose size or SHA-256 differed after the run; anything but 0 spoils it.
    pub inputs_changed: usize,
    pub tools: Vec<ToolInfo>,
    pub runs: Vec<Run>,
    /// What the field-stream prototype finds in every file of the test set, as
    /// `bench proto --json` counts it: lines and fallback lines, long strings, dedup and base64.
    /// Absent in a `values.json` written before it was measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proto: Option<Counts>,
    /// The base64 images in the files (see `images`). Absent in a `values.json` written before
    /// they were counted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub images: Option<Images>,
    /// Every run again, in the order of `runs`, on the files with the characters of every image
    /// left out. Empty, and absent from `values.json`, when the files hold no image: the files
    /// without images are then the files themselves.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runs_without_images: Vec<Run>,
    /// The opaque base64 in the files (base64 that is not an image, see `analyze::opaque`) and
    /// the baseline measured without it. Absent in a `values.json` written before it was
    /// counted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opaque_base64: Option<Opaque>,
    /// The runs these values were merged from by `bench report --merge`, in the order given.
    /// Empty, and absent from `values.json`, for the values of one `bench run`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub merged: Vec<Source>,
}

/// One run that merged values come from: its directory, its day, its machine and the runs taken
/// from it, as `<tool> (<mode>)`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Source {
    pub run: String,
    pub date: String,
    pub machine: Machine,
    pub taken: Vec<String>,
}

/// The base64 images of the test set: of all files and of the measure split.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub struct Images {
    pub all: Found,
    pub measure: Found,
}

/// The opaque base64 of the test set: of all files and of the measure split, and the runs of
/// the baseline without it.
#[derive(Debug, Default, Deserialize, Serialize)]
pub struct Opaque {
    pub all: Found,
    pub measure: Found,
    /// The runs of the baseline again, in the order of `runs`, on the files with every image and
    /// every opaque base64 string left out. Empty, and absent from `values.json`, when the files
    /// hold no opaque base64: those files are then the files without images.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runs: Vec<Run>,
}

/// The machine the run measured on.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Machine {
    /// The model name of the first CPU in `/proc/cpuinfo`.
    pub cpu: Option<String>,
    /// Threads the process may run in parallel (as `nproc`).
    pub logical_cores: usize,
    /// `MemTotal` of `/proc/meminfo`.
    pub memory_kib: Option<u64>,
}

/// How the test set was split for training.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct SplitInfo {
    pub seed: String,
    pub measure_percent: usize,
    pub train_files: usize,
    pub train_bytes: u64,
    pub measure_files: usize,
    pub measure_bytes: u64,
}

impl SplitInfo {
    /// The split of files of the given sizes.
    pub fn of(train: &[u64], measure: &[u64]) -> Self {
        Self {
            seed: split::SEED.to_owned(),
            measure_percent: split::MEASURE_PERCENT,
            train_files: train.len(),
            train_bytes: train.iter().sum(),
            measure_files: measure.len(),
            measure_bytes: measure.iter().sum(),
        }
    }
}

/// A tool as it was run: its entry of the list, the version it printed and whether it gave
/// every file back.
#[derive(Debug, Deserialize, Serialize)]
pub struct ToolInfo {
    pub name: String,
    pub version: Option<String>,
    /// Over all its runs that were measured; `null` when none was.
    pub bit_exact: Option<BitExact>,
    pub threads: u32,
    pub files: Files,
    pub modes: Vec<Mode>,
    pub train: Option<String>,
    /// Empty for a tool that only appends.
    pub pack: String,
    pub unpack: String,
    pub search: Option<String>,
    /// The commands of the mode appended; absent for a tool without them and in a
    /// `values.json` written before they were measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub append: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unpack_archive: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fetch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_archive: Option<String>,
}

/// Whether a tool gave every file back: byte for byte, only as the same JSON records, or not.
/// Ordered from best to worst.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum BitExact {
    /// Every file byte-identical in every measured run.
    Yes,
    /// Every file byte-identical or JSON-equal, at least one only JSON-equal.
    JsonEqual,
    /// At least one file neither, or not back at all: its pack or unpack failed.
    No,
}

impl BitExact {
    /// The worst verdict over the runs of one tool. A run that failed in pack or unpack lost
    /// its files; a run that failed before (version, training, tar) or in the search tells
    /// nothing. `None` when no run tells anything.
    pub fn of(runs: &[Run]) -> Option<Self> {
        runs.iter()
            .filter_map(|run| match &run.outcome {
                Outcome::Measured(measured) => Some(Self::of_run(run.file_count, measured)),
                Outcome::Failed { lost, .. } => lost.then_some(Self::No),
            })
            .max()
    }

    /// The verdict of one measured run of `count` files.
    pub fn of_run(count: usize, measured: &Measured) -> Self {
        let back = measured
            .files_identical
            .saturating_add(measured.files_json_equal);
        if measured.files_identical == count {
            Self::Yes
        } else if back == count {
            Self::JsonEqual
        } else {
            Self::No
        }
    }

    /// The name as written in `values.json`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Yes => "yes",
            Self::JsonEqual => "json-equal",
            Self::No => "no",
        }
    }
}

/// One tool in one mode.
#[derive(Debug, Deserialize, Serialize)]
pub struct Run {
    pub tool: String,
    pub mode: Mode,
    pub files: Files,
    pub file_count: usize,
    /// Sum of the sizes of the files, the base of every ratio.
    pub original_bytes: u64,
    pub threads: u32,
    #[serde(flatten)]
    pub outcome: Outcome,
}

/// The numbers of a run, or why it has none.
#[derive(Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Outcome {
    Measured(Measured),
    Failed {
        error: String,
        /// Packing or unpacking failed, so the files did not come back (see [`BitExact`]).
        /// Not in `values.json`: read back, it is `false`.
        #[serde(skip)]
        lost: bool,
    },
}

/// The numbers of a run. Times are wall-clock seconds, memory is the peak resident set in KiB
/// as GNU time reports it; per file, times and match counts are summed and the peak is the
/// largest. Sizes, times and searches cover the files that did not fail.
#[derive(Debug, Default, PartialEq, Deserialize, Serialize)]
pub struct Measured {
    pub packed_bytes: u64,
    /// The packed bytes per kind of stream, which a prototype reports through `$STREAMS`;
    /// absent for the other tools and in a `values.json` written before they were counted.
    /// Boxed, so that a failed run stays small.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub streams: Option<Box<StreamBytes>>,
    pub dictionary_bytes: u64,
    /// Packed bytes and dictionary together: what is compared.
    pub total_bytes: u64,
    pub train_seconds: Option<f64>,
    pub train_peak_kib: Option<u64>,
    pub pack_seconds: f64,
    pub pack_peak_kib: u64,
    pub unpack_seconds: f64,
    pub unpack_peak_kib: u64,
    /// The search on the packed output, `None` for a tool without one.
    pub search_seconds: Option<f64>,
    pub search_peak_kib: Option<u64>,
    /// The number of matches the search wrote to `$OUT`.
    pub search_count: Option<u64>,
    /// Files whose SHA-256 after unpacking is the one of the original.
    pub files_identical: usize,
    /// Files that came back different but with the same JSON records (see `equal`).
    pub files_json_equal: usize,
    /// Files whose pack or unpack failed (file by file only): they did not come back.
    pub files_failed: usize,
    /// The original bytes of the failed files, left out of every size.
    pub failed_bytes: u64,
    /// Why the first of them failed.
    pub failure: Option<String>,
    /// Mode appended: the smallest, the median and the largest file fetched one at a time from
    /// the archive. Empty, and absent from `values.json`, in the other modes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fetched: Vec<Fetched>,
}

/// One file fetched from the archive of a run in mode appended, byte for byte.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Fetched {
    /// Which file of the run it is.
    pub file: Pick,
    /// Its size.
    pub original_bytes: u64,
    pub seconds: f64,
    pub peak_kib: u64,
    /// The bytes the fetch read, as it wrote them to `$READ`.
    pub read_bytes: u64,
}

/// A file of a run by its size: the files sorted by size, ties in path order, the first, the
/// one in the middle (the lower one of two) and the last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Pick {
    Smallest,
    Median,
    Largest,
}

impl Pick {
    /// The name as written in `values.json`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Smallest => "smallest",
            Self::Median => "median",
            Self::Largest => "largest",
        }
    }
}

/// Pretty-printed `values.json`, with a final newline.
pub fn json(values: &Values) -> serde_json::Result<String> {
    serde_json::to_string_pretty(values).map(|mut text| {
        text.push('\n');
        text
    })
}

/// The Markdown table: machine, tools, split and one row per run.
pub fn markdown(values: &Values) -> String {
    let split = &values.split;
    [
        format!(
            "# bench run: {}, {}\n\n## Machine\n\n",
            table::cell(&values.testset),
            values.date
        ),
        machine_table(&values.machine),
        "\n## Tools\n\n".to_owned(),
        tools(&values.tools),
        format!(
            "\n## Split\n\nSeed `{}`, {} % measured: train files {} ({} bytes), measure files \
             {} ({} bytes). Input files changed during the run: {}.\n\n## Runs\n\n",
            split.seed,
            split.measure_percent,
            split.train_files,
            split.train_bytes,
            split.measure_files,
            split.measure_bytes,
            values.inputs_changed
        ),
        runs(&values.runs),
        appended(values),
        values.proto.as_ref().map_or_else(String::new, prototype),
        values
            .images
            .map_or_else(String::new, |found| images(values, found)),
        values
            .opaque_base64
            .as_ref()
            .map_or_else(String::new, |opaque| opaque_base64(values, opaque)),
    ]
    .concat()
}

/// The commands of the tools that append and the files fetched from their archives; empty when
/// no tool appends.
fn appended(values: &Values) -> String {
    let commands: Vec<Vec<String>> = values
        .tools
        .iter()
        .filter(|tool| tool.append.is_some())
        .map(|tool| {
            let mut row = vec![table::cell(&tool.name)];
            row.extend(
                [
                    &tool.append,
                    &tool.unpack_archive,
                    &tool.fetch,
                    &tool.search_archive,
                ]
                .map(|text| command(text.as_deref().unwrap_or_default())),
            );
            row
        })
        .collect();
    if commands.is_empty() {
        return String::new();
    }
    let header = strings([
        "tool",
        "append",
        "unpack_archive",
        "fetch",
        "search_archive",
    ]);
    let fetched: Vec<Vec<String>> = values
        .runs
        .iter()
        .flat_map(|run| {
            match &run.outcome {
                Outcome::Measured(measured) => measured.fetched.as_slice(),
                Outcome::Failed { .. } => &[],
            }
            .iter()
            .map(move |fetched| fetched_row(run, fetched))
        })
        .collect();
    let columns = strings([
        "tool",
        "file",
        "original bytes",
        "fetch s",
        "fetch peak MiB",
        "bytes read",
    ]);
    format!(
        "\n## Appended\n\nThe files appended one by one in path order, the archive unpacked \
         whole, three files fetched one at a time and the archive searched once.\n\n{}\n{}",
        table::markdown(&header, &commands),
        table::markdown(&columns, &fetched)
    )
}

/// One file fetched from the archive of `run`.
fn fetched_row(run: &Run, fetched: &Fetched) -> Vec<String> {
    vec![
        table::cell(&run.tool),
        fetched.file.name().to_owned(),
        fetched.original_bytes.to_string(),
        table::seconds(fetched.seconds),
        table::tenths(fetched.peak_kib, 1024),
        fetched.read_bytes.to_string(),
    ]
}

/// The opaque base64 of all files and of the measure split, and the runs of the baseline
/// without it.
fn opaque_base64(values: &Values, opaque: &Opaque) -> String {
    let split = &values.split;
    let all = split.train_bytes.saturating_add(split.measure_bytes);
    let mut out = format!(
        "\n## Opaque base64\n\nAll files: strings {}, bytes {} ({} of {} bytes). Measure split: \
         strings {}, bytes {} ({} of {} bytes).\n",
        opaque.all.strings,
        opaque.all.bytes,
        table::percent(opaque.all.bytes, all),
        all,
        opaque.measure.strings,
        opaque.measure.bytes,
        table::percent(opaque.measure.bytes, split.measure_bytes),
        split.measure_bytes,
    );
    if !opaque.runs.is_empty() {
        out.push_str(
            "\n## Runs of the baseline without images and opaque base64\n\nThe runs of the \
             baseline on the files with every image and every opaque base64 string emptied.\n\n",
        );
        out.push_str(&runs(&opaque.runs));
    }
    out
}

/// The base64 images of all files and of the measure split, and the runs without them.
fn images(values: &Values, images: Images) -> String {
    let split = &values.split;
    let all = split.train_bytes.saturating_add(split.measure_bytes);
    let mut out = format!(
        "\n## Base64 images\n\nAll files: images {}, image bytes {} ({} of {} bytes). Measure \
         split: images {}, image bytes {} ({} of {} bytes).\n",
        images.all.strings,
        images.all.bytes,
        table::percent(images.all.bytes, all),
        all,
        images.measure.strings,
        images.measure.bytes,
        table::percent(images.measure.bytes, split.measure_bytes),
        split.measure_bytes,
    );
    if !values.runs_without_images.is_empty() {
        out.push_str(
            "\n## Runs without images\n\nThe same runs on the files with every image emptied \
             (its base64 characters left out).\n\n",
        );
        out.push_str(&runs(&values.runs_without_images));
    }
    out
}

/// What the prototype found: the share of fallback lines, the dedup and the base64.
fn prototype(counts: &Counts) -> String {
    format!(
        "\n## Prototype\n\n`bench proto` on every file: {} of {} lines stored unchanged \
         (fallback, {} %), {} bit-exact files of {}, dedup saved bytes {}, base64 in {} stored \
         strings: {} bytes, {} bytes as binary.\n",
        counts.fallback_lines,
        counts.lines,
        table::hundredths(
            u128::from(counts.fallback_lines).saturating_mul(100),
            u128::from(counts.lines)
        ),
        counts.files_bit_exact,
        counts.files,
        counts.dedup_saved_bytes,
        counts.base64_strings,
        counts.base64_bytes,
        counts.base64_binary_bytes,
    )
}

/// Header cells from string literals.
pub fn strings<const N: usize>(cells: [&str; N]) -> Vec<String> {
    cells.iter().map(|&cell| cell.to_owned()).collect()
}

/// The machine as a table: CPU, logical cores, memory; `unknown` where `/proc` did not say.
pub fn machine_table(machine: &Machine) -> String {
    let unknown = || "unknown".to_owned();
    let rows = [
        vec![
            "CPU".to_owned(),
            machine.cpu.as_deref().map_or_else(unknown, table::cell),
        ],
        vec![
            "logical cores".to_owned(),
            machine.logical_cores.to_string(),
        ],
        vec![
            "memory GiB".to_owned(),
            machine
                .memory_kib
                .map_or_else(unknown, |kib| table::tenths(kib, 1_048_576)),
        ],
    ];
    table::markdown(&strings(["machine", "value"]), &rows)
}

fn tools(tools: &[ToolInfo]) -> String {
    let rows: Vec<Vec<String>> = tools
        .iter()
        .map(|tool| {
            vec![
                table::cell(&tool.name),
                tool.version
                    .as_deref()
                    .map_or_else(String::new, table::cell),
                tool.bit_exact
                    .map_or_else(String::new, |verdict| verdict.name().to_owned()),
                tool.threads.to_string(),
                tool.files.name().to_owned(),
                command(tool.train.as_deref().unwrap_or_default()),
                command(&tool.pack),
                command(&tool.unpack),
                command(tool.search.as_deref().unwrap_or_default()),
            ]
        })
        .collect();
    let header = strings([
        "tool",
        "version",
        "bit-exact",
        "threads",
        "files",
        "train",
        "pack",
        "unpack",
        "search",
    ]);
    table::markdown(&header, &rows)
}

/// A command as a code span, empty when there is none.
fn command(text: &str) -> String {
    if text.is_empty() {
        String::new()
    } else {
        format!("`{}`", table::cell(text))
    }
}

fn runs(runs: &[Run]) -> String {
    let rows: Vec<Vec<String>> = runs.iter().map(run_row).collect();
    let header = strings([
        "tool",
        "mode",
        "files",
        "original bytes",
        "dictionary bytes",
        "total bytes",
        "ratio",
        "train s",
        "pack s",
        "unpack s",
        "pack peak MiB",
        "unpack peak MiB",
        "search s",
        "matches",
        "identical",
        "JSON-equal",
        "failed",
    ]);
    table::markdown(&header, &rows)
}

fn run_row(run: &Run) -> Vec<String> {
    let mut row = vec![
        table::cell(&run.tool),
        run.mode.name().to_owned(),
        run.files.name().to_owned(),
        run.original_bytes.to_string(),
    ];
    match &run.outcome {
        Outcome::Measured(measured) => row.extend([
            measured.dictionary_bytes.to_string(),
            measured.total_bytes.to_string(),
            ratio(run, measured),
            measured
                .train_seconds
                .map_or_else(String::new, table::seconds),
            table::seconds(measured.pack_seconds),
            table::seconds(measured.unpack_seconds),
            table::tenths(measured.pack_peak_kib, 1024),
            table::tenths(measured.unpack_peak_kib, 1024),
            measured
                .search_seconds
                .map_or_else(String::new, table::seconds),
            measured
                .search_count
                .map_or_else(String::new, |count| count.to_string()),
            format!("{}/{}", measured.files_identical, run.file_count),
            measured.files_json_equal.to_string(),
            failed(measured),
        ]),
        Outcome::Failed { error, .. } => {
            row.extend(std::iter::repeat_n(String::new(), 10));
            row.push(format!("failed: {}", table::cell(error)));
            row.extend([String::new(), String::new()]);
        }
    }
    row
}

/// The failed files and why the first failed.
fn failed(measured: &Measured) -> String {
    match &measured.failure {
        Some(failure) => format!("{} ({})", measured.files_failed, table::cell(failure)),
        None => measured.files_failed.to_string(),
    }
}

/// The bytes a run packed: its files less the failed ones.
pub fn packed_original(run: &Run, measured: &Measured) -> u64 {
    run.original_bytes.saturating_sub(measured.failed_bytes)
}

/// `(original bytes - failed bytes) / total bytes` with two decimals, rounded half up; `-`
/// when nothing was written.
pub fn ratio(run: &Run, measured: &Measured) -> String {
    table::hundredths(
        u128::from(packed_original(run, measured)),
        u128::from(measured.total_bytes),
    )
}

/// The day of a Unix time, `YYYY-MM-DD` (UTC).
pub fn date(unix_seconds: u64) -> String {
    let mut days = unix_seconds.checked_div(86_400).unwrap_or_default();
    let mut year = 1970_u64;
    while days >= year_length(year) {
        days = days.saturating_sub(year_length(year));
        year = year.saturating_add(1);
    }
    let february = if year_length(year) == 366 { 29 } else { 28 };
    let mut month = 1_u64;
    for length in [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] {
        if days < length {
            break;
        }
        days = days.saturating_sub(length);
        month = month.saturating_add(1);
    }
    format!("{year:04}-{month:02}-{:02}", days.saturating_add(1))
}

fn year_length(year: u64) -> u64 {
    let divisible = |by: u64| year.checked_rem(by) == Some(0);
    if divisible(4) && (!divisible(100) || divisible(400)) {
        366
    } else {
        365
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use proptest::prelude::*;

    use super::*;

    fn measured() -> Measured {
        Measured {
            packed_bytes: 900,
            streams: Some(Box::new(StreamBytes {
                skeleton: 100,
                values: 300,
                store: 400,
                codes: 50,
                fallback: 20,
                tar: 10,
                index: 20,
                line_numbers: 0,
            })),
            dictionary_bytes: 100,
            total_bytes: 1000,
            train_seconds: Some(0.5),
            train_peak_kib: Some(2048),
            pack_seconds: 1.25,
            pack_peak_kib: 1536,
            unpack_seconds: 0.0625,
            unpack_peak_kib: 1024,
            search_seconds: Some(0.25),
            search_peak_kib: Some(512),
            search_count: Some(7),
            files_identical: 1,
            files_json_equal: 1,
            files_failed: 1,
            failed_bytes: 500,
            failure: Some("unpack: ended with exit status: 2".to_owned()),
            fetched: Vec::new(),
        }
    }

    /// A tool that only appends, with the commands of `bench proto`.
    fn appending() -> ToolInfo {
        ToolInfo {
            name: "bench proto archive".to_owned(),
            version: Some("bench 0.0.0".to_owned()),
            bit_exact: Some(BitExact::Yes),
            threads: 1,
            files: Files::All,
            modes: vec![Mode::Appended],
            train: None,
            pack: String::new(),
            unpack: String::new(),
            search: None,
            append: Some("bench proto append \"$ARCHIVE\" \"$NAME\"".to_owned()),
            unpack_archive: Some("bench proto unpack-archive \"$ARCHIVE\" \"$OUT\"".to_owned()),
            fetch: Some(
                "bench proto fetch --read \"$READ\" \"$ARCHIVE\" \"$NAME\" \"$OUT\"".to_owned(),
            ),
            search_archive: Some("bench proto search --count \"$OUT\" \"$ARCHIVE\" x".to_owned()),
        }
    }

    /// Its run: three files appended, unpacked, fetched and searched.
    fn appended_run() -> Run {
        let fetched = |file, original_bytes, seconds, read_bytes| Fetched {
            file,
            original_bytes,
            seconds,
            peak_kib: 2048,
            read_bytes,
        };
        Run {
            tool: "bench proto archive".to_owned(),
            mode: Mode::Appended,
            files: Files::All,
            file_count: 3,
            original_bytes: 3000,
            threads: 1,
            outcome: Outcome::Measured(Measured {
                packed_bytes: 1200,
                streams: None,
                dictionary_bytes: 0,
                total_bytes: 1200,
                train_seconds: None,
                train_peak_kib: None,
                pack_seconds: 0.75,
                pack_peak_kib: 3072,
                unpack_seconds: 0.125,
                unpack_peak_kib: 2048,
                search_seconds: Some(0.0625),
                search_peak_kib: Some(1024),
                search_count: Some(3),
                files_identical: 3,
                files_json_equal: 0,
                files_failed: 0,
                failed_bytes: 0,
                failure: None,
                fetched: vec![
                    fetched(Pick::Smallest, 500, 0.015_625, 400),
                    fetched(Pick::Median, 1000, 0.03125, 700),
                    fetched(Pick::Largest, 1500, 0.046_875, 1100),
                ],
            }),
        }
    }

    /// A tool that trains, packs, unpacks and searches.
    fn zstd() -> ToolInfo {
        ToolInfo {
            name: "zstd -D".to_owned(),
            version: Some("v1".to_owned()),
            bit_exact: Some(BitExact::No),
            threads: 1,
            files: Files::Measure,
            modes: Mode::both(),
            train: Some("zstd --train | x".to_owned()),
            pack: "zstd \"$IN\"".to_owned(),
            unpack: "zstd -d".to_owned(),
            search: Some("zstd -dc \"$IN\" | grep -c x".to_owned()),
            append: None,
            unpack_archive: None,
            fetch: None,
            search_archive: None,
        }
    }

    fn values() -> Values {
        Values {
            format: FORMAT,
            testset: "demo|set".to_owned(),
            date: "2026-12-04".to_owned(),
            machine: machine(),
            split: SplitInfo::of(&[10, 20], &[30]),
            inputs_changed: 0,
            tools: vec![zstd(), appending()],
            runs: vec![
                Run {
                    tool: "zstd -D".to_owned(),
                    mode: Mode::Tar,
                    files: Files::Measure,
                    file_count: 3,
                    original_bytes: 3000,
                    threads: 1,
                    outcome: Outcome::Measured(measured()),
                },
                Run {
                    tool: "zstd -D".to_owned(),
                    mode: Mode::PerFile,
                    files: Files::All,
                    file_count: 2,
                    original_bytes: 3000,
                    threads: 1,
                    outcome: Outcome::Failed {
                        error: "pack: ended with exit status: 1".to_owned(),
                        lost: true,
                    },
                },
                appended_run(),
            ],
            proto: Some(Counts {
                files: 3,
                files_bit_exact: 3,
                lines: 400,
                fallback_lines: 3,
                dedup_saved_bytes: -12,
                base64_strings: 2,
                base64_bytes: 1200,
                base64_binary_bytes: 900,
                ..Counts::default()
            }),
            images: Some(images()),
            runs_without_images: vec![run_without_images()],
            opaque_base64: Some(opaque()),
            merged: Vec::new(),
        }
    }

    /// Invented opaque base64: two strings in all files, one of them in the measure split.
    fn opaque() -> Opaque {
        Opaque {
            all: Found {
                strings: 2,
                bytes: 18,
            },
            measure: Found {
                strings: 1,
                bytes: 9,
            },
            runs: vec![run_without_opaque()],
        }
    }

    fn machine() -> Machine {
        Machine {
            cpu: Some("Invented CPU".to_owned()),
            logical_cores: 4,
            memory_kib: Some(8_000_000),
        }
    }

    /// Invented images: two in all files, one of them in the measure split.
    fn images() -> Images {
        Images {
            all: Found {
                strings: 2,
                bytes: 24,
            },
            measure: Found {
                strings: 1,
                bytes: 12,
            },
        }
    }

    /// The first run again, on the files without images.
    fn run_without_images() -> Run {
        Run {
            tool: "zstd -D".to_owned(),
            mode: Mode::Tar,
            files: Files::Measure,
            file_count: 3,
            original_bytes: 2976,
            threads: 1,
            outcome: Outcome::Measured(Measured {
                packed_bytes: 400,
                streams: None,
                total_bytes: 500,
                files_identical: 3,
                files_json_equal: 0,
                files_failed: 0,
                failed_bytes: 0,
                failure: None,
                ..measured()
            }),
        }
    }

    /// The first run again, on the files without images and opaque base64.
    fn run_without_opaque() -> Run {
        Run {
            original_bytes: 2676,
            outcome: Outcome::Measured(Measured {
                packed_bytes: 330,
                streams: None,
                total_bytes: 430,
                files_identical: 3,
                files_json_equal: 0,
                files_failed: 0,
                failed_bytes: 0,
                failure: None,
                ..measured()
            }),
            ..run_without_images()
        }
    }

    /// The exact outputs for the invented values above (ADR 0005). When an output changes on
    /// purpose, write the golden file again from the actual value of the failing test and
    /// review the diff.
    const GOLDEN_TABLE: &str = include_str!("../../tests/golden/run-values.md");
    const GOLDEN_JSON: &str = include_str!("../../tests/golden/run-values.json");

    #[test]
    fn the_table_holds_every_number() {
        assert_eq!(markdown(&values()), GOLDEN_TABLE);
    }

    #[test]
    fn the_json_holds_every_number() {
        assert_eq!(json(&values()).expect("serializable"), GOLDEN_JSON);
    }

    #[test]
    fn appended_only_with_a_tool_that_appends() {
        let mut values = values();
        assert!(markdown(&values).contains("\n## Appended\n"));
        values.tools.truncate(1);
        assert!(!markdown(&values).contains("## Appended"));
    }

    #[test]
    fn unknown_machine_values_and_missing_commands() {
        let mut values = values();
        values.tools.truncate(1);
        values.runs.truncate(2);
        values.machine = Machine {
            cpu: None,
            logical_cores: 1,
            memory_kib: None,
        };
        values.tools[0].version = None;
        values.tools[0].bit_exact = None;
        values.tools[0].train = None;
        values.tools[0].search = None;
        values.runs[0].outcome = Outcome::Measured(Measured {
            search_seconds: None,
            search_count: None,
            files_failed: 0,
            failed_bytes: 0,
            failure: None,
            ..measured()
        });
        values.proto = None;
        values.runs_without_images.clear();
        let opaque = values.opaque_base64.take().unwrap_or_default();
        values.opaque_base64 = Some(Opaque {
            runs: Vec::new(),
            ..opaque
        });
        let table = markdown(&values);
        assert!(!table.contains("## Prototype"), "{table}");
        assert!(!table.contains("## Runs without images"), "{table}");
        assert!(table.contains("All files: images 2, image bytes 24 (40.0 % of 60 bytes)"));
        values.images = None;
        assert!(!markdown(&values).contains("## Base64 images"));
        assert!(table.contains("All files: strings 2, bytes 18 (30.0 % of 60 bytes)"));
        assert!(
            !table.contains("without images and opaque base64"),
            "{table}"
        );
        values.opaque_base64 = None;
        assert!(!markdown(&values).contains("## Opaque base64"));
        assert!(table.contains("| CPU           | unknown |"), "{table}");
        assert!(table.contains("| memory GiB    | unknown |"), "{table}");
        assert!(
            table.contains("| zstd -D |         |           |       1 | measure |       |"),
            "{table}"
        );
        assert!(table.contains("| `zstd -d` |        |\n"), "{table}");
        assert!(
            table.contains("|          |         |                                     1/3 |          1 |      0 |\n"),
            "{table}"
        );
        assert!(
            table.contains("| failed: pack: ended with exit status: 1 |            |        |\n"),
            "{table}"
        );
    }

    /// `values()` with `name` as every name and error, the given size, count and failure, and
    /// train, pack and unpack times of `nanos` as `bench run` takes them (a `Duration` in
    /// seconds): written as `values.json`, and the same read back and written again.
    fn written_and_rewritten(
        name: String,
        bytes: u64,
        nanos: [u64; 3],
        count: Option<u64>,
        failure: Option<String>,
    ) -> (String, String) {
        let [train, pack, unpack] = nanos.map(|nanos| Duration::from_nanos(nanos).as_secs_f64());
        let mut values = values();
        values.testset.clone_from(&name);
        values.tools[0].version = Some(name.clone());
        values.runs[1].outcome = Outcome::Failed {
            error: name.clone(),
            lost: false,
        };
        values.runs[0].tool = name;
        values.runs[0].outcome = Outcome::Measured(Measured {
            total_bytes: bytes,
            train_seconds: Some(train),
            pack_seconds: pack,
            unpack_seconds: unpack,
            search_count: count,
            failure,
            ..measured()
        });
        let text = json(&values).expect("serializable");
        let read: Values = serde_json::from_str(&text).expect("reads back");
        (text, json(&read).expect("serializable"))
    }

    proptest! {
        /// Round trip for `bench report`: names of any characters, any sizes and counts, and
        /// times as `bench run` takes them read back as written. Half of the times are below a
        /// minute: without `float_roundtrip`, about one in 80 of those came back as another
        /// float, but only one in 200 000 of times up to 11 days (LP-61).
        #[test]
        fn json_reads_back_any_values(
            name in any::<String>(),
            bytes in any::<u64>(),
            nanos in prop::array::uniform3(prop_oneof![
                0_u64..60_000_000_000,
                0_u64..1_000_000_000_000_000,
            ]),
            count in prop::option::of(any::<u64>()),
            failure in prop::option::of(any::<String>()),
        ) {
            let (text, again) = written_and_rewritten(name, bytes, nanos, count, failure);
            prop_assert_eq!(again, text);
        }
    }

    /// Times read back bit for bit (LP-61, found by the property test above): 12 894 093 078 ns
    /// are the float written as 12.894093078000001, which `serde_json` without the feature
    /// `float_roundtrip` read back as another float, written again as 12.894093078.
    #[test]
    fn json_reads_back_times_bit_for_bit() {
        let nanos = [0, 12_894_093_078, 0];
        let (text, again) = written_and_rewritten(String::new(), 0, nanos, None, None);
        assert!(
            text.contains("\"pack_seconds\": 12.894093078000001,"),
            "{text}"
        );
        assert_eq!(again, text);
    }

    #[test]
    fn the_verdict_of_a_tool() {
        let back = |identical: usize, json_equal: usize, failed: usize| {
            Outcome::Measured(Measured {
                files_identical: identical,
                files_json_equal: json_equal,
                files_failed: failed,
                ..Measured::default()
            })
        };
        let failed = |lost: bool| Outcome::Failed {
            error: "e".to_owned(),
            lost,
        };
        let run = |outcome: Outcome| Run {
            tool: "t".to_owned(),
            mode: Mode::Tar,
            files: Files::All,
            file_count: 2,
            original_bytes: 10,
            threads: 1,
            outcome,
        };
        let cases = [
            (vec![], None),
            (vec![run(failed(false))], None),
            (
                vec![run(back(2, 0, 0)), run(failed(false))],
                Some(BitExact::Yes),
            ),
            (
                vec![run(back(2, 0, 0)), run(back(1, 1, 0))],
                Some(BitExact::JsonEqual),
            ),
            (
                vec![run(back(0, 2, 0)), run(back(1, 0, 0))],
                Some(BitExact::No),
            ),
            (
                vec![run(back(2, 0, 0)), run(failed(true))],
                Some(BitExact::No),
            ),
            (vec![run(back(1, 0, 1))], Some(BitExact::No)),
        ];
        for (runs, verdict) in cases {
            assert_eq!(BitExact::of(&runs), verdict, "{runs:?}");
        }
        assert_eq!(BitExact::Yes.name(), "yes");
        assert_eq!(BitExact::No.name(), "no");
    }

    #[test]
    fn json_has_the_numbers_or_the_error() {
        let text = json(&values()).expect("serializable");
        assert!(text.ends_with("}\n"));
        let parsed: serde_json::Value = serde_json::from_str(&text).expect("JSON");
        assert_eq!(parsed["format"], 1);
        assert_eq!(parsed["split"]["train_bytes"], 30);
        assert_eq!(parsed["runs"][0]["mode"], "tar");
        assert_eq!(parsed["runs"][0]["total_bytes"], 1000);
        assert_eq!(parsed["runs"][0]["train_peak_kib"], 2048);
        assert_eq!(parsed["runs"][0]["files_json_equal"], 1);
        assert_eq!(
            parsed["tools"][0]["modes"],
            serde_json::json!(["tar", "per-file"])
        );
        assert_eq!(parsed["runs"][1]["mode"], "per-file");
        assert_eq!(
            parsed["runs"][1]["error"],
            "pack: ended with exit status: 1"
        );
        assert!(parsed["runs"][1].get("total_bytes").is_none());
    }

    #[test]
    fn json_has_the_counts_and_the_verdict() {
        let text = json(&values()).expect("serializable");
        let parsed: serde_json::Value = serde_json::from_str(&text).expect("JSON");
        assert_eq!(parsed["runs"][0]["files_failed"], 1);
        assert_eq!(parsed["runs"][0]["failed_bytes"], 500);
        assert_eq!(parsed["runs"][0]["search_count"], 7);
        assert_eq!(parsed["tools"][0]["bit_exact"], "no");
        assert!(parsed["runs"][1].get("lost").is_none());
    }

    #[test]
    fn json_reads_back_as_written() {
        let read: Values = serde_json::from_str(GOLDEN_JSON).expect("the golden values read");
        assert_eq!(json(&read).expect("serializable"), GOLDEN_JSON);
        assert!(matches!(
            &read.runs[0].outcome,
            Outcome::Measured(numbers) if *numbers == measured()
        ));
        assert!(matches!(
            &read.runs[1].outcome,
            Outcome::Failed { lost: false, .. }
        ));
    }

    #[test]
    fn dates_from_unix_time() {
        assert_eq!(date(0), "1970-01-01");
        assert_eq!(date(951_782_400), "2000-02-29");
        assert_eq!(date(951_868_800), "2000-03-01");
        assert_eq!(date(1_709_164_800), "2024-02-29");
        assert_eq!(date(1_735_689_599), "2024-12-31");
        assert_eq!(date(1_796_342_400), "2026-12-04");
        assert_eq!(date(4_107_542_400), "2100-03-01");
    }
}
