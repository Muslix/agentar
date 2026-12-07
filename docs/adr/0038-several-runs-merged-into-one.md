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

## Addendum (2026-12-07): speeds compared per machine

`vs equally fast` and **tier** (ADR 0001, addendum of 2026-12-06) first compared only runs taken
from the same run of `merged`. A merged report gave every run of a later list `-`: the merge
keeps each tool and mode from the first list that has it, so the fast third-party tools and the
baseline were in the first list only, and the prototypes measured alone in later lists had no
comparison. The comparison report of phase 0 needs both columns for them.

Decision: in merged values, `vs equally fast` and **tier** compare runs taken from runs of the
same machine, whatever their order and day. Two runs are of the same machine when their
`machine` has the same CPU, logical cores and memory, with the CPU and the memory known; runs of
an unknown machine are compared only within themselves. Rules 2 and 3 of that addendum say "in
the same run"; for merged values they are read as "on the same machine", which is what rule 5
asks: all entries of one comparison from the same machine. The report numbers the machines in the
table of merged runs (column **machine**), names the rule next to it, and says that
`values.json` does not show whether a machine had other load. `values.json` does not change.

Rejected: keeping the baseline of every run that the merge drops (a new optional field), to get
the tier per list. It gives `vs equally fast` only against the third-party tools of the same
list, for the slow prototypes only `zstd -19` and `zpaq`, and so rates them too well.

Consequences: lists measured on one machine are rated as one run. Whether they had the same load
is not in `values.json`: lists run side by side are comparable among themselves, but not with a
run on an idle machine, and what load they ran under is said next to the results, not in the
report. Lists from different machines still get `-` where their machine has no such tool or
baseline.
