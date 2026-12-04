# 0009: Release helpers from Conventional Commits

- Status: accepted
- Date: 2026-12-04

## Context

Commits follow Conventional Commits (`feat:`, `fix:`, `!` for a breaking change). Whoever cuts
a release has to pick the next version and write release notes; both follow from the commits
since the last release, and doing it by hand is slow and easy to get wrong. Pull requests are
merged by squash: the commit on `main` has the pull request title as its subject (`LP-23: …`,
not a Conventional Commits header), and its body lists the squashed commits as `* feat: …`, as
GitHub writes it. A tool that reads only subjects would see no types at all. Tags, releases and
version numbers stay with a person; a tool may only propose.

## Decision

1. **Two subcommands of `xtask`** (ADR 0007): `release-version` prints the next version, and
   `release-notes <version>` prints Markdown release notes. Standard output holds the result
   alone, so a script can take it as it is (`gh release create … --notes "$(…)"`); the reason
   goes to standard error. Neither sets a tag, creates a release or writes a changelog. They
   are helpers, not checks: `scripts/ci.sh` does not run them, only their tests.
2. **A release is a tag `vX.Y.Z`**; pre-releases such as `v1.2.0-rc.1` and other tags are not.
   The last release is the highest one reachable from `HEAD`. Merge commits do not count; the
   commits they bring in do.
3. **Changes of a commit:** a subject that is a Conventional Commits header is one change. Any
   other commit is read as a squash merge: each body line `* <header>` is one change. A commit
   with neither is one change without a type. `!` or a `BREAKING CHANGE:` footer makes a change
   breaking; in a squash merge the footer belongs to the listed commit above it.
4. **Next version:** a breaking change raises the major number, before 1.0.0 the minor number;
   a `feat` raises the minor number; anything else (`fix`, `docs`, no type, …) the patch
   number. Without a release the first version is 0.1.0; without a change since the last
   release there is nothing to propose, which is an error.
5. **Release notes** of a version cover the commits after the release below it, up to its tag
   `v<version>` or, while that does not exist yet, up to `HEAD`. A section per kind: breaking
   changes first, then features, fixes, performance, refactoring, documentation, tests, build,
   CI, chores and other changes; one line per change, in the order of the commits.

Rejected: shell scripts (untested, ADR 0007); notes from hand-written files per release (the
notes would not come from the commits, and nothing writes such files yet); reading subjects
only (every squash merge would count as an untyped change); `git describe` for the last
release (it takes the nearest tag, not the highest version, and its failure cannot be told
apart from "no tag"); third-party release tools (a dependency and a second configuration for
what a few hundred lines do).

## Consequences

- `cargo run -p xtask -- release-version` and `cargo run -p xtask -- release-notes <version>`
  work on every clone that has the tags; a shallow clone without tags proposes 0.1.0.
- The proposal is only as good as the commit types: a breaking change without `!` or a footer
  is counted as a feature or a patch. The person who tags checks the proposal.
- If the squash message format changes (for example to the pull request body), squash merges
  become untyped changes until the parser follows.
