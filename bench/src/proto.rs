//! `bench proto`: the field-stream prototype. Splits every line of JSON into its skeleton and
//! one stream of values per field path, builds every file again from the streams alone and
//! checks it against the BLAKE3 of the original. A line that is not JSON, or that would not
//! come back byte for byte, is stored unchanged and counted as fallback. Long strings are
//! stored once per source, shared by its lines and files; the value streams refer to them.
//! UUIDs become 16 bytes and timestamps of RFC 3339 the difference to the one before in their
//! path, each only when its code gives it back as written.

mod codes;
mod json;
mod render;
mod store;
mod streams;
mod timestamp;
mod uuid;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use store::Store;
use streams::{Counts, Streams};

use crate::sources::{self, in_source};

/// Arguments of `bench proto`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct Args {
    /// Directory of logs, one subdirectory per source
    dir: PathBuf,
    /// Print JSON instead of a Markdown table
    #[arg(long)]
    json: bool,
}

/// Splits and rebuilds every file in the directory and returns the table or the JSON to print.
/// Fails when a file cannot be read or does not come back byte for byte.
pub fn run(args: &Args) -> io::Result<String> {
    let sources = count(&args.dir)
        .map_err(|err| io::Error::new(err.kind(), format!("{}: {err}", args.dir.display())))?;
    let mut total = Counts::default();
    for (_, counts) in &sources {
        total.add(counts);
    }
    check(&total)?;
    Ok(if args.json {
        render::json(&sources, &total)?
    } else {
        render::table(&sources, &total)
    })
}

/// The counts of every source in `dir`. Each file is split and rebuilt on its own, with one
/// store of long strings for all files of its source.
fn count(dir: &Path) -> io::Result<Vec<(String, Counts)>> {
    let mut counted = Vec::new();
    for source in sources::list(dir)? {
        let mut store = Store::default();
        let mut counts = Counts::default();
        for path in &source.files {
            let file = in_source(&source.name, fs::read(path))?;
            counts.add(&Streams::split(&file, &mut store).counts(&store));
        }
        counts.add(&Counts::store(&store));
        counted.push((source.name, counts));
    }
    Ok(counted)
}

/// An error unless every file came back byte for byte.
fn check(total: &Counts) -> io::Result<()> {
    let wrong = total.files.saturating_sub(total.files_bit_exact);
    if wrong == 0 {
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "{wrong} of {} files did not come back byte for byte",
            total.files
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_does_not_come_back_is_an_error() {
        let mut total = Counts {
            files: 3,
            files_bit_exact: 3,
            ..Counts::default()
        };
        assert!(check(&total).is_ok());
        total.files_bit_exact = 1;
        let err = check(&total).expect_err("two files differ");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert_eq!(
            err.to_string(),
            "2 of 3 files did not come back byte for byte"
        );
    }
}
