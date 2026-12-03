//! Walking a directory of logs: the I/O edge of `inventory`.

use std::fs::{self, File};
use std::io;
use std::path::Path;

use super::count::Stats;

/// Name of the source made of the files directly inside the scanned directory.
pub const ROOT: &str = ".";

/// Counts every source in `dir`, sorted by name: each subdirectory is one source (read
/// recursively, empty ones included), files directly in `dir` form the source [`ROOT`].
/// Symbolic links and other special files are not followed and not counted.
///
/// Errors name the source, never a file inside it.
pub fn sources(dir: &Path) -> io::Result<Vec<(String, Stats)>> {
    let mut root = Stats::default();
    let mut sources = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let mut stats = Stats::default();
            in_source(&name, add_dir(&entry.path(), &mut stats))?;
            sources.push((name, stats));
        } else if kind.is_file() {
            in_source(ROOT, add_file(&entry.path(), &mut root))?;
        }
    }
    if root.files > 0 {
        sources.push((ROOT.to_owned(), root));
    }
    sources.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(sources)
}

/// Adds every regular file below `dir` to `stats`.
fn add_dir(dir: &Path, stats: &mut Stats) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            add_dir(&entry.path(), stats)?;
        } else if kind.is_file() {
            add_file(&entry.path(), stats)?;
        }
    }
    Ok(())
}

fn add_file(path: &Path, stats: &mut Stats) -> io::Result<()> {
    stats.add_file(&mut File::open(path)?)
}

/// Names the source in an error, but not the file inside it that failed.
fn in_source(name: &str, result: io::Result<()>) -> io::Result<()> {
    result.map_err(|err| io::Error::new(err.kind(), format!("source '{name}': {err}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_name_the_source_and_keep_the_kind() {
        assert!(in_source("agent-a", Ok(())).is_ok());
        let failed = Err(io::ErrorKind::PermissionDenied.into());
        let err = in_source("agent-a", failed).expect_err("the error stays");
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(err.to_string(), "source 'agent-a': permission denied");
    }
}
