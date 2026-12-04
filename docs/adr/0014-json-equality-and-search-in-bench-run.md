# 0014: JSON equality, modes and search in bench run

- Status: accepted
- Date: 2026-12-04

## Context

`bench run` ([ADR 0013](0013-bench-run-measures-in-the-image.md)) counts files that come back
byte-identical. OpenZL and clp-s join the list
([competitors](../competitors.md)): clp-s re-serializes every record, so many files come back
with other bytes but the same data, and a plain "not identical" would hide whether it lost
data. clp-s also loses file boundaries: unpacking a tar of many files gives one file of all
records, so its tar mode cannot be checked file by file. And its strength is searching the
packed archive, which size alone does not show. OpenZL's trainers run until they are done
and use every core unless told otherwise.

## Decision

- **JSON equality as a second check.** A file whose SHA-256 differs after unpacking is read
  again and compared line by line as JSON: blank lines dropped, each pair of lines byte-equal
  or equal as `serde_json` values (keys in any order, escapes decoded, integers exact, other
  numbers as 64-bit floats). Runs count `files_identical` and `files_json_equal`; each tool
  gets the verdict `bit_exact`: `yes`, `json-equal` or `no`. Rejected: comparing with `jq`
  (reformats, not in the image), comparing numbers by their text (then `1.50` and `1.5` would
  differ, though no reader of the data can tell).
- **Modes per tool.** An entry may name the modes it runs in (`"modes"`, default both); clp-s
  runs file by file only.
- **Search per tool.** An entry may have a `search` command, run on the packed output after
  unpacking and measured like the other steps. The pattern is fixed in the commands: `error`,
  as `grep -F` after `zstd -d` and as the KQL query `*: "*error*"` in clp-s. The command writes
  the number of matches to `$OUT`, a file, and `bench run` keeps it as `search_count`: a
  search whose output goes to `/dev/null` may stop early (GNU `grep -c` does), and the count
  shows that the whole archive was read. Rejected: `set -o pipefail` for the zstd pipe (not in
  every `sh`); the command marks a failed `zstd` in a file instead.
- **A failed file is a result.** In per-file mode a file that fails to pack or unpack is
  counted (`files_failed`, `failed_bytes`, the first `failure`) and the other files are still
  measured; sizes, times and the ratio are those of the remaining files. Such a file, or a
  failed pack or unpack in tar mode, makes the verdict `no`. Rejected: failing the whole run on
  the first file (one odd line in a large set would hide every number of the tool, and the
  verdict would come from the other mode only).
- **OpenZL**: `serial` (generic) and `lz` trained on the training split with one thread and
  at most 300 seconds (`--max-time-secs`); its trained compressor is not needed to unpack, so
  the dictionary size is 0. The `zstd` profile is left out: its dictionary training ignores
  the time limit and did not finish within minutes on a few MB of invented samples with one
  thread; zstd dictionaries are measured with zstd itself.

## Consequences

- `values.json` keeps format 1: fields were added, none changed its meaning. LP-24 reads the
  verdict from `tools[].bit_exact`.
- A JSON-equal file is not a win for an archive: the verdict says it, and the report must keep
  `json-equal` apart from `yes`.
- The time limit makes the `lz` result depend on the speed of the machine; the limit is in
  the command, so `values.json` shows it.
- Comparing JSON reads a differing file twice more; for bit-exact tools nothing changes.
- A run with failed files compares fewer bytes than the others; the report must show
  `files_failed` next to its ratio.
