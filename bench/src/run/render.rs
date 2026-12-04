//! Output of `bench run`: `values.json` and the Markdown table. Numbers, tool names and
//! commands only, never a file name or line content: pure.

use serde::Serialize;

use super::split;
use super::tools::Files;
use crate::table;

/// Version of the layout of `values.json`; raised when a field changes its meaning or goes.
pub const FORMAT: u32 = 1;

/// Everything one `bench run` measured: `values.json`.
#[derive(Debug, Serialize)]
pub struct Values {
    pub format: u32,
    pub testset: String,
    pub date: String,
    pub machine: Machine,
    pub split: SplitInfo,
    pub tools: Vec<ToolInfo>,
    pub runs: Vec<Run>,
}

/// The machine the run measured on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Machine {
    /// The model name of the first CPU in `/proc/cpuinfo`.
    pub cpu: Option<String>,
    /// Threads the process may run in parallel (as `nproc`).
    pub logical_cores: usize,
    /// `MemTotal` of `/proc/meminfo`.
    pub memory_kib: Option<u64>,
}

/// How the test set was split for training.
#[derive(Debug, Serialize)]
pub struct SplitInfo {
    pub seed: &'static str,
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
            seed: split::SEED,
            measure_percent: split::MEASURE_PERCENT,
            train_files: train.len(),
            train_bytes: train.iter().sum(),
            measure_files: measure.len(),
            measure_bytes: measure.iter().sum(),
        }
    }
}

/// A tool as it was run: its entry of the list and the version it printed.
#[derive(Debug, Serialize)]
pub struct ToolInfo {
    pub name: String,
    pub version: Option<String>,
    pub threads: u32,
    pub files: Files,
    pub train: Option<String>,
    pub pack: String,
    pub unpack: String,
}

/// How the files went to the tool: as one tar archive or one call per file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    Tar,
    PerFile,
}

impl Mode {
    fn name(self) -> &'static str {
        match self {
            Self::Tar => "tar",
            Self::PerFile => "per-file",
        }
    }
}

/// One tool in one mode.
#[derive(Debug, Serialize)]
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
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Outcome {
    Measured(Measured),
    Failed { error: String },
}

/// The numbers of a run. Times are wall-clock seconds, memory is the peak resident set in KiB
/// as GNU time reports it; per file, times are summed and the peak is the largest.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Measured {
    pub packed_bytes: u64,
    pub dictionary_bytes: u64,
    /// Packed bytes and dictionary together: what is compared.
    pub total_bytes: u64,
    pub train_seconds: Option<f64>,
    pub train_peak_kib: Option<u64>,
    pub pack_seconds: f64,
    pub pack_peak_kib: u64,
    pub unpack_seconds: f64,
    pub unpack_peak_kib: u64,
    /// Files whose SHA-256 after unpacking is the one of the original.
    pub files_identical: usize,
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
        machine(&values.machine),
        "\n## Tools\n\n".to_owned(),
        tools(&values.tools),
        format!(
            "\n## Split\n\nSeed `{}`, {} % measured: train files {} ({} bytes), measure files \
             {} ({} bytes).\n\n## Runs\n\n",
            split.seed,
            split.measure_percent,
            split.train_files,
            split.train_bytes,
            split.measure_files,
            split.measure_bytes
        ),
        runs(&values.runs),
    ]
    .concat()
}

fn strings<const N: usize>(cells: [&str; N]) -> Vec<String> {
    cells.iter().map(|&cell| cell.to_owned()).collect()
}

fn machine(machine: &Machine) -> String {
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
                .map_or_else(unknown, |kib| tenths(kib, 1_048_576)),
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
                tool.threads.to_string(),
                tool.files.name().to_owned(),
                command(tool.train.as_deref().unwrap_or_default()),
                command(&tool.pack),
                command(&tool.unpack),
            ]
        })
        .collect();
    let header = strings([
        "tool", "version", "threads", "files", "train", "pack", "unpack",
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
        "identical",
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
            ratio(run.original_bytes, measured.total_bytes),
            measured.train_seconds.map_or_else(String::new, seconds),
            seconds(measured.pack_seconds),
            seconds(measured.unpack_seconds),
            tenths(measured.pack_peak_kib, 1024),
            tenths(measured.unpack_peak_kib, 1024),
            format!("{}/{}", measured.files_identical, run.file_count),
        ]),
        Outcome::Failed { error } => {
            row.extend(std::iter::repeat_n(String::new(), 8));
            row.push(format!("failed: {}", table::cell(error)));
        }
    }
    row
}

fn seconds(value: f64) -> String {
    format!("{value:.3}")
}

/// `value / unit` with one decimal, rounded half up.
fn tenths(value: u64, unit: u64) -> String {
    fixed(value, unit, 10)
}

