# 0023: Stronger text compressors in the bar

- Status: accepted
- Date: 2026-12-04

## Context

The bar so far is zstd, xz, OpenZL and clp-s ([ADR 0010](0010-benchmark-image-with-pinned-tools.md)).
The competing prototypes ([ADR 0022](0022-competing-prototypes-the-best-result-wins.md)) include
block sorting and context mixing, so before they are built we need to know how far established
text models get on agent logs: block sorting (bsc), PPM (7-Zip's PPMd), context mixing (zpaq,
paq8px) and brotli with a large window. Without these numbers a prototype could beat zstd and
still be worse than a tool anyone can install.

## Decision

1. **Four more entries in the built-in list** (`bench/tools.json`), measured like every other
   tool on all files, as one tar and file by file, in one thread:
   `brotli -q 11 --large_window=30` (the largest window, 1 GiB), `bsc -b1024 -e2` (blocks up
   to 1 GiB, so a test set below that size is one block, and the adaptive coder, which the tool
   calls its best compression), `7z -m0=PPMd -mx=9` (PPMd with order 32 and 192 MB of model
   memory) and `zpaq -m5` (its strongest built-in method).
2. **Pinned like the other tools:** brotli, 7-Zip and zpaq as Debian packages at exact versions
   from the snapshot; bsc and paq8px built from a pinned commit in their own stages. bsc is
   built without OpenMP, so it has one thread and needs no runtime library.
3. **paq8px only in the image.** It is the strongest of them, but in a manual trial on one core
   it packed and unpacked about 5 KB per second (1 MB of the subset took about three minutes in
   each direction, with 2 GiB of memory at `-8`): a 10 MB sample would take more than an hour in
   each direction, past the limit of one measurement run. It is built and checked by the
   self-test, so a later measurement on a small fixed sample only needs a list of tools and the
   sample. paq8px is GPL-2.0-or-later: it is run as a measuring tool and never linked or copied.

Rejected: cmix (slower than paq8px, with more memory); bsc with OpenMP (more threads, and the
other entries are single-threaded); zpaq on its default method (`-m1`, a fast LZ, which says
nothing about context mixing).

## Consequences

- `bench run` with the built-in list takes longer: zpaq is symmetric and the slowest entry,
  brotli at quality 11 the slowest to pack. The fixed subset still fits one run; the whole set
  is measured with a shorter list (`--tools`) or on a faster machine.
- Every report has these tools as reference points; ratios against the baseline stay against
  `zstd -19 --long=31`.
- `bench report` shows bits per byte next to the ratio, the measure context-mixing compressors
  are compared by.
- The upper bound from context mixing on a sample, in bits per byte, is follow-up work (LP-57):
  a fixed sample of about 4 MB from the measure split, smaller (at least 2 MB) if packing and
  unpacking it with paq8px takes more than 30 minutes.
