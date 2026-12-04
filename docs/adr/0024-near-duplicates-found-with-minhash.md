# 0024: Near-duplicate long strings found with MinHash, measured with a zstd prefix

- Status: accepted
- Date: 2026-12-04

## Context

Prototype A ([ADR 0022](0022-competing-prototypes-the-best-result-wins.md)) wants to store a
long string that almost repeats an earlier one (a file before and after an edit, a test run
repeated) as a delta against it. Before deltas are built we need to know how many bytes of the
long strings are near duplicates and what a delta saves. The byte classes of `bench analyze`
([ADR 0012](0012-bench-analyze-byte-classes.md)) only find exact repeats. Comparing every long
string with every earlier one is quadratic: the subset alone holds about 86 000 long strings.
The output must stay numbers only, and the run on the subset has to stay under five minutes.

## Decision

1. **A flag of `bench analyze`**, `--near-duplicates`, prints its own table per source instead
   of the byte classes. `bench run` does not run it: the classes stay as they are, and analyses
   outside the subset are left to the comparison report (ADR 0022).
2. **Per source**, as the store of long strings in the prototype
   ([ADR 0017](0017-long-strings-stored-once-per-source.md)): a long string (64 bytes or more
   between the quotes, as written) is compared with the earlier long strings of its source.
3. **Exact duplicates first**, by the BLAKE3 of their bytes.
4. **MinHash over 8-byte shingles** for the rest: 64 hash functions, an LSH index of 16 bands of
   4 places, at most the 8 newest strings per bucket. The candidate whose signature agrees in
   the most places (at least half) is the most similar earlier string; for it the exact Jaccard
   similarity of the two shingle sets is computed. The difference is one minus that similarity;
   under 10 % and 10 to 30 % are near, everything else is new.
5. **The delta is zstd with a prefix:** every string that is not an exact duplicate is
   compressed with zstd -19 alone, a near one also with the earlier string as prefix
   (`ZSTD_CCtx_refPrefix`); the smaller of the two counts, as a packer would choose per string.

Rejected: comparing every pair (quadratic); edit distance as the difference (quadratic per
pair, and the shingle sets already tell how much is shared); SimHash (one fingerprint per
string estimates no share of shingles, which the tiers need); the earlier string as a zstd
dictionary instead of a prefix (a prefix is exactly a delta against one earlier string, and a
dictionary would be built for every string anew); a crate for MinHash (the hashing and the
index fit into one small file, no new dependency).

## Consequences

- No new dependency: `blake3` and `zstd` are there for the prototype (ADR 0017, ADR 0020).
- The nearest string is an estimate: a closer one can be missed when no band matches, and the
  bucket limit drops older strings of very common bands. The tiers use the exact similarity of
  the string that was found.
- Jaccard similarity punishes strings of different length: a short string inside a long one
  counts as new, although a delta would pay. Containment is not measured.
- The saving is against each string compressed alone. zstd over a whole stream finds many of
  the same repeats in its window, so this is not what deltas add to the prototype; the
  prototype with deltas measures that.
- Every distinct long string of a source stays in memory while the source is read, plus 256
  bytes of signature each: about 120 MiB peak on the subset.
