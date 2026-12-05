# 0032: Prototype B: models per kind of stream and a learning mixer

- Status: accepted
- Date: 2026-12-05

## Context

The core of prototype B ([ADR 0031](0031-context-mixing-core-for-prototype-b.md)) predicts
every bit from the last one to four bytes and mixes the four predictions with fixed weights.
On `public-agents-subset` it packed the streams of prototype 1 about half as well as zstd -19
(0.947 against 0.500 bits per byte): it cannot see repeats longer than four bytes, every
stream starts with an empty model, and it does not use what it knows about the structure.
The next step was to give B the structure: models per kind of stream, the field path, the
record before, words, and a mixer that learns which prediction to trust.

## Decision

1. **The streams of one kind go through one model** (`cm::compress(kind, streams)`), one
   after the other, each with its name from the index (the field path for value and code
   streams). A short value stream no longer starts from nothing. The frame around the coded
   bytes states the kind, the names and the lengths, as before the length alone.
2. **Contexts by the kind of stream** (`bench/src/proto/cm/model.rs`), each a hash table of
   the counters of ADR 0031:
   - all kinds: the last 0, 1, 2, 3 and 4 bytes; all but the code streams also the last 6;
   - skeletons (own model): the byte at the same place in the line before together with the
     last byte, and with the place in the line;
   - values: the current word and the last byte, the field path with the last two bytes and
     with the place in the record, the byte in the record before;
   - store (long strings, mostly text): the current word with the last byte, the current and
     the last word;
   - codes: the field path with the last two bytes and with the place in the record.
3. **A match model** (`cm/matcher.rs`): a hash of the last 6 bytes finds the last place they
   occurred; the match is checked backwards (none when the bytes differ) and counted up to 64
   bytes; each bit of the byte after it gets the chance of a counter chosen by the length (16
   groups) and the predicted bit, until the first wrong bit of a byte.
4. **A learning mixer** (`cm/mixer.rs`): the predictions in the logistic domain, the match
   model and a constant bias, each times a weight of one of 768 sets (3 states of the match
   model × the 256 values of the bits of the byte so far); after each bit the weights of the
   set move by input × error / 2048 (online gradient descent on the coding cost), in 65536ths,
   bounded. On the Claude Code part of the subset as one tar, / 2048 coded 1.2 % smaller than
   / 1024 and / 512 3.3 % larger; / 4096 was as good as / 2048.
5. **Two APM stages** (adaptive probability maps, SSE): 33 interpolated points per context,
   one by the bits of the byte so far, one by the last byte too; the result is
   `(p + apm₁ + 2 apm₂) / 4`. Integers only, as everywhere in B.
6. **Measured as before** with `bench proto bits` (ADR 0031): the cm column now codes the
   streams of a kind together, the zstd column still each stream on its own as `fields-zstd`
   packs it.

On the whole subset as one tar archive in path order (built as in ADR 0031,
`tar --sort=name --format=ustar --owner=0 --group=0 --numeric-owner --mtime=@0` over the two
source directories, then `cargo run --release -p bench -- proto bits <tar>`):

| stream | bytes | zstd -19 bits/byte | ADR 0031 bits/byte | cm bits/byte | zstd / cm |
| :--- | ---: | ---: | ---: | ---: | ---: |
| skeleton | 15402993 | 0.006 | 0.475 | 0.012 | 0.54 |
| values | 8017787 | 0.454 | 0.610 | 0.317 | 1.43 |
| store | 47599469 | 0.615 | 1.097 | 0.514 | 1.20 |
| codes | 658557 | 4.544 | 5.744 | 3.663 | 1.24 |
| tar | 394999 | 0.173 | 0.222 | 0.143 | 1.20 |
| index | 8142 | 2.218 | 2.310 | 1.836 | 1.21 |
| **total** | 72081947 | 0.500 | 0.947 | 0.412 | 1.22 |

Every kind codes smaller than with the core of ADR 0031; the streams together 57 % smaller
(3709076 against 8536988 bytes), and 1.22 times smaller than zstd -19. Only the skeleton
stays behind zstd (22734 against 12362 bytes): its lines repeat almost whole, which long-distance matching codes for a few
bits each.

Rejected:

- *One model for every stream*: the kinds differ (binary codes, text, skeletons); separate
  models keep their counters and weights apart and need no kind in every context.
- *More mixer layers or many mixers, as in paq8*: more code and time; one layer with weight
  sets by the match state already learns which input to trust. A later step if LP-46 shows
  time to spare.
- *Bit histories (state machines) per slot and checksums against shared slots*: better
  counters, but each costs memory and code; not needed to beat the core, left for later.

## Consequences

- About four times slower than the core: `bench proto bits` on the subset (coding, decoding
  and zstd -19 over 72 MB) took about 4 minutes instead of 66 s, single-threaded; the
  target of some MB/s needs work (LP-46 measures speed and memory).
- Memory per kind: up to 2^22 counters per context (16 MiB each, at most 10 contexts), the
  match table (up to 2^20 slots) and the bytes of the kind, plus 8.6 MiB for the second APM.
- Hardly tuned: apart from the learning rate the constants (match length 6, APM weights,
  context sets) are first choices; tuning on the subset (ADR 0022) is follow-up work.
- The coded bytes changed: the pinned bytes in `cm.rs` and the golden file
  `bench/tests/golden/proto-bits.stdout` were regenerated.
