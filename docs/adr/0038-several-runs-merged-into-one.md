# 0038: Several runs merged into one `values.json`

- Status: accepted
- Date: 2026-12-06

## Context

A measurement run stays under an hour. On `public-agents-screens` every tool runs twice, with and
without images, and the slow prototypes alone take most of an hour per mode, so the set is
measured as nine shorter lists ([measuring.md](../measuring.md#the-logs-with-screenshots)). Some
of them ran on one machine, the others on a second one. A comparison of the prototypes needs
one `values.json` and one report with every tool, not nine. ADR 0035 merges runs on the subset,
but only into the README block and only from one machine.

## Decision

`bench report <dir> --merge <run>...` merges the `values.json` of the runs, in the order
given, into `<dir>/values.json` and writes its `report.md`:

- The runs must have the same test set, split, images and prototype counts, no changed input,
  and must not be merged themselves.
- Each tool keeps its entry of the first run that lists it; a later run must list it the same
  way but for its modes.
- Each tool and mode takes its run, with and without images, from the first run that has it.
  The baseline that every list measures again must have the same total bytes in every run, so
  runs that do not measure the same thing are refused rather than mixed.
- `values.json` gets an optional field `merged`: every run with its directory name, day,
  machine and the runs taken from it. The report shows this table instead of the machine, so
  every time stays tied to the machine it was measured on. `format` stays 1: values of one run
  have no `merged`, and an older `bench report` ignores the field and shows the machine of the
  first run.

Rejected: writing the merged file by hand or with a script outside `bench`, because its numbers
could not be reproduced with the tool; a machine per run in every table, because it widens
every table for a rare case; refusing runs from different machines, because the long lists had
to run elsewhere.

## Consequences

- One report per test set again, also when its lists ran on several machines. The times of
  tools from different machines are not directly comparable; the report of each list has its
  own zstd baseline on the same machine for that.
- The merged values are not merged again: merge the runs they name instead.
