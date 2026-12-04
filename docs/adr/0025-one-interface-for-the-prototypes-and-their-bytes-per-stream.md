# 0025: One interface for the prototypes, and their packed bytes per kind of stream

- Status: accepted
- Date: 2026-12-05

## Context

[ADR 0022](0022-competing-prototypes-the-best-result-wins.md) has several prototypes compete
under the same measurement, each as an entry of `bench run`, and asks that every prototype
shows where its bytes go. Until now there was one prototype, called by `bench proto pack`,
`unpack` and `train` ([ADR 0020](0020-prototype-streams-each-compressed-with-zstd.md)), and
`bench run` only saw the size of its output. The `proto` numbers in `values.json` come from
`bench proto <dir>`: they count the split streams before compression, per source, and do not
describe the packed run. `bench run` measures every entry as shell commands in a process of
its own, under GNU time, so a prototype cannot hand numbers to it as Rust values.

## Decision

- **One trait in `bench`:** a prototype packs bytes with an optional dictionary and returns the
  packed bytes and its packed bytes per kind of stream, unpacks, and trains a dictionary
  (empty when it trains nothing). Every prototype splits lines into the field streams of
  [ADR 0019](0019-field-streams-on-bytes.md). A prototype has a name; `bench proto pack`,
  `unpack` and `train` take it as `--prototype <NAME>` (prototype 1: `fields-zstd`), so the
  built-in list of `bench run` has entries per prototype, measured as before in their own
  process with time and peak memory. A test checks that every prototype has entries that
  pack, unpack and train through it.
- **The kinds of stream are fixed:** skeleton, values, store (long strings), codes, fallback,
  tar (the tar frame) and index. Each frame counts with its framing and the start of the
  packed file counts for the index, so the kinds add up to the packed size.
- **The counts go through a file:** `bench run` sets `$STREAMS` for pack, unpack and search;
  `bench proto pack --streams "$STREAMS"` writes the bytes per kind there as JSON. After a
  pack, `bench run` reads that file if it is there, checks that the kinds add up to the size
  of the output, and keeps them in the run as `streams`, summed over the files in per-file
  mode. A file that does not read or does not add up fails the pack. Any entry may write it;
  the other tools do not, and their runs have no `streams`.
- **`values.json` stays format 1:** `streams` is an optional field, absent where nothing was
  counted, so every `values.json` under `results/` reads as before. `bench report` adds a table
  "Packed bytes per kind of stream" with each kind and its share of the packed bytes.
- The packed bytes of prototype 1 do not change: a golden test pins their size and BLAKE3 on
  the fixtures, with and without a trained dictionary.

Rejected:

- *`bench run` reads the frames of the packed file:* ties the measurement to the layout of one
  prototype; every new prototype would need code in `run`.
- *Printing the counts to standard output:* `bench run` does not read the output of a command,
  and a tool that prints progress there would break the parsing.
- *A new `format` for `values.json`:* `bench report` refuses other formats (ADR 0015), so the
  results the README cites could no longer be read.
- *A free list of kinds per prototype:* the report could not line up prototypes column by
  column; all prototypes split the same way (ADR 0022), so the kinds are shared.

## Consequences

- A new prototype is a type that implements the trait, a name in the list of `--prototype`,
  and entries in `bench/tools.json`; `bench run`, `values.json` and the report need no change.
- The commands of the prototype entries changed (`--prototype`, `--streams`), so the tool
  lists under `results/` that call `bench proto` were updated to them; the `values.json`
  files there keep the commands they were measured with.
- A prototype with a part that fits none of the kinds (a model, say) has to count it in the
  dictionary or extend the list of kinds in an ADR of its own.
