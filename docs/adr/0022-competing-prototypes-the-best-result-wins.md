# 0022: Competing prototypes, the best result wins

- Status: accepted
- Date: 2026-12-04

## Context

Prototype 1 (field streams, long strings stored once, zstd per stream) is bit-exact on the
whole public test set, but only 1.03–1.13× smaller than `zstd -19 --long` packed as one tar
and not smaller file by file ([README](../../README.md#benchmark)). After the structure is
taken apart, two thirds of the bytes are long strings: code, tool output and text written by
a model. How small those get depends on the method that packs them, and which method wins on
agent logs is not known in advance. One prototype only answers whether its own method is
enough; it cannot show what the data allows.

Trying many methods has its own risk: whoever tunes ten methods on the same 100 MB finds one
that looks good on exactly those 100 MB.

## Decision

agentar is a research project until the go/no-go of [ADR 0001](0001-measure-before-building.md).
Phase 0 builds several prototypes with different packing methods, measures them under the same
rules, and the best result is used:

1. **Several methods.** At least: A, structure + LZ with deltas for near-duplicate strings;
   B, structure + context mixing (bitwise prediction, arithmetic coding); C, a small language
   model as predictor, as a limit test. Screenshots get one shared path (base64 stored as
   binary). Further methods may join under the same rules.
2. **Criteria fixed before measuring.** The thresholds of ADR 0001, per class of logs (text
   only, with screenshots), stay as they are. No threshold moves after a result is known.
   *Added 2026-12-06:* criteria for speed and for the archive scenario, which were missing,
   are fixed in an addendum to ADR 0001 before they are measured, without moving a threshold
   ([addendum of 2026-12-06](0001-measure-before-building.md#addendum-2026-12-06-speed-read-and-archive-tier-archive-scenario)).
3. **The same measurement for all.** Every prototype runs through one interface as an entry of
   `bench run`, on the same test sets, as one tar and file by file. Bit-exact round trips are
   required; dictionaries and models count in the size.
4. **A test set nobody tunes on.** Prototypes are developed and tuned on
   `public-agents-subset` and the fixtures only. The decision is measured on data no prototype
   was tuned on: the files of `public-agents` outside the subset, a second public test set
   chosen before tuning starts, and logs measured privately and locally, of which only numbers
   are reported.
5. **A budget per method.** Each prototype gets the items planned for it and at most one
   follow-up item. What does not carry by then is recorded and stopped, not tuned further.
6. **"Best" has several criteria.** First the size against the thresholds, per class; among the
   prototypes that pass, pack and unpack time, peak memory, append and search. The result may
   be a combination: parts of several prototypes in one packer, or two levels (fast and
   maximal) as zstd has them. *Added 2026-12-06:* how speed counts (`vs equally fast`, read
   tier and archive tier) and when appending and search make up for size (the archive
   scenario) is fixed in the same
   [addendum to ADR 0001](0001-measure-before-building.md#addendum-2026-12-06-speed-read-and-archive-tier-archive-scenario).
7. **Losing methods stay on record.** Every prototype keeps its entry in `bench run`, its
   numbers under `results/` and its section in the comparison report, also when it loses.
8. ADR 0001 still holds: no code for the packer itself before the go/no-go.

Rejected:

- *Refining prototype 1 until it passes:* stays in the local optimum of one method, and the
  tuning on the test set makes the result look better than it is.
- *Putting every idea into one prototype at once:* the gain of each idea could not be told
  apart, and a weak idea would hide behind a strong one.

## Consequences

- More measuring before the decision; each prototype is small and throwaway, the comparison
  report at the end of phase 0 is the deliverable.
- `bench` needs a shared prototype interface and the packed size per stream, so every
  prototype shows where its bytes go.
- A second public test set has to be chosen and pinned (lock file) before the first prototype
  is tuned.
- The README shows every prototype in the benchmark, the losing ones included.
