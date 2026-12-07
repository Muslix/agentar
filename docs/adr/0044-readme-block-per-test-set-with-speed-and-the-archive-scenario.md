# 0044: README block per test set, with speed and the archive scenario

- Status: accepted
- Date: 2026-12-07

## Context

The benchmark block of the README ([ADR 0027](0027-readme-benchmark-block-from-checked-in-results.md),
[ADR 0028](0028-readme-charts-drawn-by-bench-report.md),
[ADR 0035](0035-readme-block-from-several-runs-on-the-subset.md)) shows runs on the subset, on
which the prototypes were tuned, and one run on the whole test set with ratios only. Phase 0 is
decided on data no prototype saw ([ADR 0022](0022-competing-prototypes-the-best-result-wins.md),
[ADR 0026](0026-hold-out-test-sets-pinned-as-lists.md)): the comparison report
[phase0-comparison.md](../phase0-comparison.md) uses the merged runs
([ADR 0038](0038-several-runs-merged-into-one.md)) on `public-agents-rest`,
`public-agents-holdout` and `public-agents-screens`. The criteria of the
[addendum of 2026-12-06 to ADR 0001](0001-measure-before-building.md#addendum-2026-12-06-speed-read-and-archive-tier-archive-scenario)
add `vs equally fast`, the read and archive tier and the archive scenario. `bench report` writes
them into every report, but the block did not show them, and its form, runs on one test set and
the whole test set last, has no place for the two hold-out sets and the set of logs with
screenshots, which is not a strict hold-out set (the image rules were developed on it).

## Decision

1. **`bench report --readme <FILE> <DIR>...`** takes one or more runs, merged ones too. They are
   grouped by test set, and each test set gets its own part of the block, in the order its first
   directory is named in. Runs on one test set are merged by the rules of ADR 0035 (same machine
   and split, no changed input, one run per day, the newest run wins, each run against its own
   baseline). The last directory is no longer the whole test set: a run on the whole test set is
   a test set like the others. The intro names the machine of the first test set and that of
   every test set on another machine.
2. **The tables of a test set** are, as one tar and file by file, the columns of ADR 0027 with
   the throughput in MB/s instead of the times, plus `vs equally fast` and the tier, computed as
   `bench report` computes them, within the run each row comes from; with runs in mode appended,
   a table of the archive scenario: the baseline file by file of their run first, then each
   appended run with its size against that baseline, throughput, one search, the times of the
   files fetched one at a time and its tier; then trained dictionaries and search times as
   before. The table of the whole test set with ratios only is gone. "In short" gives the ratio of
   each prototype on every test set.
3. **The charts show the first test set**: the four charts of ADR 0028, no new ones.
4. **The README names the sets of the decision first**: the hold-out sets `public-agents-rest`
   (charted) and `public-agents-holdout`, then `public-agents-screens`, then the runs on the
   subset as development values. It says that `public-agents-screens` is not a strict hold-out
   set.
5. **Checked as before** (ADR 0027, point 3; ADR 0035, point 5): `scripts/ci.sh acceptance` runs
   the command the block names, and again with the runs of each test set in reverse order, the
   test sets in their order; a run from another machine added to the first test set is red.

Rejected: one block per test set (several markers and commands for one README); the subset
first (the charts would show development values); seconds and MB/s side by side (twelve
columns, and the report has both); charts per test set (more charts were not asked for, and the
report has every number); a sort of the test sets by name (the README would no longer decide
which test set is charted).

## Consequences

- The README shows the numbers the go/no-go is decided on, with their speed, next to the
  development values on the subset.
- The runs on these three sets ran side by side on one machine; their times, and with them
  `vs equally fast` and the tier, compare only among themselves. The README says so above the
  block, outside the numbers it writes.
- `public-agents-screens` is shown with images. Its ratios without images are in its report.
- The check of the order can only fail for a test set with more than one run; in the README that
  is the subset.
- `readme-block.stdout` is now written from three invented runs on three test sets, so that the
  golden block holds the speed columns and the archive scenario.
