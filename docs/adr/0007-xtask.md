# 0007: Repository checks in a Rust crate `xtask`

- Status: accepted
- Date: 2026-12-04

## Context

Besides building and testing the code, `scripts/ci.sh` checks the repository itself: no
local-only agent files tracked, test set lists, coverage exclusions, lint exceptions. More such
checks are planned (ADR numbers, EditorConfig, relative Markdown links, a path filter for the
`changes` job, release helpers). Written in Bash and awk, each one is code that no test runs
and no coverage gate sees; the lint exception count already needs a small lexer in awk
(ADR 0006). The usual alternative, Python scripts, adds a second language and toolchain to a
Rust-only project.

The first new check is for ADR numbers. Branches that are open at the same time easily take
the same next number, and each of them alone is green.

## Decision

1. **Crate `xtask`** in the workspace (the common "cargo xtask" pattern), a binary with one
   subcommand per check. It follows the same rules as the rest of the code: the lints of
   `[workspace.lints]`, unit and property tests, tests that run the built binary
   (`xtask/tests/cli.rs`), 100 % of lines under `scripts/ci.sh tests`.
2. **No dependencies**, standard library only, the command line parsed by hand. The `docs` job
   of CI has no Rust cache and builds `xtask` from scratch; without dependencies that takes
   seconds. A dependency for `xtask` needs an ADR that supersedes this point.
3. **`scripts/ci.sh` stays the only list of checks.** It calls each subcommand with
   `cargo run --locked --quiet -p xtask -- <command>`; `xtask` does not run other checks or
   decide which ones run. A subcommand prints a summary to standard output when the check
   passes, and what is wrong to standard error with exit status 1 when it fails; a wrong
   command line exits with status 2.
4. **Structure:** one module per subcommand. Its core works on values (file names, contents)
   and is tested directly; the subcommand's `run` reads the files, and `main.rs` reads the
   command line and prints.
5. **First subcommand `check-adr-numbers [DIR]`** (default `docs/adr`): red when two files
   named `NNNN-<title>.md` share the number `NNNN`, naming them and the next free number. CI
   checks a pull request merged with its base, so the branch that comes second turns red and
   renames its ADR: file name, title and every link to it. `ci.sh docs` also checks the check:
   two ADRs with the same number must be red.

Rejected: Python scripts (a second toolchain, decided against for this project); more Bash
and awk in `scripts/ci.sh` (untested, and harder to read the longer it gets); task runners
such as `just` or `cargo-make` (one more tool to install, and the checks would still have to
be written in something); `clap` for the command line (with `derive`, seventeen crates to
build in the uncached `docs` job, `syn` among them, for a handful of fixed subcommands); the
checks as subcommands of `bench` (`bench` is the measuring tool for users, not tooling for
this repository).

## Consequences

- `scripts/ci.sh docs` now needs a Rust toolchain and builds one crate; in CI, rustup
  installs the toolchain of `rust-toolchain.toml` first.
- New repository checks become subcommands of `xtask`, each with tests, and a call in
  `scripts/ci.sh`. Existing checks in Bash and awk may move there in their own items.
- `xtask` is never published and never part of agentar's binaries (`publish = false`).
