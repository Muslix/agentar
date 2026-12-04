//! `xtask`, the checks of the agentar repository itself, run by `scripts/ci.sh`, and its
//! release helpers.
//!
//! Standard library only, so the `docs` job of CI builds it in seconds without a cache, see
//! `docs/adr/0007-xtask.md`. Each subcommand is a module whose core works on values; this file
//! reads the command line, and the subcommand's `run` reads the files.

mod adr_numbers;
mod changes;
mod editorconfig;
mod links;
mod release;
mod repo;

use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use release::Version;

const HELP: &str = "\
Checks of the agentar repository itself, run by scripts/ci.sh, and release helpers.

Usage: xtask <COMMAND>

Commands:
  changes [BASE]            Print code=false when only documentation changed since BASE,
                            else code=true (always without BASE); the reason goes to stderr
  check-adr-numbers [DIR]   Fail when two ADRs in DIR share a number (default: docs/adr)
  check-editorconfig [DIR]  Fail when a file git tracks in DIR breaks .editorconfig
                            (default: the current directory)
  check-links [DIR]         Fail when a relative link in a Markdown file git tracks in DIR
                            leads nowhere (default: the current directory)
  release-notes VERSION     Print the release notes of VERSION (X.Y.Z), grouped by kind,
                            from the Conventional Commits since the release before it up to
                            the tag vVERSION, or up to HEAD while there is none
  release-version           Print the next version, from the Conventional Commits since the
                            last tag vX.Y.Z (0.1.0 without one); the reason goes to stderr
  help                      Print this help
";

/// Exit status for a wrong command line, the same as `bench` (clap) uses.
const USAGE_ERROR: u8 = 2;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Help,
    /// The base to compare with, `None` when none or an empty one is given.
    Changes(Option<String>),
    CheckAdrNumbers(PathBuf),
    CheckEditorconfig(PathBuf),
    CheckLinks(PathBuf),
    ReleaseNotes(Version),
    ReleaseVersion,
}

/// Reads the command line without the program name.
fn parse(args: &[OsString]) -> Result<Command, String> {
    let Some((name, rest)) = args.split_first() else {
        return Err("no command given".to_owned());
    };
    let command = match name.to_str() {
        Some("help" | "--help" | "-h") => rest.is_empty().then_some(Command::Help),
        Some("changes") => changes(rest),
        Some("check-adr-numbers") => {
            dir(rest, adr_numbers::DEFAULT_DIR).map(Command::CheckAdrNumbers)
        }
        Some("check-editorconfig") => {
            dir(rest, editorconfig::DEFAULT_DIR).map(Command::CheckEditorconfig)
        }
        Some("check-links") => dir(rest, links::DEFAULT_DIR).map(Command::CheckLinks),
        Some("release-notes") => return release_notes(rest),
        Some("release-version") => rest.is_empty().then_some(Command::ReleaseVersion),
        _ => return Err(format!("unknown command '{}'", name.to_string_lossy())),
    };
    command.ok_or_else(|| format!("too many arguments for '{}'", name.to_string_lossy()))
}

/// The optional directory argument of a check: `default` when none is given, `None` when there
/// are more arguments.
fn dir(rest: &[OsString], default: &str) -> Option<PathBuf> {
    match rest {
        [] => Some(PathBuf::from(default)),
        [dir] => Some(PathBuf::from(dir)),
        _ => None,
    }
}

/// `changes` with its optional base: no base when none or an empty one is given (the workflow
/// passes an empty one on a push), `None` when there are more arguments. A base that is not
/// UTF-8 gets replacement characters; git then fails, and every check runs.
fn changes(rest: &[OsString]) -> Option<Command> {
    match rest {
        [] => Some(Command::Changes(None)),
        [base] => {
            let base = base.to_string_lossy().into_owned();
            Some(Command::Changes((!base.is_empty()).then_some(base)))
        }
        _ => None,
    }
}

/// `release-notes` with its one argument, a version `X.Y.Z` or `vX.Y.Z`.
fn release_notes(rest: &[OsString]) -> Result<Command, String> {
    match rest {
        [] => Err("the version is missing for 'release-notes'".to_owned()),
        [version] => {
            let version = version.to_string_lossy();
            Version::parse(&version)
                .map(Command::ReleaseNotes)
                .ok_or_else(|| format!("'{version}' is not a version, write X.Y.Z or vX.Y.Z"))
        }
        _ => Err("too many arguments for 'release-notes'".to_owned()),
    }
}

