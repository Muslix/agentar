//! `check-editorconfig`: the files tracked by git keep to `.editorconfig` and `.gitattributes`.
//!
//! Each text file is checked for the properties `.editorconfig` sets for it:
//! `charset = utf-8` (valid UTF-8 without a byte order mark), `end_of_line = lf` (no carriage
//! return), `insert_final_newline = true` (a file that is not empty ends with a line feed),
//! `trim_trailing_whitespace = true` (no space or tab at the end of a line) and
//! `indent_style = space` (no tab in the indentation). Other properties and values are not
//! checked: `indent_size` is left to the formatters. Files that `.gitattributes` marks as not
//! text (`-text`, also through `binary`) are skipped, and a file with a NUL byte must be marked
//! so. Only the `.editorconfig` at the root is read, and it must say `root = true`. Nothing is
//! rewritten.

mod glob;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write as _};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;

use glob::Glob;

/// The repository root, as `scripts/ci.sh` runs from there.
pub const DEFAULT_DIR: &str = ".";

const EDITORCONFIG: &str = ".editorconfig";
const GITATTRIBUTES: &str = ".gitattributes";

/// What git's `check-attr` prints for the attribute `text` of a file marked `-text`.
const NOT_TEXT: &str = "unset";

const BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";

/// A parsed `.editorconfig`.
#[derive(Debug)]
pub struct Config {
    /// Whether the preamble says `root = true`.
    root: bool,
    /// The sections in file order: the glob and its properties, keys and values in lowercase.
    sections: Vec<(Glob, Vec<(String, String)>)>,
}

impl Config {
    pub fn parse(text: &str) -> Self {
        let mut config = Self {
            root: false,
            sections: Vec::new(),
        };
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with(['#', ';']) {
                continue;
            }
            if let Some(glob) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                config.sections.push((Glob::new(glob), Vec::new()));
            } else if let Some((key, value)) = line.split_once('=') {
                let (key, value) = (key.trim().to_lowercase(), value.trim().to_lowercase());
                match config.sections.last_mut() {
                    Some((_, properties)) => properties.push((key, value)),
                    None if key == "root" => config.root = value == "true",
                    None => {}
                }
            }
        }
        config
    }

    /// The properties for `path`, relative to the root with `/`: later sections win, and the
    /// value `unset` removes a property.
    pub fn properties(&self, path: &str) -> Properties {
        let mut properties = BTreeMap::new();
        for (glob, pairs) in &self.sections {
            if glob.matches(path) {
                properties.extend(pairs.iter().cloned());
            }
        }
        properties.retain(|_, value| value != "unset");
        Properties(properties)
    }
}

/// The properties that apply to one file.
#[derive(Debug, PartialEq, Eq)]
pub struct Properties(BTreeMap<String, String>);

impl Properties {
    fn is(&self, key: &str, value: &str) -> bool {
        self.0.get(key).is_some_and(|set| set == value)
    }
}

/// Checks the content of the text file `path` against its properties: one line per problem,
/// none when it keeps to them.
pub fn check_file(path: &str, data: &[u8], properties: &Properties) -> Vec<String> {
    if data.contains(&0) {
        return vec![format!(
            "{path}: has a NUL byte, mark it as binary in {GITATTRIBUTES}"
        )];
    }
    let mut report = Vec::new();
    if properties.is("charset", "utf-8") {
        if data.starts_with(BYTE_ORDER_MARK) {
            report.push(format!("{path}: starts with a byte order mark, remove it"));
        }
        if let Err(err) = std::str::from_utf8(data) {
            let line = line_of(data, err.valid_up_to());
            report.push(format!("{path}:{line}: not valid UTF-8"));
        }
    }
    if properties.is("end_of_line", "lf") {
        let first = data.iter().position(|byte| *byte == b'\r');
        report.extend(first.map(|offset| {
            let line = line_of(data, offset);
            format!("{path}:{line}: carriage return, end lines with LF only")
        }));
    }
    if properties.is("insert_final_newline", "true") && data.last().is_some_and(|b| *b != b'\n') {
        report.push(format!("{path}: no line feed at the end of the file"));
    }
    report.extend(check_lines(path, data, properties));
    report
}

/// The checks of each line: trailing whitespace and tabs in the indentation.
fn check_lines(path: &str, data: &[u8], properties: &Properties) -> Vec<String> {
    let trim = properties.is("trim_trailing_whitespace", "true");
    let spaces = properties.is("indent_style", "space");
    let blank = |byte: &u8| matches!(byte, b' ' | b'\t');
    let mut report = Vec::new();
    for (number, line) in (1_usize..).zip(data.split(|byte| *byte == b'\n')) {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if trim && line.last().is_some_and(blank) {
            report.push(format!(
                "{path}:{number}: whitespace at the end of the line"
            ));
        }
        if spaces && line.iter().take_while(|b| blank(b)).any(|b| *b == b'\t') {
            report.push(format!(
                "{path}:{number}: tab in the indentation, indent with spaces"
            ));
        }
    }
    report
}

