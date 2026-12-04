# 0012: `bench analyze` sorts every byte into one class with its own JSON scanner

- Status: accepted
- Date: 2026-12-04

## Context

Before building a structure-aware packer we need to know where the bytes of agent logs are:
how much is JSON syntax and keys (a template removes it), long strings that repeat (a dedup
store removes them), base64 (binary is 25 % smaller), timestamps and UUIDs (field streams with
their own coding), tool outputs (the bulk of new text). The same tool runs on private
transcripts (LP-15), so the output must hold numbers only. Shares only add up when every byte
is counted exactly once, and byte counts must refer to the bytes as written, not to a parsed
and re-serialised value. Each agent writes tool outputs into differently named fields.

## Decision

1. **One class per byte, first match wins.** Keys, quotes, `{}[]:,`, whitespace and the newline
   are keys and syntax. A string value is classed by its bytes between the quotes, escapes as
   written: long string (64 bytes or more) seen before in the same file, else in another file
   (SHA-256 of the bytes, files in sorted path order); base64; ISO 8601 timestamp; UUID; tool
   output; other. Numbers are epoch timestamps (10, 13, 16 or 19 digits up to 2100), tool
   outputs or other. Every byte of a line that is not JSON counts as lines not JSON. The order
   and the patterns are documented in [analysis.md](../analysis.md).
2. **An own strict JSON scanner on bytes** (`bench/src/analyze/json.rs`), about 200 lines, that
   keeps every key and value as the slice of the line it came from, limited to 128 levels of
   nesting like `serde_json`. A property test checks that it accepts the same lines as
   `serde_json`.
3. **Tool output fields per format in a JSON file**, `bench/formats.json`, built in and
   replaceable with `--formats <FILE>`. A format is detected by keys at the top level of a
   line; a rule names a field and optionally a sibling key and its string value
   (`content` next to `"type":"tool_result"`).
4. **Integer arithmetic for the shares**: percent with one decimal, rounded half up, from
   integer byte counts; `--json` prints the byte counts themselves (ADR 0003).

Rejected: `serde_json::Value` (normalises escapes and numbers and loses positions, so byte
counts would be wrong); `serde_json::RawValue` per field (needs a full parse anyway and has no
spans for keys and syntax); a streaming JSON crate such as `struson` (another dependency for
what fits into one small file); heuristics on field names without formats (`content` is a tool
output in one format and a user prompt in another).

## Consequences

- No new dependency: `sha2` (ADR 0011) hashes the long strings, `serde_json` reads the formats
  file.
- The classes are heuristics: base64 needs upper and lower case letters and a digit, so a hex
  digest is not base64; hex IDs without dashes (trace IDs) are other values; base64 inside
  prose is not found. The fixtures and the property tests pin the behaviour.
- New log formats are a change to `bench/formats.json`, not to code. A run on private logs
  shows in **lines without a format** when the list does not know their format.
- The memory for repeated strings grows with the number of distinct long strings (40 bytes
  each plus the map); on the 610 MB public test set a release build took about 2 seconds and
  40 MB of peak memory.
