//! `bench fetch`: downloads the files of a test set and checks them against its lock file.

mod list;
mod store;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use store::State;

/// Arguments of `bench fetch`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct Args {
    /// Name of the test set: the list bench/testsets/<TESTSET>.csv
    testset: String,
}

/// The paths of a test set, relative to the repository root.
struct Paths {
    list: PathBuf,
    lock: PathBuf,
    dir: PathBuf,
    partial: PathBuf,
}

impl Paths {
    fn of(name: &str) -> Result<Self, String> {
        check_name(name)?;
        Ok(Self {
            list: PathBuf::from(format!("bench/testsets/{name}.csv")),
            lock: PathBuf::from(format!("bench/testsets/{name}.lock")),
            dir: Path::new("testdata").join(name),
            partial: PathBuf::from(format!("testdata/{name}.partial")),
        })
    }
}

/// A test set name has only lowercase letters, digits and `-`, so it stays inside its
/// directories.
pub fn check_name(name: &str) -> Result<(), String> {
    let safe = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    if name.is_empty() || !name.bytes().all(safe) {
        return Err(format!(
            "test set name '{name}' must be lowercase letters, digits and '-'"
        ));
    }
    Ok(())
}

/// Fetches and checks every file of the test set, printing one line per downloaded file and
/// one per problem. Writes the lock file when there was none and every file is in place.
/// Returns the summary to print, or the error when any file is missing or wrong.
pub fn run(args: &Args) -> Result<String, String> {
    let paths = Paths::of(&args.testset)?;
    let entries =
        list::parse_list(&read(&paths.list)?).map_err(|err| in_file(&paths.list, &err))?;
    let lock = match fs::read_to_string(&paths.lock) {
        Ok(text) => Some(text),
        Err(err) if err.kind() == io::ErrorKind::NotFound => None,
        Err(err) => return Err(in_file(&paths.lock, &err.to_string())),
    };
    let against = match &lock {
        Some(text) => {
            let locked = list::parse_lock(text).map_err(|err| in_file(&paths.lock, &err))?;
            agree(&entries, &locked, &paths)?;
            paths.lock.display().to_string()
        }
        None => paths.list.display().to_string(),
    };
    let (mut present, mut fetched, mut failed) = (0_usize, 0_usize, 0_usize);
    for entry in &entries {
        match store::ensure(entry, &paths.dir, &paths.partial, &against) {
            Ok(State::Present) => present = present.saturating_add(1),
            Ok(State::Fetched) => {
                println!("fetched {}", entry.path);
                fetched = fetched.saturating_add(1);
            }
            Err(problem) => {
                eprintln!("bench fetch: {}: {problem}", entry.path);
                failed = failed.saturating_add(1);
            }
        }
    }
    let name = &args.testset;
    let total = entries.len();
    if failed > 0 {
        return Err(format!(
            "{name}: {failed} of {total} files missing or wrong"
        ));
    }
    let mut wrote = String::new();
    if lock.is_none() {
        fs::write(&paths.lock, list::render_lock(&entries))
            .map_err(|err| in_file(&paths.lock, &err.to_string()))?;
        wrote = format!("wrote {}\n", paths.lock.display());
    }
    Ok(format!(
        "{name}: {total} files in {} match {against} ({fetched} fetched, {present} present)\n{wrote}",
        paths.dir.display()
    ))
}

/// List and lock file must name the same files with the same checksums before anything is
/// downloaded: a file is never checked against two different values.
fn agree(
    entries: &[list::Entry],
    locked: &std::collections::BTreeMap<String, String>,
    paths: &Paths,
) -> Result<(), String> {
    let differ = list::differences(entries, locked);
    if differ.is_empty() {
        return Ok(());
    }
    for path in &differ {
        eprintln!("bench fetch: {path}: not the same in list and lock file");
    }
    Err(format!(
        "{} and {} disagree on {} files; fix the list or delete the lock file to write it again",
        paths.list.display(),
        paths.lock.display(),
        differ.len()
    ))
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|err| in_file(path, &err.to_string()))
}

fn in_file(path: &Path, err: &str) -> String {
    format!("{}: {err}", path.display())
}