/// `original / total` with two decimals, rounded half up; `-` when nothing was written.
fn ratio(original: u64, total: u64) -> String {
    fixed(original, total, 100)
}

/// `value / unit` with `scale` (10 or 100) steps per unit, rounded half up; `-` for unit 0.
fn fixed(value: u64, unit: u64, scale: u128) -> String {
    let steps = u128::from(value)
        .saturating_mul(scale)
        .saturating_add(u128::from(unit / 2))
        .checked_div(u128::from(unit));
    let digits = if scale == 100 { 2 } else { 1 };
    steps.map_or_else(
        || "-".to_owned(),
        |steps| {
            let whole = steps.checked_div(scale).unwrap_or_default();
            let part = steps.checked_rem(scale).unwrap_or_default();
            format!("{whole}.{part:0digits$}")
        },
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
    use super::*;

    fn measured() -> Measured {
        Measured {
            packed_bytes: 900,
            dictionary_bytes: 100,
            total_bytes: 1000,
            train_seconds: Some(0.5),
            train_peak_kib: Some(2048),
            pack_seconds: 1.25,
            pack_peak_kib: 1536,
            unpack_seconds: 0.0625,
            unpack_peak_kib: 1024,
            files_identical: 2,
        }
    }

    fn values() -> Values {
        Values {
            format: FORMAT,
            testset: "demo|set".to_owned(),
            date: "2026-12-04".to_owned(),
            machine: Machine {
                cpu: Some("Invented CPU".to_owned()),
                logical_cores: 4,
                memory_kib: Some(8_000_000),
            },
            split: SplitInfo::of(&[10, 20], &[30]),
            tools: vec![ToolInfo {
                name: "zstd -D".to_owned(),
                version: Some("v1".to_owned()),
                threads: 1,
                files: Files::Measure,
                train: Some("zstd --train | x".to_owned()),
                pack: "zstd \"$IN\"".to_owned(),
                unpack: "zstd -d".to_owned(),
            }],
            runs: vec![
                Run {
                    tool: "zstd -D".to_owned(),
                    mode: Mode::Tar,
                    files: Files::Measure,
                    file_count: 2,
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
                    },
                },
            ],
        }
    }

    #[test]
    fn the_table_holds_every_number() {
        let expected = "\
# bench run: demo\\|set, 2026-12-04

## Machine

| machine       |        value |
| :------------ | -----------: |
| CPU           | Invented CPU |
| logical cores |            4 |
| memory GiB    |          7.6 |

## Tools

| tool    | version | threads |   files |               train |         pack |    unpack |
| :------ | ------: | ------: | ------: | ------------------: | -----------: | --------: |
| zstd -D |      v1 |       1 | measure | `zstd --train \\| x` | `zstd \"$IN\"` | `zstd -d` |

## Split

Seed `agentar-split-1`, 20 % measured: train files 2 (30 bytes), measure files 1 (30 bytes).

## Runs

| tool    |     mode |   files | original bytes | dictionary bytes | total bytes | ratio | train s | pack s | unpack s | pack peak MiB | unpack peak MiB |                               identical |
| :------ | -------: | ------: | -------------: | ---------------: | ----------: | ----: | ------: | -----: | -------: | ------------: | --------------: | --------------------------------------: |
| zstd -D |      tar | measure |           3000 |              100 |        1000 |  3.00 |   0.500 |  1.250 |    0.062 |           1.5 |             1.0 |                                     2/2 |
| zstd -D | per-file |     all |           3000 |                  |             |       |         |        |          |               |                 | failed: pack: ended with exit status: 1 |
";
        assert_eq!(markdown(&values()), expected);
    }

    #[test]
    fn unknown_machine_values_and_missing_commands() {
        let mut values = values();
        values.machine = Machine {
            cpu: None,
            logical_cores: 1,
            memory_kib: None,
        };
        values.tools[0].version = None;
        values.tools[0].train = None;
        let table = markdown(&values);
        assert!(table.contains("| CPU           | unknown |"), "{table}");
        assert!(table.contains("| memory GiB    | unknown |"), "{table}");
        assert!(
            table.contains("| zstd -D |         |       1 | measure |       |"),
            "{table}"
        );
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
        assert_eq!(parsed["runs"][1]["mode"], "per-file");
        assert_eq!(
            parsed["runs"][1]["error"],
            "pack: ended with exit status: 1"
        );
        assert!(parsed["runs"][1].get("total_bytes").is_none());
    }

    #[test]
    fn ratios_and_tenths_round_half_up() {
        assert_eq!(ratio(1000, 3), "333.33");
        assert_eq!(ratio(2, 3), "0.67");
        assert_eq!(ratio(1, 0), "-");
        assert_eq!(tenths(1536, 1024), "1.5");
        assert_eq!(tenths(0, 1024), "0.0");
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
