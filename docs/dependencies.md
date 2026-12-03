# Third-party dependencies

Every direct dependency of the workspace: what it is for, where it comes from and its license.
Exact versions of all crates, transitive ones included, are pinned in `Cargo.lock`, and every
check in `scripts/ci.sh` runs with `--locked`.

Only permissive licenses compatible with "MIT OR Apache-2.0" are allowed: MIT, Apache-2.0,
BSD-2-Clause, BSD-3-Clause, ISC, Zlib and Unicode-3.0. This holds for transitive dependencies
too. Tools used only for measuring run in the benchmark Docker image and are never linked or
vendored.

| Crate | Used by | Purpose | License | Source |
| --- | --- | --- | --- | --- |
| `clap` 4.6 (feature `derive`) | `bench` | command line parsing, help texts and errors | MIT OR Apache-2.0 | <https://crates.io/crates/clap> |
| `serde` 1.0 (feature `derive`) | `bench` | derives serialization for the JSON output ([ADR 0003](adr/0003-bench-output-tables-and-json.md)) | MIT OR Apache-2.0 | <https://crates.io/crates/serde> |
| `serde_json` 1.0 | `bench` | writes the JSON output (`--json`), escapes names correctly | MIT OR Apache-2.0 | <https://crates.io/crates/serde_json> |

## Tools

Command line tools that `scripts/ci.sh` installs at a fixed version. They are run, never linked
into agentar.

| Tool | Used by | Purpose | License | Source |
| --- | --- | --- | --- | --- |
| `cargo-llvm-cov` 0.9.2 | `scripts/ci.sh tests` | line coverage and its 100 % gate ([ADR 0002](adr/0002-line-coverage-gate.md)) | Apache-2.0 OR MIT | <https://crates.io/crates/cargo-llvm-cov> |
