# 0029: Near-duplicate long strings as deltas against the most similar earlier one

- Status: accepted
- Date: 2026-12-05

## Context

Prototype A ([ADR 0022](0022-competing-prototypes-the-best-result-wins.md)) wants a long string
that almost repeats an earlier one (a file before and after an edit, a repeated test run) to
cost only its difference. The analysis of
[ADR 0024](0024-near-duplicates-found-with-minhash.md) found that a large share of the bytes of
long strings in `public-agents-subset` is near-duplicate, and that a delta is much smaller than
the string compressed alone. But prototype 1 compresses the whole store of long strings as one
zstd stream with a window of 2 GiB
([ADR 0020](0020-prototype-streams-each-compressed-with-zstd.md)), and zstd finds many of these
repeats in its window already. So the measure is prototype 1 itself, through the interface of
[ADR 0025](0025-one-interface-for-the-prototypes-and-their-bytes-per-stream.md). The archive
of phase L2 must stay appendable, so a delta may only refer to an earlier string.

## Decision

1. **A prototype of its own**, `fields-delta`, with entries in the built-in list of `bench run`
   next to those of `fields-zstd`. It packs exactly as prototype 1, except for the store of long
   strings; its packed files start with their own magic, so neither prototype unpacks the
   other's files.
2. **The reference is found with MinHash**, the index of ADR 0024, now one module shared by
   `bench analyze --near-duplicates` and the prototype. The index keeps only the signatures;
   the strings stay with their owner, so the store is not held twice. For each entry of the
   store without base64, in the order first seen, the most similar earlier entry without base64
   is the reference.
3. **The delta is copy and insert, not a zstd frame:** copies of at least 128 bytes from the
   reference, found by the 64-byte windows at every multiple of 64 in the reference, grown
   backwards and forwards, and the bytes between them. A copy says where it starts as a step
   from where the copy before it ended, so an edit costs a small number. The delta is kept only
   when its copies hold at least half of the string.
4. **The inserted bytes stay in the text of the store**, where zstd sees them next to the
   other text and can still find shorter repeats; the copies go to a third stream of the store,
   compressed like every stream. Both count as `store` in the packed bytes per kind of stream.
   Every delta names how many entries back its reference is.
5. **The thresholds were chosen on `public-agents-subset` only** (ADR 0022), in tar mode:
   with half of the string copied, copies of at least 16 or 32 bytes made the packed store
   larger than without deltas, 64 and more smaller; 96 to 256 bytes gave about the same, 128
   the smallest. With 128, keeping a delta from a quarter or from half of the string copied
   gave about the same, and asking for 97 % or more saved less. Each variant was measured by
   changing `WINDOW` in `bench/src/proto/delta.rs` (the shortest copy is twice it) or the share
   in `Earlier::delta`, building `bench`, and packing the files of the subset as one tar
   archive in path order (`tar --sort=name --format=ustar`) with
   `bench proto pack --prototype fields-delta --streams <file>`; the table gives `store` from
   that file. For the chosen variant and for no deltas it is the same as in the tar runs of
   `bench run` (see Consequences).

   | shortest copy | delta kept from copied | packed store bytes |
   | ---: | ---: | ---: |
   | no deltas | | 3657528 |
   | 16 | 50 % | 3985928 |
   | 32 | 50 % | 3776324 |
   | 32 | 90 % | 3702431 |
   | 32 | 97 % | 3637319 |
   | 64 | 50 % | 3630475 |
   | 96 | 50 % | 3620338 |
   | **128** | **50 %** | **3618481** |
   | 128 | 25 % | 3620101 |
   | 128 | 97 % | 3634269 |
   | 128 | 99 % | 3641455 |
   | 192 | 50 % | 3620511 |
   | 256 | 50 % | 3620160 |

Rejected:

- *zstd with the reference as prefix* (`ZSTD_CCtx_refPrefix`, as measured in ADR 0024): each
  delta would be a frame of its own with fresh entropy tables, compressed bytes that the zstd
  of the store cannot compress again, while a copy and insert delta leaves the inserted text to
  that zstd.
- *A reference to any later string*, or the best of all strings: breaks appending.
- *Containment instead of Jaccard similarity* to find the reference: the copies already decide
  whether a delta is kept; a second index is left for a follow-up if the numbers ask for it.

## Consequences

- On the subset deltas save little: in tar mode over all files the packed store shrinks from
  3657528 to 3618481 bytes and the packed size from 4510507 to 4471460 bytes, 1.10 instead of
  1.09 times smaller than `zstd -19 --long=31`; per file 6885084 instead of 6912587 bytes
  ([report](../../results/2026-12-05-public-agents-subset-deltas/report.md), from
  `bench run public-agents-subset --tools results/tools-prototypes.json` in the benchmark
  image). zstd over the whole store already finds most near-duplicates. Ordering similar
  strings next to each other is a different lever (LP-42).
- That list measures against zstd only. OpenZL and clp-s on the same subset are in the full
  run of the built-in list
  ([report](../../results/2026-12-04-public-agents-subset/report.md), from
  `scripts/bench-image.sh --run public-agents-subset`): against the same zstd baseline
  `zli --profile serial -l 9` packs 0.68 times as small in tar mode and 0.75 per file,
  `zli --profile lz (trained)` 0.68 and 0.71 on the measure split, and
  `clp-s --compression-level 19` 0.77 per file (JSON-equal, not bit-exact); prototype A packs
  1.10 times as small in tar mode and 0.93 per file.
- On the whole set `public-agents` only the round trip was checked (ADR 0022):
  `bench run public-agents --tools results/tools-public-agents-deltas.json` in the benchmark
  image, the three entries of prototype A, gave every file back byte for byte: 988 of 988 in
  tar mode and file by file, and 198 of 198 of the measure split in both modes, also with the
  dictionary trained on the other 790 files. Its sizes are not published; the comparison
  report LP-54 measures them.
- Packing costs a MinHash signature per long string and a hash table per reference; unpacking
  only copies. Signatures cost 256 bytes per distinct long string while packing.
- The packed bytes of prototype 1 do not change; a golden file pins those of prototype A.
