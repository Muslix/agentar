//! `bench analyze`: where the bytes of agent logs are, by class (keys and syntax, repeated
//! long strings, base64, tool outputs, timestamps, UUIDs, other values, lines not JSON), and how
//! much of them are base64 images and opaque base64 (base64 that is not an image); with
//! `--near-duplicates`, how many bytes of the long strings repeat an earlier one exactly or
//! almost, and what deltas against the earlier one save.

mod classify;
mod formats;
mod json;
mod near;
pub mod opaque;
mod render;

use std::fs::{self, File};
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};

use classify::{Context, Counts, Seen};
use formats::Formats;

use crate::sources::{self, in_source};

/// Arguments of `bench analyze`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct Args {
    /// Directory of logs, one subdirectory per source
    dir: PathBuf,
    /// Print JSON with byte counts instead of a Markdown table with percentages
    #[arg(long)]
    json: bool,
    /// JSON file with the tool output fields per log format, instead of the built-in list
    /// (bench/formats.json, which shows the layout)
    #[arg(long, value_name = "FILE")]
    formats: Option<PathBuf>,
    /// Instead of the classes: sort the long strings of each source into exact duplicates,
    /// near duplicates (difference under 10 %, 10 to 30 %) and new ones, and compress each with
    /// zstd -19 alone and with the most similar earlier string as prefix
    #[arg(long, conflicts_with = "formats")]
    near_duplicates: bool,
}

/// Classes every byte of every source and returns the table or the JSON to print.
pub fn run(args: &Args) -> io::Result<String> {
    if args.near_duplicates {
        return near_duplicates(&args.dir, args.json);
    }
    let formats = match &args.formats {
        None => Formats::parse(formats::BUILT_IN),
        Some(path) => {
            let text = fs::read_to_string(path)
                .map_err(|err| io::Error::new(err.kind(), format!("{}: {err}", path.display())))?;
            Formats::parse(&text).map_err(|err| format!("{}: {err}", path.display()))
        }
    };
    let (sources, total) = count(&args.dir, formats)?;
    Ok(if args.json {
        render::json(&sources, &total)?
    } else {
        render::table(&sources, &total)
    })
}

/// The analysis of `dir` with the built-in formats, as `bench analyze <dir> --json` and
/// `bench analyze <dir>` print it: the JSON and the Markdown table, for `bench run`.
pub fn both(dir: &Path) -> io::Result<(String, String)> {
    let (sources, total) = count(dir, Formats::parse(formats::BUILT_IN))?;
    let json = render::json(&sources, &total)?;
    Ok((json, render::table(&sources, &total)))
}

/// The counts of every source of `dir`, and of all of them together, with the tool output
/// fields of `formats`, or its error.
fn count(
    dir: &Path,
    formats: Result<Formats, String>,
) -> io::Result<(Vec<(String, Counts)>, Counts)> {
    let formats = formats.map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    let listed = list(dir)?;
    let mut context = Context {
        formats,
        seen: Seen::default(),
    };
    let mut file = 0_usize;
    let mut sources = Vec::with_capacity(listed.len());
    for source in listed {
        let mut counts = Counts::default();
        for path in &source.files {
            let added = File::open(path).and_then(|opened| {
                counts.add_file(&mut BufReader::new(opened), file, &mut context)
            });
            in_source(&source.name, added)?;
            file = file.saturating_add(1);
        }
        sources.push((source.name, counts));
    }
    let mut total = Counts::default();
    for (_, counts) in &sources {
        total.merge(counts);
    }
    Ok((sources, total))
}

/// The near duplicates among the long strings of every source of `dir`, each source on its
/// own, and the total: the table or the JSON to print.
fn near_duplicates(dir: &Path, json: bool) -> io::Result<String> {
    let mut sources = Vec::new();
    for source in list(dir)? {
        let mut finder = near::Finder::default();
        for path in &source.files {
            let added =
                File::open(path).and_then(|opened| finder.add_file(&mut BufReader::new(opened)));
            in_source(&source.name, added)?;
        }
        sources.push((source.name, finder.counts));
    }
    let mut total = near::Counts::default();
    for (_, counts) in &sources {
        total.merge(counts);
    }
    Ok(if json {
        near::render::json(&sources, &total)?
    } else {
        near::render::table(&sources, &total)
    })
}

/// The sources of `dir`; an error names `dir`.
fn list(dir: &Path) -> io::Result<Vec<sources::Source>> {
    sources::list(dir)
        .map_err(|err| io::Error::new(err.kind(), format!("{}: {err}", dir.display())))
}
