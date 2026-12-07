//! `bench`, the benchmark tool of agentar.
//!
//! Phase 0 measures whether a structure-aware packer for agent logs is worth building, see
//! `docs/adr/0001-measure-before-building.md`: `fetch` loads a test set, `inventory` and
//! `analyze` look at it, `run` measures the tools on it and `report` writes the report of a run.
//! `proto` is the field-stream prototype, which `run` also measures.

mod analyze;
mod fetch;
mod images;
mod inventory;
mod minhash;
mod proto;
mod report;
mod run;
mod sources;
mod table;
mod testset;

use std::process::ExitCode;

use clap::{Parser, Subcommand};

/// Benchmark tool for agentar: fetch public test sets, inspect them, run compressors and
/// report the results.
///
/// Output is numbers only (sizes, ratios, times, counts), never the content of a log line.
#[derive(Debug, Parser)]
#[command(name = "bench", version, arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
enum Command {
    /// Download a public test set and check every file against its checksum list
    ///
    /// Run from the repository root, in the benchmark image (scripts/bench-image.sh --fetch
    /// <TESTSET>) or with curl on PATH. Reads the list bench/testsets/<TESTSET>.csv and puts
    /// every file it names into testdata/<TESTSET>/, downloaded with curl. A file that is there
    /// already is only checked, never replaced; a download is kept only when its SHA-256 matches.
    ///
    /// The first run writes the SHA-256 of every file to bench/testsets/<TESTSET>.lock
    /// (`sha256sum` format); every later run checks against it. Missing or changed files and
    /// failed downloads are reported, and the command then fails.
    Fetch(fetch::Args),
    /// Count files, lines and bytes per source in a directory of logs
    ///
    /// Every subdirectory of DIR is one source, read recursively; files directly in DIR form
    /// the source ".". Symbolic links are not followed. A line ends with a newline byte, and a
    /// last line without one counts too. Line lengths are in bytes without the newline; the
    /// median and the 99th percentile use the nearest-rank method.
    ///
    /// Prints numbers and source names only, never file names or line content.
    Inventory(inventory::Args),
    /// Count where the bytes of the logs are: syntax, repeated strings, base64, tool outputs
    ///
    /// Sources and file order as in `inventory`. Every byte of every line lands in one class.
    /// Keys and syntax: keys, quotes, `{}[]:,`, whitespace and newlines. Of the values, the
    /// first class that fits wins: long strings (64 bytes or more between the quotes, as
    /// written) seen before in the same file, or in another file of the run; base64 (64
    /// characters or more, also after `data:...;base64,`); timestamps (ISO 8601 date and time,
    /// or a Unix time in s, ms, µs or ns as a number); UUIDs; tool outputs (values of the
    /// fields that --formats names for the format of the line); other values. Every byte of a
    /// line that is not JSON (or nested deeper than 128 levels) counts as lines not JSON.
    /// Base64 images (runs of 1000 or more base64 characters, under any key, that decode to the
    /// start of a PNG, JPEG, GIF or WebP file) are counted apart from the classes, with their
    /// bytes and share.
    ///
    /// With --near-duplicates it sorts the long strings of each source instead, each source on
    /// its own: exact duplicates of an earlier long string, near duplicates by the difference to
    /// the most similar earlier one (one minus the Jaccard similarity of their 8-byte shingles,
    /// found with MinHash): under 10 % or 10 to 30 %, and new ones. Every long string that is
    /// not an exact duplicate is compressed with zstd -19 alone, a near one also with the
    /// earlier string as prefix (its delta, if that is smaller).
    ///
    /// Prints numbers and source names only, never file names or line content.
    Analyze(analyze::Args),
    /// Run every compressor on a test set and measure size, time, memory and bit-exactness
    ///
    /// Run from the repository root, in the benchmark image (scripts/bench-image.sh --run
    /// <TESTSET>), where the tools are. First analyses the test set as `bench analyze` does. Measures every tool of the list on the files in
    /// testdata/<TESTSET>/, once as one tar archive (files in path order, fixed metadata) and
    /// once file by file, or in the one mode its entry names. Tools that train a dictionary
    /// train on 80 % of the files and are measured on the other 20 %, split by path with a
    /// fixed seed; the dictionary counts in the size. Every run records size, pack and unpack
    /// time, peak memory (GNU time), threads and, for tools that search, the time and the
    /// number of matches of a search on the packed output. It checks the SHA-256 of every file
    /// after unpacking, and whether a file that differs still holds the same JSON records; each
    /// tool gets the verdict yes, json-equal or no. A file that fails to pack or unpack on its
    /// own is counted as failed, and the other files are still measured. When the files hold
    /// base64 images (as in `analyze`), every tool is measured again on the files with every
    /// image emptied: its base64 characters left out, so `"data":"..."` becomes `"data":""`.
    ///
    /// Writes results/<DATE>-<TESTSET>/values.json and values.md and prints the Markdown table.
    /// Next to them it writes analysis.json and analysis.md, what `bench analyze --json` and
    /// `bench analyze` print for testdata/<TESTSET>/, and report.md, what `bench report` writes.
    /// Numbers, tool names and commands only, never file names or line content. Fails when a
    /// tool fails; the results are written then too.
    Run(run::Args),
    /// Write the report of one run: sizes, ratios against zstd, times, memory, bit-exactness
    ///
    /// Reads DIR/values.json, written by `bench run` (DIR is results/<DATE>-<TESTSET>/), and
    /// writes DIR/report.md: the machine (CPU, logical cores, memory), the tools with their
    /// versions, the test set and its split, one table per mode with size, ratio, bits per
    /// byte, the ratio against the baseline, pack and unpack time, peak memory and whether every file came back
    /// byte for byte, the share of base64 images in the files and in the baseline's output with
    /// every ratio with and without them, then training and search times. The baseline is the first tool of the list
    /// (zstd -19 --long=31), compared in the same mode on the same files; on the measure split
    /// it is the first tool with the same pack and unpack commands that trains nothing.
    ///
    /// `bench run` writes the same report at its end. Prints the report too. Every number is
    /// from values.json; numbers, tool names and versions only, never file names or line
    /// content. No rating, no go or no-go.
    ///
    /// With --readme FILE, it writes no report.md: it reads the values.json of the runs DIR...,
    /// groups them by test set, merges the runs of one test set, and replaces the benchmark
    /// block of FILE, the lines from <!-- bench:start --> to <!-- bench:end -->, with tables made
    /// from them, per test set in the order of its first run: as one tar and file by file with
    /// throughput, vs equally fast and tier, the archive scenario, the measure split with
    /// trained dictionaries and the search times, every prototype (`bench proto`) in bold.
    /// Above them, charts of the first test set: the packed size against the baseline as one
    /// tar and file by file, and the time and peak memory to pack it as one tar, each written as
    /// docs/img/bench-<chart>-light.svg and -dark.svg next to FILE, with the same numbers in
    /// their alternative texts. The block names the command, with the directories as given: run
    /// it from the directory of FILE, so that the links to the reports and charts work. Prints
    /// the block too.
    Report(report::Args),
    /// Split JSON lines into field streams and rebuild every file from them, bit for bit
    ///
    /// The field-stream prototype. Sources and file order as in `inventory`. Every line that is
    /// one JSON value is split into its skeleton (brackets, keys in their order, whitespace)
    /// and its values, which go to one stream per field path, as written: escapes, number
    /// formats and duplicate keys stay. A line that is not JSON, or would not come back byte
    /// for byte, is stored unchanged and counted as a fallback line. A UUID becomes 16 bytes and
    /// an RFC 3339 timestamp the difference to the one before in its path, in a code stream
    /// per path, only when the code gives the value back as written. Every file is then built
    /// again from the streams alone and checked against the BLAKE3 of the original; stream
    /// sizes count one newline per record. Nothing is compressed.
    ///
    /// Prints numbers and source names only, never file names or line content. Fails when a
    /// file does not come back byte for byte.
    ///
    /// `bench proto pack`, `unpack` and `train` are the prototypes as packers, which
    /// `bench run` measures (bench/tools.json): every stream compressed with zstd -19 on its
    /// own, with or without a dictionary; prototype A keeps a long string close to an earlier
    /// one as a delta against it.
    Proto(proto::Args),
}

