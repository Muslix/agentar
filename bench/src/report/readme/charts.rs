//! The charts of the benchmark block (ADR 0028): from the run on the subset, the packed size
//! against the baseline as one tar and file by file, and the time and peak memory to pack it
//! as one tar; each as an SVG file for a light and for a dark page, shown by a `<picture>`
//! element whose alternative text holds the same numbers. Every number is from the values, as
//! in the tables: same names, same rounding. Pure.

use super::svg::{self, Bar, Better, Chart, Line, Theme};
use super::{by_ratio, duration, is_prototype, mib, mode_phrase, threads};
use crate::report::render::{base, versus};
use crate::run::{BitExact, Files, Measured, Mode, Outcome, Run, Values, packed_original};
use crate::table;

/// The directory of the charts, relative to the README.
pub const DIR: &str = "docs/img";

/// The thresholds of ADR 0001 against the baseline, drawn across the size charts.
const THRESHOLDS: [(f64, &str); 2] = [(1.3, "minimum 1.3×"), (2.0, "goal 2×")];

/// The width of the size charts, and of the time and memory charts, which stand side by side.
const WIDE: f64 = 720.0;
const HALF: f64 = 430.0;

/// A chart file: its path relative to the README and its content.
#[derive(Debug, PartialEq, Eq)]
pub struct Image {
    pub path: String,
    pub svg: String,
}

/// The charts of the run on the subset: the Markdown that shows them, a sentence and the
/// `<picture>` elements, and their files. A chart without bars is left out; both are empty
/// when no chart has any.
pub fn charts(values: &Values, bases: &[(Files, &str)]) -> (String, Vec<Image>) {
    let size = format!(
        "{} MB",
        table::tenths(
            values
                .split
                .train_bytes
                .saturating_add(values.split.measure_bytes),
            1_000_000
        )
    );
    let wide = [
        (
            "bench-size-tar",
            size_chart(values, bases, Mode::Tar, &size),
        ),
        (
            "bench-size-files",
            size_chart(values, bases, Mode::PerFile, &size),
        ),
    ];
    let half = [
        ("bench-pack-time", pack_chart(values, Pack::Time, &size)),
        ("bench-pack-memory", pack_chart(values, Pack::Memory, &size)),
    ];
    let mut images = Vec::new();
    let mut groups = Vec::new();
    // The time and the memory chart stand side by side: no blank line between them.
    for (charts, shown, between) in [(wide, "720", "\n\n"), (half, "49%", "\n")] {
        let pictures: Vec<String> = charts
            .into_iter()
            .filter_map(|(name, chart)| {
                let chart = chart?;
                images.extend(Theme::both().map(|theme| Image {
                    path: path(name, theme),
                    svg: svg::svg(&chart, theme),
                }));
                Some(picture(name, shown, &chart))
            })
            .collect();
        if !pictures.is_empty() {
            groups.push(pictures.join(between));
        }
    }
    if groups.is_empty() {
        return (String::new(), images);
    }
    let markdown = format!(
        "The charts show the subset `{}` from the tables below, agentar's prototypes \
         highlighted.\n\n{}\n\n",
        table::cell(&values.testset),
        groups.join("\n\n")
    );
    (markdown, images)
}

/// The path of a chart file relative to the README.
fn path(name: &str, theme: Theme) -> String {
    format!("{DIR}/{name}-{}.svg", theme.name())
}

/// The `<picture>` element of a chart: the dark file on a dark page, else the light one,
/// `shown` wide.
fn picture(name: &str, shown: &str, chart: &Chart) -> String {
    format!(
        "<picture>\n  <source media=\"(prefers-color-scheme: dark)\" srcset=\"{}\">\n  \
         <img alt=\"{}\" src=\"{}\" width=\"{shown}\">\n</picture>",
        path(name, Theme::Dark),
        svg::escape(&svg::alt(chart)),
        path(name, Theme::Light)
    )
}

