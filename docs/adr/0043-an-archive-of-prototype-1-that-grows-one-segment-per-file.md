# 0043: An archive of prototype 1 that grows one segment per file

- Status: accepted
- Date: 2026-12-07

## Context

The go/no-go has a second path besides size: append new sessions to an archive and read or
search one of them without unpacking the rest (addendum of ADR 0001). `zstd -19 --long=31`
file by file can do that, but it repeats nothing across files: on `public-agents-subset` it
packs 6402123 bytes against 4937158 as one tar
([results](../../results/2026-12-07-public-agents-subset-line-numbers/report.md)). Prototype 1
shares one store of long strings over all files of a tar. The question is how much of that is
left when files come one at a time and each has to stay readable on its own. This is a
measuring aid of `bench proto`, not the archive format of agentar (ADR 0001 still holds).

## Decision

An archive is a directory with one segment file per appended file, `00000000.seg`,
`00000001.seg`, … in the order they were appended. `bench proto append --prototype fields-zstd
ARCHIVE FILE…` writes the next segments, `bench proto unpack-archive ARCHIVE OUT` writes every
file back under the name it was appended with.

A segment starts with the magic `agentar-segment-1` and then holds frames as prototype 1 writes
them, each zstd at level 19 with long-distance matching on its own, or stored when that is not
smaller (*zstd level: see the [addendum](#addendum-2026-12-07-measured-by-bench-run)*):

- the head: the name of the file as given (a relative path without `..`), the number of the
  first store entry the segment adds, the BLAKE3 of the file, whether its last line has no
  newline, and the names of its streams;
- the two frames of the store with only the long strings that are new with this file;
- one frame per stream of the file, as prototype 1 splits it.

A reference names a long string by its number in the store of the whole archive, so it points
into its own segment or an earlier one, never a later one. There is no index file: `append`
reads the head and the store frames of every segment the archive has and builds the index
(BLAKE3 to entry number) in memory; the head says where the entries of each segment start, so
the segment of an entry is known without it. The archive is therefore only its segments, and
the index cannot drift from them. Files appended in one call or in several give the same
segments. `append` reads every new segment back and fails if its file does not come back with
its BLAKE3; there is no fallback segment.

Deliberately missing:

- no zstd window or dictionary across segments: each segment is packed on its own, so one file
  can be read from its segment and the store frames of the earlier segments it refers to;
- no removing or replacing a segment, and no appending lines to a file already in the archive:
  a name the archive holds is refused;
- the codes of UUIDs and timestamps start anew in every segment;
- only prototype 1 as it packs by default: no other prototype, transform, store coder, zstd
  level or dictionary. *zstd level: see the
  [addendum](#addendum-2026-12-07-measured-by-bench-run).*

## Consequences

- The first number, the subset appended in path order at level 19: 6771293 bytes in 499
  segments, all files back byte for byte. That is larger than `zstd -19 --long=31` file by
  file (6402123) and only 2.0 % smaller than prototype 1 file by file (6912587); as one tar
  prototype 1 packs 4510507. Long strings stored once across files save little on their own;
  most of what packing as one tar gains is lost when every segment is packed on its own.
- Appending reads the store of the archive at every call; reading one file back (LP-80) reads
  its segment and the store frames of the segments it refers to.
- A follow-up that shares more than whole long strings across segments needs a new decision
  that keeps segments readable on their own.

## Addendum (2026-12-07): fetching one file

- **Decision.** `bench proto fetch ARCHIVE PATH OUT` reads one file back without unpacking the
  others ([measuring.md](../measuring.md#archive-of-segments)). Still without an index file, it
  finds the file by reading the head of each segment from the first on, then reads the rest of
  its segment and, of the earlier segments, only the store frames of those that hold an entry
  the file refers to; the entries of the other segments stay empty and are never read. It
  reads each segment only as far as it needs, so what it prints as `bytes read` is what came
  from the archive. A reference to an entry left out would give a file with another BLAKE3,
  which fails.
- **Measured** on the subset appended in path order (499 segments, 6 771 293 bytes), by hand as
  [measuring.md](../measuring.md#fetching-one-file-against-zstd) describes, on a shared machine,
  so the times are development values; `zstd -19 --long=31` as one tar packs 4 937 160 bytes
  there:

  | file | bytes | prototype 1 fetch | bytes read | heads / segments read | zstd as one tar | zstd file by file | bytes read |
  | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
  | smallest | 2 355 | 6 ms | 212 927 | 314 / 1 | 75 ms | 1 ms | 893 |
  | median | 22 806 | 7 ms | 300 737 | 444 / 1 | 75 ms | 1 ms | 4 129 |
  | largest | 82 038 213 | 248 ms | 3 340 000 | 499 / 1 | 85 ms | 70 ms | 3 434 515 |

  Every file of the subset fetched once comes back byte for byte in 2 to 255 ms. A file needs
  few segments beyond its own (none for 274 files, at most 7), and those earlier store frames
  are 3 823 891 of the 94 338 549 bytes all 499 fetches read. The heads are the cost: 668 bytes
  per segment on average, 83 743 365 of those bytes (88.8 %) went to finding the file by its
  name, and for 482 files that is more than their own segment. The median fetch reads 181 236
  bytes, 2.7 % of the archive, where zstd file by file reads one small file. The largest file
  is the last segment: rebuilding its lines from the streams takes 3.5 times as long as
  `zstd -d` of it on its own.
- **Consequence.** One file comes back well inside 1 s, but finding it costs a read of every
  earlier head. Without that, the 499 fetches would have read 11.2 % of their bytes, plus what
  keeping the names and where each segment's parts start in one place costs. That needs a
  decision of its own.

## Addendum (2026-12-07): searching the archive

- **Decision.** `bench proto search ARCHIVE TEXT` counts the lines of the archive with TEXT in a
  string value without rebuilding them
  ([measuring.md](../measuring.md#searching-the-archive-against-zstd)). It reads every segment
  whole. Each long string is searched once, in the segment that brings it into the store, which
  gives one bit per entry; a reference takes the bit of its entry, so a long string shared by
  many lines and files costs one search. The other values are searched in their value streams,
  a UUID or timestamp after decoding its code; the skeletons only say which line a value belongs
  to, and no line is written. A line counts by its string values as written between their
  quotes, as clp-s counts records, not by its raw bytes as `grep -c` counts lines: keys and
  matches across two values do not count ([measuring.md](../measuring.md#search)). A line kept
  unchanged counts by its bytes.
- **Measured** on the subset appended in path order (499 segments, 6 771 293 bytes), by hand as
  [measuring.md](../measuring.md#searching-the-archive-against-zstd) describes, on a shared
  machine, so the times are development values; median of five, process start included:

  | search for `error` | time | lines counted |
  | :--- | ---: | ---: |
  | prototype 1, `bench proto search` | 226 ms | 783 of 7 376 |
  | `zstd -19 --long=31` as one tar, `zstd -d` piped into `grep -F -c` | 108 ms | 2 826 |
  | `zstd -19 --long=31` file by file, the same for each of the 499 files | 568 ms | 2 826 |

  783 is the count of clp-s on the subset, and the reference that rebuilds every line and
  searches its string values counts the same. `bench run` measured the two zstd searches of the
  same set at 82 ms and 1 111 ms
  ([results](../../results/2026-12-07-public-agents-subset-line-numbers/report.md)); it starts
  a shell and writes a file per search, so file by file costs it more. The search peaks at
  105 MiB, the streams of the largest segment. Unpacking every file with `unpack-archive` takes
  390 ms on the same machine.
- **Consequence.** On the subset, searching the archive is about 2.5 times as fast as
  `zstd -d | grep` file by file, which is what the archive scenario of ADR 0001 asks for, and
  about half as fast as zstd as one tar. Without rebuilding lines it takes about 40 % less
  time than unpacking everything; the rest is reading: every frame of every segment is
  decompressed and the store is decoded, its base64 encoded again, before anything is
  searched. Skipping the frames that
  cannot hold the text needs something kept per frame and a decision of its own.

## Addendum (2026-12-07): measured by bench run

- **Decision.** `bench proto append --level N` packs every zstd frame of the new segments at
  level N, 1 to 19, 19 by default, with long-distance matching at every level; unpacking,
  fetching and searching need no level. `bench run` measures an entry with the four commands of
  an archive in the mode appended ([measuring.md](../measuring.md#modes)): every file appended
  with one call each in path order, the archive unpacked whole and compared, the smallest, the
  median and the largest file fetched one at a time, and one search for `error`. The built-in
  list appends prototype 1 at levels 19 and 9; `zstd -19 --long=31` file by file, the
  comparison of the archive scenario, is the baseline in mode per-file of the same run. The
  rest of this ADR holds: no other prototype, transform, store coder or dictionary.
- **Measured** on the subset with
  `scripts/bench-image.sh --run public-agents-subset --tools results/tools-public-agents-subset-appended.json`
  ([report](../../results/2026-12-07-public-agents-subset-appended/report.md), table
  appended), every file back byte for byte, on a shared machine, so the times are development
  values (rule 5 of the addendum of ADR 0001). Against rule 4 of that addendum:

  | | level 19 | level 9 | `zstd -19 --long=31` file by file | met |
  | :--- | ---: | ---: | ---: | :--- |
  | total bytes | 6 771 293 | 7 353 940 | 6 402 123 | |
  | at least 1.3× smaller than zstd file by file | 0.95× | 0.87× | 1.00× | no |
  | one file back in at most 1 s: smallest, median, largest | 0.007, 0.008, 0.272 s | 0.007, 0.008, 0.308 s | | yes |
  | search no slower than `zstd -d \| grep` file by file | 0.249 s | 0.246 s | 1.087 s | yes |
  | read tier: unpack at most 10 times as long as zstd file by file | 0.395 s | 0.388 s | 0.797 s | yes |
  | pack: all appends added up | 23.213 s | 11.411 s | 24.313 s | |

  `zstd -19 --long=31` as one tar packs 4 937 158 bytes in the same run and searches them in
  0.077 s. A fetch reads 3.1 % (smallest), 4.4 % (median) and 49.3 % (largest) of the archive
  at level 19. The times agree with those taken by hand above (largest file 248 ms, search
  226 ms); that `bench run` measures zstd file by file slower is explained there.
- **Consequence.** Fetching, searching and the read tier meet rule 4, size does not: at either
  level the archive is larger than `zstd -19 --long=31` file by file, so prototype 1 as an
  archive of segments does not meet the second way to a go on the subset. Level 9 halves the
  time of appending for an archive 8.6 % larger. These are the numbers this method leaves on
  record (ADR 0022, rule 7); the comparison report (LP-54) judges the archive scenario on the
  hold-out runs.
