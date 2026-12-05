# 0033: Prototype B as an entry of bench run, with two variants

- Status: accepted
- Date: 2026-12-05

## Context

The coder of prototype B ([ADR 0031](0031-context-mixing-core-for-prototype-b.md),
[ADR 0032](0032-models-per-kind-of-stream-and-a-learning-mixer.md)) was measured only with
`bench proto bits`: bits per byte of the bare streams, without framing, without the time of
splitting and rebuilding, and without peak memory. The comparison of the prototypes
([ADR 0022](0022-competing-prototypes-the-best-result-wins.md)) needs B as an entry of
`bench run`, through the interface of
[ADR 0025](0025-one-interface-for-the-prototypes-and-their-bytes-per-stream.md), in tar mode
and file by file, next to the bar and prototype A, with its times and memory, and its two
main knobs (the size of the tables and the number of models) as variants.

## Decision

1. **A prototype `fields-cm`** (`bench/src/proto/mixing.rs`). It splits as prototype 1
   (`fields-zstd`) and codes the frames of each kind (skeletons, values, store, codes,
   fallback, tar headers) one after the other through one model of that kind, as
   `bench proto bits` does; the index is coded on its own. The packed file: a magic, the
   length of the index and the coded index, the length of every other frame, then per kind the
   length of its coded bytes and the bytes. The index names the streams, so their kinds; with
   the lengths that is all the coder needs. Packing decodes again and compares, as every
   prototype does. Unpacking refuses bytes left over and lengths that cannot be reserved.
2. **No dictionary.** The model learns while it codes. `bench proto train` writes an empty
   dictionary for B, pack and unpack refuse a non-empty one, and the built-in list has no `-D`
   entry for B (the test of the built-in list asks B only for pack and unpack).
3. **Two variants turn the knobs** (`cm::Settings`), each with its own magic:
   `fields-cm-small` allows tables of up to 2^18 instead of 2^22 slots per context, a
   sixteenth of the memory; `fields-cm-orders` keeps only the contexts of the last 0 to 6
   bytes and the match model, dropping those of the structure (words, record before, field
   path). They are measured in tar mode only.
4. **One entry in the built-in list**: `fields-cm` on all files, tar and file by file (2
   runs, about 12 minutes on the subset). Its measure split and the two variants are only in
   `results/tools-public-agents-subset-cm.json`, the list of the measurement below; the test
   of the built-in list looks for the variants there.
5. **The built-in list on the subset as two runs.** Summed from the times of their steps in
   the reports of `results/`, the built-in list takes about 61 minutes on the subset without
   B and about 73 with it, more than one measurement run of an hour; ADR 0023's "the fixed
   subset still fits one run" no longer holds. `results/tools-built-in-bar.json` holds the
   tools of the bar (about 45 minutes), `results/tools-built-in-prototypes.json` the
   prototypes with the two zstd baselines they are compared with (about 30 minutes); a test
   checks that together they are the built-in list, entry for entry.

Measured on `public-agents-subset` only (ADR 0022), with
`scripts/bench-image.sh --run public-agents-subset --tools results/tools-public-agents-subset-cm.json`,
which runs the bar (zstd, bsc, PPMd, OpenZL, clp-s), prototype A
(`fields-lz`) and the four B entries
([report](../../results/2026-12-05-public-agents-subset-cm/report.md)):

| entry | tar vs zstd | per file vs zstd | tar pack s | tar unpack s | tar pack / unpack peak MiB |
| :--- | ---: | ---: | ---: | ---: | ---: |
| `zstd -19 --long=31` | 1.00 | 1.00 | 42 | 0.1 | 248 / 100 |
| prototype A, `fields-lz` | 1.17 | 1.01 | 136 | 0.8 | 715 / 376 |
| **prototype B, `fields-cm`** | **1.33** | **1.18** | 216 | 91 | 523 / 448 |
| `fields-cm`, measure split | 1.33 | 1.28 | 198 | 96 | 453 / 338 |
| `fields-cm-small` (2^18) | 1.17 | – | 153 | 83 | 527 / 363 |
| `fields-cm-orders` | 1.28 | – | 152 | 74 | 486 / 402 |

