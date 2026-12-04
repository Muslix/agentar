//! The files of a test set on disk: checksums and downloads, the I/O edge of `fetch`.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use std::process::Command;

use sha2::{Digest, Sha256};

use super::list::Entry;

/// What [`ensure`] did with a file that is in place now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// It was there already, with the expected checksum.
    Present,
    /// It was missing and has been downloaded and checked.
    Fetched,
}

/// Makes sure `dir` holds the file of `entry` with its SHA-256. An existing file is only
/// checked and never replaced; a missing one is downloaded to `partial` first and moved into
/// place only when its checksum matches. `against` names where the expected checksum comes
/// from, for the error.
pub fn ensure(entry: &Entry, dir: &Path, partial: &Path, against: &str) -> io::Result<State> {
    let target = dir.join(&entry.path);
    match sha256_of(&target) {
        Ok(actual) if actual == entry.sha256 => Ok(State::Present),
        Ok(actual) => Err(io::Error::other(format!(
            "changed: SHA-256 {actual} differs from {against}, left as it is"
        ))),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            download(&entry.url, partial)?;
            let actual = sha256_of(partial)?;
            if actual != entry.sha256 {
                fs::remove_file(partial)?;
                return Err(io::Error::other(format!(
                    "download differs: SHA-256 {actual} differs from {against}, not kept"
                )));
            }
            fs::create_dir_all(target.parent().unwrap_or(dir))?;
            fs::rename(partial, &target)?;
            Ok(State::Fetched)
        }
        Err(err) => Err(err),
    }
}

/// The SHA-256 of a file as 64 lowercase hex digits, read in blocks.
pub fn sha256_of(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut block = vec![0; 1 << 16];
    loop {
        let read = file.read(&mut block)?;
        let Some(data) = block.get(..read).filter(|data| !data.is_empty()) else {
            break;
        };
        hasher.update(data);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// Downloads `url` to `to` with curl (ADR 0011): no `.curlrc`, HTTP and HTTPS only, redirects
/// followed, an HTTP error is a failure, transient errors are tried again.
fn download(url: &str, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to.parent().unwrap_or(Path::new(".")))?;
    let status = Command::new("curl")
        .args([
            "--disable",
            "--fail",
            "--silent",
            "--show-error",
            "--location",
        ])
        .args(["--proto", "=http,https", "--retry", "3", "--output"])
        .arg(to)
        .arg(url)
        .status();
    match status {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => {
            // curl may leave a partial file behind; the next run downloads it again anyway.
            let _ = fs::remove_file(to);
            Err(io::Error::other(format!(
                "download failed: curl ended with {status}"
            )))
        }
        Err(err) => Err(io::Error::new(
            err.kind(),
            format!("download failed: curl did not start: {err}"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_of_known_contents() {
        let dir = std::env::temp_dir().join(format!("agentar-store-{}", std::process::id()));
        fs::create_dir_all(&dir).expect("scratch directory");
        let empty = dir.join("empty");
        fs::write(&empty, b"").expect("empty file");
        let large = dir.join("large");
        fs::write(&large, vec![b'a'; 1_000_000]).expect("file larger than one block");
        assert_eq!(
            sha256_of(&empty).expect("readable"),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_of(&large).expect("readable"),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
        fs::remove_dir_all(&dir).expect("cleaned up");
    }
}
