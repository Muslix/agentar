# 0016: Fetch, analyse, measure and report in the image, with a fixed subset

- Status: accepted
- Date: 2026-12-04

## Context

Phase 0 must be reproducible by anyone with Docker: load the public test set, analyse it,
measure every tool and write the report, every number under `results/<date>-<testset>/`.
After ADR 0011 and ADR 0013 only `bench run` ran in the benchmark image: `bench fetch` needed
`curl` and Rust on the host, `bench analyze` printed to standard output only, and
`bench report` had to be started by hand on a directory whose date only `bench run` knows.
A full measurement of the public test set may also take longer than a runner allows, and a
subset copied by hand cannot be reproduced.

## Decision

1. **Two steps, both in the image.** `scripts/bench-image.sh --fetch <testset>` runs
   `bench fetch` in the image, the only step with network: the repository is mounted
   read-only, only `testdata/` and `bench/testsets/` (for the lock file) are writable. The
   image has `curl` and the CA certificates from the same Debian snapshot, at fixed versions.
   `scripts/bench-image.sh --run <testset>` runs `bench run` without network, as before.
2. **`bench run` writes everything of one run into one directory.** Before measuring, it
   analyses the test set as `bench analyze` does with the built-in formats and writes
   `analysis.json` and `analysis.md`; at the end it writes `report.md` with the code of
   `bench report`. One process, one date: the analysis, the values and the report can never
   end up in directories of different days. `bench analyze <dir>` and `bench report <dir>`
   stay for other directories and for writing a report again.
3. **A fixed subset is a test set list.** `bench/testsets/<set>-subset.csv` holds the rows of
   `<set>.csv` taken in the order of the SHA-256 of the seed `agentar-subset-1`, a newline and
   the path, each kept while the total stays at most 100 000 000 bytes, in path order.
   `scripts/ci.sh docs` checks that the list is exactly that selection. `bench fetch` and
   `bench run` treat it as any other test set; its lock file is committed.

Rejected: a shell chain of `bench analyze`, `bench run` and `bench report` in the container
(each would take the date on its own, and a run across midnight splits the results); a
`--date` option (a caller could misdate results); a `--subset` option of `bench run` (new code
in the measurement, while a list needs none and is checked like the full one); `fetch` on the
host only (needs Rust and curl there, and LP-14 runs every step in the image).

## Consequences

- The image is larger by curl and its libraries; they are pinned like xz and GNU time and
  listed in `docs/tools.md`.
- `bench run` reads every file once more for the analysis; on the public test set that is
  small against the compressors.
- A change to the full list changes its subset: write both lists and both lock files in the
  same change. The subset is fetched into its own directory, `testdata/<set>-subset/`.
- `scripts/ci.sh tests` checks the Docker calls of `--fetch` with a stand-in; `acceptance`
  checks that `bench run` writes the analysis of `bench analyze` and a report that
  `bench report` writes again unchanged.
