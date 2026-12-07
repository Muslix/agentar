# 0040: Prototype C stops after the feasibility spike

- Status: accepted
- Date: 2026-12-06

## Context

The feasibility spike of prototype C
([ADR 0034](0034-prototype-c-feasibility-of-a-small-language-model.md)) showed that a small
language model can run in integer arithmetic only, gives the same probabilities on every CPU,
and predicts text it has not seen well: 0.837 bits per byte on 64 windows of the text strings
of the sample, against 1.232 for `paq8px -8` on the same bytes. ADR 0034 recommended to go on
with LP-53, a range coder over the model's tables, later planned as an estimate of the code
length of all text strings of the sample instead.

[ADR 0022](0022-competing-prototypes-the-best-result-wins.md) gives each prototype the items
planned for it and at most one follow-up item; what does not carry by then is recorded and
stopped (rule 5). It also asks every prototype to run as an entry of `bench run` with a
bit-exact round trip (rule 3) and to keep that entry and its numbers under `results/`
(rule 7).

## Decision

Prototype C ends with the spike. No coder for the model's tables, no estimate of the code
length, no faster inference (such as batched windows) and no entry of C in `bench run` are
built. The numbers of ADR 0034 are the numbers of C. The crate `lm-spike` stays in the
repository and in CI as the evidence behind them.

Why:

- **Prototype B already is the archive level.** Context mixing unpacks about as slowly as it
  packs: on one thread B packs about 0.43 MB/s (decoding once more to check) and unpacks
  0.89 MB/s, where A unpacks more than a hundred times faster
  ([ADR 0033](0033-prototype-b-in-bench-run.md)). B is the slow, small level of ADR 0022,
  rule 6.
- **C would be orders of magnitude slower than B.** The model runs at about 87 bytes per second
  per core in the AVX2 build and 42 in the default one (ADR 0034), about ten thousand times
  slower than B unpacks, and a decoder runs the same model, so C would unpack as slowly as it
  packs. The text strings of the public set would take about two months on one core
  (ADR 0034). Faster inference does not close four orders of magnitude.
- **Where logs carry screenshots, text is the smallest part of the packed size.** Text here
  means the strings a language model predicts: tool output, code and prose. On the public set,
  which holds text only, the long strings are 72 % of the bytes
  ([phase 0 report](../phase0-report.md#what-the-data-say-about-the-levers), point 5), and
  there a model of the text is the lever. But base64 images are 84.3 % of what
  `zstd -19 --long=31` keeps of `public-agents-screens`
  ([ADR 0039](0039-image-recompressors-measured-on-the-images-of-the-logs.md)), and private
  logs checked locally look alike: images and other base64 take most of the packed size
  (ADR 0022, rule 4; no numbers from private logs are published). A language model does not
  predict those bytes, so a much better coder for the text strings moves the size of such an
  archive little.
- **The estimate would not have changed the decision.** It would have given a better size for
  C on all text strings of the sample, but nothing on speed or on the share of text, which
  decide here.

Rejected:

- *The coder of ADR 0034 with batched inference*: two more items, all that is left of the
  budget of rule 5, for a level that would still be orders of magnitude slower than B.
- *Only the estimate of the code length on the sample*: a better size number that changes none
  of the reasons above.

## Consequences

- C deviates from ADR 0022, rules 3 and 7: it has no entry in `bench run`, no directory under
  `results/` and no round trip. Its numbers are those of ADR 0034, measured with `lm-spike` on
  the fixed sample, and reproducible with the commands in
  [lm-spike/README.md](../../lm-spike/README.md).
- The comparison report (LP-54) lists C with the numbers of ADR 0034: what a small language
  model reaches on text it has not seen, and what it costs.
- ADR 0034 keeps its measurements; its recommendation and the consequences that plan LP-53 are
  superseded by this ADR.
- `lm-spike` is not developed further. `scripts/ci.sh` still builds, lints and tests it with
  100 % of lines, and its test still pins the digest of the tiny model, so the determinism of
  the integer inference stays checked.
- A real coder for C would come only as a new item with a new ADR.