/// Prints the outcome of a release helper: the result alone to standard output, so that a
/// script can take it as it is, and the reason to standard error; or, like [`finish`], what
/// went wrong with a failing exit status.
fn print_release(command: &str, outcome: Result<(String, String), String>) -> ExitCode {
    match outcome {
        Ok((output, reason)) => {
            eprintln!("xtask {command}: {reason}");
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(report) => finish(command, Err(report)),
    }
}

/// Prints the outcome of a check, each line prefixed with the command: the summary to standard
/// output, or what is wrong to standard error with a failing exit status.
fn finish(command: &str, outcome: Result<String, String>) -> ExitCode {
    match outcome {
        Ok(summary) => {
            println!("xtask {command}: {summary}");
            ExitCode::SUCCESS
        }
        Err(report) => {
            for line in report.lines() {
                eprintln!("xtask {command}: {line}");
            }
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    match parse(&args) {
        Ok(Command::Help) => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        Ok(Command::Changes(base)) => {
            let (code, reason) = changes::run(Path::new("."), base.as_deref());
            // Standard output is the line for $GITHUB_OUTPUT and nothing else.
            eprintln!("xtask changes: {reason}");
            println!("code={code}");
            ExitCode::SUCCESS
        }
        Ok(Command::CheckAdrNumbers(dir)) => finish("check-adr-numbers", adr_numbers::run(&dir)),
        Ok(Command::CheckEditorconfig(dir)) => {
            finish("check-editorconfig", editorconfig::run(&dir))
        }
        Ok(Command::CheckLinks(dir)) => finish("check-links", links::run(&dir)),
        Ok(Command::ReleaseNotes(version)) => {
            print_release("release-notes", release::run_notes(Path::new("."), version))
        }
        Ok(Command::ReleaseVersion) => {
            print_release("release-version", release::run_version(Path::new(".")))
        }
        Err(message) => {
            eprint!("xtask: {message}\n\n{HELP}");
            ExitCode::from(USAGE_ERROR)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(args: &[&str]) -> Result<Command, String> {
        parse(&args.iter().map(OsString::from).collect::<Vec<_>>())
    }

    #[test]
    fn help_has_three_spellings() {
        for spelling in ["help", "--help", "-h"] {
            assert_eq!(parsed(&[spelling]), Ok(Command::Help), "{spelling}");
        }
    }

    #[test]
    fn changes_takes_an_optional_base() {
        assert_eq!(parsed(&["changes"]), Ok(Command::Changes(None)));
        assert_eq!(parsed(&["changes", ""]), Ok(Command::Changes(None)));
        assert_eq!(
            parsed(&["changes", "origin/main"]),
            Ok(Command::Changes(Some("origin/main".to_owned())))
        );
    }

    #[test]
    fn check_adr_numbers_defaults_to_docs_adr() {
        assert_eq!(
            parsed(&["check-adr-numbers"]),
            Ok(Command::CheckAdrNumbers(PathBuf::from("docs/adr")))
        );
        assert_eq!(
            parsed(&["check-adr-numbers", "elsewhere"]),
            Ok(Command::CheckAdrNumbers(PathBuf::from("elsewhere")))
        );
    }

    #[test]
    fn check_editorconfig_defaults_to_the_current_directory() {
        assert_eq!(
            parsed(&["check-editorconfig"]),
            Ok(Command::CheckEditorconfig(PathBuf::from(".")))
        );
        assert_eq!(
            parsed(&["check-editorconfig", "repo"]),
            Ok(Command::CheckEditorconfig(PathBuf::from("repo")))
        );
    }

    #[test]
    fn check_links_defaults_to_the_current_directory() {
        assert_eq!(
            parsed(&["check-links"]),
            Ok(Command::CheckLinks(PathBuf::from(".")))
        );
        assert_eq!(
            parsed(&["check-links", "repo"]),
            Ok(Command::CheckLinks(PathBuf::from("repo")))
        );
    }

    #[test]
    fn release_notes_take_a_version() {
        for spelling in ["0.2.0", "v0.2.0"] {
            assert_eq!(
                parsed(&["release-notes", spelling]),
                Ok(Command::ReleaseNotes(Version::parse("0.2.0").unwrap())),
                "{spelling}"
            );
        }
        assert_eq!(
            parsed(&["release-notes"]),
            Err("the version is missing for 'release-notes'".to_owned())
        );
        assert_eq!(
            parsed(&["release-notes", "0.2"]),
            Err("'0.2' is not a version, write X.Y.Z or vX.Y.Z".to_owned())
        );
        assert_eq!(
            parsed(&["release-notes", "0.2.0", "0.3.0"]),
            Err("too many arguments for 'release-notes'".to_owned())
        );
    }

    #[test]
    fn release_version_takes_no_argument() {
        assert_eq!(parsed(&["release-version"]), Ok(Command::ReleaseVersion));
        assert_eq!(
            parsed(&["release-version", "minor"]),
            Err("too many arguments for 'release-version'".to_owned())
        );
    }

    #[test]
    fn wrong_command_lines_say_what_is_wrong() {
        assert_eq!(parsed(&[]), Err("no command given".to_owned()));
        assert_eq!(
            parsed(&["changes", "a", "b"]),
            Err("too many arguments for 'changes'".to_owned())
        );
        assert_eq!(
            parsed(&["check-adr-numbers", "a", "b"]),
            Err("too many arguments for 'check-adr-numbers'".to_owned())
        );
        assert_eq!(
            parsed(&["check-editorconfig", "a", "b"]),
            Err("too many arguments for 'check-editorconfig'".to_owned())
        );
        assert_eq!(
            parsed(&["check-links", "a", "b"]),
            Err("too many arguments for 'check-links'".to_owned())
        );
        assert_eq!(
            parsed(&["help", "me"]),
            Err("too many arguments for 'help'".to_owned())
        );
        assert_eq!(
            parsed(&["--help", "me"]),
            Err("too many arguments for '--help'".to_owned())
        );
        assert_eq!(
            parsed(&["check-spelling"]),
            Err("unknown command 'check-spelling'".to_owned())
        );
    }

    #[cfg(unix)]
    #[test]
    fn paths_need_not_be_utf8() {
        use std::os::unix::ffi::OsStringExt;

        let dir = OsString::from_vec(b"adr-\xff".to_vec());
        let args = [OsString::from("check-adr-numbers"), dir.clone()];
        assert_eq!(
            parse(&args),
            Ok(Command::CheckAdrNumbers(PathBuf::from(dir)))
        );
        let base = OsString::from_vec(b"origin/\xff".to_vec());
        assert_eq!(
            parse(&[OsString::from("changes"), base]),
            Ok(Command::Changes(Some("origin/\u{fffd}".to_owned())))
        );
        let unknown = OsString::from_vec(b"check-\xff".to_vec());
        assert_eq!(
            parse(&[unknown]),
            Err("unknown command 'check-\u{fffd}'".to_owned())
        );
    }
}
