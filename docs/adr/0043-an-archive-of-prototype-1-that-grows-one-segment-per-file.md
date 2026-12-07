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
smaller:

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
  level or dictionary.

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
