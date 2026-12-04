//! Reading the repository for the checks: the files git tracks, their content, and git itself.

use std::fs;
use std::io::{self, Write as _};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;

/// The regular files git tracks below `root` that match `pathspec` (all of them when it is
/// empty), relative to `root` with `/`. A tracked file that is missing, a directory (a
/// submodule) or a symlink is left out.
pub fn tracked_files(root: &Path, pathspec: &[&str]) -> Result<Vec<String>, String> {
    let args = [&["ls-files", "-z"][..], pathspec].concat();
    Ok(fields(&git(root, &args, &[])?)?
        .into_iter()
        .filter(|path| is_regular_file(&root.join(path)))
        .collect())
}

/// Reads the file `path` below `root`.
pub fn read(root: &Path, path: &str) -> Result<Vec<u8>, String> {
    fs::read(root.join(path)).map_err(|err| format!("cannot read {path}: {err}"))
}

/// Whether `path` is a regular file: not missing, not a directory (a submodule), not a symlink.
fn is_regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file())
}

/// The fields of the output of git with `-z`, separated by NUL bytes.
pub fn fields(output: &[u8]) -> Result<Vec<String>, String> {
    output
        .split(|byte| *byte == 0)
        .filter(|field| !field.is_empty())
        .map(|field| {
            String::from_utf8(field.to_vec()).map_err(|_| {
                let path = String::from_utf8_lossy(field);
                format!("{path}: the path is not UTF-8, rename it")
            })
        })
        .collect()
}

/// Runs git in `root` with `args` and `input` on its standard input. Gives its standard output,
/// or what went wrong.
pub fn git(root: &Path, args: &[&str], input: &[u8]) -> Result<Vec<u8>, String> {
    let command = format!("git {}", args.join(" "));
    let cannot_run = |err: io::Error| format!("cannot run {command}: {err}");
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(&cannot_run)?;
    let stdin = child.stdin.take();
    // Written by a thread of its own: git may fill the output pipe before it reads all input.
    let output = thread::scope(|scope| {
        scope.spawn(|| stdin.map(|mut stdin| stdin.write_all(input)));
        child.wait_with_output()
    });
    let output = output.map_err(cannot_run)?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    Err(format!("{command} failed: {}", stderr.trim_end()))
}
