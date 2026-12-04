//! `bench`, the benchmark tool of agentar.
//!
//! Phase 0 measures whether a structure-aware packer for agent logs is worth building, see
//! `docs/adr/0001-measure-before-building.md`. `fetch`, `inventory`, `analyze` and `run` are
//! implemented; `report` is only a scaffold so far: it has its help text and exits with an
//! error when run.

mod analyze;
mod fetch;
mod inventory;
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
#[command(name = "bench", arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
enum Command {
    /// Download a public test set and check every file against its checksum list
    ///
    /// Run from the repository root. Reads the list bench/testsets/<TESTSET>.csv and puts every
    /// file it names into testdata/<TESTSET>/, downloaded with curl. A file that is there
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
    ///
    /// Prints numbers and source names only, never file names or line content.
    Analyze(analyze::Args),
    /// Run every compressor on a test set and measure size, time, memory and bit-exactness
    ///
    /// Run from the repository root, in the benchmark image (scripts/bench-image.sh --run
    /// <TESTSET>), where the tools are. Measures every tool of the list on the files in
    /// testdata/<TESTSET>/, once as one tar archive (files in path order, fixed metadata) and
    /// once file by file, or in the one mode its entry names. Tools that train a dictionary
    /// train on 80 % of the files and are measured on the other 20 %, split by path with a
    /// fixed seed; the dictionary counts in the size. Every run records size, pack and unpack
    /// time, peak memory (GNU time), threads and, for tools that search, the time and the
    /// number of matches of a search on the packed output. It checks the SHA-256 of every file
    /// after unpacking, and whether a file that differs still holds the same JSON records; each
    /// tool gets the verdict yes, json-equal or no. A file that fails to pack or unpack on its
    /// own is counted as failed, and the other files are still measured.
    ///
    /// Writes results/<DATE>-<TESTSET>/values.json and values.md and prints the Markdown table.
    /// Numbers, tool names and commands only, never file names or line content. Fails when a
    /// tool fails; the results are written then too.
    Run(run::Args),
    /// Write the report from the measurements
    Report,
}

impl Command {
    /// The name of the subcommand as typed on the command line.
    fn name(&self) -> &'static str {
        match self {
            Self::Fetch(_) => "fetch",
            Self::Inventory(_) => "inventory",
            Self::Analyze(_) => "analyze",
            Self::Run(_) => "run",
            Self::Report => "report",
        }
    }
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Fetch(args) => match fetch::run(&args) {
            Ok(summary) => {
                print!("{summary}");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("bench fetch: {err}");
                ExitCode::FAILURE
            }
        },
        Command::Inventory(args) => match inventory::run(&args) {
            Ok(report) => {
                print!("{report}");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("bench inventory: {err}");
                ExitCode::FAILURE
            }
        },
        Command::Analyze(args) => match analyze::run(&args) {
            Ok(report) => {
                print!("{report}");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("bench analyze: {err}");
                ExitCode::FAILURE
            }
        },
        Command::Run(args) => match run::run(&args) {
            Ok(table) => {
                print!("{table}");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("bench run: {err}");
                ExitCode::FAILURE
            }
        },
        command @ Command::Report => {
            eprintln!("bench {}: not implemented yet", command.name());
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
            args.extend(sub.get_positionals().map(|_| "value"));
            let parsed = Cli::try_parse_from(args).map(|cli| cli.command);
            assert_eq!(
                parsed.as_ref().map(Command::name).ok(),
                Some(sub.get_name())
            );
        }
    }
}
