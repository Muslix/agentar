# 0026: Hold-out test sets pinned as lists

- Status: accepted
- Date: 2026-12-05

## Context

[ADR 0022](0022-competing-prototypes-the-best-result-wins.md) (rule 4) lets prototypes be tuned
on `public-agents-subset` and the fixtures only, and measures the decision on data no prototype
was tuned on: the files of `public-agents` outside the subset, a second public test set chosen
before tuning starts, and private logs. The first two must be fixed before the first prototype
is tuned, so that nobody can choose them after seeing which data a method likes, and `bench run`
must be able to measure them as they are.

## Decision

1. **The rest is a list.** `bench/testsets/public-agents-rest.csv` holds the rows of
   `public-agents.csv` that are not in `public-agents-subset.csv`, in path order, with its own
   lock file. `bench fetch` and `bench run` treat it like every other test set; no new option
   in `bench`. `scripts/ci.sh docs` checks that `<set>-rest.csv` is exactly this selection.
2. **A second public set, chosen by rules.** `bench/testsets/public-agents-holdout.csv` holds
   files of other datasets than `public-agents`, with other harnesses and models where the
   public datasets allow it: JSONL as published, a license on our list, 200 to 600 MB. Inside a
   dataset the files are taken by a plain rule (folders, file names, not empty), never one by
   one, so that no file is picked for how it compresses. `scripts/ci.sh docs` checks the size and
   that no file of `<set>-holdout.csv` is in `<set>.csv`, by neither URL nor SHA-256.
3. **Measured once, at the end.** No prototype runs on `public-agents-rest` or
   `public-agents-holdout` before the comparison report of all prototypes; that report measures
   every prototype on them with the same list of tools. A hold-out set is not changed after a
   prototype was measured on it; a new one gets a new name.

Rejected: an `--exclude` option of `bench run` for the rest (code and tests for what a list
already does, and the files measured would not be pinned by a lock file); picking the hold-out
files one by one (the choice itself could favour a method); a hold-out set from the same
datasets as `public-agents` (the same generator and conversion would be on both sides).

## Consequences

- The decision measures three sets: the rest (510 MB), the hold-out set (480 MB) and private
  logs measured locally. Downloads grow by 480 MB; the rest can be filled from
  `testdata/public-agents/` without a download ([test set](../testset.md#rest-of-the-set)).
- Names ending in `-rest` and `-holdout` are checked by `scripts/ci.sh docs` as such.
- A change to `public-agents.csv` or its subset needs a new rest and lock file in the same change.
