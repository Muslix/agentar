# agentar

Packs JSONL logs and transcripts of AI agents much smaller than zstd, lets you append new
lines and search the archive without unpacking it. Every file comes back bit for bit.

**Status: experimental.** Nothing to use yet. Phase 0 measures whether the idea is worth
building: against `zstd -19 --long`, zstd with a trained dictionary, `xz`, OpenZL and clp-s,
on public agent trajectories only. Why measuring comes first, and the thresholds for going on:
[ADR 0001](docs/adr/0001-measure-before-building.md).

## Development

Needs Rust stable (see `rust-toolchain.toml`) and a C linker (`cc`). `scripts/ci.sh` runs
every check that CI runs; `scripts/ci.sh static`, `tests` or `acceptance` runs one part.
`scripts/ci.sh static` runs clippy with the lints of `[workspace.lints]` in `Cargo.toml` and
the limits in `clippy.toml`: the pedantic group; outside tests no `unwrap`, `expect`, `panic`,
indexing or arithmetic that can overflow; small functions; clock and environment read only at
the edge. A lint exception is `#[expect(…, reason = "…")]` on an item, never `#[allow]` and
never for a whole crate or module. `scripts/lint-exceptions.txt` says how many such exceptions
each lint may have outside test code; one more or one less is red, so the counts only go down.
The probes in `scripts/lint-probes/` and `scripts/exception-probes/` show each rule catching
its case ([ADR 0006](docs/adr/0006-lint-gate.md)). `scripts/ci.sh static` also checks
licenses, advisories and sources of every dependency with cargo-deny and `deny.toml`
([ADR 0004](docs/adr/0004-dependency-gate-with-cargo-deny.md)).
`scripts/ci.sh tests` measures coverage with cargo-llvm-cov and fails unless every line runs in
a test; the report goes to `coverage/lcov.info`
([ADR 0002](docs/adr/0002-line-coverage-gate.md)). Both tools are installed at a fixed version
on first use. `scripts/ci.sh acceptance` runs the release build on the invented fixtures and
compares its output with the golden files in `bench/tests/golden/`
([ADR 0005](docs/adr/0005-property-tests-golden-files-and-acceptance.md)).
The benchmark tool: `cargo run -p bench -- --help`. `cargo run -p bench -- inventory <dir>`
counts files, lines, bytes and line lengths per source (one subdirectory each) as a Markdown
table, or as JSON with `--json`; it prints numbers and source names only
([ADR 0003](docs/adr/0003-bench-output-tables-and-json.md)).
`cargo run -p bench -- proto <dir>` runs the field-stream prototype: it splits every JSON line
into a skeleton and one stream of values per field path, builds every file again from the
streams and checks its BLAKE3; lines that are not JSON are stored unchanged and counted as
fallback lines ([ADR 0016](docs/adr/0016-field-streams-on-bytes.md)). A string value with at
least 64 bytes between its quotes is stored once per source, shared by all its lines and files,
and its value stream holds a reference; `dedup saved bytes` is what the value streams and the
store hold less than the value streams alone would, negative when long strings do not repeat
([ADR 0017](docs/adr/0017-long-strings-stored-once-per-source.md)). A UUID becomes its 16 bytes
and an RFC 3339 timestamp the difference to the timestamp before it in its path, in a code
stream per path, but only when the code gives the value back as written; `code saved bytes` is
what value and code streams hold less than the value streams would without codes
([ADR 0018](docs/adr/0018-uuids-and-timestamps-as-codes-checked-on-the-way-back.md)).
Checks of the repository itself are subcommands of the crate `xtask`, run by
`scripts/ci.sh docs`: `cargo run -p xtask -- help` lists them; `check-adr-numbers` fails when
two ADRs share a number ([ADR 0007](docs/adr/0007-xtask.md)); `check-editorconfig` fails when
a file that git tracks breaks `.editorconfig` (UTF-8, LF, final newline, trailing whitespace,
tabs in the indentation). Files marked `binary` in `.gitattributes` are skipped, and a file with
a NUL byte must be marked so. `check-links` fails when a relative link or image in a Markdown
file that git tracks leads to a path that does not exist; anchors are ignored, and links with a
scheme (`https:`, `mailto:`) or to an anchor only are neither checked nor fetched.
In CI, `scripts/ci.sh changes <base>` (`xtask changes`) prints `code=false` when only
`README.md`, `LICENSE-*` or Markdown below `docs/` changed since the base, and the workflow then
skips the jobs `static`, `cargo-test` and `acceptance`; without a base, or when in doubt, it
prints `code=true` ([ADR 0008](docs/adr/0008-path-filter-for-documentation-only-changes.md)).
For releases, `cargo run -p xtask -- release-version` proposes the next version from the
Conventional Commits since the last tag `vX.Y.Z` (breaking: major, before 1.0.0 minor; `feat`:
minor; anything else: patch), and `cargo run -p xtask -- release-notes <version>` prints the
release notes of that version as Markdown, grouped by kind. Squash merges count with the
commits listed in their body. Both only print; tags and releases are set by hand
([ADR 0009](docs/adr/0009-release-helpers-from-conventional-commits.md)).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this work, as defined in the Apache-2.0 license, shall be dual licensed as above, without
any additional terms or conditions.
