//! `bench`, the benchmark tool of agentar.
//!
//! Phase 0 measures whether a structure-aware packer for agent logs is worth building, see
//! `docs/adr/0001-measure-before-building.md`. `inventory` and the field-stream prototype
//! `proto` are implemented; the other subcommands are only a scaffold so far: each one has its
//! help text and exits with an error when run.

mod inventory;
mod proto;
mod sources;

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
    Fetch,
    /// Count files, lines and bytes per source in a directory of logs
    ///
    /// Every subdirectory of DIR is one source, read recursively; files directly in DIR form
    /// the source ".". Symbolic links are not followed. A line ends with a newline byte, and a
    /// last line without one counts too. Line lengths are in bytes without the newline; the
    /// median and the 99th percentile use the nearest-rank method.
    ///
    /// Prints numbers and source names only, never file names or line content.
    Inventory(inventory::Args),
    /// Analyse the structure of the logs: repeated keys and values, field types
    Analyze,
    /// Run every compressor on a test set and measure size, time, memory and bit-exactness
    Run,
    /// Write the report from the measurements
    Report,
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
    Proto(proto::Args),
}

impl Command {
    /// The name of the subcommand as typed on the command line.
    fn name(&self) -> &'static str {
        match self {
            Self::Fetch => "fetch",
            Self::Inventory(_) => "inventory",
            Self::Analyze => "analyze",
            Self::Run => "run",
            Self::Report => "report",
            Self::Proto(_) => "proto",
        }
    }
}

fn main() -> ExitCode {
    let command = Cli::parse().command;
    let result = match &command {
        Command::Inventory(args) => inventory::run(args),
        Command::Proto(args) => proto::run(args),
        _ => {
            eprintln!("bench {}: not implemented yet", command.name());
            return ExitCode::FAILURE;
        }
    };
    match result {
        Ok(report) => {
            print!("{report}");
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
            args.extend(sub.get_positionals().map(|_| "value"));
            let parsed = Cli::try_parse_from(args).map(|cli| cli.command);
            assert_eq!(
                parsed.as_ref().map(Command::name).ok(),
                Some(sub.get_name())
            );
        }
    }
}
