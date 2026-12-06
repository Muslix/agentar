# agentar

**An archive for the logs of AI agents: smaller than zstd, appendable, searchable without
unpacking, and every file comes back bit for bit.**

[![ci](https://github.com/Muslix/agentar/actions/workflows/ci.yml/badge.svg)](https://github.com/Muslix/agentar/actions/workflows/ci.yml)
[![license: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)
![status: research](https://img.shields.io/badge/status-research-orange)

> [!IMPORTANT]
> agentar is in its research phase. There is nothing to install yet. The line above is the
> goal; the [benchmark](#benchmark) at the end shows how far the prototypes are, measured on
> public data.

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
| clp-s (CLP for JSON) | ⚠️ 1.3× larger | ✅ | ✅ | ❌ |
| Parquet via DuckDB | not measured | ✅ SQL on converted data | ❌ | ❌ |
| **agentar (goal)** | **2× smaller** | ✅ | ✅ | ✅ |

Sizes from the [benchmark](#benchmark) on 100 MB of public agent logs. Why the others fall
short, with sources and a round-trip test, is in [docs/competitors.md](docs/competitors.md).
Two examples: clp-s rewrites what it stores (whitespace, `\uXXXX` escapes, final newlines)
and returns `18446744073709551615` as `-1` without an error; OpenZL is bit-exact, but its
command line has no JSON support yet, so on these logs it packs like a weaker zstd.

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

## Status and plan

The first prototype is bit-exact on all 988 files of the public test set, but far from the 2×
goal. After taking the structure apart, two thirds of the bytes are long strings: code, tool
output and text written by a model. How small those get decides everything, so phase 0 now
compares different ways of packing them. Where each stands on the subset is in the
[benchmark](#benchmark) below:

| Step | Method | State |
| --- | --- | --- |
| Measuring tools | `bench`: fetch, analyze, run, report; pinned image with zstd, xz, brotli, bsc, 7-Zip, zpaq, paq8px, OpenZL, clp-s, preflate-rs, Lepton, JPEG XL | ✅ done |
| Prototype 1 | field streams, long strings stored once, zstd per stream | ✅ measured |
| Wider baseline | brotli, bsc, PPMd, zpaq on the subset; paq8px as an upper bound on a sample | ✅ measured |
| Prototype A | structure + LZ, with deltas for near-duplicate strings | ✅ measured on the subset |
| Prototype B | structure + context mixing: bitwise prediction, arithmetic coding | ✅ measured on the subset |
| Prototype C | a small language model as predictor, as a limit test | planned |
| Screenshots | a public test set with images; base64 stored as binary; lossless repacking of the images measured | ✅ measured |
| Go/no-go | the best prototype per class of logs against the thresholds | open |

Logs with screenshots are a class of their own. On `public-agents-screens` (137 files,
603 MB from five public sources) base64 images are 65.3 % of the bytes and 84.3 % of what
`zstd -19 --long=31` keeps of them: as one tar it writes 244 002 232 bytes (2.47), prototype B
230 937 077 (2.61, 1.06 times smaller), and with every image emptied 38 372 608 and 35 186 858
(1.09 times smaller). PNG and JPEG files are compressed already, so the images, not the text, set
the size. Tools that repack them losslessly and give every file back byte for byte make the 539
PNG files of the set 41.2 % smaller (preflate-rs) and the 167 JPEG files about 30 % (Lepton);
added up by hand from separate runs, not measured in one packer, that would put the screenshot
logs near 1.47 times smaller than zstd. agentar does not repack images in phase 0; the numbers
are input for a recompressor of its own. Commands and tables:
[measuring.md](docs/measuring.md#the-logs-with-screenshots),
[analysis.md](docs/analysis.md#lossless-image-recompression),
[ADR 0039](docs/adr/0039-image-recompressors-measured-on-the-images-of-the-logs.md).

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
packer itself is written before the go/no-go decision.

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

Measured on the public test set ([docs/testset.md](docs/testset.md)): agent trajectories of
Claude Code-style, OpenHands and DeepSWE runs, MIT-licensed, in three JSONL formats. Charts and
tables name each tool as `bench run` does: OpenZL is its command line `zli`. The numbers on the
subset are development values, because the prototypes are tuned on it; the go/no-go is decided
on the hold-out set, data no prototype saw
([ADR 0022](docs/adr/0022-competing-prototypes-the-best-result-wins.md)).

<!-- bench:start -->
The charts show the subset `public-agents-subset` from the tables below, agentar's prototypes highlighted; variants of a prototype are in the tables only.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/bench-size-tar-dark.svg">
  <img alt="Packed size against zstd, 100.0 MB as one tar, higher is better: zpaq -m5 1.38×; bench proto cm, context mixing per kind of stream 1.33× (agentar prototype); bench proto lz, best of zstd, LZMA2, brotli per stream 1.17× (agentar prototype); bench proto, zstd -19 per stream 1.09× (agentar prototype); bsc -b1024 -e2 1.08×; brotli -q 11 --large_window=30 1.07×; xz -9e 1.06×; zstd -19 --long=31 1.00× (baseline); 7z -m0=PPMd -mx=9 0.99×; zli --profile serial -l 9 0.68×; minimum 1.3×, goal 2×" src="docs/img/bench-size-tar-light.svg" width="720">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/bench-size-files-dark.svg">
  <img alt="Packed size against zstd, 100.0 MB file by file, higher is better: bench proto cm, context mixing per kind of stream 1.18× (agentar prototype); zpaq -m5 1.17×; brotli -q 11 --large_window=30 1.09×; xz -9e 1.04×; bsc -b1024 -e2 1.04×; bench proto lz, best of zstd, LZMA2, brotli per stream 1.01× (agentar prototype); zstd -19 --long=31 1.00× (baseline); bench proto, zstd -19 per stream 0.93× (agentar prototype); 7z -m0=PPMd -mx=9 0.83×; clp-s --compression-level 19 0.77× (same JSON, not same bytes); zli --profile serial -l 9 0.75×; minimum 1.3×, goal 2×" src="docs/img/bench-size-files-light.svg" width="720">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/bench-pack-time-dark.svg">
  <img alt="Time to pack 100.0 MB as one tar, lower is better: zli --profile serial -l 9 1.9 s; bsc -b1024 -e2 3.3 s; 7z -m0=PPMd -mx=9 11.3 s; bench proto, zstd -19 per stream 18.7 s (agentar prototype); zstd -19 --long=31 41.7 s; xz -9e 66.3 s; brotli -q 11 --large_window=30 128.8 s; bench proto lz, best of zstd, LZMA2, brotli per stream 136.0 s (agentar prototype); bench proto cm, context mixing per kind of stream 215.8 s (agentar prototype); zpaq -m5 285.3 s" src="docs/img/bench-pack-time-light.svg" width="49%">
</picture>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/bench-pack-memory-dark.svg">
  <img alt="Peak memory while packing 100.0 MB as one tar, lower is better: zli --profile serial -l 9 213 MiB; bsc -b1024 -e2 234 MiB; zstd -19 --long=31 248 MiB; 7z -m0=PPMd -mx=9 264 MiB; bench proto, zstd -19 per stream 455 MiB (agentar prototype); bench proto cm, context mixing per kind of stream 523 MiB (agentar prototype); xz -9e 674 MiB; bench proto lz, best of zstd, LZMA2, brotli per stream 715 MiB (agentar prototype); brotli -q 11 --large_window=30 846 MiB; zpaq -m5 874 MiB" src="docs/img/bench-pack-memory-light.svg" width="49%">
</picture>

Measured with `bench run` on 12th Gen Intel(R) Core(TM) i3-12100 (4 logical cores), one thread per tool. **Ratio** is original size over packed size; **vs zstd** is the ratio over the ratio of `zstd -19 --long=31` on the same files in the same run, so above 1.00 means smaller than zstd. agentar's prototypes (`bench proto`) are in bold. This block is written by `bench report --readme README.md results/2026-12-04-public-agents-subset-text-compressors results/2026-12-05-public-agents-subset-cm results/2026-12-04-public-agents` from the `values.json` of these runs; `scripts/ci.sh` fails when it differs.

In short, against `zstd -19 --long=31` on the same files: **bench proto, zstd -19 per stream** 1.09 as one tar and 0.93 file by file on the subset, 1.03 as one tar and 0.98 file by file on the whole test set; **bench proto lz, best of zstd, LZMA2, brotli per stream** 1.17 as one tar and 1.01 file by file on the subset; **bench proto cm, context mixing per kind of stream** 1.33 as one tar and 1.18 file by file on the subset.

<details>
<summary>All numbers as tables</summary>

**Subset `public-agents-subset` (2026-12-04, 2026-12-05): 499 files, 100.0 MB, packed as one tar**

| Tool                                                       |  Packed | Ratio | vs zstd |    Pack |  Unpack | Peak memory | Same bytes |
| :--------------------------------------------------------- | ------: | ----: | ------: | ------: | ------: | ----------: | ---------: |
| zpaq -m5                                                   | 3.58 MB | 27.9× |    1.38 | 285.3 s | 253.4 s |     874 MiB |          ✅ |
| **bench proto cm, context mixing per kind of stream**      | 3.71 MB | 27.0× |    1.33 | 215.8 s |  91.2 s |     523 MiB |          ✅ |
| **bench proto cm, orders and match model only**            | 3.86 MB | 25.9× |    1.28 | 151.8 s |  74.0 s |     486 MiB |          ✅ |
| **bench proto cm, tables of up to 2^18 slots**             | 4.23 MB | 23.6× |    1.17 | 153.3 s |  82.6 s |     527 MiB |          ✅ |
| **bench proto lz, best of zstd, LZMA2, brotli per stream** | 4.23 MB | 23.6× |    1.17 | 136.0 s |  0.79 s |     715 MiB |          ✅ |
| **bench proto, zstd -19 per stream**                       | 4.51 MB | 22.2× |    1.09 |  18.7 s |  0.68 s |     455 MiB |          ✅ |
| bsc -b1024 -e2                                             | 4.59 MB | 21.8× |    1.08 |   3.3 s |   2.3 s |     234 MiB |          ✅ |
| brotli -q 11 --large_window=30                             | 4.60 MB | 21.7× |    1.07 | 128.8 s |  0.35 s |     846 MiB |          ✅ |
| xz -9e                                                     | 4.64 MB | 21.5× |    1.06 |  66.3 s |  0.36 s |     674 MiB |          ✅ |
| zstd -19 --long=31                                         | 4.94 MB | 20.3× |    1.00 |  41.7 s |  0.14 s |     248 MiB |          ✅ |
| 7z -m0=PPMd -mx=9                                          | 4.97 MB | 20.1× |    0.99 |  11.3 s |   9.4 s |     264 MiB |          ✅ |
| zli --profile serial -l 9                                  | 7.30 MB | 13.7× |    0.68 |   1.9 s |  0.23 s |     213 MiB |          ✅ |

**Subset, file by file**

| Tool                                                       |  Packed | Ratio | vs zstd |    Pack |  Unpack | Peak memory |       Same bytes |
| :--------------------------------------------------------- | ------: | ----: | ------: | ------: | ------: | ----------: | ---------------: |
| **bench proto cm, context mixing per kind of stream**      | 5.42 MB | 18.5× |    1.18 | 274.2 s | 144.8 s |     406 MiB |                ✅ |
| zpaq -m5                                                   | 5.49 MB | 18.2× |    1.17 | 264.9 s | 279.6 s |     844 MiB |                ✅ |
| brotli -q 11 --large_window=30                             | 5.86 MB | 17.1× |    1.09 | 119.6 s |   2.1 s |     686 MiB |                ✅ |
| xz -9e                                                     | 6.16 MB | 16.2× |    1.04 |  64.6 s |   2.1 s |     656 MiB |                ✅ |
| bsc -b1024 -e2                                             | 6.17 MB | 16.2× |    1.04 |   7.4 s |   6.2 s |     188 MiB |                ✅ |
| **bench proto lz, best of zstd, LZMA2, brotli per stream** | 6.31 MB | 15.8× |    1.01 | 161.9 s |   2.1 s |     625 MiB |                ✅ |
| zstd -19 --long=31                                         | 6.40 MB | 15.6× |    1.00 |  56.9 s |   3.2 s |     230 MiB |                ✅ |
| **bench proto, zstd -19 per stream**                       | 6.91 MB | 14.5× |    0.93 |  21.6 s |   1.7 s |     305 MiB |                ✅ |
| 7z -m0=PPMd -mx=9                                          | 7.76 MB | 12.9× |    0.83 |  16.5 s |  14.8 s |     264 MiB |                ✅ |
| clp-s --compression-level 19                               | 8.30 MB | 12.0× |    0.77 | 236.1 s |  10.7 s |     640 MiB | ❌ same JSON only |
| zli --profile serial -l 9                                  | 8.54 MB | 11.7× |    0.75 |   7.0 s |   5.1 s |     176 MiB |                ✅ |

**Trained dictionaries (measure split of the subset)**

Tools that train are trained on 399 files of the subset (14.4 MB) and measured on the other 100 files (85.6 MB); the dictionary counts in the size.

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

**Whole test set `public-agents` (2026-12-04): 988 files, 609.8 MB**

| Tool                                 | One tar | vs zstd | File by file | vs zstd |
| :----------------------------------- | ------: | ------: | -----------: | ------: |
| **bench proto, zstd -19 per stream** |   19.9× |    1.03 |        15.4× |    0.98 |
| zstd -19 --long=31                   |   19.3× |    1.00 |        15.8× |    1.00 |

</details>

Search on the packed subset, the same pattern with every tool that searches (its command is in the report):

| Tool                         | One tar | File by file |
| :--------------------------- | ------: | -----------: |
| zstd -19 --long=31           |  0.14 s |        4.9 s |
| clp-s --compression-level 19 |         |        9.2 s |

Full reports with versions, training times and every column: subset [2026-12-04-public-agents-subset-text-compressors](results/2026-12-04-public-agents-subset-text-compressors/report.md), [2026-12-05-public-agents-subset-cm](results/2026-12-05-public-agents-subset-cm/report.md); whole set [2026-12-04-public-agents](results/2026-12-04-public-agents/report.md).
<!-- bench:end -->

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this work, as defined in the Apache-2.0 license, shall be dual licensed as above, without
any additional terms or conditions.
