# 0017: Long strings stored once per source, found by their BLAKE3

- Status: accepted
- Date: 2026-12-04

## Context

Agent logs repeat long texts: the same system prompt and tool descriptions in every session,
the same file content in several tool results. zstd only finds a repeat inside its window. The
field streams of [ADR 0019](0019-field-streams-on-bytes.md) put such values into the same
stream, but still keep every copy. The prototype has to show how many bytes a store of long
strings saves before anything is compressed, with every file still coming back bit for bit.

## Decision

1. **A long string** is a string value with at least 64 bytes between its quotes, counted as
   written (escapes are not decoded). Keys, numbers, literals, shorter strings and fallback
   lines stay as they are.
2. **One store per source**, shared by all its files: a source stands for what one archive
   would hold. The store keeps each long string once, as written with its quotes, in the order
   first seen, and finds it again by the BLAKE3 of those bytes: it keeps the hash and the entry
   number, not a second copy of the string as a key.
3. **A reference in the value stream** stands for a long string: the byte 0x00 and the entry
   number in decimal digits. A JSON value never starts with a byte below 0x20, so a reference
   cannot be read as a value, and it never holds a newline.
4. **The way back** resolves each reference through the store; the rebuilt file must still have
   the BLAKE3 of the original ([ADR 0019](0019-field-streams-on-bytes.md)). A hash collision or
   a wrong reference shows there, and `bench proto` fails.
5. **Counted** per source: long strings, stored strings, store bytes and `dedup_saved_bytes`,
   the bytes that value streams and store hold less than the value streams would without the
   store. It is signed: a long string that never repeats costs its reference and a newline.

Rejected: the 32-byte hash as reference (half the size of a short long string, and binary
bytes can be a newline); storing only strings seen twice (needs a second pass over every file
of a source and does not work when lines are appended later); one store for the whole
directory (sources are different agents, and the numbers per source must add up to the
total); comparing the bytes again on every hash hit (a BLAKE3 collision is not expected, and
the check of the file catches one).

## Consequences

- The numbers are raw bytes before compression. Whether the store still pays once each stream
  is compressed (zstd finds repeats inside its window too) is measured when the streams are
  compressed.
- While its files are read, the store of a source holds every distinct long string in memory:
  fine for test sets below 800 MB, not a design for the archive format.
- The limit of 64 bytes is a first guess; the compressed sizes will tell whether to change it.
- No long string repeats in the invented fixtures, so their saving is negative there (three
  bytes per stored string); a test writes files that share long strings.
