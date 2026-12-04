//! The changes a commit message lists, read as Conventional Commits.
//!
//! A commit whose subject is a Conventional Commits header (`feat(scope)!: description`) is one
//! change. Any other commit is read as a squash merge as GitHub writes it: the subject is the
//! title of the pull request, and the body lists the squashed commits as `* <header>`, each of
//! them a change. A commit that lists none is one change without a type, its subject the
//! description.

/// One change: the parts of its Conventional Commits header and whether it breaks
/// compatibility.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// The type in lower case (`feat`, `fix`, …), empty for a commit without one.
    pub kind: String,
    pub scope: Option<String>,
    pub description: String,
    /// Marked with `!` before the colon, or followed by a `BREAKING CHANGE:` footer.
    pub breaking: bool,
}

/// The changes of one commit message, see the module documentation. A blank message has none.
///
/// A `BREAKING CHANGE:` (or `BREAKING-CHANGE:`) line marks the change it follows: the commit
/// itself, or in a squash merge the listed commit above it. Above the first listed commit it
/// marks the pull request, which then is a change of its own.
pub fn changes(message: &str) -> Vec<Change> {
    let mut lines = message.trim_start().lines();
    let subject = lines.next().unwrap_or_default().trim();
    if let Some(change) = header(subject) {
        let breaking = change.breaking || lines.any(is_breaking_footer);
        return vec![Change { breaking, ..change }];
    }
    let mut listed: Vec<Change> = Vec::new();
    let mut breaking = false;
    for line in lines {
        if let Some(change) = line.strip_prefix("* ").and_then(header) {
            listed.push(change);
        } else if is_breaking_footer(line) {
            match listed.last_mut() {
                Some(change) => change.breaking = true,
                None => breaking = true,
            }
        }
    }
    if breaking || (listed.is_empty() && !subject.is_empty()) {
        let own = Change {
            kind: String::new(),
            scope: None,
            description: subject.to_owned(),
            breaking,
        };
        listed.insert(0, own);
    }
    listed
}

/// Reads a Conventional Commits header, `<type>[(<scope>)][!]: <description>`: the type is
/// ASCII letters (any case), the scope is not empty and has no parentheses, the description is
/// not empty.
fn header(line: &str) -> Option<Change> {
    let (head, description) = line.split_once(':')?;
    let description = description.trim();
    let (head, breaking) = match head.strip_suffix('!') {
        Some(head) => (head, true),
        None => (head, false),
    };
    let (kind, scope) = match head.split_once('(') {
        Some((kind, scope)) => (kind, Some(scope.strip_suffix(')')?)),
        None => (head, None),
    };
    let kind_ok = !kind.is_empty() && kind.bytes().all(|byte| byte.is_ascii_alphabetic());
    let scope_ok = scope.is_none_or(|scope| !scope.is_empty() && !scope.contains(['(', ')']));
    (kind_ok && scope_ok && !description.is_empty()).then(|| Change {
        kind: kind.to_ascii_lowercase(),
        scope: scope.map(str::to_owned),
        description: description.to_owned(),
        breaking,
    })
}

