//! `bench report`: reads the `values.json` of one `bench run` and writes the report next to it,
//! `report.md`; with `--readme`, reads the `values.json` of the runs on the subset and of the
//! run on the whole test set and writes the benchmark block of the README and its charts
//! instead. Every number in them is from `values.json`.

mod readme;
mod render;

use std::fmt::Display;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::run::{FORMAT, Values};

/// Arguments of `bench report`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct Args {
    /// Directory of one run, results/<DATE>-<TESTSET>/: holds the values.json of bench run;
    /// with --readme, a run on the subset
    dir: PathBuf,
    /// With --readme: more runs on the subset, then the run on the whole test set, last
    #[arg(requires = "readme", value_name = "DIR")]
    more: Vec<PathBuf>,
    /// Write the benchmark block of this README, the lines from <!-- bench:start --> to
    /// <!-- bench:end -->, and its charts in docs/img/ next to it, instead of report.md: from
    /// the runs on the subset, merged (a tool in several runs counts from the newest), and the
    /// run on the whole test set
    #[arg(long, value_name = "FILE", requires = "more")]
    readme: Option<PathBuf>,
}

/// Reads `values.json` in the directory, writes `report.md` next to it and returns the report
/// to print; with `--readme`, writes the benchmark block of the README and its charts and
/// returns the block.
pub fn run(args: &Args) -> Result<String, String> {
    match (&args.readme, args.more.split_last()) {
        (Some(file), Some((whole, more))) => readme(file, &args.dir, more, whole),
        _ => write(&args.dir, &load(&args.dir)?),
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

/// Replaces the benchmark block of the README `file` with the one made from the runs on the
/// subset in `first` and `more`, merged, and the run in `whole`, writes the charts it shows below
/// the directory of `file`, and returns the block with a final newline. The block names the
/// command: the file name of the README and the directories as given, so it reads the same
/// wherever the README is when it is checked.
fn readme(file: &Path, first: &Path, more: &[PathBuf], whole: &Path) -> Result<String, String> {
    let first_values = load(first)?;
    let more_values = more
        .iter()
        .map(|dir| load(dir))
        .collect::<Result<Vec<_>, _>>()?;
    let whole_values = load(whole)?;
    let first = first.display().to_string();
    let more: Vec<String> = more.iter().map(|dir| dir.display().to_string()).collect();
    let whole = whole.display().to_string();
    let mut dirs = vec![first.as_str()];
    dirs.extend(more.iter().map(String::as_str));
    dirs.push(&whole);
    let name = file
        .file_name()
        .unwrap_or(file.as_os_str())
        .to_string_lossy();
    let command = format!("bench report --readme {name} {}", dirs.join(" "));
    let more: Vec<readme::Source> = more_values
        .iter()
        .zip(&more)
        .map(|(values, dir)| readme::Source { values, dir })
        .collect();
    let first = readme::Source {
        values: &first_values,
        dir: &first,
    };
    let subset = readme::Merged::of(&first, &more)?;
    let whole = readme::Source {
        values: &whole_values,
        dir: &whole,
    };
    let whole = readme::Merged::of(&whole, &[])?;
    let (block, images) = readme::block(&command, &subset, &whole);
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
