//! `preflate-container pack <IN> <OUT>`, `unpack <IN> <OUT>` and `--version`: the container of
//! preflate-rs as a command line tool for the benchmark image, which only measures with it
//! (ADR 0039). The container finds deflate streams, such as the zlib stream of a PNG, keeps
//! their data with the reconstruction information preflate needs to deflate them again byte
//! for byte, and compresses the rest with zstd; it codes the pixels of RGB and RGBA PNGs as
//! lossless WebP and JPEG files with Lepton. Packing unpacks again and compares.
//!
//! bench/Dockerfile builds this file as `container/src/main.rs` of preflate-rs, in place of its
//! empty one, with the Cargo.lock of preflate-rs at the pinned commit. Not part of the
//! workspace, never linked into agentar.

use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use std::process::ExitCode;

use preflate_container::{
    PreflateContainerConfig, PreflateContainerProcessor, ProcessBuffer, RecreateContainerProcessor,
};

/// The zstd level of the container: the default of `preflate_util`, the tool of preflate-rs.
const LEVEL: i32 = 9;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [step, input, output] if step == "pack" => pack(input, output),
        [step, input, output] if step == "unpack" => unpack(input, output),
        [flag] if flag == "--version" => {
            let commit = option_env!("PREFLATE_COMMIT").unwrap_or("unknown");
            println!("preflate-rs {} {commit}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        _ => Err("usage: preflate-container pack|unpack <IN> <OUT> | --version".to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("preflate-container: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Packs `input` into `output` with the default settings of the container.
fn pack(input: &str, output: &str) -> Result<(), String> {
    let config = PreflateContainerConfig::default();
    copy(
        &mut PreflateContainerProcessor::new(&config, LEVEL, false),
        input,
        output,
    )
}

/// Unpacks what [`pack`] wrote.
fn unpack(input: &str, output: &str) -> Result<(), String> {
    let config = PreflateContainerConfig::default();
    copy(
        &mut RecreateContainerProcessor::new(config.chunk_plain_text_limit),
        input,
        output,
    )
}

/// Runs `processor` from the file `input` to the file `output`.
fn copy(processor: &mut impl ProcessBuffer, input: &str, output: &str) -> Result<(), String> {
    let mut reader = BufReader::new(File::open(input).map_err(|err| err.to_string())?);
    let mut writer = BufWriter::new(File::create(output).map_err(|err| err.to_string())?);
    processor
        .copy_to_end(&mut reader, &mut writer)
        .map_err(|err| format!("{err:?}"))?;
    writer.flush().map_err(|err| err.to_string())
}