/// Whether `line` is a footer that marks a breaking change.
fn is_breaking_footer(line: &str) -> bool {
    line.starts_with("BREAKING CHANGE:") || line.starts_with("BREAKING-CHANGE:")
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn change(kind: &str, scope: Option<&str>, description: &str, breaking: bool) -> Change {
        Change {
            kind: kind.to_owned(),
            scope: scope.map(str::to_owned),
            description: description.to_owned(),
            breaking,
        }
    }

    #[test]
    fn a_header_has_a_type_an_optional_scope_and_a_description() {
        assert_eq!(
            changes("feat: release-version proposes the next version\n"),
            [change(
                "feat",
                None,
                "release-version proposes the next version",
                false
            )]
        );
        assert_eq!(
            changes("Fix(xtask):no space needed"),
            [change("fix", Some("xtask"), "no space needed", false)]
        );
        assert_eq!(
            changes("\n\n  docs:  trimmed  \n"),
            [change("docs", None, "trimmed", false)]
        );
    }

    #[test]
    fn a_bang_or_a_footer_marks_a_breaking_change() {
        assert_eq!(
            changes("feat!: drop the old format"),
            [change("feat", None, "drop the old format", true)]
        );
        assert_eq!(
            changes("refactor(cli)!: rename a flag"),
            [change("refactor", Some("cli"), "rename a flag", true)]
        );
        for footer in ["BREAKING CHANGE: gone", "BREAKING-CHANGE: gone"] {
            let message = format!("fix: change the output\n\nWhy.\n\n{footer}\n");
            assert_eq!(
                changes(&message),
                [change("fix", None, "change the output", true)],
                "{footer}"
            );
        }
        // Only at the start of a line, in upper case.
        assert_eq!(
            changes("fix: a\n\nno BREAKING CHANGE: here\nbreaking change: neither\n"),
            [change("fix", None, "a", false)]
        );
    }

    #[test]
    fn other_subjects_are_no_header() {
        for subject in [
            "LP-22: Path filter for the changes mode (#16)",
            "Merge branch 'main' into topic",
            "feat",
            "feat:",
            "feat:   ",
            ": no type",
            "feat (scope): space before the scope",
            "feat(): empty scope",
            "feat(a(b)): nested scope",
            "feat(open: no closing parenthesis",
            "feat(scope)x: text after the scope",
            "feat!!: two bangs",
            "fe4t: digit in the type",
        ] {
            assert_eq!(header(subject), None, "{subject}");
        }
    }

    #[test]
    fn a_commit_without_a_header_is_one_change_without_a_type() {
        assert_eq!(
            changes("Update the README\n\nMore text.\n* not a header\n"),
            [change("", None, "Update the README", false)]
        );
        assert_eq!(changes(""), []);
        assert_eq!(changes(" \n\n"), []);
    }

    #[test]
    fn a_squash_merge_lists_the_squashed_commits() {
        let message = "LP-30: bench inventory with real numbers per source (#8)\n\n\
            * build: serde and serde_json for the JSON output (LP-30)\n\n\
            * feat(bench): inventory counts files and lines (LP-30)\n\n\
            Every subdirectory is one source.\n\n\
            * LP-19: an older pull request (#3)\n\n\
            * test!: golden files (LP-30)\n\n\
            ---------\n\n\
            Co-authored-by: Someone <someone@example.invalid>\n";
        assert_eq!(
            changes(message),
            [
                change(
                    "build",
                    None,
                    "serde and serde_json for the JSON output (LP-30)",
                    false
                ),
                change(
                    "feat",
                    Some("bench"),
                    "inventory counts files and lines (LP-30)",
                    false
                ),
                change("test", None, "golden files (LP-30)", true),
            ]
        );
    }

    #[test]
    fn a_footer_in_a_squash_merge_marks_the_commit_above_it() {
        let message = "LP-40: new format\n\n\
            * feat: version 2 of the format\n\n\
            BREAKING CHANGE: version 1 is no longer read\n\n\
            * fix: a typo\n";
        assert_eq!(
            changes(message),
            [
                change("feat", None, "version 2 of the format", true),
                change("fix", None, "a typo", false),
            ]
        );
    }

    #[test]
    fn a_footer_above_the_listed_commits_marks_the_pull_request() {
        let message = "LP-41: new format\n\n\
            BREAKING CHANGE: version 1 is no longer read\n\n\
            * feat: version 2 of the format\n";
        assert_eq!(
            changes(message),
            [
                change("", None, "LP-41: new format", true),
                change("feat", None, "version 2 of the format", false),
            ]
        );
        assert_eq!(
            changes("Drop version 1\n\nBREAKING CHANGE: gone\n"),
            [change("", None, "Drop version 1", true)]
        );
    }

    proptest! {
        #[test]
        fn a_written_header_is_read_back(
            kind in "[A-Za-z]{1,8}",
            scope in prop::option::of("[a-z0-9_-]{1,8}"),
            breaking in any::<bool>(),
            description in "[A-Za-z0-9][A-Za-z0-9 ,.()-]{0,30}",
        ) {
            let scoped = scope.as_ref().map(|scope| format!("({scope})")).unwrap_or_default();
            let bang = if breaking { "!" } else { "" };
            let message = format!("{kind}{scoped}{bang}: {description}\n\nBody text.\n");
            prop_assert_eq!(
                changes(&message),
                [Change {
                    kind: kind.to_ascii_lowercase(),
                    scope,
                    description: description.trim().to_owned(),
                    breaking,
                }]
            );
        }
    }
}
