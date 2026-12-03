# 0004: Dependency gate with cargo-deny

- Status: accepted
- Date: 2026-12-03

## Context

agentar is licensed "MIT OR Apache-2.0" and should be usable in companies. Every crate that is
compiled into it, or with it for tests and builds, must be under a permissive license
compatible with that, and must not carry a known vulnerability. Until now this was a rule in
`docs/dependencies.md` that a reviewer had to check by hand, crate by crate, also for every
transitive dependency that an update pulls in. A second version of the same crate, a git
dependency or another registry would slip in the same way.

## Decision

1. **Gate:** `scripts/ci.sh static` runs `cargo deny --locked check` with `deny.toml` in the
   repository root. It is red when one of these fails:
   - **Licenses:** only MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib and
     Unicode-3.0. A crate with a choice (`MIT OR Unlicense`) passes when one option is in the
     list. Dev and build dependencies are checked too.
   - **Advisories** from the RustSec database: vulnerabilities, and also unmaintained and
     unsound crates anywhere in the tree; yanked versions.
   - **Bans:** one version per crate, no wildcard version requirements.
   - **Sources:** crates.io only, no git dependencies, no other registry.
2. **Exceptions** go into `deny.toml` with a reason next to them (`ignore` with `reason` for an
   advisory, `skip` for a duplicate version), in a pull request that says why.
3. **Tool:** cargo-deny, version pinned in `scripts/ci.sh` and installed with
   `cargo install --locked --version` when missing, as cargo-llvm-cov in ADR 0002.

Rejected: a hand-written license check over `cargo metadata` (SPDX expressions and license
files are easy to get wrong, and there would be no advisories); `cargo audit` (advisories
only); the GitHub action of cargo-deny (the workflow only calls `scripts/ci.sh`, and the check
must run the same way locally).

## Consequences

- A new dependency with another license, a git source or a second version of a crate is red
  in `ci.sh static` before review. `docs/dependencies.md` still names every direct dependency
  with its purpose.
- The advisory database is fetched from GitHub on every run, so `ci.sh static` needs network
  access. A new advisory can turn a branch red without a change in it; then update the crate,
  or ignore the advisory with a reason.
- The first run on a machine compiles cargo-deny (about three minutes). CI keeps it in the
  Rust cache.
