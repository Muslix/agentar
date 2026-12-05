# 0030: The best LZ method per stream, and the store ordered by field path and similarity

- Status: accepted
- Date: 2026-12-05

## Context

Prototype A ([ADR 0022](0022-competing-prototypes-the-best-result-wins.md)) is meant to take
from LZ methods what they can give. Until now every stream of the prototype is zstd -19
([ADR 0020](0020-prototype-streams-each-compressed-with-zstd.md)), although the bar of
[ADR 0023](0023-stronger-text-compressors-in-the-bar.md) shows `xz -9e`, `brotli -q 11` and
`bsc` packing the same subset 6 to 8 % smaller than `zstd -19 --long=31` in tar mode. And the
store of long strings keeps its entries in the order first seen, so strings of different fields
alternate and two near-duplicates can be far apart; deltas against similar strings
([ADR 0029](0029-near-duplicate-long-strings-as-deltas.md)) saved only about 1 %. Two levers
remain: a better method per stream, and an order that puts similar strings next to each other.

## Decision

1. **A prototype of its own**, `fields-lz`, with entries in the built-in list of `bench run`. It
   packs as `fields-delta` with the two changes below; its packed files start with their own
   magic.
2. **Every frame takes the smallest of zstd, LZMA2 and brotli** (and stays stored when none is
   smaller). zstd as before; LZMA2, the method of `xz`, at preset 9 with the match search of
   `xz -9e` and a dictionary as large as the frame, at most 64 MiB; brotli at quality 11 with a
   window as large as the frame, at most 1 GiB as `--large_window=30`. The kind byte of the
   frame names the method; the parameters follow from the length the frame states, so they are
   not stored. Both come from pure Rust crates (`lzma-rust2`, `brotli`), so the packed bytes are
   the same on every machine. The choice is made per frame, not fixed per kind of stream: on the
   subset LZMA2 won the store and the tar headers, zstd the skeletons, and the value and code
   streams were split between all three (brotli for most of the small ones).
3. **The store is ordered by field path and similarity** before it is encoded: the entries each
   value stream refers to first, path by path in the order of the paths, then any others; inside
   a path an entry follows the most similar earlier entry of that path (MinHash, the index of
   [ADR 0024](0024-near-duplicates-found-with-minhash.md)) and the entries that followed that
   one before; an entry with base64 or without a similar one starts a new family. The references
   in the value streams are renumbered to the new order, so unpacking needs nothing else. An
   entry always comes after the one it follows, so a delta still points back.
4. **What each lever brought**, chosen and measured on `public-agents-subset` only (ADR 0022),
   its files packed as one tar archive in path order (`tar --sort=name --format=ustar`) with
   `bench proto pack --prototype fields-lz --streams <file>`. Each row without one of the levers
   was measured by switching it off for the run: the ordering by skipping the reorder in
   `Split::new` (`bench/src/proto/pack.rs`), the similarity by treating every entry as one that
   starts a family in `Store::families` (`bench/src/proto/store.rs`), the other methods by
   trying only zstd in `encode` (`pack.rs`).

   | variant | values | store | packed bytes |
   | :--- | ---: | ---: | ---: |
   | `fields-delta`: order first seen, zstd | 455802 | 3618481 | 4472007 |
   | by field path, zstd | 441632 | 3604670 | 4444023 |
   | by field path and similarity, zstd | 452353 | 3589979 | 4440053 |
   | order first seen, best method per frame | 430927 | 3432822 | 4260084 |
   | **by field path and similarity, best method per frame** | **428902** | **3405886** | **4231123** |

   The better method gives most (4.7 %), the order a little more (0.7 % with zstd, 0.7 % on
   top of the methods). Ordering by path alone makes the value streams smaller (a path's new
   strings get consecutive numbers); similarity makes the store smaller but its references cost
   about as much in the value streams. Both are kept: together they are the smallest.

Rejected:

- *bsc*: as small as brotli on the bar and much faster, but there is no Rust crate of libbsc,
  and binding its C++ ourselves needs `unsafe`, which the workspace forbids. A BWT coder of our
  own is a project of its own; if the comparison report wants the speed, it is a follow-up.
- *zpaq* and other context mixing: prototype B
  ([ADR 0022](0022-competing-prototypes-the-best-result-wins.md)).
- *A fixed method per kind of stream*: faster to pack, but the winners differ between streams
  of the same kind; trying all costs only packing time.
- *xz through liblzma (C)*: the library on the build machine could differ from the bundled one
  and change the packed bytes, which golden files pin.
- *Numbering references per path*, which would make the similarity order free in the value
  streams: changes the value streams of every prototype; left for later if the numbers ask.

## Consequences

- RESULTS
- Packing tries three methods per frame: in tar mode on the subset it takes about six times as
  long as `fields-delta`; unpacking runs one decoder per frame, LZMA2 and brotli are slower to
  decode than zstd. MinHash signatures are computed twice per long string, once for the order
  and once for the deltas.
- Appending stays possible: a block appended later orders only its own new strings, its deltas
  and references point back, and each of its frames picks its method again. The order pays off
  less in small blocks. Only zstd uses the trained dictionary; LZMA2 and brotli start empty in
  every frame (brotli has its built-in dictionary).
- Search stays possible as before: a field search decodes the value stream of its path and the
  store; the store is still one frame, now with the strings of a path together, so a later
  format could split it by path and decode only what a query needs.
