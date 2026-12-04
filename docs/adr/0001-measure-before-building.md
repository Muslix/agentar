# 0001: Measure before building

- Status: accepted
- Date: 2026-12-03

## Context

agentar wants to pack JSONL logs of AI agents much smaller than general-purpose compressors,
append new lines without repacking and search the archive without unpacking it, while every
file comes back bit for bit. A packer that understands the JSON structure (a lossless
tokenizer on bytes, field streams, deduplication of long strings, an archive format with an
index) is months of work. Whether it pays off is open:

- `zstd -19 --long`, with or without a trained dictionary, may already catch most of the
  repetition in agent logs (the same keys, system prompts and tool output again and again).
- OpenZL compresses structured data format-aware and is the strongest direct competitor on
  size.
- clp-s already searches compressed JSON logs without unpacking them.
- Public agent trajectories may look different from the logs that agents in daily use write.

If we build first, we may spend that effort on a format that is no better than what exists.

## Decision

Phase 0 measures before any packer code is written.

1. **Third-party tools and one prototype only.** The baselines are `zstd -19 --long=31`, zstd
   with a trained dictionary and `xz -9e`; the competitors are OpenZL and clp-s. A rough
   prototype of the structure-aware approach (field streams, deduplication, zstd per field)
   lives inside the benchmark tool as one more entry. It decodes its own output again, so its
   bit-exactness is checked like that of every other tool.
2. **Everything in Rust, no Python**, the benchmark tool included: one binary `bench` in this
   Cargo workspace with the subcommands `fetch`, `inventory`, `analyze`, `run` and `report`.
   One toolchain and one set of checks for the whole repo, and code of the prototype can move
   into the packer later. External tools run in a benchmark Docker image, pinned by version.
3. **Reproducible numbers.** Every number in the README or a report comes from `bench`, with
   the command next to it. Published numbers come from public test sets only. Measurement
   output contains numbers (sizes, ratios, times, counts), never the content of a log line,
   because the same tool runs on private logs locally.
4. **Go/no-go at the end of phase 0**, against thresholds fixed in advance:
   - **Go** if the prototype is at least **2× smaller than `zstd -19 --long`** on real agent
     logs, **or** about the same size as OpenZL but with appending and search, which OpenZL
     does not offer (and clp-s does not already do equally well).
   - **No-go** below **1.3×** against `zstd -19 --long` and without an advantage in appending
     or search.

Rejected:

- *Building the packer first and measuring later:* risks months of work on a format that turns
  out to be no better than OpenZL or a zstd dictionary.
- *Python for the benchmark tool:* quicker to start, but a second toolchain with its own
  checks, and the prototype could not move into the packer.
- *Comparing against zstd only:* would overstate the gain; OpenZL and clp-s are the tools a
  reader would choose instead.

## Consequences

- No packer code (tokenizer, archive format, packer command line) before the go/no-go
  decision. Phase 0 work touches `bench`, its test set lists and the benchmark image.
- `bench` is held to the same checks as the packer will be: formatting, clippy, tests and
  coverage, all in `scripts/ci.sh`.
- A tool that does not return every file byte-identical is reported as such, never counted
  as a win.
- Measurements on private logs are done locally by a maintainer with the same `bench`
  command; the repo and its pull requests only ever see public data.
- A no-go stops the project while little code exists; the measurements remain as a public,
  reproducible comparison of the tools.

## Addendum (2026-12-04): thresholds per class of logs

Real agent sessions can be largely base64 screenshots, which no text packer shrinks
([ADR 0021](0021-base64-images-counted-and-measured-apart.md)). The go/no-go thresholds above
therefore apply per class of logs, each decided on its own: **text-only agent logs**, measured
by the ratios without images, and **agent logs with screenshots**, measured by the ratios with
them. The decision text above is otherwise unchanged.

## Addendum (2026-12-04): several prototypes

Phase 0 compares several prototypes with different packing methods under the same rules, and
the go/no-go uses the best result per class of logs:
[ADR 0022](0022-competing-prototypes-the-best-result-wins.md).
