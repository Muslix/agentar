//! `release-version` and `release-notes`: the next version and the release notes, from the
//! Conventional Commits since the last release.
//!
//! A release is a tag `vX.Y.Z`; pre-releases such as `v1.2.0-rc.1` are not. Merge commits do not
//! count, the commits they bring in do. Both commands only print: tags, releases and version
//! numbers are set by a person. See `docs/adr/0009-release-helpers-from-conventional-commits.md`.

mod commit;

use std::borrow::Cow;
use std::fmt;
use std::iter;
use std::path::Path;

use crate::repo;
use commit::Change;

/// The version proposed while no release is tagged.
const FIRST: Version = Version {
    major: 0,
    minor: 1,
    patch: 0,
};

/// The headings of the release notes in their order, after "Breaking changes", each with the
/// type of the changes it holds. Changes of any other type or none come last.
const GROUPS: [(&str, &str); 9] = [
    ("feat", "Features"),
    ("fix", "Fixes"),
    ("perf", "Performance"),
    ("refactor", "Refactoring"),
    ("docs", "Documentation"),
    ("test", "Tests"),
    ("build", "Build"),
    ("ci", "CI"),
    ("chore", "Chores"),
];
const BREAKING: &str = "Breaking changes";
const OTHER: &str = "Other changes";

/// A version `X.Y.Z`, ordered by its numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
}

impl Version {
    /// Reads `X.Y.Z` or `vX.Y.Z`, each part decimal digits.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.strip_prefix('v').unwrap_or(text);
        let mut parts = text.split('.').map(number);
        let version = Self {
            major: parts.next()??,
            minor: parts.next()??,
            patch: parts.next()??,
        };
        parts.next().is_none().then_some(version)
    }

    /// The version after this one for a change of `level`. Before 1.0.0 a breaking change
    /// raises the minor number only. `None` when the number would overflow.
    fn next(self, level: Level) -> Option<Self> {
        let Self {
            major,
            minor,
            patch,
        } = self;
        Some(match level {
            Level::Major if major > 0 => Self {
                major: major.checked_add(1)?,
                minor: 0,
                patch: 0,
            },
            Level::Major | Level::Minor => Self {
                major,
                minor: minor.checked_add(1)?,
                patch: 0,
            },
            Level::Patch => Self {
                major,
                minor,
                patch: patch.checked_add(1)?,
            },
        })
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// A part of a version: decimal digits only (`str::parse` would also take a leading `+`).
fn number(part: &str) -> Option<u64> {
    if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    part.parse().ok()
}

/// How far a change moves the version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Level {
    Patch,
    Minor,
    Major,
}

/// A breaking change is major, a `feat` minor, anything else (`fix`, `docs`, no type, …) patch.
fn level(change: &Change) -> Level {
    if change.breaking {
        Level::Major
    } else if change.kind == "feat" {
        Level::Minor
    } else {
        Level::Patch
    }
}

/// The releases among `tags`: each tag `vX.Y.Z` with its version.
fn releases(tags: &[String]) -> impl Iterator<Item = (&str, Version)> {
    tags.iter()
        .filter(|tag| tag.starts_with('v'))
        .filter_map(|tag| Some((tag.as_str(), Version::parse(tag)?)))
}

/// The release that the notes of `version` start after: the highest of `tags` below it, `None`
/// when there is none. A release above `version` is an error.
fn previous(tags: &[String], version: Version) -> Result<Option<(&str, Version)>, String> {
    if let Some((tag, _)) = releases(tags).find(|(_, release)| *release > version) {
        return Err(format!(
            "{version} is below the release {tag}: give the version of a release tag or a \
             new one above the last release"
        ));
    }
    Ok(releases(tags)
        .filter(|(_, release)| *release < version)
        .max_by_key(|(_, release)| *release))
}

/// The changes in the commit `messages`, in their order.
fn all_changes(messages: &[String]) -> Vec<Change> {
    messages
        .iter()
        .flat_map(|message| commit::changes(message))
        .collect()
}

