# 0015: bench report from values.json

- Status: accepted
- Date: 2026-12-04

## Context

`bench run` ([ADR 0013](0013-bench-run-measures-in-the-image.md)) writes every number of a
measurement to `values.json`, and `values.md` lists them run by run, 17 columns wide. The
phase 0 report needs a readable summary in which every number comes from `bench`, with the
machine and the tool versions next to it, and one question answered per tool: how much smaller
than `zstd -19 --long`? A ratio against zstd only means something on the same files in the
same mode: the dictionary tools are measured on the 20 % measure split, clp-s file by file
only, and in file-by-file mode a tool may fail on some files.

## Decision

- **`bench report <dir>` reads only `<dir>/values.json`** and writes `<dir>/report.md`, also
  printed. It measures nothing, so it runs anywhere and can be run again on old results.
- **The same types read and write.** `values.json` is read back with the serde types of
  `bench run` (`Deserialize` next to `Serialize`); the `format` field is read first, and
  another format is refused. A property test checks that any values read back as written.
  Rejected: a second set of types for reading, which could drift from the writer unnoticed.
- **The baseline is found by its commands, not its name.** It is the first tool of the list;
  on the other set of files, the first tool with the same pack and unpack commands that
  trains nothing. Each run is compared with the baseline's run in the same mode on the same
  files. Rejected: matching tool names (breaks when a name is reworded), a `--baseline`
  option (no caller yet).
- **vs baseline = ratio of the run / ratio of the baseline run**, each ratio
  `(original bytes - failed bytes) / total bytes`, in integers. Without failed files it is
  the baseline's total bytes over the run's; with them, a tool is compared on the files it
  packed, and `no (N failed)` stands next to it.
- **Describe, do not rate.** No go or no-go, no "winner"; that is the phase 0 report.

## Consequences

- Changing `values.json` (a field renamed or its meaning changed) means raising `format`;
  `bench report` then refuses older files until it is taught to read them.
- The first tool of `bench/tools.json` must stay `zstd -19 --long=31`, and its measure split
  entry must keep the same commands, or the report compares with another tool (it names the
  baseline it used). `scripts/ci.sh acceptance` checks that the report of a run with the
  built-in list names both zstd entries as baselines.
- `report-values.json` and `report.md` in `bench/tests/golden/` change with every change to
  the report; the diff shows it in the pull request.
