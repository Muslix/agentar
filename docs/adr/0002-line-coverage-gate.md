# 0002: Line coverage gate with cargo-llvm-cov

- Status: accepted
- Date: 2026-12-03

## Context

Until now `scripts/ci.sh tests` was green when every test passed, not when the tests ran the
code. A new function without a test or a forgotten error path went unnoticed. agentar's core
will be a tokenizer and codecs that must give every file back bit for bit; an untested path
there is a file that may not come back. A threshold below 100 % does not say which line may be
missing, and it drifts down with every change.

Stable Rust has source-based coverage (`-C instrument-coverage`) and reports lines, functions
and regions. Branch coverage and the `#[coverage(off)]` attribute are nightly only.

## Decision

1. **Gate:** `scripts/ci.sh tests` runs every test of the workspace (unit tests and the tests
   under `tests/` that run the built binary) under `cargo llvm-cov` and is red below 100 % of
   lines (`--fail-under-lines 100`). Files under `tests/`, `examples/` and `benches/` are not
   measured (default of cargo-llvm-cov); everything else is, unit test modules included.
2. **Report:** `coverage/lcov.info` (git-ignored), written before the gate decides, so CI
   uploads it even when red. The terminal shows coverage per file and the uncovered lines.
3. **Tool:** cargo-llvm-cov, version pinned in `scripts/ci.sh`. When it is missing or another
   version, `ci.sh` installs it with `cargo install --locked --version`: the same on every
   machine, built from the crates.io source with its own lockfile. The LLVM tools come from
   the `llvm-tools` component in `rust-toolchain.toml`.
4. **Exclusions** need a reason in the same line. Stable Rust cannot exclude a single line;
   code can only leave the coverage build through `cfg(coverage)` or `cfg!(coverage)` (and
   `coverage(off)` once it is stable). Every such line carries `// reason: <why>`;
   `scripts/ci.sh docs` fails otherwise. Whole files only with `--ignore-filename-regex` in
   `scripts/ci.sh`, reason in the same line. There are none.

Rejected: a threshold below 100 % (see context); branch coverage and `#[coverage(off)]` on a
nightly toolchain (a second, moving toolchain just for measuring; revisit when they are
stable); a gate on regions (every `?` and `&&` is a region, and stable Rust offers no way to
exclude one that cannot fail in practice); release binaries with checksums (one checksum per
platform to keep up to date); cargo-tarpaulin (Linux only, less exact than LLVM's
instrumentation).

## Consequences

- New code comes with tests in the same pull request; `scripts/ci.sh tests` lists the lines
  that no test runs.
- 100 % of lines is not 100 % of cases: property tests for round trips, golden files and
  fuzzing stay required.
- The first run on a machine without cargo-llvm-cov compiles it (about a minute). CI keeps it
  in the Rust cache.
- Coverage builds use their own subdirectory `llvm-cov-target` of the target directory, so
  dependencies are built a second time with instrumentation.
- `cargo test` stays available for quick local runs; only `scripts/ci.sh tests` is the gate.
