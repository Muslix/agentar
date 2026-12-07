//! The store coder of `bench proto pack --store-coder bsc` (ADR 0042): the frames of the store
//! of prototype 1 go through the external tool bsc, the command line tool of libbsc that the
//! benchmark image builds for the bsc entry of `bench run`, with the same settings:
//! `bsc e IN OUT -b1024 -e2` to code, `bsc d IN OUT` to decode. A measuring aid, not a part of
//! agentar: it runs a process, the I/O edge of [`super::pack`], which only knows [`Coder`].
//! bsc reads and writes files, so each call writes two scratch files next to the output of
//! `bench proto` and removes them again. Without bsc on the PATH, or when bsc fails, packing or
//! unpacking fails with an error that says so.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::pack::Coder;

/// The tool, found on the PATH.
const TOOL: &str = "bsc";
/// The options of coding, those of the bsc entry of `bench run`: blocks of up to 1024 MB, so
/// the store of a test set is one block, and the stronger of the two entropy coders.
const OPTIONS: [&str; 2] = ["-b1024", "-e2"];

/// bsc, with its scratch files next to a file that `bench proto` writes.
pub struct Bsc {
    input: PathBuf,
    output: PathBuf,
}

impl Bsc {
    /// bsc with its scratch files next to `output`: `<output>.bsc-in` and `<output>.bsc-out`.
    pub fn next_to(output: &Path) -> Self {
        let scratch = |suffix: &str| {
            let mut name = OsString::from(output);
            name.push(suffix);
            PathBuf::from(name)
        };
        Self {
            input: scratch(".bsc-in"),
            output: scratch(".bsc-out"),
        }
    }

    /// `bytes` through `bsc <step> IN OUT <options>`; the scratch files are removed again,
    /// whether bsc ran or not.
    fn run(&self, step: &str, options: &[&str], bytes: &[u8]) -> io::Result<Vec<u8>> {
        fs::write(&self.input, bytes)?;
        let result = self
            .call(step, options)
            .and_then(|()| fs::read(&self.output));
        for path in [&self.input, &self.output] {
            // bsc writes no output when it cannot start or fails early: nothing to remove.
            fs::remove_file(path).ok();
        }
        result
    }

    /// Runs `bsc <step> IN OUT <options>`, its own messages to standard error; an error when
    /// it cannot start or does not succeed.
    fn call(&self, step: &str, options: &[&str]) -> io::Result<()> {
        let status = Command::new(TOOL)
            .arg(step)
            .arg(&self.input)
            .arg(&self.output)
            .args(options)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .status()
            .map_err(|err| not_started(&err))?;
        if status.success() {
            return Ok(());
        }
        Err(io::Error::other(format!("{TOOL} {step} failed: {status}")))
    }
}

/// The error of bsc that could not start, most often because it is not on the PATH.
fn not_started(err: &io::Error) -> io::Error {
    io::Error::new(
        err.kind(),
        format!(
            "cannot run {TOOL} ({err}): a store coded by bsc (--store-coder bsc) needs the tool \
             bsc on the PATH, as in the benchmark image"
        ),
    )
}

impl Coder for Bsc {
    fn encode(&self, bytes: &[u8]) -> io::Result<Vec<u8>> {
        self.run("e", &OPTIONS, bytes)
    }

    fn decode(&self, coded: &[u8]) -> io::Result<Vec<u8>> {
        self.run("d", &[], coded)
    }
}
