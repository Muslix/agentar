# 0045: Phase 0 ends with a no-go

- Status: accepted
- Date: 2026-12-07

## Context

[ADR 0001](0001-measure-before-building.md) fixed before any measurement when agentar would be
built: a go at 2× smaller than `zstd -19 --long` on real agent logs, a no-go below 1.3× unless
appending or search make up for it. Its
[addendum of 2026-12-06](0001-measure-before-building.md#addendum-2026-12-06-speed-read-and-archive-tier-archive-scenario)
added speed (`vs equally fast`, read and archive tier) and a second way to a go, the archive
scenario: appended at least 1.3× smaller than zstd file by file, one file back in at most one
second, search not slower than `zstd -d | grep`.
[ADR 0022](0022-competing-prototypes-the-best-result-wins.md) let several prototypes compete,
tuned on a subset and judged on data none of them saw.

The [comparison report](../phase0-comparison.md) sets every prototype and the bar of
third-party tools against these criteria, on two text-only hold-out sets and on a set of logs
with screenshots. Every entry came back byte for byte. Logs that agents write in daily use were
measured locally as well; they point the same way, and no numbers from them are published.

## Decision

agentar is not built. Phase 0 ends with a no-go for both classes of logs, and the project stops
here. No packer, no archive format and no phase L1.

Why, with the numbers of the comparison report:

- **Text-only logs: far below both thresholds.** The best entry is prototype B, context mixing:
  1.18× and 1.24× smaller than `zstd -19 --long=31` as one tar on the two text-only hold-out
  sets, and 1.09× on the text of the screenshot set. B is archive tier and at most 1.02
  `vs equally fast`: `zpaq -m5`, an existing tool, is as small or smaller (1.23–1.31×). In the
  read tier the best is 1.12×. Tuning did not carry over: B was 1.33× on the subset it was tuned
  on.
- **Logs with screenshots: the images set the size.** Images and opaque base64 are 91.5 % of
  what zstd writes for that set, so a packer that only packs text better cannot pass 1.09×
  there. The best prototype reaches 1.06×.
- **The archive scenario is not met either.** Prototype 1 as an archive of segments searches
  1.4–4.4× faster than `zstd -d | grep` file by file and fetches one file in at most 0.42 s on
  two of the three sets, but it is only 1.00–1.04× of zstd file by file in size, not 1.3×.
  Read as rule 4 of the addendum asks, the search advantage alone does not lift the no-go.
- **A stronger model of the text is no way out.** A small language model predicts the text well,
  but runs about ten thousand times slower than B unpacks
  ([ADR 0040](0040-prototype-c-stops-after-the-feasibility-spike.md)), and in logs with
  screenshots text is the smaller part of the packed size.

What stays, so that anyone can check the numbers or pick the work up:

- `bench` with all its commands, the benchmark image with pinned tools, the test set lists and
  every run under `results/` with its tool list. `scripts/ci.sh` keeps them reproducible.
- The prototypes 1, A and B as entries of `bench run`, the crate `lm-spike` behind ADR 0034, and
  the reports: [phase 0 report](../phase0-report.md) (prototype 1) and the
  [comparison report](../phase0-comparison.md) (all of them).
- The repository stays public under MIT or Apache-2.0. It is no longer developed.

What would change the decision, measured the same way:

- **Logs that differ from the public sets.** If logs of some agent pack at 2× or more with the
  combination the comparison report lists for a go (prototype 1 at zstd 9 and 19 with line
  numbers out, the store coded by a BWT, an archive of segments), the thresholds of ADR 0001
  would be met for them. The tools to check that on one's own logs are here (`bench inventory`,
  `bench analyze`, `bench run`, numbers only, no content).
- **Lossless repacking of the images.** It is the only lever measured that moves logs with
  screenshots: preflate-rs makes the PNG files of the screenshot set 1.60× smaller than zstd
  and the JPEG files 1.33×, bit for bit
  ([ADR 0039](0039-image-recompressors-measured-on-the-images-of-the-logs.md)).
  That is the work of a general recompressor, not of a log packer.
- **Search as the goal instead of size.** The archive of segments searches several times faster
  than zstd file by file at about the same size. A tool built for search, not for 2×, would
  start from there; it needs context shared across segments to stay as small as zstd as one tar.

Rejected:

- *A go on the search advantage alone*: rule 4 of the addendum counts appending and search only
  together with 1.3× in size, fixed before measuring. Moving the threshold after the result is
  what ADR 0001 was written to prevent.
- *A go for the archive tier with prototype B*: an existing tool (`zpaq -m5`) is as small and
  faster, so B adds nothing a user could not have today.
- *Building the image recompressor inside agentar*: it serves any file with PNG or JPEG inside,
  not only agent logs (ADR 0039).

## Consequences

- No more work is planned for agentar. New issues and pull requests are welcome, but nobody is
  assigned to them.
- The README states the no-go at the top. The goal in its first line stays as the question
  phase 0 answered.
- Numbers in the README and the reports are not updated any more; they are the state of
  2026-12-07.
