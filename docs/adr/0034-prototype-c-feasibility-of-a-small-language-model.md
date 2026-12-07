# 0034: Prototype C: a small language model in integer arithmetic, feasibility

- Status: accepted; the recommendation is superseded by
  [ADR 0040](0040-prototype-c-stops-after-the-feasibility-spike.md)
- Date: 2026-12-05

## Context

Prototype C ([ADR 0022](0022-competing-prototypes-the-best-result-wins.md)) codes the text
strings of agent logs token by token with the probabilities of a small language model; the
rest of a line would go the way of prototype A. It is a limit test, not a product path: it
shows how far a model gets and what that costs. Before building the coder (LP-53), this spike
answers whether C can be built at all:

- **A model whose weights may be passed on**, 50 to 500 million parameters.
- **The same probabilities on every CPU.** Packing and unpacking must compute bit-identical
  frequency tables, or the arithmetic decoder goes wrong at the first difference. Float
  inference does not give that: SIMD widths, fused multiply-add, the order of sums in threads
  and the `exp` of each libm differ between machines and builds.
- **Bits per byte and speed** on the fixed sample of LP-57 (99 files, 3.5 MB), against
  paq8px, the upper bound of context mixing, and zstd. No Python.

## Decision

1. **Model: `SmolLM2-135M`** (Apache-2.0, Llama architecture, 30 layers, 576 dimensions,
   vocabulary 49152, tied embeddings), pinned by revision and SHA-256
   ([lm-spike/model.sha256](../../lm-spike/model.sha256)); the weights stay in `testdata/`.
   It is at the small end of the range, so it runs on a CPU at all, and it is trained on web
   text and code, which agent logs mostly are. Larger models of the range (such as
   `SmolLM2-360M`, same license) cost about as much more time per token as they have more
   weights; they were not measured.
2. **Own integer inference in Rust, no candle.** candle computes in floats (also its
   quantized kernels, which sum in `f32`), so it would not give the same tables on every CPU.
   The crate `lm-spike` runs the decoder with int8 weights (one scale per row), activations
   cut to 13 bits and a power of two before each matrix, so a row sums in an `i32` without
   overflow, and fixed point for everything else: RMS norm with an integer square root,
   rotary positions, softmax and SiLU through `exp` from a table of 2^x, cos and sin from
   Taylor series in Q30. The weights are turned into integers by the bits of their bfloat16
   values. No float operation decides a probability; floats only print the results. The
   next-token table is integer: each token 1 plus its share of 2^24, what a range coder
   takes as is.
3. **Separate from the build of `bench`:** its own crate, no dependency in either direction,
   no new dependency (clap, serde, serde_json). It is checked like every crate (lints, 100 %
   of lines), and a test pins the digest of the frequency tables of an invented tiny model,
   so CI on other machines checks the determinism.
4. **What is measured.** `lm-spike strings` takes every JSON string value of at least 64
   bytes (escapes kept) from the sample: 1681 strings, 2 573 914 bytes, 1 014 081 tokens.
   `lm-spike bits` cuts the tokens into windows of 1024, each coded from an empty context,
   and measures 64 windows spread evenly over the text (65 536 tokens, 167 502 bytes); all of
   them would take hours (below). The other tools ran on exactly these bytes
   (`--selected`) and on all text strings, in the benchmark image, each checked bit-exact.

