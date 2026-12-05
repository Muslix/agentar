//! The two commands: reading files, printing numbers. Never prints text from the input.

use crate::measure;
use crate::model::Model;
use crate::safetensors::Tensors;
use crate::strings;
use crate::tokenizer::Tokenizer;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// The token every window starts from: `<|endoftext|>` in `SmolLM2`.
pub const START: u32 = 0;

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// A text file; bytes that are not UTF-8 become U+FFFD and then fail as JSON or tokens.
fn read_text(path: &Path) -> Result<String, String> {
    Ok(String::from_utf8_lossy(&read(path)?).into_owned())
}

/// Every `*.jsonl` below `dir`, in path order.
fn jsonl_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            jsonl_files(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "jsonl") {
            out.push(path);
        }
    }
    out.sort();
    Ok(())
}

/// `strings`: writes the text strings of every JSON lines file below `dir` to `out`.
///
/// # Errors
///
/// When a file cannot be read or written.
pub fn strings(dir: &Path, out: &Path, min: usize) -> Result<String, String> {
    let mut files = Vec::new();
    jsonl_files(dir, &mut files)?;
    let mut text = Vec::new();
    let mut count = 0_usize;
    for file in &files {
        count = count.saturating_add(strings::extract(&read(file)?, min, &mut text));
    }
    fs::write(out, &text).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(format!(
        "strings: files {}, strings {count}, bytes {}\n",
        files.len(),
        text.len()
    ))
}

/// What `bits` measures.
pub struct Bits<'a> {
    pub model: &'a Path,
    pub text: &'a Path,
    pub window: usize,
    pub windows: usize,
    pub threads: usize,
    pub selected: Option<&'a Path>,
}

/// `bits`: loads the model, codes the chosen windows of `text`; `measure` runs the coding and
/// returns its summary and the seconds it took.
///
/// # Errors
///
/// When a file cannot be read or written, or the model is not as expected.
pub fn bits(
    args: &Bits,
    timed: impl FnOnce(&Model, &[&[u32]], usize) -> (measure::Summary, f64),
) -> Result<String, String> {
    let file = |name: &str| args.model.join(name);
    let (vocab, merges) = (
        read_text(&file("vocab.json"))?,
        read_text(&file("merges.txt"))?,
    );
    let tokenizer = Tokenizer::new(&vocab, &merges)?;
    let tensors = Tensors::parse(read(&file("model.safetensors"))?)?;
    let (config, positions) = (
        read_text(&file("config.json"))?,
        args.window.saturating_add(1),
    );
    let model = Model::load(&config, &tensors, positions)?;
    drop(tensors);
    let text = read(args.text)?;
    let tokens = tokenizer.encode(&text);
    let back = tokenizer.decode(&tokens) == text;
    let windows = measure::windows(&tokens, args.window, args.windows);
    let selected: Vec<u8> = windows.iter().flat_map(|w| tokenizer.decode(w)).collect();
    if let Some(path) = args.selected {
        fs::write(path, &selected).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let (summary, seconds) = timed(&model, &windows, args.threads);
    let mut out = String::new();
    let parameters = model.parameters();
    let _ = writeln!(
        out,
        "model: parameters {parameters}, vocabulary {}, int8 weights",
        tokenizer.vocab_size()
    );
    let _ = writeln!(
        out,
        "text: bytes {}, tokens {}, bytes without a token {}, decodes back {back}",
        text.len(),
        tokens.len(),
        tokenizer.unknown(&text)
    );
    let _ = writeln!(
        out,
        "measured: windows {} of {} tokens, tokens {}, bytes {}",
        windows.len(),
        args.window,
        summary.tokens,
        selected.len()
    );
    let _ = writeln!(
        out,
        "bits: {:.0}, bits/byte {:.4}, bits/token {:.4}",
        summary.bits,
        summary.bits / count(selected.len()),
        summary.bits / count(summary.tokens)
    );
    let _ = writeln!(out, "digest: {:016x}", summary.digest);
    let _ = writeln!(
        out,
        "speed: threads {}, seconds {seconds:.1}, tokens/s {:.1}",
        args.threads,
        count(summary.tokens) / seconds.max(1e-9)
    );
    Ok(out)
}

/// A count as a float, for the printed ratios only.
fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX)).max(1.0)
}
