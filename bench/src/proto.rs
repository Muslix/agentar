//! `bench proto`: the field-stream prototype. Splits every line of JSON into its skeleton and
//! one stream of values per field path, builds every file again from the streams alone and
//! checks it against the BLAKE3 of the original. A line that is not JSON, or that would not
//! come back byte for byte, is stored unchanged and counted as fallback. Long strings are
//! stored once per source, shared by its lines and files; the value streams refer to them.
//! UUIDs become 16 bytes and timestamps of RFC 3339 the difference to the one before in their
//! path, each only when its code gives it back as written.

mod base64;
mod bytes;
mod codes;
mod json;
mod pack;
mod render;
mod store;
mod streams;
mod timestamp;
mod uuid;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use store::Store;
pub use streams::Counts;
use streams::Streams;

use crate::sources::{self, in_source};

/// Arguments of `bench proto`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
pub struct Args {
    #[command(subcommand)]
    step: Option<Step>,
    /// Directory of logs, one subdirectory per source
    #[arg(required = true)]
    dir: Option<PathBuf>,
    /// Print JSON instead of a Markdown table
    #[arg(long)]
    json: bool,
}

/// The prototype as a packer, for `bench run` (bench/tools.json).
#[derive(Debug, Clone, PartialEq, Eq, clap::Subcommand)]
enum Step {
    /// Pack one file or a tar archive: every stream compressed with zstd -19 on its own
    ///
    /// The members of a tar archive are split as one text, so value streams and long strings
    /// cover every file; tar headers and padding stay as they are. Base64 in long strings is
    /// stored as the bytes it decodes to when it encodes back to the same text. Packing
    /// unpacks again and compares; if the input does not come back byte for byte, it is packed
    /// unchanged. Not the archive format of agentar.
    Pack(Files),
    /// Unpack what `bench proto pack` packed, with the same dictionary
    Unpack(Files),
    /// Train a zstd dictionary of at most 110 KiB on the streams of sample files
    ///
    /// Every file in SAMPLES is split as `bench proto pack` splits its input; each of its
    /// streams is one sample. Writes an empty dictionary when zstd finds the samples too few or
    /// too small for one.
    Train(Train),
}

/// The files of `pack` and `unpack`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
struct Files {
    /// Dictionary written by `bench proto train`
    #[arg(long, value_name = "FILE")]
    dict: Option<PathBuf>,
    /// File to read
    input: PathBuf,
    /// File to write
    output: PathBuf,
}

/// The paths of `train`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
struct Train {
    /// Directory of sample files
    samples: PathBuf,
    /// Dictionary to write
    dict: PathBuf,
}

/// Runs a step of the packer, or splits and rebuilds every file in the directory and returns
/// the table or the JSON to print. Fails when a file cannot be read or does not come back byte
/// for byte.
pub fn run(args: &Args) -> io::Result<String> {
    if let Some(step) = &args.step {
        return run_step(step).map(|()| String::new());
    }
    let dir = args.dir.clone().unwrap_or_default();
    let sources = count(&dir)
        .map_err(|err| io::Error::new(err.kind(), format!("{}: {err}", dir.display())))?;
    let total = sum(&sources);
    check(&total)?;
    Ok(if args.json {
        render::json(&sources, &total)?
    } else {
        render::table(&sources, &total)
    })
}

/// The numbers of the prototype over every source in `dir`, for `bench run`.
pub fn totals(dir: &Path) -> io::Result<Counts> {
    count(dir).map(|sources| sum(&sources))
}

/// The sum of the numbers of every source.
fn sum(sources: &[(String, Counts)]) -> Counts {
    let mut total = Counts::default();
    for (_, counts) in sources {
        total.add(counts);
    }
    total
}

/// Packs, unpacks or trains, reading and writing the files the step names.
fn run_step(step: &Step) -> io::Result<()> {
    match step {
        Step::Pack(files) => convert(files, pack::pack),
        Step::Unpack(files) => convert(files, pack::unpack),
        Step::Train(train) => {
            let entries: io::Result<Vec<PathBuf>> = fs::read_dir(&train.samples)?
                .map(|entry| entry.map(|entry| entry.path()))
                .collect();
            let mut paths = entries?;
            paths.sort();
            let samples: Vec<Vec<u8>> = paths.iter().map(fs::read).collect::<io::Result<_>>()?;
            fs::write(&train.dict, pack::train(&samples))
        }
    }
}

/// Writes `output` from `input` and the dictionary through `step`.
fn convert(files: &Files, step: fn(&[u8], &[u8]) -> io::Result<Vec<u8>>) -> io::Result<()> {
    let dict = files
        .dict
        .as_ref()
        .map_or_else(|| Ok(Vec::new()), fs::read)?;
    let output = step(&fs::read(&files.input)?, &dict)?;
    fs::write(&files.output, output)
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