/// How many commits and changes, and how many of these break compatibility, are `feat`, are
/// `fix` or are something else.
fn summary(commits: usize, changes: &[Change]) -> String {
    let count = |is: fn(&Change) -> bool| changes.iter().filter(|c| is(c)).count();
    let breaking = count(|c| c.breaking);
    let feat = count(|c| !c.breaking && c.kind == "feat");
    let fix = count(|c| !c.breaking && c.kind == "fix");
    let other = count(|c| !c.breaking && c.kind != "feat" && c.kind != "fix");
    format!(
        "{commits} commit(s), {} change(s): {breaking} breaking, {feat} feat, {fix} fix, \
         {other} other",
        changes.len()
    )
}

/// The next version after the release `tag` at `current`, for the commit `messages` since,
/// and why in one line.
fn propose(tag: &str, current: Version, messages: &[String]) -> Result<(Version, String), String> {
    let changes = all_changes(messages);
    let Some(level) = changes.iter().map(level).max() else {
        return Err(format!("no changes since {tag}: nothing to release"));
    };
    let next = current
        .next(level)
        .ok_or_else(|| format!("{tag} cannot be raised: a number would overflow"))?;
    let step = match level {
        Level::Major if current.major == 0 => "minor (breaking before 1.0.0)",
        Level::Major => "major",
        Level::Minor => "minor",
        Level::Patch => "patch",
    };
    let summary = summary(messages.len(), &changes);
    Ok((next, format!("since {tag}: {summary}: {step}")))
}

/// The release notes for `changes`: a section `## <heading>` for each group that has changes,
/// one line `- [**<scope>:** ]<description>` for each change, in the order of the commits.
fn notes(changes: &[Change]) -> String {
    let group = |change: &Change| {
        if change.breaking {
            return BREAKING;
        }
        GROUPS
            .iter()
            .find(|(kind, _)| *kind == change.kind)
            .map_or(OTHER, |(_, heading)| *heading)
    };
    let headings = iter::once(BREAKING)
        .chain(GROUPS.iter().map(|(_, heading)| *heading))
        .chain(iter::once(OTHER));
    let sections: Vec<String> = headings
        .filter_map(|heading| {
            let entries: Vec<String> = changes
                .iter()
                .filter(|change| group(change) == heading)
                .map(entry)
                .collect();
            (!entries.is_empty()).then(|| format!("## {heading}\n\n{}\n", entries.join("\n")))
        })
        .collect();
    sections.join("\n")
}

/// One line of the release notes.
fn entry(change: &Change) -> String {
    match &change.scope {
        Some(scope) => format!("- **{scope}:** {}", change.description),
        None => format!("- {}", change.description),
    }
}

/// The tags of the repository in `root`: all of them, or those reachable from `commit`.
fn tags(root: &Path, commit: Option<&str>) -> Result<Vec<String>, String> {
    let mut args = vec!["tag", "--list"];
    if let Some(commit) = commit {
        args.extend(["--merged", commit]);
    }
    let output = repo::git(root, &args, &[])?;
    Ok(String::from_utf8_lossy(&output)
        .lines()
        .map(str::to_owned)
        .collect())
}

/// The messages of the commits after the tag `since` (all when `None`) up to `until`, oldest
/// first, without merge commits and blank messages.
fn messages(root: &Path, since: Option<&str>, until: &str) -> Result<Vec<String>, String> {
    let range = since.map_or_else(
        || until.to_owned(),
        |since| format!("refs/tags/{since}..{until}"),
    );
    let args = [
        "log",
        "--no-merges",
        "--reverse",
        "-z",
        "--format=%B",
        "--end-of-options",
        &range,
        "--",
    ];
    let output = repo::git(root, &args, &[])?;
    Ok(output
        .split(|byte| *byte == 0)
        .map(String::from_utf8_lossy)
        .filter(|message| !message.trim().is_empty())
        .map(Cow::into_owned)
        .collect())
}

/// `release-version`: the next version for the repository in `root` with a line feed, and why.
pub fn run_version(root: &Path) -> Result<(String, String), String> {
    let tags = tags(root, Some("HEAD"))?;
    let Some((tag, current)) = releases(&tags).max_by_key(|(_, version)| *version) else {
        return Ok((
            format!("{FIRST}\n"),
            format!("no release tag vX.Y.Z reachable from HEAD: the first version is {FIRST}"),
        ));
    };
    let messages = messages(root, Some(tag), "HEAD")?;
    let (next, reason) = propose(tag, current, &messages)?;
    Ok((format!("{next}\n"), reason))
}

