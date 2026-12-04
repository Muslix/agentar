//! `bench inventory`: files, lines, bytes and line lengths per source in a directory of logs.

mod count;
mod render;

use std::fs::File;
use std::io;
use std::path::PathBuf;

use count::Stats;

use crate::sources::{self, in_source};

/// Arguments of `bench inventory`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct Args {
    /// Directory of logs, one subdirectory per source
    dir: PathBuf,
    /// Print JSON instead of a Markdown table
    #[arg(long)]
    json: bool,
}

/// Counts the sources in the directory and returns the table or the JSON to print.
pub fn run(args: &Args) -> io::Result<String> {
    let listed = sources::list(&args.dir)
        .map_err(|err| io::Error::new(err.kind(), format!("{}: {err}", args.dir.display())))?;
    let mut sources = Vec::with_capacity(listed.len());
    for source in listed {
        let mut stats = Stats::default();
        for path in &source.files {
            let added = File::open(path).and_then(|mut file| stats.add_file(&mut file));
            in_source(&source.name, added)?;
        }
        sources.push((source.name, stats));
    }
    let mut total = Stats::default();
    for (_, stats) in &sources {
        total.merge(stats);
    }
    Ok(if args.json {
        render::json(&sources, &total)?
    } else {
        render::table(&sources, &total)
    })
}
