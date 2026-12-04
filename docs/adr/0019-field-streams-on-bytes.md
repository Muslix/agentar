# 0019: Field streams split on bytes, checked line by line and by BLAKE3

- Status: accepted
- Date: 2026-12-04

## Context

Phase L0 needs a rough prototype that shows what a packer gains when it knows the structure of
JSON lines. It must give every file back bit for bit. The round-trip check in
[competitors.md](../competitors.md#round-trip-check) shows where tools that parse JSON into
values fail: decoded `\uXXXX` and `\/` escapes, removed whitespace, integers beyond 64 bits,
and duplicate keys. Logs written by Python (`json.dumps`) have spaces after every `:` and `,`
and escape all non-ASCII text, so a parse-and-reprint approach would fall back on most of
their lines.

## Decision

1. **A tokenizer on bytes, nothing decoded.** Each line that is one JSON value (RFC 8259,
   whitespace around it allowed) is split into a skeleton and its values. The skeleton keeps
   brackets, commas, colons, whitespace and keys exactly as written, in their order, duplicates
   included; each scalar value is cut out and replaced by the byte 0x00, which JSON text cannot
   hold unescaped. A value keeps its bytes as written: a string with its quotes and escapes, a
   number in its own notation. Bytes inside strings are copied, not checked to be UTF-8.
2. **One stream per field path.** A value goes to the stream of its path: the keys (as written)
   and array levels from the top of the line down. Path elements are marked by the bytes 0x01
   (key) and 0x02 (array element), so a key with a `.` or `[` in it cannot collide with a
   nested key. Every stream, and the skeleton stream, is a list of records, each followed by a
   newline; no record can hold one.
3. **Every line is checked when it is split**: filling its skeleton again with its values, path
   by path, must give the line byte for byte. A line that is not JSON or fails this check is
   stored unchanged (fallback) and counted; an empty skeleton record marks it.
4. **Every file is checked when it is rebuilt**: the file built from the streams alone must have
   the BLAKE3 of the original. BLAKE3 is the hash of the archive format to come; the crate
   `blake3` is used with its pure Rust code (feature `pure`, no C compiler in the build).
5. Streams are per file. `bench proto <DIR>` splits and rebuilds every file and prints the
   counts (lines, fallback lines, streams, bytes per stream kind), numbers only.

Rejected: parsing with `serde_json` and printing again (loses whitespace, escapes and number
notation; would need a fallback for most lines of Python logs); decoding escapes to UTF-8 in
the streams (the escape style would have to be stored per character; can be measured later
on top of this); SHA-256 (the checksum of the test set lists, but BLAKE3 is the archive's
hash and faster).

## Consequences

- The fallback counter shows how much of a test set is not JSON; on JSON lines the round trip
  holds by construction, and the line check catches a tokenizer bug instead of losing data.
- Escaped text stays escaped in the streams (`\u00e9` is six bytes): later items that encode
  values (dedup of long strings, timestamps, UUIDs) work on the bytes as written and check
  that their own way back is exact.
- `blake3` 1.8.3 and its dependencies are in `Cargo.lock`, see
  [dependencies.md](../dependencies.md). Later versions need `cpufeatures` 0.3, while `sha2`
  0.10 (the checksums of `bench fetch`) needs 0.2, and cargo-deny allows one version per crate.
- Nothing is compressed yet: stream sizes are raw bytes plus one newline per record.