/// `release-notes`: the release notes of `version` for the repository in `root`, and what they
/// cover. They start after the release before `version` (at the first commit without one) and
/// end at the tag `v<version>`, or at `HEAD` while it does not exist.
pub fn run_notes(root: &Path, version: Version) -> Result<(String, String), String> {
    let tag = format!("v{version}");
    let (until, end) = if tags(root, None)?.contains(&tag) {
        (format!("refs/tags/{tag}"), tag)
    } else {
        ("HEAD".to_owned(), "HEAD".to_owned())
    };
    let tags = tags(root, Some(&until))?;
    let since = previous(&tags, version)?.map(|(since, _)| since);
    let messages = messages(root, since, &until)?;
    let changes = all_changes(&messages);
    let range = format!("since {} up to {end}", since.unwrap_or("the first commit"));
    if changes.is_empty() {
        return Err(format!("no changes {range}: nothing to write"));
    }
    let summary = summary(messages.len(), &changes);
    Ok((notes(&changes), format!("{version}, {range}: {summary}")))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn version(major: u64, minor: u64, patch: u64) -> Version {
        Version {
            major,
            minor,
            patch,
        }
    }

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn a_version_is_three_numbers_with_an_optional_v() {
        assert_eq!(Version::parse("1.2.3"), Some(version(1, 2, 3)));
        assert_eq!(Version::parse("v0.10.0"), Some(version(0, 10, 0)));
        assert_eq!(
            Version::parse("18446744073709551615.0.0"),
            Some(version(u64::MAX, 0, 0))
        );
        for text in [
            "",
            "v",
            "1",
            "1.2",
            "1.2.3.4",
            "1.2.",
            ".1.2",
            "1..2",
            "1.2.x",
            "+1.2.3",
            "-1.2.3",
            "vv1.2.3",
            "V1.2.3",
            "1.2.3-rc.1",
            " 1.2.3",
            "18446744073709551616.0.0",
        ] {
            assert_eq!(Version::parse(text), None, "{text}");
        }
        assert_eq!(version(0, 10, 2).to_string(), "0.10.2");
    }

    #[test]
    fn releases_are_the_tags_v_x_y_z() {
        let tags = strings(&["0.9.0", "v0.1.0", "v1.0.0-rc.1", "v0.2.0", "latest", "vx"]);
        assert_eq!(
            releases(&tags).collect::<Vec<_>>(),
            [("v0.1.0", version(0, 1, 0)), ("v0.2.0", version(0, 2, 0))]
        );
    }

    #[test]
    fn the_notes_start_after_the_release_below() {
        let tags = strings(&["v0.1.0", "v0.10.0", "v0.2.0", "v1.0.0-rc.1"]);
        assert_eq!(
            previous(&tags, version(0, 10, 0)),
            Ok(Some(("v0.2.0", version(0, 2, 0))))
        );
        assert_eq!(
            previous(&tags, version(0, 11, 0)),
            Ok(Some(("v0.10.0", version(0, 10, 0))))
        );
        assert_eq!(previous(&tags[..1], version(0, 1, 0)), Ok(None));
        assert_eq!(previous(&[], version(0, 1, 0)), Ok(None));
        assert_eq!(
            previous(&tags, version(0, 3, 0)),
            Err(
                "0.3.0 is below the release v0.10.0: give the version of a release tag or a \
                 new one above the last release"
                    .to_owned()
            )
        );
    }

    #[test]
    fn a_breaking_change_is_major_from_1_0_0_on() {
        let messages = strings(&["fix: a", "feat!: b", "feat: c"]);
        assert_eq!(
            propose("v1.4.2", version(1, 4, 2), &messages),
            Ok((
                version(2, 0, 0),
                "since v1.4.2: 3 commit(s), 3 change(s): 1 breaking, 1 feat, 1 fix, 0 other: \
                 major"
                    .to_owned()
            ))
        );
        assert_eq!(
            propose("v0.4.2", version(0, 4, 2), &messages),
            Ok((
                version(0, 5, 0),
                "since v0.4.2: 3 commit(s), 3 change(s): 1 breaking, 1 feat, 1 fix, 0 other: \
                 minor (breaking before 1.0.0)"
                    .to_owned()
            ))
        );
    }

    #[test]
    fn a_feature_is_minor_anything_else_patch() {
        let messages = strings(&["docs: a", "LP-9: b\n\n* feat(x): c\n* fix: d\n", "chore: e"]);
        assert_eq!(
            propose("v0.4.2", version(0, 4, 2), &messages),
            Ok((
                version(0, 5, 0),
                "since v0.4.2: 3 commit(s), 4 change(s): 0 breaking, 1 feat, 1 fix, 2 other: \
                 minor"
                    .to_owned()
            ))
        );
        for message in ["fix: a", "docs: a", "Update the README"] {
            let (next, reason) = propose("v1.0.0", version(1, 0, 0), &strings(&[message])).unwrap();
            assert_eq!(next, version(1, 0, 1), "{message}");
            assert!(reason.ends_with(": patch"), "{reason}");
        }
    }

    #[test]
    fn nothing_to_release_and_overflow_are_errors() {
        assert_eq!(
            propose("v1.0.0", version(1, 0, 0), &[]),
            Err("no changes since v1.0.0: nothing to release".to_owned())
        );
        let max = u64::MAX;
        for (current, message) in [
            (version(max, 0, 0), "feat!: a"),
            (version(0, max, 0), "feat!: a"),
            (version(1, max, 0), "feat: a"),
            (version(1, 0, max), "fix: a"),
        ] {
            assert_eq!(
                propose("vX", current, &strings(&[message])),
                Err("vX cannot be raised: a number would overflow".to_owned()),
                "{current}"
            );
        }
    }

    #[test]
    fn the_notes_group_the_changes_by_kind() {
        let messages = strings(&[
            "fix(cli): exit status 2 for a wrong command line",
            "feat: release-version",
            "LP-23: Release helpers (#17)\n\n\
             * docs: ADR 0009\n\n* feat(xtask)!: rename a command\n\n* test: fixture repository\n",
            "Update the README",
            "style: format",
            "feat: release-notes",
            "perf: faster\n\nBREAKING CHANGE: needs more memory",
            "refactor: a",
            "build: b",
            "ci: c",
            "chore: d",
            "perf: e",
        ]);
        assert_eq!(
            notes(&all_changes(&messages)),
            "## Breaking changes\n\n\
             - **xtask:** rename a command\n\
             - faster\n\
             \n## Features\n\n\
             - release-version\n\
             - release-notes\n\
             \n## Fixes\n\n\
             - **cli:** exit status 2 for a wrong command line\n\
             \n## Performance\n\n- e\n\
             \n## Refactoring\n\n- a\n\
             \n## Documentation\n\n- ADR 0009\n\
             \n## Tests\n\n- fixture repository\n\
             \n## Build\n\n- b\n\
             \n## CI\n\n- c\n\
             \n## Chores\n\n- d\n\
             \n## Other changes\n\n\
             - Update the README\n\
             - format\n"
        );
        assert_eq!(
            notes(&all_changes(&strings(&["fix: a"]))),
            "## Fixes\n\n- a\n"
        );
        assert_eq!(notes(&[]), "");
    }

    #[test]
    fn the_summary_counts_commits_and_changes() {
        let messages = strings(&["LP-1: a\n\n* feat: b\n* feat!: c\n* fix: d\n", "", "e"]);
        assert_eq!(
            summary(messages.len(), &all_changes(&messages)),
            "3 commit(s), 4 change(s): 1 breaking, 1 feat, 1 fix, 1 other"
        );
    }

    proptest! {
        #[test]
        fn a_version_is_read_back(major in any::<u64>(), minor in any::<u64>(), patch in any::<u64>()) {
            let written = version(major, minor, patch);
            prop_assert_eq!(Version::parse(&written.to_string()), Some(written));
            prop_assert_eq!(Version::parse(&format!("v{written}")), Some(written));
        }

        #[test]
        fn the_next_version_is_higher(
            major in 0..4_u64,
            minor in any::<u64>(),
            patch in any::<u64>(),
            level in prop::sample::select(vec![Level::Patch, Level::Minor, Level::Major]),
        ) {
            let current = version(major, minor, patch);
            match current.next(level) {
                Some(next) => {
                    prop_assert!(next > current);
                    prop_assert_eq!(next.major == current.major, level != Level::Major || major == 0);
                }
                None => prop_assert!(minor == u64::MAX || patch == u64::MAX),
            }
        }
    }
}
