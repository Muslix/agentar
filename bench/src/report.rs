//! `bench report`: reads the `values.json` of one `bench run` and writes the report next to it,
//! `report.md`; with `--readme`, reads the `values.json` of runs on one or more test sets and
//! writes the benchmark block of the README and its charts instead; with `--merge`, merges the
//! `values.json` of several runs into one and writes it with its report. Every number in them is
//! from `values.json`.

mod appended;
mod merge;
mod readme;
mod render;
mod speed;

use std::fmt::Display;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// The baseline of each set of files, for `bench run`.
pub use render::baselines;

use crate::run::{FORMAT, Values, json};

/// Arguments of `bench report`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct Args {
    /// Directory of one run, results/<DATE>-<TESTSET>/: holds the values.json of bench run;
    /// with --readme, the first run the block shows; with --merge, where the merged values.json
    /// and its report.md go
    dir: PathBuf,
    /// With --readme: more runs the block shows
    #[arg(requires = "readme", value_name = "DIR")]
    more: Vec<PathBuf>,
    /// Write the benchmark block of this README, the lines from <!-- bench:start --> to
    /// <!-- bench:end -->, and its charts in docs/img/ next to it, instead of report.md: one part
    /// per test set, in the order of its first run, the runs on one test set merged (a tool in
    /// several runs counts from the newest); the charts show the first test set
    #[arg(long, value_name = "FILE")]
    readme: Option<PathBuf>,
    /// Merge the values.json of these runs on the same test set, in this order, into
    /// DIR/values.json and write its report.md: each tool and mode from the first run that
    /// has it, every run named with its machine
    #[arg(long, value_name = "RUN", num_args = 2.., conflicts_with = "readme")]
    merge: Vec<PathBuf>,
}

/// Reads `values.json` in the directory, writes `report.md` next to it and returns the report
/// to print; with `--readme`, writes the benchmark block of the README and its charts and
/// returns the block.
pub fn run(args: &Args) -> Result<String, String> {
    match &args.readme {
        Some(file) => readme(file, &args.dir, &args.more),
        None if !args.merge.is_empty() => merged(&args.dir, &args.merge),
        None => write(&args.dir, &load(&args.dir)?),
    }
}

/// Writes the report of `values` to `report.md` in `dir` and returns it; `bench run` calls it
/// at its end too.
pub fn write(dir: &Path, values: &Values) -> Result<String, String> {
    let report = render::markdown(values);
    let target = dir.join("report.md");
    at(&target, fs::write(&target, &report))?;
    Ok(report)
}

/// Replaces the benchmark block of the README `file` with the one made from the runs in `first`
/// and `more`, grouped by test set and merged within one, writes the charts it shows below the
/// directory of `file`, and returns the block with a final newline. The block names the
/// command: the file name of the README and the directories as given, so it reads the same
/// wherever the README is when it is checked.
fn readme(file: &Path, first: &Path, more: &[PathBuf]) -> Result<String, String> {
    let dirs: Vec<&Path> = std::iter::once(first)
        .chain(more.iter().map(PathBuf::as_path))
        .collect();
    let values = dirs
        .iter()
        .map(|dir| load(dir))
        .collect::<Result<Vec<_>, _>>()?;
    let names: Vec<String> = dirs.iter().map(|dir| dir.display().to_string()).collect();
    let name = file
        .file_name()
        .unwrap_or(file.as_os_str())
        .to_string_lossy();
    let command = format!("bench report --readme {name} {}", names.join(" "));
    let sources: Vec<readme::Source> = values
        .iter()
        .zip(&names)
        .map(|(values, dir)| readme::Source { values, dir })
        .collect();
    let sets = readme::sets(&sources)?;
    let (block, images) = readme::block(&command, &sets);
    let text = at(file, fs::read_to_string(file))?;
    let spliced = at(file, readme::splice(&text, &block))?;
    let root = file.parent().unwrap_or(Path::new(""));
    for image in images {
        let target = root.join(&image.path);
        let dir = target.parent().unwrap_or(root);
        at(dir, fs::create_dir_all(dir))?;
        at(&target, fs::write(&target, image.svg))?;
    }
    at(file, fs::write(file, spliced))?;
    Ok(format!("{block}\n"))
}

/// Merges the values of the runs into `dir`/values.json, writes its report and returns it. A run
/// is named by the name of its directory.
fn merged(dir: &Path, runs: &[PathBuf]) -> Result<String, String> {
    let mut parts = Vec::new();
    for run in runs {
        let name = run.file_name().unwrap_or(run.as_os_str());
        parts.push((name.to_string_lossy().into_owned(), load(run)?));
    }
    let first = parts.remove(0);
    let values = merge::merge(first, parts)?;
    at(dir, save(dir, &values))?;
    write(dir, &values)
}

/// Writes `values` to `dir`/values.json, making `dir` if needed.
fn save(dir: &Path, values: &Values) -> io::Result<()> {
    let text = json(values)?;
    fs::create_dir_all(dir)?;
    fs::write(dir.join("values.json"), text)
}

/// The values in `dir`/values.json.
fn load(dir: &Path) -> Result<Values, String> {
    let source = dir.join("values.json");
    let text = at(&source, fs::read_to_string(&source))?;
    at(&source, read(&text))
}

/// Only the version of the layout, read first, so a later layout is named as such instead of
/// failing on a field.
#[derive(Deserialize)]
struct Layout {
    format: u32,
}

/// The values of `values.json`, if it has the layout this version reads.
fn read(text: &str) -> Result<Values, String> {
    let layout: Layout = serde_json::from_str(text).map_err(|err| err.to_string())?;
    if layout.format != FORMAT {
        return Err(format!(
            "format {}, but bench report reads format {FORMAT}",
            layout.format
        ));
    }
    serde_json::from_str(text).map_err(|err| err.to_string())
}

/// Names the path in an error.
fn at<T, E: Display>(path: &Path, result: Result<T, E>) -> Result<T, String> {
    result.map_err(|err| format!("{}: {err}", path.display()))
}
