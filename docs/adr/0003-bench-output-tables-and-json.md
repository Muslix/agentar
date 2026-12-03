# 0003: Output of bench as Markdown tables and JSON

- Status: accepted
- Date: 2026-12-03

## Context

`bench inventory` is the first subcommand that prints numbers; `analyze`, `run` and `report`
follow. Its output is read by people (in a terminal, in a pull request, in the phase 0 report)
and by programs (scripts, later `bench report`). The same tool runs on private transcripts
locally, so the output must hold numbers only: never line content, never file names.
Source names are directory names chosen by whoever lays out the test set; they may contain
any character, so they have to be escaped in both formats.

## Decision

1. **Default: a Markdown table**, padded so it also reads well in a terminal, and can be
   pasted into a pull request or report unchanged. `|` and control characters in names are
   escaped; a missing value is `-`.
2. **`--json`: pretty-printed JSON**, written with `serde` (derive) and `serde_json`. A
   missing value is `null`. Field names carry their unit (`line_bytes_median`).
3. **Integers only** where exact values exist: counts, bytes, and percentiles by the
   nearest-rank method (a value that occurs in the data), no floating point.

Rejected: JSON written by hand (escaping arbitrary names is easy to get wrong and needs its
own tests); CSV (quoting rules differ between readers, no nesting for later reports); smaller
serialization crates such as `miniserde` (less known, and `serde_json` is the format crate
that other Rust tools and reviewers already know).

## Consequences

- `serde`, `serde_json` and their dependencies (`serde_core`, `serde_derive`, `itoa`,
  `memchr`, `zmij`) are in `Cargo.lock`; all under MIT or Apache-2.0 (`memchr`: Unlicense OR
  MIT, used under MIT). See `docs/dependencies.md`.
- Later subcommands print the same two formats and reuse `serde_json` instead of adding
  another format crate.
- Tests compare the exact output bytes, so any change to a table or JSON layout shows up in
  the diff of a pull request.
