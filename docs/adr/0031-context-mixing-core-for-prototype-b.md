# 0031: The core of prototype B: a binary arithmetic coder and a first context model

- Status: accepted
- Date: 2026-12-05

## Context

Prototype B ([ADR 0022](0022-competing-prototypes-the-best-result-wins.md)) predicts every
bit of the field streams from several contexts and codes it arithmetically, the principle of
the paq family. paq, lpaq and cmix are GPL, so B is our own code after published descriptions
of the method. Packing and unpacking must compute exactly the same probabilities, on every
machine, or the bytes do not come back. Before models per stream and learned mixing are worth
building, the core has to stand and show where it is against zstd on the same streams.

## Decision

1. **A binary arithmetic coder on 32-bit integers** (`bench/src/proto/cm/coder.rs`): the
   interval `low..=high` is split by the 12-bit probability of a one with a 64-bit product, a
   settled top byte goes out, the end is the top byte of `low`, and the decoder reads `0xff`
   past the end. The coded bytes do not state their length; the frame around them does.
2. **A first context model** (`bench/src/proto/cm/model.rs`): contexts of order 1 to 4 (the
   last one to four bytes), each in a hash table of adaptive counters indexed by the hash of
   the context and the bits of the byte so far. A counter holds a 22-bit probability and a use
   count and moves towards each bit by `1 / (n + 1.5)`, at least by `1 / 13.5`. The tables have
   about four slots per byte of the stream, at least 2^12 and at most 2^22 per order (2^16 for
   order 1), so a small stream does not pay for a large table and unpacking sizes them from the
   length alone.
3. **A simple mixer**: the four predictions are added in the logistic domain with fixed weights
   (64, 80, 96 and 112 in 256ths, higher orders weigh more); `stretch` and `squash` come from a
   table of 33 integer points with linear steps between them. No floating point anywhere.
4. **Measured on the streams of prototype 1, not yet a prototype of its own.**
   `bench proto bits <file>` splits a file or a tar archive as `fields-zstd` does, codes every
   stream on its own with the coder and with zstd -19 as `fields-zstd` compresses it (both
   without framing), checks that the coder gives each stream back, and prints bits per byte
   per kind of stream. An entry in `bench run` follows when B is complete.
5. **Tuned on `public-agents-subset` only** (ADR 0022), by changing the constants `LIMIT`,
   `WEIGHTS` and `MAX_BITS` in `model.rs` and running `bench proto bits` on the subset's Claude
   Code files as one tar: a counter limit of 12 coded the streams 9 % smaller than 255 (30 and
   60 lay between, 8 and 6 at most 0.5 % smaller than 12, with a worse skeleton); tables of
   2^24 instead of 2^22 slots gave 1 % for four times the memory; other fixed weights changed
   the total by −0.7 % to +2.8 %.

On the whole subset, its files as one tar archive in path order
(`tar --sort=name --format=ustar --owner=0 --group=0 --numeric-owner --mtime=@0`), the coder
packs the streams about half as well as zstd -19:

| stream | bytes | zstd -19 bits/byte | cm bits/byte |
| :--- | ---: | ---: | ---: |
| skeleton | 15402993 | 0.006 | 0.475 |
| values | 8017787 | 0.454 | 0.610 |
| store | 47599469 | 0.615 | 1.097 |
| codes | 658557 | 4.544 | 5.744 |
| tar | 394999 | 0.173 | 0.222 |
| index | 8142 | 2.218 | 2.310 |
| **total** | 72081947 | 0.500 | 0.947 |

Rejected:

- *Floating point mixing*: faster to write, but `exp` and rounding may differ between
  machines and libraries; one differing bit breaks the stream.
- *Bit histories (state machines) per context, as in lpaq*: better counters, but more code
  before the core stands; a counter with an adaptive rate is the simplest that learns.
- *Learned mixer weights, a second stage (SSE), word and column contexts*: the next step of
  prototype B, measured against this table.

## Consequences

- Orders 1 to 4 cannot see repeats longer than four bytes, which zstd's long-distance matching
  codes almost for free: the skeleton costs 0.475 bits per byte against 0.006, the store 1.097
  against 0.615. B can only win with contexts that reach back further (higher orders, the
  field path, the line before) and a mixer that learns which to trust.
- Slow, as expected: `bench proto bits` on the subset (coding, decoding and zstd -19 over
  72 MB of streams) took about 66 s, single-threaded. At most 3 × 16 MiB and 256 KiB of
  tables per stream.
- The coded bytes are a format: a unit test pins the bytes of one line and the golden file
  `bench/tests/golden/proto-bits.stdout` the sizes on a fixture, compared again by
  `scripts/ci.sh acceptance` with the release build.