impl Command {
    /// The name of the subcommand as typed on the command line.
    fn name(&self) -> &'static str {
        match self {
            Self::Fetch(_) => "fetch",
            Self::Inventory(_) => "inventory",
            Self::Analyze(_) => "analyze",
            Self::Run(_) => "run",
            Self::Report(_) => "report",
            Self::Proto(_) => "proto",
        }
    }
}

fn main() -> ExitCode {
    let command = Cli::parse().command;
    let result = match &command {
        Command::Fetch(args) => fetch::run(args),
        Command::Inventory(args) => inventory::run(args).map_err(|err| err.to_string()),
        Command::Analyze(args) => analyze::run(args).map_err(|err| err.to_string()),
        Command::Run(args) => run::run(args),
        Command::Report(args) => report::run(args),
        Command::Proto(args) => proto::run(args).map_err(|err| err.to_string()),
    };
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("bench {}: {err}", command.name());
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn command_definition_is_consistent() {
        Cli::command().debug_assert();
    }

    #[test]
    fn names_match_the_command_line() {
        for sub in Cli::command().get_subcommands() {
            let mut args = vec!["bench", sub.get_name()];
            // Only the required ones: an optional one may need an option too (report WHOLE).
            args.extend(
                sub.get_positionals()
                    .filter(|arg| arg.is_required_set())
                    .map(|_| "value"),
            );
            let parsed = Cli::try_parse_from(args).map(|cli| cli.command);
            assert_eq!(
                parsed.as_ref().map(Command::name).ok(),
                Some(sub.get_name())
            );
        }
    }
}
