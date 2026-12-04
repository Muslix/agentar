//! `bench report`: reads the `values.json` of one `bench run` and writes the report next to it,
//! `report.md`. Every number in it is from `values.json`.

mod render;

use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::run::{FORMAT, Values};

/// Arguments of `bench report`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct Args {
    /// Directory of one run, results/<DATE>-<TESTSET>/: holds the values.json of bench run
    dir: PathBuf,
}

/// Reads `values.json` in the directory, writes `report.md` next to it and returns the report
/// to print.
pub fn run(args: &Args) -> Result<String, String> {
    let source = args.dir.join("values.json");
    let text = fs::read_to_string(&source).map_err(|err| at(&source, &err))?;
    let values = read(&text).map_err(|err| at(&source, &err))?;
    write(&args.dir, &values)
}

/// Writes the report of `values` to `report.md` in `dir` and returns it; `bench run` calls it
/// at its end too.
pub fn write(dir: &Path, values: &Values) -> Result<String, String> {
    let report = render::markdown(values);
    let target = dir.join("report.md");
    fs::write(&target, &report).map_err(|err| at(&target, &err))?;
    Ok(report)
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
fn at(path: &Path, err: &dyn std::fmt::Display) -> String {
    format!("{}: {err}", path.display())
}
