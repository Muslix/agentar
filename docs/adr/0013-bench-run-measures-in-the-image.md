# 0013: bench run measures in the benchmark image

- Status: accepted
- Date: 2026-12-04

## Context

`bench run` measures zstd and xz now, OpenZL, clp-s and the prototype later
([docs/measuring.md](../measuring.md)). Every number must be reproducible with one command, on
the tools of the benchmark image ([ADR 0010](0010-benchmark-image-with-pinned-tools.md)), and
must not depend on the shell, the tar program or the clock of the machine more than needed.
The image had no `bench` in it, and its build had no context.

## Decision

- **bench runs inside the image.** A build stage compiles it from the files git tracks, with
  the pinned Rust image of the same Debian release (same glibc) and `RUSTUP_TOOLCHAIN` set, so
  rust-toolchain.toml does not download another compiler. `scripts/bench-image.sh` sends the
  tracked files as build context; this replaces "the build needs no context" of ADR 0010.
  `--run <testset>` runs `bench run` in the image without network. Rejected: running the tools
  through `docker run` from the host (Docker's start-up would be in every time), and mounting
  a binary built on the host (its glibc may be newer than the image's).
- **Tools are a list in `bench/tools.json`**, each a shell command with its paths in
  environment variables, so later items add entries instead of code.
- **bench writes the tar archive itself** (ustar, fixed order and metadata) and reads it back
  to hash every file; tar programs differ in defaults and record padding.
- **Time is measured by bench, memory by GNU time.** bench reads the clock around each call
  (one exception for the clock in the edge module, [ADR 0006](0006-lint-gate.md)); GNU time
  `%M` gives the peak resident set without unsafe code. GNU time's own `%e` has only
  hundredths of a second, too coarse for one call per file.
- **The training split is by path**: ordered by SHA-256 of a fixed seed and the path, the
  first ⌈20 %⌉ are measured. It needs no random number generator and does not change when
  files are read in another order.

## Consequences

- A change to `bench` needs `scripts/bench-image.sh` again before a measurement; Docker's cache
  rebuilds only the `bench-build` stage, and only when the workspace manifests or a crate change.
- `scripts/ci.sh tests` checks `bench run` with the stand-ins of the image's tools (no Docker),
  and the calls of `scripts/bench-image.sh --run`; `scripts/ci.sh acceptance` runs the release
  build of `bench run` on the fixtures with the same stand-ins.
- A tool gets the original file in per-file mode. The image mounts `testdata/` read-only, and
  `bench run` checks every input again after the last tool, so a command that deletes or
  rewrites its input fails the run instead of spoiling the test set unnoticed.
- Times include starting GNU time and `sh`, about a millisecond per call; per-file numbers on
  many small files carry that overhead.
- `values.json` has a format number; LP-24 (`bench report`) and later tools read it.
