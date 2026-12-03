# 0006: Lint gate with fixed limits and a ratchet on exceptions

- Status: accepted
- Date: 2026-12-03

## Context

agentar's packer and unpacker will read untrusted input and must give every file back bit for
bit. A panic on a malformed line is a lost archive, a hidden clock read makes output
irreproducible, and long, deeply nested functions are where a byte goes missing. Clippy can
check all of this, but only if the lints are switched on everywhere, the limits are fixed, and
exceptions stay rare and visible.

Clippy checks that an `#[expect(…)]` has a reason (`allow_attributes_without_reason`) and is
still needed (`unfulfilled_lint_expectations`). It does not check how many there are. Without
a count, an exception costs one line, and over time the rules hold only where nobody needed an
exception.

## Decision

1. **Lints**, in `[workspace.lints]` of `Cargo.toml` (every crate has `[lints] workspace =
   true`) and `clippy.toml`, run by `scripts/ci.sh static` with `-D warnings`:

   | Concern | Lint and setting | Why this value |
   | --- | --- | --- |
   | Style, correctness, naming | `cargo fmt --check`; clippy groups `all` and `pedantic` at `deny` (priority -1); exceptions from pedantic only by name with a reason in `Cargo.toml`: `must_use_candidate` | pedantic catches casts, lossy conversions and missing docs of errors; the one exception is noise on every function that returns a value |
   | Complexity | `cognitive_complexity = "deny"`, `cognitive-complexity-threshold = 15` | 15 is the usual limit for cognitive complexity (SonarSource's default for it); clippy's default of 25 lets a function nest far before it is flagged |
   | Function length | `too_many_lines = "deny"`, `too-many-lines-threshold = 60` | a body of 60 lines fits on one screen; clippy's default is 100 |
   | Arguments | `too-many-arguments-threshold = 5` | more than five inputs is a missing struct; clippy's default is 7 |
   | Exceptions | only `#[expect(<lint>, reason = "…")]` on the item: `allow_attributes` and `allow_attributes_without_reason` at `deny`; no `#![allow]` or `#![expect]` for a crate or module (a check in `ci.sh`, clippy sees outer attributes only) | an exception sits next to the code it excuses, says why, and fails once it is no longer needed |
   | Dead exceptions | built in: an unfulfilled `#[expect]` raises `unfulfilled_lint_expectations` | an exception that is no longer needed is removed, not kept as slack |
   | Clock and environment | `disallowed-methods`: `SystemTime::now`, `Instant::now`, `std::env::var`, `std::env::var_os` | time and configuration are passed in, so the core stays reproducible; only the edge module of a binary reads them, one `#[expect]` per call |
   | Crash safety | `unsafe_code = "forbid"`; `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `arithmetic_side_effects` at `deny`; tests may unwrap, expect, panic and index (`allow-*-in-tests` in `clippy.toml`) | untrusted input must give an error, never a crash; a failure in a test is a failed test |

   The probes in `scripts/lint-probes/` show each rule catching its case
   (`check_lint_probes` in `scripts/ci.sh`).

2. **Ratchet on exceptions:** `scripts/ci.sh static` counts the lints named in `expect(…)`
   attributes outside test code, per lint (`#[expect(a, b, …)]` counts once for `a` and once
   for `b`; `expect` inside `cfg_attr` and in inner attributes `#![…]` counts too), and
   compares them with
   `scripts/lint-exceptions.txt` (`<lint> <count>` per line; a lint not listed allows none).
   One more than listed is red: fix the code instead. One less is red too, with the hint to
   lower the count in the same pull request. The list starts empty.
   - **Test code** is not counted, as clippy sees it: a file with `#![cfg(test)]` (every file
     under `<crate>/tests/` starts with it), and the item after a line `#[cfg(test)]` or
     `#[test]`. That item ends at the first line where the brackets it opened are closed
     again and that ends with `;`, `}` or `,` (a field, a variant or a match arm; not a `,` in
     a `where` clause), or at a bracket that closes more than the item opened. Test code has
     its own allowances, and an exception there never reaches a user.
   - An inner attribute that allows a lint (`#![allow(…)]`, also inside `cfg_attr` over
     several lines) is red as `allow:<lint>`, which the list cannot hold: clippy's
     `allow_attributes` checks outer attributes only.
   - The probes in `scripts/exception-probes/` hold each placement once, with the expected
     counts; `ci.sh` checks that they match, that one `#[expect]` more is red and that one less
     is red with the hint.
3. **Limits and counts are never raised to make a check pass.** A limit applies to every
   function: raising it for one raises it for all, silently, and every later function may grow
   up to the new value. An exception on the one function keeps the limit for the rest and is
   visible where it applies. The count makes every new exception a visible line in the diff of
   `scripts/lint-exceptions.txt`, reviewed with its reason. Lowering is forced so that the list
   never holds slack: an exception removed in one pull request cannot be taken by another one
   unnoticed. The one planned raise is `clippy::disallowed_methods`, one per read of the clock
   or the environment in the edge module of a binary, named in the pull request.

Rejected: a check in Rust that parses the sources with `syn` (exact on every placement, but it
needs a crate to run in; a task-runner crate is planned separately, and the count can move
there); counting test code too (it has its own allowances, and its exceptions would drown the
ones that matter); one total instead of a count per lint (a freed size exception would pay for
a new `unwrap`); raising a limit in `clippy.toml` for a single function (see 3).

## Consequences

- A pull request that adds an exception changes `scripts/lint-exceptions.txt` and says why;
  one that removes an exception lowers the count. `ci.sh static` lists the place of every
  exception when a count is exceeded.
- The count reads source text with a small lexer, not the syntax tree. The lexer knows
  strings, raw strings, char literals and comments, also over several lines, so brackets and
  attributes in them neither count nor move the end of a test item. The count relies on
  rustfmt putting `#[cfg(test)]` and `#[test]` on a line of their own (`cargo fmt --check`
  runs first). Where it errs:
  - **Counts more** (red, so visible in review): an `#[expect]` above `#[cfg(test)]` on a test
    item (put `#[cfg(test)]` first); a test item with generic parameters over several lines,
    because angle brackets are not counted and a line ending in `,` inside `<…>` ends the item
    early, so the rest of it is counted.
  - **Counts less** (an exception can pass unnoticed): no case is known for code that compiles
    and is formatted by rustfmt. The lexer is not a full Rust lexer: a literal it does not know
    could hide a bracket or open a string, and the end of a test item would move. Review has to
    catch that; a parser on the syntax tree would not have this gap (see the rejected
    alternative).
- New lints, limits or banned calls get a probe in `scripts/lint-probes/`; a new placement
  the count must know gets a case in `scripts/exception-probes/`.
