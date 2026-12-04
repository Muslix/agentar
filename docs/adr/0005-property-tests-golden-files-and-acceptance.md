# 0005: Property tests, golden files and the acceptance run

- Status: accepted
- Date: 2026-12-03

## Context

agentar has to give every file back bit for bit, and the archive format will be read by later
versions. Example-based unit tests check the cases someone thought of; line coverage
(ADR 0002) shows that code ran, not that it is right for every input. Two more kinds of tests
are needed before the first codec exists: tests that try many generated inputs for a round
trip, and tests that pin exact output bytes, so that any change to a format shows up in the
diff of a pull request. `scripts/ci.sh acceptance` was a placeholder; it should run the
program the way a user does.

## Decision

1. **Property tests with `proptest`** (dev-dependency, without default features: no forking,
   no timeouts, fewer crates). Every round trip gets one, in the test module next to the code:
   generate the input, go there and back, compare. The patterns are
   `inventory::count` (lines joined into a file come back from the count, at any read size)
   and `inventory::render` (source names and numbers come back from the JSON output).
   When proptest finds a failure, it writes the shrunk input to `proptest-regressions/`;
   commit that file with the fix, so the case runs first from then on.
2. **Golden files** in `bench/tests/golden/`: the exact standard output of one command on fixed
   input, compared byte for byte by `bench/tests/golden.rs`. A golden file is never edited by
   hand: when an output changes on purpose, the command in `golden.rs` writes it again and the
   pull request shows the diff. Later format bytes (archives) follow the same pattern.
3. **Acceptance:** `scripts/ci.sh acceptance` builds `bench` in release mode, runs it on the
   invented fixtures in `bench/fixtures/` and compares every output with the same golden files.
   It also checks itself: a golden file with one byte more must be red.

Rejected: `quickcheck` (less control over generators and shrinking than `proptest`); snapshot
crates such as `insta` or `trycmd` (another dependency and a review tool for three files);
expected output inline in the tests (no single source for the tests and the acceptance run,
and binary format bytes do not fit into a string).

## Consequences

- `proptest` and its dependencies (random number generators, `regex-syntax`) are in
  `Cargo.lock` as dev-dependencies; licenses are checked by cargo-deny (ADR 0004), see
  `docs/dependencies.md`.
- Every pull request that changes the output of `bench` also changes a golden file; the diff
  is the review.
- The acceptance run checks the release build, which the tests under coverage never run.