Measured on a shared x86-64 machine, an Intel Core i3-12100 with 4 logical cores, under load
from other jobs (load 6 to 8 during the runs), with the commands in
[lm-spike/README.md](../../lm-spike/README.md) and the tools of the benchmark image
(`zstd -19 --long=31`, `xz -9e`, `paq8px -8`). OpenZL (`zli`) and clp-s were not run: clp-s
takes JSON records, not a text file of strings, and is not bit-exact, and the profiles of
`zli` that take such text are zstd and a trainable LZ
([competitors.md](../competitors.md#openzl)), the kind of coder zstd and xz stand for here.

| bytes | tool | size | bits/byte |
| :--- | :--- | ---: | ---: |
| 64 windows, 167 502 B | **`SmolLM2-135M`, integer** | 17 518 B ideal code length (140 137 bits) | **0.837** |
| 64 windows, 167 502 B | `paq8px -8` | 25 793 B | 1.232 |
| 64 windows, 167 502 B | `xz -9e` | 40 200 B | 1.920 |
| 64 windows, 167 502 B | `zstd -19 --long=31` | 41 567 B | 1.985 |
| all strings, 2 573 914 B | `paq8px -8` | 147 362 B | 0.458 |
| all strings, 2 573 914 B | `xz -9e` | 268 288 B | 0.834 |
| all strings, 2 573 914 B | `zstd -19 --long=31` | 278 131 B | 0.864 |

The size of the model is its ideal code length, the sum of the bits of every token under the
model's integer tables; a range coder would add a few bytes per window to end its output. The
other sizes are packed files, each checked bit-exact.

Speed and size, one thread, one window of 1024 tokens (2.56 bytes per token on average):

| build | tokens/s | bytes/s | peak memory |
| :--- | ---: | ---: | ---: |
| x86-64 (SSE2), the default | 16.4 | 42 | 454 MiB |
| x86-64-v3 (AVX2) | 34.0 | 87 | 454 MiB |
| 3 threads, x86-64, the 64 windows (other checks ran meanwhile) | 36.7 | 94 | – |

The model has 134 515 008 parameters, 135 MB as int8 (269 MB as bfloat16 on disk), plus
204 672 scales, one per row of each int8 matrix; `lm-spike bits` prints the sum, 134 719 680,
as its parameters. paq8px packed the 64 windows in 36 s (4.7 KB/s) and unpacked them in 25 s,
50 to 110 times as fast as the model on one core (AVX2 or SSE2 build); all text strings took
it 440 s and 473 s. The SSE2 and the AVX2 build give the same frequency tables (digest
`ae43989db65b8c5a` for 2 windows of 128 tokens, `1af565d008cdacb2` for one of 1024), as do 1
and 3 threads (the test with the tiny model), and the tokens decode back to the text byte for
byte. No byte of the
strings lacked a token of its own (`SmolLM2` has none for 21 bytes that UTF-8 text hardly
holds; a coder needs an escape for them).

**Superseded by [ADR 0040](0040-prototype-c-stops-after-the-feasibility-spike.md):**
prototype C stops after this spike, and no coder is built on it. The measurements above stay
as they are.

**Recommendation: go on ("weiter") with LP-53, as the limit test it is meant to be, not as a
product path.** On text it has not seen before, the model needs 0.837 bits per byte, 32 % less
than paq8px (1.232) and less than half of zstd (1.985) on the same bytes, and it is
deterministic by construction. Its costs are speed and long repeats: about 87 bytes per second
per core, and a window of 1024 tokens that does not see what repeats across the sample, where
zstd on all text strings already reaches 0.864 and paq8px 0.458.

## Consequences

[ADR 0040](0040-prototype-c-stops-after-the-feasibility-spike.md) supersedes the first two
consequences and the last one: LP-53, a coder and faster inference are not built, C has no
entry in `bench run`, and no measurement of C on private transcripts follows. The others still
hold.

- LP-53 codes the text strings with a range coder over exactly these integer tables and
  decodes them back. It must take the repeats out first or alongside: code only what the
  store of prototype A leaves (long strings once), or mix the model with a match model as in
  prototype B. Without that, C is no better than zstd on all text strings and far behind
  paq8px, if the 64 windows are typical.
- All text strings of the sample are 1.01 million tokens: about 7.7 hours at the 36.7
  tokens per second measured on 3 threads (about 2.8 hours only if 3 threads of the AVX2 build
  reached 3 × 34.0 tokens per second), more than a measurement run of 60 minutes. LP-53
  either batches windows (a decoder can run many independent windows as one matrix product,
  which reads every weight once per batch instead of once per token) or measures a fixed part
  of the sample, as here.
- Beyond the sample C stays out of reach: the text strings of the 610 MB public set would take
  about two months on one core. The comparison report (LP-54) lists C as the limit, with these
  costs.
- The determinism holds by construction (integer operations are defined the same on every
  target) and is checked twice: the digest of the tiny model in CI, and equal digests of the
  SSE2 and AVX2 builds here. Any change to the arithmetic changes that digest on purpose.
- The tokenizer splits text close to the GPT-2 pattern but not exactly as the trained one;
  any split decodes back, a different one only costs bits. Unescaping JSON strings before the
  model (it saw real newlines, not `\n`) may gain more and needs its own way back.
- Measurements on private transcripts: a human runs the same two commands locally on their
  own text strings and reports bits per byte and tokens per second; nothing else leaves the
  machine.
