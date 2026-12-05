# 0008: Path filter for documentation-only changes

- Status: accepted; the README part of point 2 superseded by [0027](0027-readme-benchmark-block-from-checked-in-results.md)
- Date: 2026-12-04

## Context

The workflow runs the job `changes` first and skips the heavy jobs `static`, `cargo-test` and
`acceptance` when it reports `code=false`; the job `docs` and the gate job `tests` always run.
So far `scripts/ci.sh changes` always printed `code=true`: a pull request that only fixes a
typo in an ADR waited for clippy, the coverage run and the release build. The workflow cannot
be changed by agents, so the filter has to live behind `scripts/ci.sh changes`. Skipping a job
is only safe for files that nothing in those jobs reads.

## Decision

1. **`xtask changes [BASE]`** prints one line to standard output, `code=false` or `code=true`;
   the reason goes to standard error. `scripts/ci.sh changes [<base>]` builds `xtask` with its
   output on standard error and calls it, so the workflow can append standard output to
   `$GITHUB_OUTPUT` as it is. The subcommand only reports; the workflow decides which jobs run,
   and `scripts/ci.sh` stays the only list of checks (ADR 0007, point 3).
2. **Documentation** is `README.md` and `LICENSE-*` at the top of the repository and Markdown
   files (`*.md`) anywhere below `docs/`. No build reads them, and the checks that do (ADR
   numbers, EditorConfig, relative links) run in the `docs` job on every change. Everything
   else is code, also other files below `docs/` and Markdown elsewhere.
3. **What changed** is `git diff --name-only --no-renames <base>...HEAD`: the changes of the
   branch since it left the base, a renamed file at its old and its new path.
4. **In doubt every check runs** (`code=true`): without a base or with an empty one (a push to
   `main`), when git fails (an unknown base, no common commit), when nothing changed, and when
   `xtask` cannot be built.

Rejected: a path filter action from the marketplace (one more third-party action, and the logic
would live outside `scripts/ci.sh` and could not run locally); `paths-ignore` in the workflow
(the required gate job would be missing on documentation-only pull requests, so they could not
be merged, and agents cannot change the workflow anyway); `*.md` anywhere as documentation
(Markdown next to code may become input of a test or a build, as golden files or fixtures do).

## Consequences

- A pull request that only touches the README, the licenses or Markdown below `docs/` is green
  after the `docs` job, in a few minutes.
- A test, build or check of a heavy job that starts reading one of these files must either run
  in the `docs` job too or narrow `is_docs` in `xtask/src/changes.rs` in the same pull request.
- Merges into `main` always run every check: a push has no base.
