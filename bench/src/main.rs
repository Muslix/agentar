//! `bench`, the benchmark tool of agentar.
//!
//! Phase 0 measures whether a structure-aware packer for agent logs is worth building, see
//! `docs/adr/0001-measure-before-building.md`. The subcommands are only a scaffold so far:
//! each one has its help text and exits with an error when run.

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
enum Command {
    /// Download a public test set and check every file against its checksum list
    Fetch,
    /// Count files, lines and bytes per source in a directory of logs
    Inventory,
    /// Analyse the structure of the logs: repeated keys and values, field types
    Analyze,
    /// Run every compressor on a test set and measure size, time, memory and bit-exactness
    Run,
    /// Write the report from the measurements
    Report,
}

impl Command {
    /// The name of the subcommand as typed on the command line.
    fn name(self) -> &'static str {
        match self {
            Self::Fetch => "fetch",
            Self::Inventory => "inventory",
            Self::Analyze => "analyze",
            Self::Run => "run",
            Self::Report => "report",
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    eprintln!("bench {}: not implemented yet", cli.command.name());
    ExitCode::FAILURE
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
            let parsed = Cli::try_parse_from(["bench", sub.get_name()]).map(|cli| cli.command);
            assert_eq!(parsed.map(Command::name).ok(), Some(sub.get_name()));
        }
    }
}