/// The number of the line, from 1, that holds the byte at `offset`.
fn line_of(data: &[u8], offset: usize) -> usize {
    let line_feeds = data.iter().take(offset).filter(|b| **b == b'\n').count();
    line_feeds.saturating_add(1)
}

/// Checks the files git tracks below `root`, see the module documentation. Gives a summary, or
/// one line per problem.
pub fn run(root: &Path) -> Result<String, String> {
    if !root.join(GITATTRIBUTES).is_file() {
        return Err(format!("{GITATTRIBUTES} is missing"));
    }
    // Bytes that are not UTF-8 become replacement characters here; the check of the file
    // itself reports them.
    let config = Config::parse(&String::from_utf8_lossy(&read(root, EDITORCONFIG)?));
    let files: Vec<String> = fields(&git(root, &["ls-files", "-z"], &[])?)?
        .into_iter()
        .filter(|path| is_regular_file(&root.join(path)))
        .collect();
    let binary = binary_files(root, &files)?;
    let mut report = Vec::new();
    if !config.root {
        report.push(format!(
            "{EDITORCONFIG}: 'root = true' is missing at the top"
        ));
    }
    let text: Vec<&String> = files
        .iter()
        .filter(|path| !binary.contains(*path))
        .collect();
    for path in &text {
        let data = read(root, path)?;
        report.extend(check_file(path, &data, &config.properties(path)));
    }
    if !report.is_empty() {
        return Err(report.join("\n"));
    }
    Ok(format!(
        "{} text files keep to {EDITORCONFIG} ({} binary skipped)",
        text.len(),
        binary.len()
    ))
}

/// Reads the file `path` below `root`.
fn read(root: &Path, path: &str) -> Result<Vec<u8>, String> {
    fs::read(root.join(path)).map_err(|err| format!("cannot read {path}: {err}"))
}

/// Whether `path` is a regular file: not missing, not a directory (a submodule), not a symlink.
fn is_regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file())
}

/// The `files` that `.gitattributes` marks as not text.
fn binary_files(root: &Path, files: &[String]) -> Result<BTreeSet<String>, String> {
    let input: Vec<u8> = files
        .iter()
        .flat_map(|path| path.bytes().chain([0]))
        .collect();
    let output = git(root, &["check-attr", "-z", "--stdin", "text"], &input)?;
    // Three fields per file: its path, the attribute and its value.
    Ok(fields(&output)?
        .chunks_exact(3)
        .filter_map(|file| match file {
            [path, _, value] if value == NOT_TEXT => Some(path.clone()),
            _ => None,
        })
        .collect())
}

