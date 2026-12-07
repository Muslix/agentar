//! `lm-spike`: measures how well a small language model predicts the text strings of agent
//! logs, and how fast. Prints numbers only.

use clap::{Parser, Subcommand};
use lm_spike::{cli, measure};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

#[derive(Parser)]
#[command(
    name = "lm-spike",
    about = "Prototype C feasibility spike: a small language model in integer arithmetic"
)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Write the string values (not keys) of at least <MIN> bytes of every *.jsonl below <DIR>
    /// to <OUT>, one per line
    Strings {
        dir: PathBuf,
        out: PathBuf,
        #[arg(long, default_value_t = 64)]
        min: usize,
    },
    /// Measure the bits per byte of <TEXT> under the model in <MODEL> (config.json, vocab.json,
    /// merges.txt, model.safetensors) and the tokens per second
    Bits {
        model: PathBuf,
        text: PathBuf,
        /// Tokens per window; every window starts from an empty context
        #[arg(long, default_value_t = 1024)]
        window: usize,
        /// Windows to measure, spread evenly over the text; 0 measures all
        #[arg(long, default_value_t = 0)]
        windows: usize,
        #[arg(long, default_value_t = 1)]
        threads: usize,
        /// Write the bytes of the measured windows here, to measure other tools on them
        #[arg(long)]
        selected: Option<PathBuf>,
    },
}

fn main() -> ExitCode {
    let result = match Args::parse().command {
        Command::Strings { dir, out, min } => cli::strings(&dir, &out, min),
        Command::Bits {
            model,
            text,
            window,
            windows,
            threads,
            selected,
        } => {
            let args = cli::Bits {
                model: &model,
                text: &text,
                window,
                windows,
                threads,
                selected: selected.as_deref(),
            };
            cli::bits(&args, |model, windows, threads| {
                #[expect(clippy::disallowed_methods, reason = "the edge times the measurement")]
                let started = Instant::now();
                let summary = measure::measure(model, windows, threads, cli::START);
                (summary, started.elapsed().as_secs_f64())
            })
        }
    };
    match result {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("lm-spike: {error}");
            ExitCode::FAILURE
        }
    }
}
