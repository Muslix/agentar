//! `check-adr-numbers`: every ADR has a number of its own.
//!
//! Branches that are open at the same time easily take the same next number, and each of them
//! alone is green. CI checks a pull request merged with its base, so the branch that comes
//! second turns red there and renames its ADR to the next free number.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

/// Where the ADRs are, relative to the repository root.
pub const DEFAULT_DIR: &str = "docs/adr";

/// The highest number an ADR file name can carry.
const MAX_NUMBER: u16 = 9999;

/// The number of an ADR file name: four digits, a hyphen, a title and `.md`, as in
/// `0002-line-coverage-gate.md`. Other names are not ADRs and give `None`.
pub fn number(name: &str) -> Option<u16> {
    let (digits, rest) = name.split_at_checked(4)?;
    let titled = rest
        .strip_prefix('-')
        .and_then(|title| title.strip_suffix(".md"))
        .is_some();
    if titled && digits.bytes().all(|byte| byte.is_ascii_digit()) {
        digits.parse().ok()
    } else {
        None
    }
}

/// Checks the file names of an ADR directory, `dir` only names it in the messages. Gives a
/// summary when every number is used once, else one line per number used twice or more, with
/// the names that use it, and the next free number to rename to.
pub fn check(dir: &str, names: &[String]) -> Result<String, String> {
    let mut by_number: BTreeMap<u16, Vec<&str>> = BTreeMap::new();
    for name in names {
        if let Some(number) = number(name) {
            by_number.entry(number).or_default().push(name);
        }
    }
    let mut report: Vec<String> = by_number
        .iter_mut()
        .filter(|(_, names)| names.len() > 1)
        .map(|(number, names)| {
            names.sort_unstable();
            format!("ADR number {number:04} is used by {}", names.join(", "))
        })
        .collect();
    if report.is_empty() {
        let files: usize = by_number.values().map(Vec::len).sum();
        return Ok(format!(
            "{files} numbered files in {dir}, each number used once"
        ));
    }
    let next = by_number
        .last_key_value()
        .and_then(|(highest, _)| highest.checked_add(1))
        .filter(|next| *next <= MAX_NUMBER);
    report.push(match next {
        Some(next) => format!(
            "rename the ADR of your branch to the next free number, {next:04}: \
             its file name, its title and every link to it"
        ),
        None => "rename the ADR of your branch to a free number: \
                 its file name, its title and every link to it"
            .to_owned(),
    });
    Err(report.join("\n"))
}

/// Reads the names in `dir` and checks them, see [`check`].
pub fn run(dir: &Path) -> Result<String, String> {
    let names = file_names(dir).map_err(|err| format!("cannot read {}: {err}", dir.display()))?;
    check(&dir.display().to_string(), &names)
}

/// The names of the entries in `dir`; a name that is not UTF-8 gets replacement characters.
fn file_names(dir: &Path) -> io::Result<Vec<String>> {
    fs::read_dir(dir)?
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
        .collect()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use proptest::sample::Index;

    use super::*;

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn numbers_come_from_adr_file_names_only() {
        assert_eq!(number("0002-line-coverage-gate.md"), Some(2));
        assert_eq!(number("0000-template.md"), Some(0));
        assert_eq!(number("9999-last.md"), Some(9999));
        assert_eq!(number("0001-.md"), Some(1));
        for other in [
            "README.md",
            "001-short.md",
            "00001-long.md",
            "0001_underscore.md",
            "0001.md",
            "0001-md",
            "0001-title.txt",
            "0001-title.md.orig",
            "0001-title.MD",
            "+001-plus.md",
            "00é1-accent.md",
            "",
        ] {
            assert_eq!(number(other), None, "{other}");
        }
    }

    #[test]
    fn distinct_numbers_pass() {
        let adrs = names(&["0000-template.md", "0001-a.md", "0002-b.md", "notes.txt"]);
        assert_eq!(
            check("docs/adr", &adrs),
            Ok("3 numbered files in docs/adr, each number used once".to_owned())
        );
        assert_eq!(
            check("empty", &[]),
            Ok("0 numbered files in empty, each number used once".to_owned())
        );
    }

    #[test]
    fn a_duplicate_number_is_found() {
        let adrs = names(&[
            "0003-xtask.md",
            "0001-a.md",
            "0003-bench-output.md",
            "0002-b.md",
            "0002-c.md",
            "0002-a.md",
            "003-not-an-adr.md",
        ]);
        assert_eq!(
            check("docs/adr", &adrs),
            Err(
                "ADR number 0002 is used by 0002-a.md, 0002-b.md, 0002-c.md\n\
                 ADR number 0003 is used by 0003-bench-output.md, 0003-xtask.md\n\
                 rename the ADR of your branch to the next free number, 0004: \
                 its file name, its title and every link to it"
                    .to_owned()
            )
        );
    }

    #[test]
    fn no_next_free_number_after_9999() {
        let adrs = names(&["9999-a.md", "9999-b.md"]);
        assert_eq!(
            check("docs/adr", &adrs),
            Err("ADR number 9999 is used by 9999-a.md, 9999-b.md\n\
                 rename the ADR of your branch to a free number: \
                 its file name, its title and every link to it"
                .to_owned())
        );
    }

    fn adr_names(numbers: &[u16]) -> Vec<String> {
        numbers
            .iter()
            .map(|number| format!("{number:04}-title.md"))
            .collect()
    }

    proptest! {
        #[test]
        fn any_set_of_distinct_numbers_passes(
            numbers in prop::collection::btree_set(0..=MAX_NUMBER, 0..30),
        ) {
            let numbers: Vec<u16> = numbers.into_iter().collect();
            let summary = check("dir", &adr_names(&numbers));
            let expected = format!("{} numbered files in dir, each number used once", numbers.len());
            prop_assert_eq!(summary, Ok(expected));
        }

        #[test]
        fn a_second_adr_with_a_taken_number_is_found(
            numbers in prop::collection::btree_set(0..MAX_NUMBER, 1..30),
            taken in any::<Index>(),
        ) {
            let numbers: Vec<u16> = numbers.into_iter().collect();
            let taken = *taken.get(&numbers);
            let mut adrs = adr_names(&numbers);
            adrs.push(format!("{taken:04}-other.md"));
            let next = numbers.last().and_then(|highest| highest.checked_add(1)).unwrap();
            let expected = format!(
                "ADR number {taken:04} is used by {taken:04}-other.md, {taken:04}-title.md\n\
                 rename the ADR of your branch to the next free number, {next:04}: \
                 its file name, its title and every link to it"
            );
            prop_assert_eq!(check("dir", &adrs), Err(expected));
        }
    }
}