/// The fields of the output of git with `-z`, separated by NUL bytes.
fn fields(output: &[u8]) -> Result<Vec<String>, String> {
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
fn git(root: &Path, args: &[&str], input: &[u8]) -> Result<Vec<u8>, String> {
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

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// The properties `.editorconfig` of this repository sets for code.
    fn all() -> Properties {
        Config::parse(
            "root = true\n[*]\ncharset = utf-8\nend_of_line = lf\ninsert_final_newline = true\n\
             trim_trailing_whitespace = true\nindent_style = space\n",
        )
        .properties("main.rs")
    }

    fn none() -> Properties {
        Properties(BTreeMap::new())
    }

    fn checked(data: &[u8]) -> Vec<String> {
        check_file("f.rs", data, &all())
    }

    #[test]
    fn the_preamble_sets_root() {
        assert!(Config::parse("root = true\n").root);
        assert!(Config::parse("  ROOT=True  \n[*]\n").root);
        assert!(!Config::parse("root = false\n").root);
        assert!(!Config::parse("").root);
        assert!(!Config::parse("[*]\nroot = true\n").root);
        assert!(!Config::parse("root = true\nroot = false\n").root);
        assert!(Config::parse("charset = utf-8\nroot = true\n").root);
    }

    #[test]
    fn later_sections_win_and_unset_removes() {
        let config = Config::parse(
            "# comment\n; comment\nroot = true\n\n[*]\nindent_style = space\n\
             trim_trailing_whitespace = true\nnot a property\n\n\
             [*.md]\ntrim_trailing_whitespace = false\n\n\
             [docs/*.md]\nIndent_Style = UNSET\n",
        );
        let pairs = |pairs: &[(&str, &str)]| {
            Properties(
                pairs
                    .iter()
                    .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
                    .collect(),
            )
        };
        assert_eq!(
            config.properties("src/main.rs"),
            pairs(&[
                ("indent_style", "space"),
                ("trim_trailing_whitespace", "true")
            ])
        );
        assert_eq!(
            config.properties("README.md"),
            pairs(&[
                ("indent_style", "space"),
                ("trim_trailing_whitespace", "false")
            ])
        );
        assert_eq!(
            config.properties("docs/a.md"),
            pairs(&[("trim_trailing_whitespace", "false")])
        );
        assert_eq!(Config::parse("").properties("a"), none());
    }

    #[test]
    fn a_clean_file_passes() {
        assert_eq!(checked(b""), Vec::<String>::new());
        assert_eq!(
            checked("fn main() {\n    println!(\"\u{e4}\");\n}\n\n".as_bytes()),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_byte_order_mark_is_found() {
        assert_eq!(
            checked(b"\xEF\xBB\xBFfn main() {}\n"),
            ["f.rs: starts with a byte order mark, remove it"]
        );
    }

    #[test]
    fn invalid_utf8_is_found_on_its_line() {
        assert_eq!(checked(b"a\nb\n\xC3(\n"), ["f.rs:3: not valid UTF-8"]);
    }

    #[test]
    fn a_carriage_return_is_found_once_on_its_first_line() {
        assert_eq!(
            checked(b"a\nb\r\nc\r\n"),
            ["f.rs:2: carriage return, end lines with LF only"]
        );
        assert_eq!(
            checked(b"a\rb\n"),
            ["f.rs:1: carriage return, end lines with LF only"]
        );
    }

    #[test]
    fn a_missing_final_line_feed_is_found() {
        assert_eq!(
            checked(b"a\nb"),
            ["f.rs: no line feed at the end of the file"]
        );
    }

    #[test]
    fn trailing_whitespace_is_found_on_each_line() {
        assert_eq!(
            checked(b"a \nb\n\t\nc \r\n"),
            [
                "f.rs:4: carriage return, end lines with LF only",
                "f.rs:1: whitespace at the end of the line",
                "f.rs:3: whitespace at the end of the line",
                "f.rs:3: tab in the indentation, indent with spaces",
                "f.rs:4: whitespace at the end of the line",
            ]
        );
    }

    #[test]
    fn a_tab_in_the_indentation_is_found() {
        assert_eq!(
            checked(b"fn f() {\n\tg();\n  \th();\n    let x =\t1;\n}\n"),
            [
                "f.rs:2: tab in the indentation, indent with spaces",
                "f.rs:3: tab in the indentation, indent with spaces",
            ]
        );
    }

    #[test]
    fn a_nul_byte_needs_the_binary_attribute() {
        assert_eq!(
            check_file("logo.png", b"\x89PNG\x00\r\n", &none()),
            ["logo.png: has a NUL byte, mark it as binary in .gitattributes"]
        );
    }

    #[test]
    fn only_the_properties_set_are_checked() {
        let all_problems = b"\xEF\xBB\xBF\xFF\r\n\tx \t";
        assert_eq!(check_file("f", all_problems, &none()), Vec::<String>::new());
        let other_values = Config::parse(
            "[*]\ncharset = latin1\nend_of_line = crlf\ninsert_final_newline = false\n\
             trim_trailing_whitespace = false\nindent_style = tab\n",
        )
        .properties("f");
        assert_eq!(
            check_file("f", all_problems, &other_values),
            Vec::<String>::new()
        );
        assert_eq!(checked(all_problems).len(), 6);
    }

    /// Lines without trailing whitespace, indented with spaces.
    fn clean_lines() -> impl Strategy<Value = Vec<String>> {
        prop::collection::vec(
            "( {0,8}[a-z();{}\u{e4}-]([a-z ();{}=\t\u{e4}-]{0,20}[a-z();])?)?",
            1..20,
        )
    }

    proptest! {
        #[test]
        fn clean_text_passes(lines in clean_lines()) {
            let text = lines.join("\n") + "\n";
            prop_assert_eq!(checked(text.as_bytes()), Vec::<String>::new());
        }

        #[test]
        fn a_tab_at_the_start_of_a_line_is_found_on_it(
            lines in clean_lines(),
            index in any::<prop::sample::Index>(),
        ) {
            let mut lines = lines;
            let at = index.index(lines.len());
            lines[at].insert(0, '\t');
            let text = lines.join("\n") + "\n";
            let report = checked(text.as_bytes());
            let line = at.saturating_add(1);
            // An otherwise empty line now ends with the tab, too.
            let tab = format!("f.rs:{line}: tab in the indentation, indent with spaces");
            prop_assert!(report.contains(&tab), "{report:?}");
            prop_assert!(report.len() <= 2, "{report:?}");
        }
    }
}