/// The packed size of every run on all files in `mode` against the baseline, best first, as
/// in the table; `None` without a run that has a measured baseline.
fn size_chart(values: &Values, bases: &[(Files, &str)], mode: Mode, size: &str) -> Option<Chart> {
    let runs = runs(values, mode);
    let bars: Vec<Bar> = by_ratio(&runs)
        .into_iter()
        .filter_map(|(run, numbers)| {
            let (base_run, base_numbers) = base(&values.runs, bases, run)?;
            Some(Bar {
                name: run.tool.clone(),
                value: times(run, numbers, base_run, base_numbers),
                label: format!("{}×", versus(run, numbers, base_run, base_numbers)),
                note: note(values, run, numbers, run.tool == base_run.tool),
                highlight: prototype(values, &run.tool),
            })
        })
        .collect();
    let (_, baseline) = bases.first()?;
    (!bars.is_empty()).then(|| Chart {
        title: format!("Packed size against zstd, {size} {}", mode_phrase(mode)),
        better: Better::Higher,
        unit: format!("times smaller than {baseline} on the same files"),
        width: WIDE,
        bars,
        lines: THRESHOLDS
            .iter()
            .map(|&(at, label)| Line {
                at,
                label: label.to_owned(),
            })
            .collect(),
        suffix: "×",
    })
}

/// What a pack chart shows of a run as one tar.
#[derive(Debug, Clone, Copy)]
enum Pack {
    Time,
    Memory,
}

impl Pack {
    /// Where the bar ends and what is written at its end.
    fn of(self, numbers: &Measured) -> (f64, String) {
        match self {
            Self::Time => (numbers.pack_seconds, duration(numbers.pack_seconds)),
            Self::Memory => {
                let kib = u32::try_from(numbers.pack_peak_kib).unwrap_or(u32::MAX);
                (f64::from(kib) / 1024.0, mib(numbers.pack_peak_kib))
            }
        }
    }
}

/// The pack time or the peak memory while packing of every run on all files as one tar,
/// lowest first; `None` without a measured run.
fn pack_chart(values: &Values, pack: Pack, size: &str) -> Option<Chart> {
    let runs = runs(values, Mode::Tar);
    let mut bars: Vec<Bar> = runs
        .iter()
        .filter_map(|&run| match &run.outcome {
            Outcome::Measured(numbers) => {
                let (value, label) = pack.of(numbers);
                Some(Bar {
                    name: run.tool.clone(),
                    value,
                    label,
                    note: note(values, run, numbers, false),
                    highlight: prototype(values, &run.tool),
                })
            }
            Outcome::Failed { .. } => None,
        })
        .collect();
    bars.sort_by(|a, b| a.value.total_cmp(&b.value));
    let (title, unit, suffix) = match pack {
        Pack::Time => (
            format!("Time to pack {size} as one tar"),
            format!("seconds, {}", threads(values.tools.iter())),
            " s",
        ),
        Pack::Memory => (
            format!("Peak memory while packing {size} as one tar"),
            "MiB".to_owned(),
            "",
        ),
    };
    (!bars.is_empty()).then(|| Chart {
        title,
        better: Better::Lower,
        unit,
        width: HALF,
        bars,
        lines: Vec::new(),
        suffix,
    })
}

/// The runs on all files in `mode`.
fn runs(values: &Values, mode: Mode) -> Vec<&Run> {
    values
        .runs
        .iter()
        .filter(|run| run.mode == mode && run.files == Files::All)
        .collect()
}

/// The ratio of a run over the ratio of its baseline, to four decimals.
fn times(run: &Run, numbers: &Measured, base: &Run, base_numbers: &Measured) -> f64 {
    let product = |a: u64, b: u64| u128::from(a).saturating_mul(u128::from(b));
    let over = product(packed_original(run, numbers), base_numbers.total_bytes);
    let under = product(numbers.total_bytes, packed_original(base, base_numbers));
    let parts = over
        .saturating_mul(10_000)
        .checked_div(under)
        .unwrap_or_default();
    f64::from(u32::try_from(parts).unwrap_or(u32::MAX)) / 10_000.0
}

/// The note under the name of a run: a prototype, the baseline, a tool that gave the files
/// back only as the same JSON or not at all, failed files.
fn note(values: &Values, run: &Run, numbers: &Measured, baseline: bool) -> String {
    let mut parts = Vec::new();
    if prototype(values, &run.tool) {
        parts.push("agentar prototype".to_owned());
    }
    if baseline {
        parts.push("baseline".to_owned());
    }
    match BitExact::of_run(run.file_count, numbers) {
        BitExact::Yes => {}
        BitExact::JsonEqual => parts.push("same JSON, not same bytes".to_owned()),
        BitExact::No => parts.push("not the same bytes".to_owned()),
    }
    if numbers.files_failed > 0 {
        parts.push(format!("{} failed", numbers.files_failed));
    }
    parts.join(", ")
}

/// Whether the tool named so is a prototype of agentar.
pub(super) fn prototype(values: &Values, tool: &str) -> bool {
    values
        .tools
        .iter()
        .any(|info| info.name == tool && is_prototype(info))
}
