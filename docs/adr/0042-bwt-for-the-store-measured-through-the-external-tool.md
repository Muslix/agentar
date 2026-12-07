# 0042: BWT for the store, measured through the external tool bsc

- Status: accepted
- Date: 2026-12-07

## Context

The store of long strings is about 80 % of what prototype 1 packs on `public-agents-subset`
in tar mode. zstd at level 19 packs it smallest among the zstd levels but slowly (about 15 s of
the pack time); at level 9 prototype 1 packs in about 2 s, about as fast as `bsc` on the raw
files, but larger than it (5209629 against 4591942 bytes). A block-sorting coder
(BWT) packs text like the store small and fast. libbsc does that, and the benchmark image
already builds its command line tool for the `bsc -b1024 -e2` entry of the bar. ADR 0030
rejected bsc inside the prototypes: there is no Rust crate of libbsc, and binding its C++
needs `unsafe`, which the workspace forbids.

## Decision

`bench proto pack --store-coder bsc` codes the frames of the store of prototype 1 with the
external tool bsc, `bsc e IN OUT -b1024 -e2` and `bsc d IN OUT`, the settings of the bar entry,
in place of zstd; every other frame stays zstd at the chosen level. It works with and without
`--transforms line-numbers`; each has a magic of its own (`agentar-bsc-1`,
`agentar-lines-bsc-1`), so `bench proto unpack` needs no option. A frame stays stored when
bsc does not make it smaller, as with zstd.

The packer stays pure: it is given a store coder, as it is given the clock, and the process
runs at the edge (`bench/src/proto/bsc.rs`), which writes the frame to a scratch file next to
the output and reads the result back. A missing or failing bsc fails pack and unpack with an
error that says so. It is a measuring aid for the benchmark image, not a part of agentar.

Not built here: a BWT coder of our own or a binding to libbsc. Either needs, before it can
replace the external tool:

- a binding: an exception to `unsafe_code = "forbid"` for one small crate (its own ADR), a C++
  compiler in the build, a fuzz target for the decoder, and the libbsc license (Apache-2.0)
  in `docs/dependencies.md`;
- a coder of our own in safe Rust: a suffix array in linear time for the forward transform,
  the inverse transform, and an entropy stage as strong as the one of libbsc (adaptive
  context modelling after the transform); a simpler move-to-front and entropy stage gives up
  part of the gain. Property tests for the round trip and a fuzz target for the decoder, as
  for every parser of untrusted input.

## Measured

`scripts/bench-image.sh --run public-agents-subset --tools results/tools-public-agents-subset-speed.json`,
[report](../../results/2026-12-07-public-agents-subset-bsc-store/report.md), on a runner shared
with other jobs, so times are a guide only (ADR 0001, addendum rule 5). Tar mode:

| entry | store bytes | packed bytes | vs baseline | vs equally fast | pack s | unpack s | tier |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | :--- |
| `bench proto, zstd -9 per stream` | 4248106 | 5209629 | 0.95 | 1.14 | 1.95 | 0.45 | read |
| `bench proto, zstd -9 per stream, store bsc` | 3515238 | 4476759 | 1.10 | 1.03 | 3.75 | 1.31 | archive |
| `bench proto, zstd -19 per stream` | 3657528 | 4510507 | 1.09 | 1.02 | 15.61 | 0.45 | read |
| `bench proto, zstd -9 per stream, line numbers out, store bsc` | 3200286 | 4169071 | 1.18 | 1.10 | 3.74 | 1.32 | archive |
| `bench proto, zstd -19 per stream, line numbers out` | 3271319 | 4131254 | 1.20 | 1.11 | 14.29 | 0.44 | read |

The equally fast tool of both bsc entries is `bsc -b1024 -e2` on the raw files (4591942 bytes,
2.01 s). With bsc the store is 17 % smaller than with zstd -9 and 4 % smaller than with
zstd -19, and prototype 1 packs about four times as fast as at level 19 for about the same
size. Unpacking runs bsc, so both entries are archive tier, as bsc itself. Per file, where
each file is a block of its own and every frame of the store a process, the bsc entries lose
(0.93 and 0.97 vs baseline, 0.90 and 0.94 vs equally fast).

## Consequences

- The comparison report (LP-54) has a fast entry of the archive tier at about the size of
  prototype 1 at level 19, from the same tool the bar measures.
- Whether a BWT coder of our own is worth building is decided there; the work it needs is
  listed above. Until then the entries need the benchmark image.
- The times include bsc as a process and its files, and the check after packing runs `bsc d`
  once more; a coder in the same process would save part of that.