B packs the subset to 0.297 bits per byte in tar mode, 12 % smaller than A, and file by file
1.18 times smaller than zstd where A reaches 1.01 (on the measure split 1.28 against A's
1.15). The packed file costs 396 bytes more than the streams in `bench proto bits` (ADR 0032).
The knobs: tables of 2^18 slots make B 14 % larger, as large as A; without the contexts of the
structure it is 4 % larger (the value streams 23 %, the store 2 %). `zpaq -m5`, the context
mixing of the bar, still packs the subset 1.38 times smaller than zstd in tar mode
([report](../../results/2026-12-04-public-agents-subset-text-compressors/report.md)).

On the fixed sample of the measure split ([docs/testset.md](../testset.md#fixed-sample)), with
`bench run public-agents-subset-sample --tools results/tools-public-agents-subset-sample-cm.json`
([report](../../results/2026-12-05-public-agents-subset-sample-cm/report.md)), B needs 0.605
bits per byte as one tar (1.34 times smaller than zstd), as small as `zpaq -m5` (0.607) and
46 % larger than the upper bound `paq8px -8` (0.415,
[report](../../results/2026-12-04-public-agents-subset-sample/report.md)); it packs in 11 s
and unpacks in 5 s where paq8px takes 601 s and 539 s.

Rejected:

- *Priming the model with a trained sample, as a dictionary for B*: would help file by file,
  where every file starts with an empty model, but is a design of its own (what to keep, how
  large); left for a follow-up if the comparison report asks for it.
- *Each stream coded on its own*: the coder needs the streams of a kind together to learn
  across them ([ADR 0032](0032-models-per-kind-of-stream-and-a-learning-mixer.md)).
- *Every B entry in the built-in list* (measure split, both variants): six runs, about 29
  minutes on the subset, for numbers this ADR already records.

## Consequences

- Prototype B is the smallest prototype on the subset, just above the 1.3 of the no-go
  threshold ([ADR 0001](0001-measure-before-building.md)) in tar mode; the comparison report
  decides on data no prototype has seen.
- Slow: on the measure split, as one tar, about 0.43 MB/s to pack (which decodes once more to
  check) and 0.89 MB/s to unpack, single-threaded; A unpacks more than a hundred times faster.
  On the subset memory stays below 530 MiB, as the tables are sized by the bytes of a kind and
  freed kind by kind; the smaller tables save almost nothing at the peak, which the input and
  its frames set.
- The aims set for prototype B are not reached on the subset: it packs 1.33 times smaller
  than `zstd -19 --long` in tar mode and 1.18 times file by file instead of at least 1.5, and
  0.43 MB/s instead of some MB/s.
- Times vary: the tar run of `fields-cm` on all files of the subset overlapped with a second B
  process on the same machine for part of its time, so its 216 s and 91 s do not reproduce;
  the speeds above are from the measure split, 85 % of the bytes, which ran without a second
  B process.
- On the whole set `public-agents` only the round trip was checked (ADR 0022), as two runs of
  `fields-cm` one after the other, each under an hour:
  `scripts/bench-image.sh --run public-agents --tools results/tools-public-agents-cm.json`
  (tar mode) and the same with `results/tools-public-agents-cm-per-file.json` (file by file).
  Every file came back byte for byte, 988 of 988 in tar mode and file by file. Packing took
  about 21 minutes in tar mode and 24 file by file, unpacking 9 and 11, with a peak of 2.3 GiB
  in tar mode and 1.1 GiB file by file; the file-by-file run shared the machine with other
  work, but with no second B process. Their sizes are not published; the comparison report
  measures them.
- Two B measurements on one machine slow each other to less than half their speed, as both
  work through large tables: run them one after the other.
- Every kind is coded even when empty, two bytes each: in file by file mode 2 KB of 5.4 MB.
- The built-in list grows by two runs of B, about 12 minutes on the subset; a full
  measurement of the subset is two runs from now on (decision 5).
