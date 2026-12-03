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
