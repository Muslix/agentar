# 0028: README charts drawn by bench report

- Status: accepted; the charts show several runs on the subset, without variants of a prototype, since [0035](0035-readme-block-from-several-runs-on-the-subset.md); they show the first test set of the block since [0044](0044-readme-block-per-test-set-with-speed-and-the-archive-scenario.md)
- Date: 2026-12-05

## Context

The README shows four bar charts of the run on the subset: the packed size against
`zstd -19 --long` as one tar and file by file, and the time and peak memory to pack it as one
tar, each as an SVG for a light and one for a dark page. They were drawn by hand, and so were
the numbers in their alternative texts. [ADR 0027](0027-readme-benchmark-block-from-checked-in-results.md)
made the tables of the benchmark block come from `values.json` and checked them in CI, but left
the charts out: a new measurement would leave stale bars next to fresh tables, and nothing
would notice.

## Decision

1. **`bench report --readme` draws the charts too**, from the same values and with the same
   names, rounding and order as the tables: size against the baseline best first, time and
   memory lowest first; failed runs have no bar. It writes them as
   `docs/img/bench-<chart>-light.svg` and `-dark.svg` next to the README and puts the
   `<picture>` elements, with alternative texts made from the same numbers, at the top of the
   block. A chart without bars is left out.
2. **The SVG is written as text by `bench` itself**, in the style of the hand-drawn charts:
   horizontal bars, prototypes highlighted in colour and bold, the rest gray, "Higher is
   better" or "Lower is better" under the title, lines at the thresholds 1.3× and 2× of ADR
   0001 in the size charts, values at the ends of the bars, a light and a dark palette. No
   plotting library: the layout is small (a grid, bars, text) and has to be byte for byte the
   same on every machine, so positions are plain arithmetic, rounded to one decimal, and text
   widths are estimated from a table of character classes rather than measured with a font.
3. **The check of ADR 0027 covers the charts:** `scripts/ci.sh acceptance` runs the command the
   block names in an empty directory and compares the charts it writes with `docs/img/bench-*`,
   file by file and as a set. Probes change one value in a chart and remove one chart; both
   must be red. Golden files for the invented values are in `bench/tests/golden/readme-img/`.

Rejected: a plotting crate such as `plotters` (a large dependency tree for four bar charts, and
its SVG output follows its own layout and fonts, so the style of the README would change);
charts rendered by a script outside `bench` (a second toolchain, against the rule that every
number comes from the benchmark tool); display names such as "agentar prototype 1" or
"OpenZL" in the charts (a mapping to maintain, as ADR 0027 rejected for the tables; the note
under a name says what it is).

## Consequences

- Every run of `bench report --readme` rewrites the eight files; a new measurement changes the
  README block and the charts in one go, and the pull request shows both.
- Text widths are estimates: generous for the common sans-serif fonts, so long names make the
  label column wider than needed rather than being cut off; a chart whose names leave less than
  120 pixels for the bars gets wider.
- The charts show only the run on the subset. More charts (the whole test set, prototypes per
  class of logs) need code in `bench`, not a hand-drawn file.
