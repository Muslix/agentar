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
   copies of at least 16 or 32 bytes made the packed store larger than without deltas, 64 and
   more smaller; 96 to 256 bytes gave about the same, 128 the smallest. With 128, keeping a
   delta from a quarter or from half of the string copied gave about the same, and asking for
   97 % or more saved less.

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
- Packing costs a MinHash signature per long string and a hash table per reference; unpacking
  only copies. Signatures cost 256 bytes per distinct long string while packing.
- The packed bytes of prototype 1 do not change; a golden file pins those of prototype A.
