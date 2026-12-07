# 0027: README benchmark block from checked-in results

- Status: accepted; point 1 extended to several runs on the subset by [0035](0035-readme-block-from-several-runs-on-the-subset.md), and to runs on several test sets, without the run on the whole test set last, with speed columns and the archive scenario by [0044](0044-readme-block-per-test-set-with-speed-and-the-archive-scenario.md)
- Date: 2026-12-05

## Context

The benchmark section of the README holds the numbers people quote: sizes, ratios against
`zstd -19 --long`, times and memory of every tool on the public test set. They were copied by
hand from `results/<date>-<testset>/report.md`. Every new measurement or prototype means
copying again, and a typo or a stale number would go unnoticed: no check compares the README
with the results. [ADR 0022](0022-competing-prototypes-the-best-result-wins.md) also asks that
the README shows every prototype, the losing ones included, which hand-made tables tend to
forget.

The `docs` job of CI builds only `xtask`, which has no dependencies, so that a change to the
documentation is checked in minutes ([ADR 0007](0007-xtask.md),
[ADR 0008](0008-path-filter-for-documentation-only-changes.md)). Rendering the block needs
`bench`, which builds the C library of zstd.

## Decision

1. **`bench report --readme <FILE> <DIR> <WHOLE>`** reads the `values.json` of the run on the
   subset (`DIR`) and of the run on the whole test set (`WHOLE`) and replaces the lines from
   `<!-- bench:start -->` to `<!-- bench:end -->` of `FILE` with a block made from them only:
   the machine, the subset as one tar and file by file, the measure split with trained
   dictionaries, the whole test set, the search times and links to both reports. Every run of
   these files is a row, failed ones included; prototypes (tools packed by `bench proto`) are in
   bold and get a sentence "In short" with their ratio against the baseline. The tables use the
   baseline and the ratio of `bench report` ([ADR 0015](0015-bench-report-from-values-json.md)).
   It writes no `report.md`: the reports under `results/` stay as their run wrote them.
2. **The block names its command** with the directories as given, so the README itself says
   which results it shows, and a new measurement means running that command with other
   directories. Prose with numbers lives in the block and is written with it; text outside the
   block holds no number that `bench report --readme` writes.
3. **The check runs in the full `scripts/ci.sh` run**, in the mode `acceptance`, with the
   release binary it builds anyway: it runs the command the block names on a copy of the
   README and compares the copy byte for byte with `README.md`. A probe changes one number in
   the block of a copy, another removes the command; both must be red. The `docs` mode stays as
   it is and builds only `xtask`.
4. **The path filter counts the benchmark as code:** `README.md`, everything below `results/`
   and `docs/img/bench-*` make `xtask changes` print `code=true`, so the job `acceptance` runs
   whenever the block or its sources change. This supersedes the README part of point 2 of ADR
   0008; `LICENSE-*` and the other Markdown below `docs/` stay documentation.

Rejected: the check in the `docs` mode (it would build `bench` with zstd in the uncached job,
ADR 0007); a list of result directories in `scripts/ci.sh` (two places to change for one new
measurement, and the README would not say where its numbers come from); a template file with
placeholders (a second source of the README text, and every new tool would need a new
placeholder); display names such as "OpenZL" for `zli` in the tables (a mapping to maintain;
the tables use the names of `values.json`, as the reports do, and the text above the block
explains them).

## Consequences

- A pull request that changes only the README now waits for `static`, `cargo-test` and
  `acceptance`, a few minutes more than before.
- Numbers in the README outside the block (the problem table, the plan, the charts and their
  alternative texts) are not checked by this; the charts are LP-59, the rest stays prose until
  it moves into the block.
- `bench/tests/golden/readme-block.stdout` changes with every change to the block, and
  `README.md` with it; the diff shows both in the pull request.
- A new prototype appears in the block without a change to `bench`, once its results are under
  `results/` and the command is run with them.
