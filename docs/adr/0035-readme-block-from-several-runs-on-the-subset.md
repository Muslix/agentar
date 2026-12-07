# 0035: README block from several runs on the subset

- Status: accepted; the runs are grouped by test set, each test set with its own tables, and the last directory is no longer the run on the whole test set, since [0044](0044-readme-block-per-test-set-with-speed-and-the-archive-scenario.md)
- Date: 2026-12-05

## Context

[ADR 0027](0027-readme-benchmark-block-from-checked-in-results.md) and
[ADR 0028](0028-readme-charts-drawn-by-bench-report.md) build the benchmark block and its charts
from one run on the subset and one on the whole test set. The prototypes are measured in
separate runs, though: the stronger text compressors in one, prototypes A and B in a later one,
each with its own `zstd -19 --long=31`. With one run the README showed prototype 1 in the
charts and B only in the prose, and a new prototype would mean measuring every tool of the bar
again, more than an hour on the runner, just to have them in one `values.json`.

## Decision

1. **`bench report --readme <FILE> <DIR>... <WHOLE>`** takes one or more runs on the subset;
   the last directory is the run on the whole test set. The form of ADR 0027 is the case of one
   run. The block names the command with every directory and links the reports of all runs.
2. **Only comparable runs are merged:** the same test set, the same machine (CPU, logical
   cores, memory) and the same split, no input changed during any run, and each run of another
   day. `values.json` holds only the date of a run, so of two runs of one day nobody can say
   which is newer. Otherwise `bench report` stops with the run and the reason, and writes
   nothing.
3. **The newest run wins:** a tool in several runs (by its name) is taken with all its runs
   from the run with the latest date, whatever the order of the directories. It keeps the
   place where it first appears. Each run is compared with the baseline of its own run, so a
   ratio "vs zstd" never mixes two measurements.
4. **Variants stay out of the charts:** a prototype whose name before the first comma is that
   of a prototype listed before it on the same files in the run it comes from (`bench proto cm,
   orders and match model only` after `bench proto cm, context mixing per kind of stream`) is a
   variant. It is in the tables, but not in the charts and not in the sentence "In short", so
   these show prototype 1, A, B and the tools of the bar. Judged within its own run, a main
   entry stays one when an older run held only a variant of it.
5. **Checked as before:** `scripts/ci.sh acceptance` runs the command the block names, and the
   same with the runs on the subset in reverse order, which must give the same block but for
   the command; a run from another machine added to the command must be red.

Rejected: a list of display names or of the tools to chart (a mapping to maintain, as ADR 0027
rejected); the last run named wins, also only for runs of one day (the README would depend on
the order of the directories, not on the measurement); one `values.json` merged by hand
(numbers no command reproduces);
taking the baseline of the newest run for all tools (a ratio would divide numbers of two
measurements).

## Consequences

- A new prototype appears in the README by adding its run to the command; the other tools keep
  their numbers from earlier runs on the same machine and split.
- Two runs of one day (such as the runs of prototype A and B on 2026-12-05) cannot both be in
  the block; one of them has to be measured again on another day, or left out.
- Times of different runs stand side by side in one table; they are from the same machine, but
  not from the same hour, so small differences in time are noise.
- The numbers on the subset are development values: the prototypes are tuned on it. The README
  says so above the block; the decision is made on the hold-out set
  ([ADR 0022](0022-competing-prototypes-the-best-result-wins.md)).
