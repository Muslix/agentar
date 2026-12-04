//! Walking a directory of logs: the I/O edge shared by `inventory` and `analyze`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Name of the source made of the files directly inside the scanned directory.
pub const ROOT: &str = ".";

/// One source of a log directory: its name and its regular files, sorted by path.
#[derive(Debug)]
pub struct Source {
    pub name: String,
    pub files: Vec<PathBuf>,
}

/// Lists every source in `dir`, sorted by name: each subdirectory is one source (read
/// recursively, empty ones included), files directly in `dir` form the source [`ROOT`].
/// Symbolic links and other special files are not followed and not listed. Files are sorted
/// by path, so every run reads them in the same order.
///
/// Errors name the source, never a file inside it.
pub fn list(dir: &Path) -> io::Result<Vec<Source>> {
    let mut root = Vec::new();
    let mut sources = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let mut files = Vec::new();
            in_source(&name, add_dir(&entry.path(), &mut files))?;
            files.sort();
            sources.push(Source { name, files });
        } else if kind.is_file() {
            root.push(entry.path());
        }
    }
    if !root.is_empty() {
        root.sort();
        sources.push(Source {
            name: ROOT.to_owned(),
            files: root,
        });
    }
    sources.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(sources)
}

/// Adds the path of every regular file below `dir` to `files`.
fn add_dir(dir: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            add_dir(&entry.path(), files)?;
        } else if kind.is_file() {
            files.push(entry.path());
        }
    }
    Ok(())
}

/// Names the source in an error, but not the file inside it that failed.
pub fn in_source<T>(name: &str, result: io::Result<T>) -> io::Result<T> {
    result.map_err(|err| io::Error::new(err.kind(), format!("source '{name}': {err}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_name_the_source_and_keep_the_kind() {
        assert_eq!(in_source("agent-a", Ok(7)).ok(), Some(7));
        let failed: io::Result<()> = Err(io::ErrorKind::PermissionDenied.into());
        let err = in_source("agent-a", failed).expect_err("the error stays");
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(err.to_string(), "source 'agent-a': permission denied");
    }
}
