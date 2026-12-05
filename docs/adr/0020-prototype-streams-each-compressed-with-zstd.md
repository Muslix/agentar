# 0020: Prototype streams each compressed with zstd, measured as a tool of `bench run`

- Status: accepted; its base64 point extended by [0037](0037-base64-block-forms-and-images-inside-strings.md)
- Date: 2026-12-04

## Context

The field-stream prototype (`bench proto`, ADR 0019, 0017, 0018) splits JSON lines into
streams but compresses nothing. Phase L0 has to show how small it gets next to zstd, xz,
OpenZL and clp-s, measured the same way: size, times, peak memory and a bit-exact round trip
in `bench run`, with and without a dictionary trained on the training split. `bench run`
measures shell commands that turn `$IN` into `$OUT`, in tar mode and file by file.

## Decision

- `bench proto pack`, `unpack` and `train` are the prototype as a packer; three entries in
  `bench/tools.json` call them like any other tool, so the generic measurement applies.
- Every stream (skeletons, fallback lines, values and codes per path, the store, the tar frame,
  an index) is one zstd frame at level 19, kept uncompressed when that is not smaller. One
  dictionary of at most 110 KiB serves every stream; `train` makes each stream of each sample
  one sample.
- zstd gets the settings of the `zstd -19 --long=31` it is compared with: long-distance
  matching and a window of up to 2 GiB (`window_log` 31; zstd makes it smaller for a smaller
  stream). The frames leave out the content size and the dictionary ID, which the frame header
  of the prototype and its single dictionary make redundant.
- A tar input is split into its files, which are split as one text, so a value stream and the
  store cover every file; the tar headers and padding are kept as they are. This deliberately
  differs from `bench proto <dir>`: one store of long strings for all files of all sources
  instead of one per source (ADR 0017), and one delta state for timestamps across all files
  instead of one per file (ADR 0018), because the packer sees one input. The `proto` numbers
  in `values.json` come from `bench proto <dir>` and do not describe the packed run.
- Base64 in a stored long string is kept as binary when it encodes back to the same text.
- Packing unpacks and compares; when the input does not come back byte for byte, `pack`
  fails, so `bench run` counts the file as failed (file by file) or the run as failed (tar
  mode) instead of measuring an unchanged copy under the name of the prototype.
- zstd comes from the `zstd` crate (C library 1.6.0, the version in the benchmark image).
  Rejected: calling the `zstd` command per stream (thousands of processes, and the tests would
  need it on the host); `ruzstd` (pure Rust, but no level 19 and no dictionary training).
- `values.json` gets the counts of `bench proto` over the test set (`proto`): fallback lines,
  dedup and base64 before and after, which a shell tool cannot report.

## Consequences

- Building `bench` needs a C compiler (in the image and in CI it is there).
- The packed layout is a measuring aid with its own magic, not the archive format of phase
  L1; nothing must read it later.
- A tar that is not ustar as `bench run` writes it is packed as one file: correct, but its tar
  headers end up in fallback lines.
- The dictionary entry trains on all streams with one dictionary; per-path dictionaries are a
  later question.
