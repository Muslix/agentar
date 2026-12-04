# 0018: UUIDs as 16 bytes and timestamps as deltas, checked on the way back

- Status: accepted
- Date: 2026-12-04

## Context

Agent logs carry a session or call UUID and a timestamp in almost every line. As written, a UUID
takes 38 bytes with its quotes and a timestamp 22 to 37, although a UUID is 16 bytes of data and
consecutive timestamps of one field differ by a few seconds. The field streams of
[ADR 0016](0016-field-streams-on-bytes.md) keep both as text. Their notations vary: hex letters
in lower or upper case, `T`, `t` or a space between date and time, `Z`, `z` or an offset, no
fraction or up to nine digits of one. The prototype has to show what a shorter form saves
while every file still comes back bit for bit.

## Decision

1. **A code stream per path**, next to its value stream. In the value stream, a coded value is a
   short record: a marker byte below 0x20 (no value as written starts with one; 0x00 stays the
   reference into the store of [ADR 0017](0017-long-strings-stored-once-per-source.md)), and no
   newline. The code stream is binary and needs no separators: every code has a known length or
   ends itself.
2. **UUIDs**: only the form of 36 characters `8-4-4-4-12`, all hex letters in lower or all in
   upper case (the marker tells which, 0x03 or 0x04). The code is the 16 bytes.
3. **Timestamps of RFC 3339**: year to second at their fixed places, up to nine digits of a
   fraction, a zone `Z`, `z` or `+HH:MM`/`-HH:MM`; `T`, `t` or a space between date and time.
   The date and time are counted in nanoseconds since 1970 as written, in their own offset. The
   code is the difference to the timestamp before it in the same path, in steps of the last
   digit of its own fraction, as a signed LEB128 varint (zigzag). The record is the marker 0x05,
   followed by the shape (separator, number of fraction digits, zone as written, for example
   `T3Z`) only when it differs from the shape of the timestamp before.
4. **Coded only when it comes back**: every value is decoded again right after it is encoded,
   from the same state the reader will have, and must give the bytes as written. Otherwise it
   stays text: mixed case, braces, a URN or no hyphens; a leap second `60`, a date that does
   not exist, ten digits of fraction, a missing zone or an escape. The rebuilt file is still
   checked against its BLAKE3.
5. **Counted** per source: timestamps, UUIDs, code bytes and `code_saved_bytes`, the bytes that
   value and code streams hold less than the value streams would hold the values as written.

Rejected: decoding times to UTC (the offset would have to be applied both ways; a difference in
the written offset is exact, and a change of offset is rare within one path); a fixed step of
one nanosecond (a millisecond timestamp would need a varint three bytes longer); parsing with a
date library (a dependency for some lines of arithmetic, and it would normalise notations);
UUIDs in mixed case with a case mask (rare, and they stay exact as text); hex identifiers
without hyphens such as trace IDs (another kind of field, outside this decision).

## Consequences

- Records and codes are raw bytes before compression. Whether codes still pay once each stream
  is compressed, and whether the varint should rather be fixed-width for zstd, is measured when
  the streams are compressed.
- The delta state is per path and per file: a file can be rebuilt on its own, from its first
  line on. Appending lines later has to carry that state over.
- New value codes follow the same rule: encode, decode at once, keep the text unless it comes
  back byte for byte, and never let a record hold a newline or start like a value.
