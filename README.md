# agentar

**An archive for the logs of AI agents: smaller than zstd, appendable, searchable without
unpacking, and every file comes back bit for bit.**

[![ci](https://github.com/Muslix/agentar/actions/workflows/ci.yml/badge.svg)](https://github.com/Muslix/agentar/actions/workflows/ci.yml)
[![license: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)
![status: no-go, not developed](https://img.shields.io/badge/status-no--go%2C%20not%20developed-lightgrey)

> [!IMPORTANT]
> **Phase 0 ended on 2026-12-07 with a no-go, and agentar will not be built.** No prototype came
> near the 2× goal on data it was not tuned on: at best 1.24× smaller than `zstd -19 --long=31`
> on text-only logs and 1.06× on logs with screenshots
> ([ADR 0045](docs/adr/0045-phase-0-ends-with-a-no-go.md),
> [comparison report](docs/phase0-comparison.md)). The line above was the question; this
> repository is the answer, kept as it is: the benchmark tool, the prototypes, every
> measurement and the reports. If you want to go on from here, start with
> [Picking this up](#picking-this-up).

## The problem

Coding agents such as Claude Code or OpenHands record every session as JSON Lines: each
prompt, each tool call, each tool output, often whole files and, with browser automation,
screenshots as base64. A busy session runs into tens or hundreds of megabytes. People keep
these logs to understand what an agent did, for audits, and as data for evaluations.

To archive them today, you pick which property to give up:

| Tool | Size vs `zstd -19 --long` | Search without unpacking | Append | Same bytes back |
| --- | :---: | :---: | :---: | :---: |
| `zstd -19 --long` | ✅ baseline | ❌ | ✅ concatenated frames | ✅ |
| OpenZL | ⚠️ 1.5× larger | ❌ | ❌ | ✅ |
| clp-s (CLP for JSON) | ⚠️ 1.1–1.3× larger | ✅ but slower than `zstd -d \| grep` | ✅ | ❌ |
| Parquet via DuckDB | not measured | ✅ SQL on converted data | ❌ | ❌ |
| agentar prototype B (phase 0) | ⚠️ 1.06–1.23× smaller | ❌ | ❌ | ✅ |
| agentar archive of prototype 1 (phase 0) | ⚠️ 1.00–1.04× smaller, against zstd file by file | ✅ 1.4–4.4× faster than `zstd -d \| grep` file by file | ✅ one segment per file | ✅ |
| **agentar (goal)** | **2× smaller** | ✅ | ✅ | ✅ |

Numbers from the [phase 0 comparison report](docs/phase0-comparison.md): OpenZL and clp-s on
100 MB of public agent logs, clp-s also on the logs with screenshots
([competitors](docs/phase0-comparison.md#competitors-openzl-and-clp-s)); the prototypes on two
public hold-out sets they were not tuned on and on the logs with screenshots: B, the smallest
prototype, as one tar, which is not built as an archive, and the archive of prototype 1 from the
[archive scenario](docs/phase0-comparison.md#archive-scenario), against zstd file by file. Why
the others fall short, with sources and a round-trip test, is
in [docs/competitors.md](docs/competitors.md). Two examples: clp-s rewrites what it stores
(whitespace, `\uXXXX` escapes, final newlines) and returns `18446744073709551615` as `-1`
without an error; OpenZL is bit-exact, but its command line has no JSON support yet, so on these
logs it packs like a weaker zstd.

## What agentar is meant to do

- **Bit for bit.** Every file comes back with the same bytes, checked with a hash, never just
  "the same JSON".
- **Much smaller than `zstd -19 --long`.** Go on at 2× or more; stop below 1.3× unless append
  and search make up for it. The thresholds were fixed before measuring:
  [ADR 0001](docs/adr/0001-measure-before-building.md).
- **As fast as possible, as slow as necessary.** A result counts only if every existing tool
  that packs at least as fast is larger, and appending, reading one file and search count only
  for formats that unpack in at most 10 times the time of `zstd -19 --long=31`
  ([addendum to ADR 0001](docs/adr/0001-measure-before-building.md#addendum-2026-12-06-speed-read-and-archive-tier-archive-scenario)).
- **Append** new lines and sessions without repacking the archive.
- **Search** the archive without unpacking it.
- **Screenshots** count apart: base64 images are found by their file signature
  ([ADR 0036](docs/adr/0036-images-found-by-their-file-signature.md)), stored as binary
  ([ADR 0037](docs/adr/0037-base64-block-forms-and-images-inside-strings.md)), and logs with and
  without images are judged separately
  ([ADR 0021](docs/adr/0021-base64-images-counted-and-measured-apart.md)).
- **One binary**, written in Rust, licensed MIT or Apache-2.0.

## How the prototypes work

Agent logs repeat the same JSON structure over and over, filled with long strings that often
repeat too: a file the agent read twice, the same tool output in two places. All prototypes
take the structure apart in the same way and pack each part on its own:

```mermaid
flowchart LR
    L["JSONL line"] --> S["Skeleton: keys and syntax"]
    L --> V["One value stream per field path"]
    V --> D["Long strings: stored once, then referenced"]
    V --> C["Timestamps and UUIDs: compact codes"]
    S --> Z["Each stream packed on its own"]
    V --> Z
    D --> Z
    C --> Z
```

Lines that are not JSON are kept as they are, and every file is rebuilt and checked on the
way back. They differ in how they pack the streams:

- **Prototype 1** packs each stream with zstd:
  [ADR 0019](docs/adr/0019-field-streams-on-bytes.md),
  [ADR 0017](docs/adr/0017-long-strings-stored-once-per-source.md),
  [ADR 0018](docs/adr/0018-uuids-and-timestamps-as-codes-checked-on-the-way-back.md),
  [ADR 0020](docs/adr/0020-prototype-streams-each-compressed-with-zstd.md).
- **Prototype A** (`bench proto lz`) stores a long string that is almost the same as an
  earlier one as the difference to it, and packs each stream with whichever of zstd, LZMA2
  and brotli makes it smallest:
  [ADR 0029](docs/adr/0029-near-duplicate-long-strings-as-deltas.md),
  [ADR 0030](docs/adr/0030-best-lz-method-per-stream-and-an-ordered-store.md).
- **Prototype B** (`bench proto cm`) codes the streams bit by bit with context mixing: models
  for each kind of stream predict the next bit, a learning mixer weighs them, and an
  arithmetic coder writes the result. Smaller, but much slower:
  [ADR 0031](docs/adr/0031-context-mixing-core-for-prototype-b.md),
  [ADR 0032](docs/adr/0032-models-per-kind-of-stream-and-a-learning-mixer.md),
  [ADR 0033](docs/adr/0033-prototype-b-in-bench-run.md).

## Status

Phase 0 measured different ways of packing the logs and set them against thresholds fixed in
advance, on two hold-out sets no prototype was tuned on and on a set of logs with screenshots,
which is not a strict hold-out set: the image rules were developed on it. The
[comparison report](docs/phase0-comparison.md) holds the result; the [benchmark](#benchmark)
below shows the runs it uses:

| Step | Method | State |
| --- | --- | --- |
| Measuring tools | `bench`: fetch, analyze, run, report; pinned image with zstd, xz, brotli, bsc, 7-Zip, zpaq, paq8px, OpenZL, clp-s, preflate-rs, Lepton, JPEG XL; throughput, `vs equally fast` and the read and archive tier | ✅ done |
| Prototype 1 | field streams, long strings stored once, zstd per stream, at levels 3, 9 and 19 | ✅ measured on the hold-out sets |
| Wider baseline | brotli, bsc, PPMd, zpaq, `zstd -3` and `-9`; paq8px as an upper bound on a sample | ✅ measured |
| Prototype A | structure + LZ, with deltas for near-duplicate strings | ✅ measured on the hold-out sets |
| Prototype B | structure + context mixing: bitwise prediction, arithmetic coding | ✅ measured on the hold-out sets |
| Prototype C | a small language model as predictor, as a limit test | ✅ feasibility only, no entry in `bench run` ([ADR 0040](docs/adr/0040-prototype-c-stops-after-the-feasibility-spike.md)) |
| Screenshots | a public test set with images; base64 stored as binary; lossless repacking of the images measured | ✅ measured |
| Transforms | line numbers of file views taken out before packing ([ADR 0041](docs/adr/0041-line-numbers-of-file-views-taken-out-before-packing.md)); a store coded by bsc ([ADR 0042](docs/adr/0042-bwt-for-the-store-measured-through-the-external-tool.md)) | ✅ measured, line numbers kept |
| Archive scenario | prototype 1 as an archive of one segment per file: append, fetch one file, search ([ADR 0043](docs/adr/0043-an-archive-of-prototype-1-that-grows-one-segment-per-file.md)) | ✅ measured |
| Comparison report | every prototype per class of logs against the thresholds | ✅ [written](docs/phase0-comparison.md) |
| Go/no-go | the best prototype per class of logs, with private logs measured locally | ❌ no-go ([ADR 0045](docs/adr/0045-phase-0-ends-with-a-no-go.md)) |

What the report finds, against `zstd -19 --long=31` on the same files
([summary](docs/phase0-comparison.md#summary)):

- **Text-only logs:** the best prototype, B, is 1.18–1.24× smaller as one tar on the two
  text-only hold-out sets and 1.09× on the screenshot set without its images. It is archive
  tier and at most 1.02 `vs equally fast`: on the two text-only sets `zpaq -m5` is smaller and
  packs faster. In the read tier the best is 1.05–1.12×. Every value is below the 1.3× of the
  no-go threshold.
- **Logs with screenshots:** the best prototype is 1.06×. Images and opaque base64 are 91.5 % of
  what zstd writes for this set, so a packer that only packs text better cannot pass 1.09×
  there. Repacking the images losslessly would help: preflate-rs makes the 539 PNG files of the
  set 1.60× smaller than zstd does, and the 167 JPEG files 1.33×
  ([images](docs/phase0-comparison.md#repacking-the-images-lp-50)); that is the work of a
  recompressor, not of agentar
  ([ADR 0039](docs/adr/0039-image-recompressors-measured-on-the-images-of-the-logs.md)).
- **Archive scenario:** the archive searches 1.4–4.4× faster than `zstd -d | grep` file by file
  and fetches one file in at most 0.416 s on two sets and 1.113 s on the third, but it is only
  1.00–1.04× of zstd file by file in size, not the 1.3× that the second way to a go asks for.
- **Tuning did not carry over:** B is 1.33× on the subset it was tuned on and 1.18–1.23× on the
  hold-out sets.
- **Decision:** no-go for both classes of logs
  ([ADR 0045](docs/adr/0045-phase-0-ends-with-a-no-go.md)). Logs measured locally pointed the
  same way; their numbers are not published.

How far context mixing gets, the upper bound for the prototypes: on a fixed sample of 99
Claude Code-style sessions (3.5 MB, whole files from the measure split of the subset) as one
tar, `paq8px -8` needs 0.415 bits per byte, 1.95 times smaller than `zstd -19 --long=31` at
0.811, but takes 601 s to pack and 539 s to unpack with 2.3 GiB of memory (zstd: 1.2 s and
0.02 s); `zpaq -m5` gets 1.34 there, `bsc` 1.08, `brotli` 1.07, `7z` PPMd 1.05, `xz -9e` 1.04
([report](results/2026-12-04-public-agents-subset-sample/report.md), sample and command in
[docs/testset.md](docs/testset.md#fixed-sample)). Prototype B needs 0.605 bits per byte on
this sample, as small as `zpaq -m5` and 46 % above paq8px
([report](results/2026-12-05-public-agents-subset-sample-cm/report.md)).

The rules of the comparison, so that the winner is not just tuned to the test data: every
prototype is measured the same way, tuned only on one subset and judged on data it never saw
(the [rest of the set and a second public set](docs/testset.md#hold-out-set)),
gets a fixed budget, and losing methods stay on record
([ADR 0022](docs/adr/0022-competing-prototypes-the-best-result-wins.md)). No code for the
packer itself was written before the decision, and after the no-go none will be.

## Picking this up

The repository is no longer developed, but everything needed to check the numbers or to go on
is here, under MIT or Apache-2.0:

- **Measure your own logs.** If the logs of your agents differ from the public sets, measure
  them the same way before building anything. `bench inventory`, `bench analyze`, `bench run`
  and `bench report` print numbers only, never the content of a line, so they are safe on
  private logs ([docs/development.md](docs/development.md),
  [docs/measuring.md](docs/measuring.md)). The thresholds stay those of
  [ADR 0001](docs/adr/0001-measure-before-building.md): 2× for a go, below 1.3× a no-go. If
  your logs reach 2×, the comparison report lists the combination the numbers support
  ([Recommendation](docs/phase0-comparison.md#recommendation)).
- **Repack the images.** In logs with screenshots, the images set the size. Lossless
  recompressors made the PNG files of the screenshot set 1.60× smaller than zstd and the JPEG
  files 1.33×, byte for byte
  ([ADR 0039](docs/adr/0039-image-recompressors-measured-on-the-images-of-the-logs.md)). That
  is a general recompressor for any file with images inside, not a log packer.
- **Build for search, not for size.** The archive of segments searched 1.4–4.4× faster than
  `zstd -d | grep` file by file at about the size of zstd file by file
  ([ADR 0043](docs/adr/0043-an-archive-of-prototype-1-that-grows-one-segment-per-file.md)). A
  tool whose goal is search could start there; to stay as small as zstd as one tar it needs
  context shared across segments.
- **Do not start with a better text model.** Context mixing is no smaller than `zpaq -m5`,
  which exists, and a small language model predicts the text well but runs four orders of magnitude
  slower ([ADR 0040](docs/adr/0040-prototype-c-stops-after-the-feasibility-spike.md)).

What lost and why is on record in the
[comparison report](docs/phase0-comparison.md#methods-that-lost). Every run under
[`results/`](results/) comes with its tool list, so it can be repeated with
`scripts/bench-image.sh --run <set> --tools <list>`.

## Development

Needs Rust stable (see `rust-toolchain.toml`), a C linker, and Docker for measuring.

```sh
scripts/ci.sh                                       # every check that CI runs
cargo run -p bench -- --help                        # the benchmark tool
scripts/bench-image.sh --fetch public-agents        # download the public test set
scripts/bench-image.sh --run public-agents-subset \
  --tools results/tools-built-in-bar.json           # measure 100 MB with the tools of the bar
```

Checks, lint rules, coverage, the benchmark image and every `bench` command:
[docs/development.md](docs/development.md). How values are measured:
[docs/measuring.md](docs/measuring.md). Decisions: [docs/adr/](docs/adr/).

## Benchmark

Measured on four public test sets of agent trajectories ([docs/testset.md](docs/testset.md)),
in that order: `public-agents-rest`, the files of `public-agents` outside the subset;
`public-agents-holdout`, three sources chosen before tuning started; `public-agents-screens`,
logs with screenshots; and the subset `public-agents-subset`. The first two are hold-out sets,
data no prototype was tuned on ([ADR 0026](docs/adr/0026-hold-out-test-sets-pinned-as-lists.md));
`public-agents-screens` is not a strict hold-out set: the image rules were developed on it, and
it is the only set for the logs with screenshots. The go/no-go is decided on these three; the
numbers on the subset are development values, because the prototypes are tuned on it
([ADR 0022](docs/adr/0022-competing-prototypes-the-best-result-wins.md)). The runs on these
three sets ran side by side on one machine, up to 20 at a time: their times, throughput,
`vs equally fast` and tiers compare among themselves, not with a machine without other load
([how it was measured](docs/phase0-comparison.md#how-it-was-measured)). Charts and tables name
each tool as `bench run` does: OpenZL is its command line `zli`; `bench proto` entries are
agentar's prototypes, prototype 1 as `bench proto, zstd -N per stream`, A as `bench proto lz`
and `bench proto deltas`, B as `bench proto cm`, and the archive as `bench proto archive`.

<!-- bench:start -->
The charts show the test set `public-agents-rest`, the first in the tables below, agentar's prototypes highlighted; variants of a prototype are in the tables only.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/bench-size-tar-dark.svg">
  <img alt="Packed size against zstd, 509.8 MB as one tar, higher is better: zpaq -m5 1.29×; bench proto cm, context mixing per kind of stream 1.18× (agentar prototype); bench proto lz, best of zstd, LZMA2, brotli per stream 1.11× (agentar prototype); brotli -q 11 --large_window=30 1.10×; bsc -b1024 -e2 1.08×; bench proto deltas, zstd -19 per stream 1.03× (agentar prototype); bench proto, zstd -19 per stream 1.02× (agentar prototype); xz -9e 1.01×; zstd -19 --long=31 1.00× (baseline); zstd -9 --long=31 0.76×; zstd -3 --long=31 0.63×; minimum 1.3×, goal 2×" src="docs/img/bench-size-tar-light.svg" width="720">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/bench-size-files-dark.svg">
  <img alt="Packed size against zstd, 509.8 MB file by file, higher is better: zpaq -m5 1.31×; bench proto cm, context mixing per kind of stream 1.18× (agentar prototype); brotli -q 11 --large_window=30 1.09×; bsc -b1024 -e2 1.09×; bench proto lz, best of zstd, LZMA2, brotli per stream 1.07× (agentar prototype); xz -9e 1.06×; zstd -19 --long=31 1.00× (baseline); bench proto deltas, zstd -19 per stream 0.99× (agentar prototype); bench proto, zstd -19 per stream 0.99× (agentar prototype); zstd -9 --long=31 0.78×; zstd -3 --long=31 0.66×; minimum 1.3×, goal 2×" src="docs/img/bench-size-files-light.svg" width="720">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/bench-pack-time-dark.svg">
  <img alt="Time to pack 509.8 MB as one tar, lower is better: zstd -3 --long=31 2.3 s; zstd -9 --long=31 7.0 s; bsc -b1024 -e2 19.0 s; bench proto, zstd -19 per stream 183.7 s (agentar prototype); bench proto deltas, zstd -19 per stream 206.8 s (agentar prototype); zstd -19 --long=31 223.5 s; xz -9e 372.2 s; brotli -q 11 --large_window=30 664.5 s; bench proto lz, best of zstd, LZMA2, brotli per stream 1143.6 s (agentar prototype); zpaq -m5 1154.8 s; bench proto cm, context mixing per kind of stream 1776.3 s (agentar prototype)" src="docs/img/bench-pack-time-light.svg" width="49%">
</picture>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/bench-pack-memory-dark.svg">
  <img alt="Peak memory while packing 509.8 MB as one tar, lower is better: zstd -3 --long=31 522 MiB; zstd -9 --long=31 564 MiB; xz -9e 675 MiB; zstd -19 --long=31 834 MiB; zpaq -m5 975 MiB; bsc -b1024 -e2 1419 MiB; bench proto cm, context mixing per kind of stream 2597 MiB (agentar prototype); bench proto, zstd -19 per stream 2648 MiB (agentar prototype); bench proto deltas, zstd -19 per stream 2706 MiB (agentar prototype); brotli -q 11 --large_window=30 4216 MiB; bench proto lz, best of zstd, LZMA2, brotli per stream 4423 MiB (agentar prototype)" src="docs/img/bench-pack-memory-light.svg" width="49%">
</picture>

Measured with `bench run` on Intel(R) Core(TM) Ultra 9 285K (24 logical cores) (`public-agents-subset` on 12th Gen Intel(R) Core(TM) i3-12100 (4 logical cores)), one thread per tool. **Ratio** is original size over packed size; **vs zstd** is the ratio over the ratio of `zstd -19 --long=31` on the same files in the same run, so above 1.00 means smaller than zstd. **vs equally fast** is the ratio over the ratio of the smallest tool other than a prototype that packed the same files in the same mode at least as fast on the same machine, `-` when none did: above 1.00, no such tool is as small. **MB/s** is 1,000,000 bytes of the files that came back per second. **Tier** is `read` when a tool unpacks at most 10 times as long as the baseline of its run on the same machine, else `archive`. agentar's prototypes (`bench proto`) are in bold. This block is written by `bench report --readme README.md results/2026-12-07-public-agents-rest results/2026-12-07-public-agents-holdout results/2026-12-07-public-agents-screens results/2026-12-04-public-agents-subset-text-compressors results/2026-12-05-public-agents-subset-cm` from the `values.json` of these runs; `scripts/ci.sh` fails when it differs.

In short, against `zstd -19 --long=31` on the same files: **bench proto, zstd -19 per stream** 1.02 as one tar and 0.99 file by file on `public-agents-rest`, 1.03 as one tar and 0.99 file by file on `public-agents-holdout`, 1.03 as one tar and 1.03 file by file on `public-agents-screens`, 1.09 as one tar and 0.93 file by file on `public-agents-subset`; **bench proto deltas, zstd -19 per stream** 1.03 as one tar and 0.99 file by file on `public-agents-rest`, 1.03 as one tar and 0.99 file by file on `public-agents-holdout`, 1.03 as one tar and 1.03 file by file on `public-agents-screens`; **bench proto lz, best of zstd, LZMA2, brotli per stream** 1.11 as one tar and 1.07 file by file on `public-agents-rest`, 1.08 as one tar and 1.04 file by file on `public-agents-holdout`, 1.04 as one tar and 1.03 file by file on `public-agents-screens`, 1.17 as one tar and 1.01 file by file on `public-agents-subset`; **bench proto cm, context mixing per kind of stream** 1.18 as one tar and 1.18 file by file on `public-agents-rest`, 1.23 as one tar and 1.24 file by file on `public-agents-holdout`, 1.06 as one tar and 1.06 file by file on `public-agents-screens`, 1.33 as one tar and 1.18 file by file on `public-agents-subset`.

<details>
<summary>All numbers as tables</summary>

**`public-agents-rest` (2026-12-07): 489 files, 509.8 MB, packed as one tar**

| Tool                                                             |   Packed | Ratio | vs zstd | vs equally fast | Pack MB/s | Unpack MB/s |    Tier | Peak memory | Same bytes |
| :--------------------------------------------------------------- | -------: | ----: | ------: | --------------: | --------: | ----------: | ------: | ----------: | ---------: |
| zpaq -m5                                                         | 22.38 MB | 22.8× |    1.29 |            1.17 |      0.44 |        0.46 | archive |     975 MiB |          ✅ |
| **bench proto cm, context mixing per kind of stream**            | 24.59 MB | 20.7× |    1.18 |            0.91 |      0.29 |        0.56 | archive |    2597 MiB |          ✅ |
| **bench proto, zstd -9 per stream, line numbers out, store bsc** | 24.60 MB | 20.7× |    1.18 |            1.09 |     13.61 |       38.36 | archive |    2674 MiB |          ✅ |
| **bench proto, zstd -19 per stream, line numbers out**           | 25.77 MB | 19.8× |    1.12 |            1.04 |      2.71 |      151.28 |    read |    2675 MiB |          ✅ |
| **bench proto lz, best of zstd, LZMA2, brotli per stream**       | 25.96 MB | 19.6× |    1.11 |            1.01 |      0.45 |      118.01 |    read |    4423 MiB |          ✅ |
| brotli -q 11 --large_window=30                                   | 26.28 MB | 19.4× |    1.10 |            1.02 |      0.77 |      395.67 |    read |    4216 MiB |          ✅ |
| bsc -b1024 -e2                                                   | 26.77 MB | 19.0× |    1.08 |            1.42 |     26.81 |       45.75 | archive |    1419 MiB |          ✅ |
| **bench proto, zstd -9 per stream, store bsc**                   | 26.93 MB | 18.9× |    1.07 |            0.99 |     13.04 |       36.48 | archive |    2652 MiB |          ✅ |
| **bench proto deltas, zstd -19 per stream**                      | 28.14 MB | 18.1× |    1.03 |            0.95 |      2.46 |      167.63 |    read |    2706 MiB |          ✅ |
| **bench proto, zstd -19 per stream**                             | 28.40 MB | 18.0× |    1.02 |            0.94 |      2.78 |      176.24 |    read |    2648 MiB |          ✅ |
| xz -9e                                                           | 28.50 MB | 17.9× |    1.01 |            0.94 |      1.37 |      279.11 |    read |     675 MiB |          ✅ |
| zstd -19 --long=31                                               | 28.93 MB | 17.6× |    1.00 |            0.93 |      2.28 |      749.46 |    read |     834 MiB |          ✅ |
| **bench proto, zstd -9 per stream, line numbers out**            | 32.00 MB | 15.9× |    0.90 |            1.19 |     30.33 |      157.15 |    read |    2681 MiB |          ✅ |
| **bench proto, zstd -9 per stream**                              | 35.27 MB | 14.5× |    0.82 |            1.08 |     33.58 |      180.30 |    read |    2656 MiB |          ✅ |
| zstd -9 --long=31                                                | 38.08 MB | 13.4× |    0.76 |            1.20 |     72.51 |      711.21 |    read |     564 MiB |          ✅ |
| **bench proto, zstd -3 per stream**                              | 42.73 MB | 11.9× |    0.68 |            0.89 |     46.50 |      171.97 |    read |    2663 MiB |          ✅ |
| zstd -3 --long=31                                                | 45.77 MB | 11.1× |    0.63 |               - |    223.99 |      600.86 |    read |     522 MiB |          ✅ |

**`public-agents-rest`, file by file**

| Tool                                                             |   Packed | Ratio | vs zstd | vs equally fast | Pack MB/s | Unpack MB/s |    Tier | Peak memory | Same bytes |
| :--------------------------------------------------------------- | -------: | ----: | ------: | --------------: | --------: | ----------: | ------: | ----------: | ---------: |
| zpaq -m5                                                         | 24.71 MB | 20.6× |    1.31 |            1.20 |      0.44 |        0.44 | archive |     944 MiB |          ✅ |
| **bench proto cm, context mixing per kind of stream**            | 27.45 MB | 18.6× |    1.18 |            0.90 |      0.29 |        0.57 | archive |    1152 MiB |          ✅ |
| **bench proto, zstd -9 per stream, line numbers out, store bsc** | 28.47 MB | 17.9× |    1.13 |            1.04 |     13.46 |       34.53 |    read |    1171 MiB |          ✅ |
| brotli -q 11 --large_window=30                                   | 29.59 MB | 17.2× |    1.09 |            1.00 |      0.79 |      176.29 |    read |    2060 MiB |          ✅ |
| bsc -b1024 -e2                                                   | 29.62 MB | 17.2× |    1.09 |            1.39 |     26.11 |       37.68 |    read |     745 MiB |          ✅ |
| **bench proto, zstd -19 per stream, line numbers out**           | 30.06 MB | 17.0× |    1.07 |            0.99 |      2.63 |      105.39 |    read |    1168 MiB |          ✅ |
| **bench proto lz, best of zstd, LZMA2, brotli per stream**       | 30.07 MB | 17.0× |    1.07 |            0.82 |      0.44 |       91.57 |    read |    2608 MiB |          ✅ |
| xz -9e                                                           | 30.30 MB | 16.8× |    1.06 |            0.98 |      1.40 |      141.74 |    read |     674 MiB |          ✅ |
| **bench proto, zstd -9 per stream, store bsc**                   | 30.72 MB | 16.6× |    1.05 |            0.96 |     12.77 |       31.65 |    read |    1155 MiB |          ✅ |
| zstd -19 --long=31                                               | 32.27 MB | 15.8× |    1.00 |            0.92 |      2.31 |      229.37 |    read |     446 MiB |          ✅ |
| **bench proto deltas, zstd -19 per stream**                      | 32.45 MB | 15.7× |    0.99 |            0.91 |      2.31 |      124.02 |    read |    1187 MiB |          ✅ |
| **bench proto, zstd -19 per stream**                             | 32.70 MB | 15.6× |    0.99 |            0.91 |      2.60 |      123.43 |    read |    1151 MiB |          ✅ |
| **bench proto, zstd -9 per stream, line numbers out**            | 36.11 MB | 14.1× |    0.89 |            1.14 |     27.04 |      103.76 |    read |    1172 MiB |          ✅ |
| **bench proto, zstd -9 per stream**                              | 39.38 MB | 12.9× |    0.82 |            1.05 |     30.41 |      117.38 |    read |    1156 MiB |          ✅ |
| zstd -9 --long=31                                                | 41.21 MB | 12.4× |    0.78 |            1.19 |     62.77 |      233.65 |    read |     272 MiB |          ✅ |
| **bench proto, zstd -3 per stream**                              | 47.00 MB | 10.8× |    0.69 |            0.88 |     40.05 |      115.46 |    read |    1166 MiB |          ✅ |
| zstd -3 --long=31                                                | 49.04 MB | 10.4× |    0.66 |               - |    145.34 |      251.95 |    read |     246 MiB |          ✅ |

**`public-agents-rest`, appended to an archive one file at a time, against `zstd -19 --long=31` file by file**

| Tool                                         |     Mode |   Packed | vs zstd file by file | Pack MB/s | Unpack MB/s | Search | Fetch one file: smallest, median, largest | Tier | Same bytes |
| :------------------------------------------- | -------: | -------: | -------------------: | --------: | ----------: | -----: | ----------------------------------------: | ---: | ---------: |
| zstd -19 --long=31                           | per-file | 32.27 MB |                 1.00 |      2.31 |      229.37 |  3.0 s |                                           | read |          ✅ |
| **bench proto archive, zstd -19 per stream** | appended | 32.15 MB |                 1.00 |      2.62 |      234.53 |  1.1 s |                     0.01 s, 0.01 s, 1.1 s | read |          ✅ |
| **bench proto archive, zstd -9 per stream**  | appended | 38.76 MB |                 0.83 |     21.17 |      246.05 |  1.2 s |                     0.01 s, 0.01 s, 1.1 s | read |          ✅ |

Search on the packed `public-agents-rest`, the same pattern with every tool that searches (its command is in the report):

| Tool               | One tar | File by file |
| :----------------- | ------: | -----------: |
| zstd -19 --long=31 |  0.96 s |        3.0 s |

**`public-agents-holdout` (2026-12-07): 739 files, 480.2 MB, packed as one tar**

| Tool                                                             |   Packed | Ratio | vs zstd | vs equally fast | Pack MB/s | Unpack MB/s |    Tier | Peak memory | Same bytes |
| :--------------------------------------------------------------- | -------: | ----: | ------: | --------------: | --------: | ----------: | ------: | ----------: | ---------: |
| zpaq -m5                                                         | 45.25 MB | 10.6× |    1.27 |            1.17 |      0.38 |        0.41 | archive |     955 MiB |          ✅ |
| **bench proto cm, context mixing per kind of stream**            | 46.79 MB | 10.3× |    1.23 |            0.97 |      0.26 |        0.52 | archive |    2578 MiB |          ✅ |
| **bench proto, zstd -9 per stream, line numbers out, store bsc** | 52.07 MB |  9.2× |    1.11 |            1.01 |     10.91 |       28.30 | archive |    2624 MiB |          ✅ |
| bsc -b1024 -e2                                                   | 52.74 MB |  9.1× |    1.09 |            1.24 |     16.82 |       24.53 | archive |    1475 MiB |          ✅ |
| **bench proto lz, best of zstd, LZMA2, brotli per stream**       | 53.46 MB |  9.0× |    1.08 |            0.99 |      0.45 |      107.09 |    read |    3744 MiB |          ✅ |
| **bench proto, zstd -9 per stream, store bsc**                   | 53.62 MB |  9.0× |    1.07 |            0.98 |     10.31 |       26.46 | archive |    2619 MiB |          ✅ |
| brotli -q 11 --large_window=30                                   | 53.77 MB |  8.9× |    1.07 |            0.98 |      0.56 |      260.83 |    read |    4168 MiB |          ✅ |
| xz -9e                                                           | 54.63 MB |  8.8× |    1.05 |            0.97 |      1.25 |      159.29 |    read |     674 MiB |          ✅ |
| **bench proto, zstd -19 per stream, line numbers out**           | 54.64 MB |  8.8× |    1.05 |            0.97 |      2.73 |      118.74 |    read |    2622 MiB |          ✅ |
| **bench proto deltas, zstd -19 per stream**                      | 55.87 MB |  8.6× |    1.03 |            0.94 |      2.56 |      148.88 |    read |    2610 MiB |          ✅ |
| **bench proto, zstd -19 per stream**                             | 56.01 MB |  8.6× |    1.03 |            0.94 |      2.72 |      119.91 |    read |    2617 MiB |          ✅ |
| zstd -19 --long=31                                               | 57.59 MB |  8.3× |    1.00 |            0.92 |      1.79 |      530.71 |    read |     815 MiB |          ✅ |
| **bench proto, zstd -9 per stream, line numbers out**            | 60.45 MB |  7.9× |    0.95 |            1.08 |     25.16 |      127.07 |    read |    2605 MiB |          ✅ |
| **bench proto, zstd -9 per stream**                              | 62.13 MB |  7.7× |    0.93 |            1.05 |     25.42 |      129.46 |    read |    2599 MiB |          ✅ |
| zstd -9 --long=31                                                | 65.20 MB |  7.4× |    0.88 |            1.11 |     59.34 |      648.13 |    read |     538 MiB |          ✅ |
| **bench proto, zstd -3 per stream**                              | 68.53 MB |  7.0× |    0.84 |            0.95 |     34.77 |      132.85 |    read |    2621 MiB |          ✅ |
| zstd -3 --long=31                                                | 72.49 MB |  6.6× |    0.79 |               - |    186.21 |      710.58 |    read |     495 MiB |          ✅ |

**`public-agents-holdout`, file by file**

| Tool                                                             |   Packed | Ratio | vs zstd | vs equally fast | Pack MB/s | Unpack MB/s |    Tier | Peak memory | Same bytes |
| :--------------------------------------------------------------- | -------: | ----: | ------: | --------------: | --------: | ----------: | ------: | ----------: | ---------: |
| **bench proto cm, context mixing per kind of stream**            | 56.97 MB |  8.4× |    1.24 |            1.01 |      0.28 |        0.55 | archive |     177 MiB |          ✅ |
| zpaq -m5                                                         | 57.27 MB |  8.4× |    1.23 |            1.15 |      0.47 |        0.46 | archive |     299 MiB |          ✅ |
| **bench proto, zstd -9 per stream, line numbers out, store bsc** | 65.26 MB |  7.4× |    1.08 |            1.01 |     10.53 |       23.13 |    read |      68 MiB |          ✅ |
| brotli -q 11 --large_window=30                                   | 65.85 MB |  7.3× |    1.07 |            1.00 |      0.80 |      101.32 |    read |     126 MiB |          ✅ |
| bsc -b1024 -e2                                                   | 66.02 MB |  7.3× |    1.07 |            1.15 |     18.33 |       20.35 |    read |      43 MiB |          ✅ |
| **bench proto lz, best of zstd, LZMA2, brotli per stream**       | 67.57 MB |  7.1× |    1.04 |            0.97 |      0.62 |       67.58 |    read |     232 MiB |          ✅ |
| **bench proto, zstd -9 per stream, store bsc**                   | 67.72 MB |  7.1× |    1.04 |            0.97 |     10.15 |       22.32 |    read |      67 MiB |          ✅ |
| xz -9e                                                           | 67.78 MB |  7.1× |    1.04 |            0.97 |      2.34 |       85.04 |    read |     164 MiB |          ✅ |
| **bench proto, zstd -19 per stream, line numbers out**           | 68.65 MB |  7.0× |    1.03 |            0.96 |      3.80 |       76.99 |    read |     126 MiB |          ✅ |
| zstd -19 --long=31                                               | 70.53 MB |  6.8× |    1.00 |            0.94 |      2.64 |      132.74 |    read |     104 MiB |          ✅ |
| **bench proto deltas, zstd -19 per stream**                      | 71.32 MB |  6.7× |    0.99 |            0.93 |      3.32 |       87.74 |    read |     134 MiB |          ✅ |
| **bench proto, zstd -19 per stream**                             | 71.33 MB |  6.7× |    0.99 |            0.93 |      3.28 |       77.82 |    read |     126 MiB |          ✅ |
| **bench proto, zstd -9 per stream, line numbers out**            | 72.79 MB |  6.6× |    0.97 |            1.04 |     23.96 |       83.17 |    read |      68 MiB |          ✅ |
| zstd -9 --long=31                                                | 75.73 MB |  6.3× |    0.93 |            1.09 |     34.95 |      137.54 |    read |      27 MiB |          ✅ |
| **bench proto, zstd -9 per stream**                              | 75.89 MB |  6.3× |    0.93 |            1.00 |     24.80 |       87.60 |    read |      68 MiB |          ✅ |
| **bench proto, zstd -3 per stream**                              | 81.68 MB |  5.9× |    0.86 |            1.01 |     34.95 |       83.44 |    read |      69 MiB |          ✅ |
| zstd -3 --long=31                                                | 82.53 MB |  5.8× |    0.85 |               - |     88.89 |      138.80 |    read |      16 MiB |          ✅ |

**`public-agents-holdout`, appended to an archive one file at a time, against `zstd -19 --long=31` file by file**

| Tool                                         |     Mode |   Packed | vs zstd file by file | Pack MB/s | Unpack MB/s | Search | Fetch one file: smallest, median, largest | Tier | Same bytes |
| :------------------------------------------- | -------: | -------: | -------------------: | --------: | ----------: | -----: | ----------------------------------------: | ---: | ---------: |
| zstd -19 --long=31                           | per-file | 70.53 MB |                 1.00 |      2.64 |      132.74 |  4.9 s |                                           | read |          ✅ |
| **bench proto archive, zstd -19 per stream** | appended | 68.53 MB |                 1.03 |      1.74 |      226.75 |  1.1 s |                    0.01 s, 0.01 s, 0.10 s | read |          ✅ |
| **bench proto archive, zstd -9 per stream**  | appended | 72.79 MB |                 0.97 |      2.98 |      293.82 |  1.0 s |                    0.01 s, 0.01 s, 0.09 s | read |          ✅ |

Search on the packed `public-agents-holdout`, the same pattern with every tool that searches (its command is in the report):

| Tool               | One tar | File by file |
| :----------------- | ------: | -----------: |
| zstd -19 --long=31 |  0.75 s |        4.9 s |

**`public-agents-screens` (2026-12-07): 137 files, 603.5 MB, packed as one tar**

| Tool                                                             |    Packed | Ratio | vs zstd | vs equally fast | Pack MB/s | Unpack MB/s |    Tier | Peak memory | Same bytes |
| :--------------------------------------------------------------- | --------: | ----: | ------: | --------------: | --------: | ----------: | ------: | ----------: | ---------: |
| **bench proto cm, context mixing per kind of stream**            | 230.94 MB |  2.6× |    1.06 |            1.02 |      0.25 |        0.46 | archive |    3500 MiB |          ✅ |
| **bench proto lz, best of zstd, LZMA2, brotli per stream**       | 234.84 MB |  2.6× |    1.04 |            1.04 |      0.38 |       93.58 |    read |    4954 MiB |          ✅ |
| zpaq -m5                                                         | 235.29 MB |  2.6× |    1.04 |            1.02 |      0.30 |        0.30 | archive |     951 MiB |          ✅ |
| **bench proto, zstd -19 per stream, line numbers out**           | 236.54 MB |  2.6× |    1.03 |            1.05 |      3.48 |      157.87 |    read |    3315 MiB |          ✅ |
| **bench proto deltas, zstd -19 per stream**                      | 236.67 MB |  2.5× |    1.03 |            1.05 |      3.30 |      146.65 |    read |    3594 MiB |          ✅ |
| **bench proto, zstd -19 per stream**                             | 236.72 MB |  2.5× |    1.03 |            1.05 |      3.60 |      157.24 |    read |    3608 MiB |          ✅ |
| **bench proto, zstd -9 per stream, line numbers out, store bsc** | 239.13 MB |  2.5× |    1.02 |            1.03 |      4.08 |        7.94 | archive |    3318 MiB |          ✅ |
| **bench proto, zstd -9 per stream, store bsc**                   | 239.31 MB |  2.5× |    1.02 |            1.03 |      3.96 |        7.51 | archive |    3613 MiB |          ✅ |
| brotli -q 11 --large_window=30                                   | 239.45 MB |  2.5× |    1.02 |            1.02 |      0.34 |      159.43 |    read |    4870 MiB |          ✅ |
| **bench proto, zstd -9 per stream, line numbers out**            | 243.55 MB |  2.5× |    1.00 |            1.02 |     38.69 |      160.83 |    read |    3322 MiB |          ✅ |
| **bench proto, zstd -9 per stream**                              | 243.77 MB |  2.5× |    1.00 |            1.01 |     39.83 |      159.14 |    read |    3617 MiB |          ✅ |
| zstd -19 --long=31                                               | 244.00 MB |  2.5× |    1.00 |            1.01 |      2.08 |      485.06 |    read |    1247 MiB |          ✅ |
| xz -9e                                                           | 244.14 MB |  2.5× |    1.00 |            1.00 |      1.25 |       51.06 |    read |     674 MiB |          ✅ |
| zstd -9 --long=31                                                | 247.39 MB |  2.4× |    0.99 |            1.02 |     78.41 |      638.37 |    read |     728 MiB |          ✅ |
| **bench proto, zstd -3 per stream**                              | 250.58 MB |  2.4× |    0.97 |            0.99 |     50.59 |      156.67 |    read |    3624 MiB |          ✅ |
| zstd -3 --long=31                                                | 253.50 MB |  2.4× |    0.96 |               - |    274.18 |      618.34 |    read |     646 MiB |          ✅ |
| bsc -b1024 -e2                                                   | 256.68 MB |  2.4× |    0.95 |            0.96 |      5.90 |        7.48 | archive |    2290 MiB |          ✅ |

**`public-agents-screens`, file by file**

| Tool                                                             |    Packed | Ratio | vs zstd | vs equally fast | Pack MB/s | Unpack MB/s |    Tier | Peak memory | Same bytes |
| :--------------------------------------------------------------- | --------: | ----: | ------: | --------------: | --------: | ----------: | ------: | ----------: | ---------: |
| **bench proto cm, context mixing per kind of stream**            | 241.08 MB |  2.5× |    1.06 |            1.02 |      0.24 |        0.47 | archive |     440 MiB |          ✅ |
| zpaq -m5                                                         | 245.38 MB |  2.5× |    1.04 |            1.02 |      0.34 |        0.34 | archive |     879 MiB |          ✅ |
| **bench proto, zstd -9 per stream, line numbers out, store bsc** | 246.91 MB |  2.4× |    1.04 |            1.05 |      4.23 |        8.23 | archive |     405 MiB |          ✅ |
| **bench proto, zstd -9 per stream, store bsc**                   | 247.08 MB |  2.4× |    1.04 |            1.04 |      4.25 |        8.02 | archive |     466 MiB |          ✅ |
| **bench proto lz, best of zstd, LZMA2, brotli per stream**       | 247.16 MB |  2.4× |    1.03 |            1.03 |      0.63 |       81.22 |    read |    1026 MiB |          ✅ |
| **bench proto, zstd -19 per stream, line numbers out**           | 249.36 MB |  2.4× |    1.03 |            1.04 |      4.97 |      151.05 |    read |     419 MiB |          ✅ |
| **bench proto deltas, zstd -19 per stream**                      | 249.50 MB |  2.4× |    1.03 |            1.03 |      4.76 |      149.75 |    read |     481 MiB |          ✅ |
| **bench proto, zstd -19 per stream**                             | 249.53 MB |  2.4× |    1.03 |            1.03 |      5.04 |      149.04 |    read |     481 MiB |          ✅ |
| brotli -q 11 --large_window=30                                   | 251.31 MB |  2.4× |    1.02 |            1.02 |      0.56 |      148.39 |    read |     640 MiB |          ✅ |
| xz -9e                                                           | 255.18 MB |  2.4× |    1.00 |            1.00 |      2.03 |       51.93 |    read |     645 MiB |          ✅ |
| zstd -19 --long=31                                               | 255.80 MB |  2.4× |    1.00 |            1.01 |      2.90 |      360.58 |    read |     262 MiB |          ✅ |
| **bench proto, zstd -9 per stream, line numbers out**            | 256.55 MB |  2.4× |    1.00 |            1.01 |     39.48 |      162.17 |    read |     419 MiB |          ✅ |
| **bench proto, zstd -9 per stream**                              | 256.74 MB |  2.4× |    1.00 |            1.01 |     40.00 |      154.62 |    read |     481 MiB |          ✅ |
| zstd -9 --long=31                                                | 258.19 MB |  2.3× |    0.99 |            1.03 |     70.12 |      413.75 |    read |     107 MiB |          ✅ |
| bsc -b1024 -e2                                                   | 263.26 MB |  2.3× |    0.97 |            0.98 |      7.31 |        7.61 | archive |     334 MiB |          ✅ |
| **bench proto, zstd -3 per stream**                              | 263.29 MB |  2.3× |    0.97 |            0.98 |     52.45 |      155.74 |    read |     466 MiB |          ✅ |
| zstd -3 --long=31                                                | 264.99 MB |  2.3× |    0.97 |               - |    219.27 |      422.23 |    read |      81 MiB |          ✅ |

**`public-agents-screens`, appended to an archive one file at a time, against `zstd -19 --long=31` file by file**

| Tool                                         |     Mode |    Packed | vs zstd file by file | Pack MB/s | Unpack MB/s | Search | Fetch one file: smallest, median, largest | Tier | Same bytes |
| :------------------------------------------- | -------: | --------: | -------------------: | --------: | ----------: | -----: | ----------------------------------------: | ---: | ---------: |
| zstd -19 --long=31                           | per-file | 255.80 MB |                 1.00 |      2.90 |      360.58 |  2.2 s |                                           | read |          ✅ |
| **bench proto archive, zstd -19 per stream** | appended | 245.35 MB |                 1.04 |      2.57 |      244.08 |  1.5 s |                    0.01 s, 0.08 s, 0.42 s | read |          ✅ |
| **bench proto archive, zstd -9 per stream**  | appended | 252.04 MB |                 1.01 |      5.00 |      275.73 |  1.4 s |                    0.01 s, 0.07 s, 0.41 s | read |          ✅ |

Search on the packed `public-agents-screens`, the same pattern with every tool that searches (its command is in the report):

| Tool               | One tar | File by file |
| :----------------- | ------: | -----------: |
| zstd -19 --long=31 |   1.1 s |        2.2 s |

**`public-agents-subset` (2026-12-04, 2026-12-05): 499 files, 100.0 MB, packed as one tar**

| Tool                                                       |  Packed | Ratio | vs zstd | vs equally fast | Pack MB/s | Unpack MB/s |    Tier | Peak memory | Same bytes |
| :--------------------------------------------------------- | ------: | ----: | ------: | --------------: | --------: | ----------: | ------: | ----------: | ---------: |
| zpaq -m5                                                   | 3.58 MB | 27.9× |    1.38 |            1.28 |      0.35 |        0.39 | archive |     874 MiB |          ✅ |
| **bench proto cm, context mixing per kind of stream**      | 3.71 MB | 27.0× |    1.33 |            1.24 |      0.46 |        1.10 | archive |     523 MiB |          ✅ |
| **bench proto cm, orders and match model only**            | 3.86 MB | 25.9× |    1.28 |            1.19 |      0.66 |        1.35 | archive |     486 MiB |          ✅ |
| **bench proto cm, tables of up to 2^18 slots**             | 4.23 MB | 23.6× |    1.17 |            1.09 |      0.65 |        1.21 | archive |     527 MiB |          ✅ |
| **bench proto lz, best of zstd, LZMA2, brotli per stream** | 4.23 MB | 23.6× |    1.17 |            1.09 |      0.74 |      126.62 |    read |     715 MiB |          ✅ |
| **bench proto, zstd -19 per stream**                       | 4.51 MB | 22.2× |    1.09 |            1.02 |      5.35 |      147.33 |    read |     455 MiB |          ✅ |
| bsc -b1024 -e2                                             | 4.59 MB | 21.8× |    1.08 |            1.59 |     30.22 |       43.00 | archive |     234 MiB |          ✅ |
| brotli -q 11 --large_window=30                             | 4.60 MB | 21.7× |    1.07 |            1.00 |      0.78 |      288.79 |    read |     846 MiB |          ✅ |
| xz -9e                                                     | 4.64 MB | 21.5× |    1.06 |            0.99 |      1.51 |      279.84 |    read |     674 MiB |          ✅ |
| zstd -19 --long=31                                         | 4.94 MB | 20.3× |    1.00 |            0.93 |      2.40 |      703.71 |    read |     248 MiB |          ✅ |
| 7z -m0=PPMd -mx=9                                          | 4.97 MB | 20.1× |    0.99 |            0.92 |      8.87 |       10.65 | archive |     264 MiB |          ✅ |
| zli --profile serial -l 9                                  | 7.30 MB | 13.7× |    0.68 |               - |     52.22 |      430.52 |    read |     213 MiB |          ✅ |

**`public-agents-subset`, file by file**

| Tool                                                       |  Packed | Ratio | vs zstd | vs equally fast | Pack MB/s | Unpack MB/s |    Tier | Peak memory |       Same bytes |
| :--------------------------------------------------------- | ------: | ----: | ------: | --------------: | --------: | ----------: | ------: | ----------: | ---------------: |
| **bench proto cm, context mixing per kind of stream**      | 5.42 MB | 18.5× |    1.18 |            1.14 |      0.36 |        0.69 | archive |     406 MiB |                ✅ |
| zpaq -m5                                                   | 5.49 MB | 18.2× |    1.17 |            1.07 |      0.38 |        0.36 | archive |     844 MiB |                ✅ |
| brotli -q 11 --large_window=30                             | 5.86 MB | 17.1× |    1.09 |            1.05 |      0.84 |       47.19 |    read |     686 MiB |                ✅ |
| xz -9e                                                     | 6.16 MB | 16.2× |    1.04 |            1.00 |      1.55 |       47.18 |    read |     656 MiB |                ✅ |
| bsc -b1024 -e2                                             | 6.17 MB | 16.2× |    1.04 |            1.38 |     13.45 |       16.13 |    read |     188 MiB |                ✅ |
| **bench proto lz, best of zstd, LZMA2, brotli per stream** | 6.31 MB | 15.8× |    1.01 |            0.98 |      0.62 |       46.77 |    read |     625 MiB |                ✅ |
| zstd -19 --long=31                                         | 6.40 MB | 15.6× |    1.00 |            0.96 |      1.76 |       31.05 |    read |     230 MiB |                ✅ |
| **bench proto, zstd -19 per stream**                       | 6.91 MB | 14.5× |    0.93 |            0.89 |      4.62 |       58.56 |    read |     305 MiB |                ✅ |
| 7z -m0=PPMd -mx=9                                          | 7.76 MB | 12.9× |    0.83 |            0.80 |      6.07 |        6.76 |    read |     264 MiB |                ✅ |
| clp-s --compression-level 19                               | 8.30 MB | 12.0× |    0.77 |            0.74 |      0.42 |        9.38 |    read |     640 MiB | ❌ same JSON only |
| zli --profile serial -l 9                                  | 8.54 MB | 11.7× |    0.75 |               - |     14.19 |       19.57 |    read |     176 MiB |                ✅ |

**Trained dictionaries (measure split of `public-agents-subset`)**

Tools that train are trained on 399 files of `public-agents-subset` (14.4 MB) and measured on the other 100 files (85.6 MB); the dictionary counts in the size.

| Tool                                                                       | One tar | vs zstd | File by file | vs zstd | Training |
| :------------------------------------------------------------------------- | ------: | ------: | -----------: | ------: | -------: |
| **bench proto cm, context mixing per kind of stream (measure split)**      |   30.1× |    1.33 |        27.2× |    1.28 |          |
| **bench proto lz, best of zstd, LZMA2, brotli per stream (measure split)** |   27.4× |    1.21 |        24.6× |    1.15 |          |
| **bench proto, zstd -19 per stream (measure split)**                       |   25.5× |    1.13 |        22.6× |    1.06 |          |
| **bench proto, zstd -19 per stream -D 110 KiB**                            |   23.3× |    1.03 |        22.2× |    1.04 |   0.92 s |
| zstd -19 --long=31 (measure split)                                         |   22.6× |    1.00 |        21.3× |    1.00 |          |
| zstd -19 --long=31 -D 110 KiB                                              |   21.1× |    0.93 |        20.9× |    0.98 |   19.6 s |
| zstd -19 --long=31 -D 1 MiB                                                |   20.6× |    0.91 |        20.4× |    0.96 |   27.2 s |
| zli --profile lz (trained)                                                 |   15.7× |    0.69 |        15.3× |    0.72 |  309.8 s |

Search on the packed `public-agents-subset`, the same pattern with every tool that searches (its command is in the report):

| Tool                         | One tar | File by file |
| :--------------------------- | ------: | -----------: |
| zstd -19 --long=31           |  0.14 s |        4.9 s |
| clp-s --compression-level 19 |         |        9.2 s |

</details>

Full reports with versions, training times and every column: `public-agents-rest` [2026-12-07-public-agents-rest](results/2026-12-07-public-agents-rest/report.md); `public-agents-holdout` [2026-12-07-public-agents-holdout](results/2026-12-07-public-agents-holdout/report.md); `public-agents-screens` [2026-12-07-public-agents-screens](results/2026-12-07-public-agents-screens/report.md); `public-agents-subset` [2026-12-04-public-agents-subset-text-compressors](results/2026-12-04-public-agents-subset-text-compressors/report.md), [2026-12-05-public-agents-subset-cm](results/2026-12-05-public-agents-subset-cm/report.md).
<!-- bench:end -->

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this work, as defined in the Apache-2.0 license, shall be dual licensed as above, without
any additional terms or conditions.
