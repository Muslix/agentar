# Phase 0 report: prototype 1 on the public test set

What the first prototype (field streams, long strings stored once, codes for UUIDs and
timestamps, every stream packed with zstd -19 on its own;
[measuring.md](measuring.md#prototype)) achieves on the public test set, measured against the
baseline and the competitors. This is **not** the go/no-go of the project: phase 0 compares
several prototypes with different packing methods, and the decision uses the best result per
class of logs ([ADR 0022](adr/0022-competing-prototypes-the-best-result-wins.md)). Here:
the numbers, where prototype 1 stands against the thresholds of
[ADR 0001](adr/0001-measure-before-building.md), and what the data say about the levers. The
comparison of all prototypes on the hold-out sets, with the recommendation for the go/no-go, is
the [phase 0 comparison report](phase0-comparison.md).

Every number below is in a file under [`results/`](../results/), listed at the end with the
command that writes it. Byte counts are copied as they are written there; a percentage that
is not in those files is the quotient of two numbers that are, both named next to it.

## Summary

- **Bit-exact:** all 988 files of the whole set come back byte for byte, and 0 of 18367 lines
  needed the fallback (stored unchanged).
- **Size:** 1.03× smaller than `zstd -19 --long=31` packed as one tar, 0.98× file by file
  (whole set). On the subset 1.09× and 0.93×. Per source: 1.09× and 1.07× on the OpenHands
  runs, 1.00× on the DeepSWE file, and on the Claude Code-style sessions 1.00× as one tar but
  0.77× file by file.
- **Against ADR 0001:** every set measured here has an image share of 0.0 %, so these numbers
  are about text-only logs. Prototype 1 is below 1.3× in every run and has neither append nor
  search: on its own it is in the no-go range. It packs smaller than OpenZL as measured, but
  that route of ADR 0001 needs append and search, which it does not have.
- **Levers:** storing long strings once removes 18 % of the input bytes, but `zstd --long=31`
  finds the same repeats; codes for UUIDs and timestamps save 0.3 % of the input. What
  remains is 72 % of the input as long strings seen once (tool output, code, text written by a
  model). How well those are packed decides the size, and prototype 1 leaves that to zstd.
- **Cost:** packs faster than `zstd -19` (175.291 s instead of 222.248 s for the whole set as
  one tar), unpacks slower (4.249 s instead of 0.655 s) and needs about twice the peak memory
  (2535.7 MiB instead of 1185.7 MiB).

## How it was measured

Sets, all from the public test set ([testset.md](testset.md)), all JSONL as published:

| Set | Files | Bytes | Sources | Image share | Tools |
| --- | ---: | ---: | --- | ---: | --- |
| `public-agents` (whole set) | 988 | 609750067 | `claude-code-mimo`, `deepswe-kimi-k2`, `openhands-swe-bench-lite` | 0.0 % | zstd baseline, prototype 1 ([list](../results/tools-public-agents.json)) |
| `public-agents-subset` | 499 | 99997961 | `claude-code-mimo` (498 files), `openhands-swe-bench-lite` (1 file) | 0.0 % | every built-in tool ([`bench/tools.json`](../bench/tools.json)) |
| one set per source | see [per source](#per-source) | | one each | 0.0 % | zstd baseline, prototype 1 ([list](../results/tools-per-source.json)) |

- **Subset instead of the whole set for the full list.** The built-in list on the whole set
  does not fit into one measurement run of at most 60 minutes: on the 100 MB of the subset,
  `xz -9e` alone packs for 60.668 s plus 61.597 s, clp-s for 186.558 s and the training of
  OpenZL's `lz` profile takes 308.950 s. The subset is fixed: seed `agentar-subset-1`, at most
  100000000 bytes ([testset.md](testset.md#fixed-subset)). The whole set is measured with the
  baseline and the prototype only. Since prototypes A and B joined the list, it no longer fits
  one run on the subset either (about 73 minutes): it is measured there as two lists
  ([measuring.md](measuring.md#tools),
  [ADR 0033](adr/0033-prototype-b-in-bench-run.md)).
- **Split.** Tools that train a dictionary train on 80 % of the files and are measured on the
  other 20 % (seed `agentar-split-1`, [measuring.md](measuring.md#split)). On the subset the
  measure split is 100 files, 85563382 bytes: it holds the one OpenHands file of the subset
  (82038213 bytes, [analysis](../results/2026-12-04-public-agents-subset/analysis.md)), so
  dictionaries are measured mostly on one large file there.
- **Modes.** Every tool packs the files once as one tar and once file by file
  ([measuring.md](measuring.md#modes)); the tables keep the two apart.
- **Times.** Every tool runs with one thread on an Intel Core i3-12100 with **4 logical
  cores**, which other jobs share, so times are indicative and vary between runs; sizes do
  not. A second run of the whole set and the subset on the same day gave the same size for
  every entry except two: OpenZL `lz`, whose training stops after a time limit, and clp-s,
  by a few bytes.
- **Images.** None of the sets holds a base64 image (`base64 image share` 0.0 % in every
  `analysis.md`). The ratios with and without images are therefore the same, and nothing here
  says anything about logs with screenshots.

## Where the bytes are

The structure analysis of the whole set ([analysis.md](analysis.md) explains the classes):

| Class | `claude-code-mimo` | `deepswe-kimi-k2` | `openhands-swe-bench-lite` | Whole set |
| --- | ---: | ---: | ---: | ---: |
| keys and syntax | 14.3 % | 2.4 % | 8.2 % | 6.4 % |
| long strings seen before in the same file | 29.4 % | 9.9 % | 18.9 % | 16.1 % |
| long strings seen before in another file | 7.3 % | 0.0 % | 4.1 % | 2.7 % |
| tool outputs | 19.7 % | 67.6 % | 40.5 % | 49.7 % |
| timestamps | 0.7 % | 0.0 % | 0.6 % | 0.4 % |
| UUIDs | 4.4 % | 0.0 % | 0.2 % | 0.4 % |
| other values | 24.1 % | 20.1 % | 27.4 % | 24.3 % |
| base64, lines not JSON | 0.0 % | 0.0 % | 0.0 % | 0.0 % |
| bytes | 40062976 | 237391034 | 332296057 | 609750067 |

Source: [`results/2026-12-04-public-agents/analysis.md`](../results/2026-12-04-public-agents/analysis.md).
Structure in the narrow sense (keys and syntax, timestamps, UUIDs) is 7.2 % of the whole set
and 19.4 % of the Claude Code-style sessions; three quarters of the whole set are tool output
and other values seen once.

## Baseline and competitors (subset)

Image share 0.0 %. Ratios and `vs zstd` as in
[`results/2026-12-04-public-agents-subset/report.md`](../results/2026-12-04-public-agents-subset/report.md);
bit-exact as measured, append and search from [competitors.md](competitors.md), which does
not cover xz.

| Tool | Files | One tar: bytes | ratio | vs zstd | File by file: bytes | ratio | vs zstd | Bit-exact | Append | Search packed |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- | --- |
| `zstd -19 --long=31` | all | 4937158 | 20.25 | 1.00 | 6402123 | 15.62 | 1.00 | yes | yes (frames) | no |
| `xz -9e` | all | 4641216 | 21.55 | 1.06 | 6161048 | 16.23 | 1.04 | yes | not checked | no |
| OpenZL `zli --profile serial -l 9` | all | 7300196 | 13.70 | 0.68 | 8543657 | 11.70 | 0.75 | yes | no | no |
| clp-s `--compression-level 19` | all | | | | 8301211 | 12.05 | 0.77 | json-equal | yes (archives) | yes |
| prototype 1 | all | 4510507 | 22.17 | 1.09 | 6912587 | 14.47 | 0.93 | yes | no | no |
| `zstd -19 --long=31` (measure split) | measure | 3785207 | 22.60 | 1.00 | 4020663 | 21.28 | 1.00 | yes | yes (frames) | no |
| `zstd -19 --long=31 -D 110 KiB` | measure | 4061090 | 21.07 | 0.93 | 4099963 | 20.87 | 0.98 | yes | yes (frames) | no |
| `zstd -19 --long=31 -D 1 MiB` | measure | 4144687 | 20.64 | 0.91 | 4196583 | 20.39 | 0.96 | yes | yes (frames) | no |
| OpenZL `zli --profile lz` (trained) | measure | 5561971 | 15.38 | 0.68 | 5660608 | 15.12 | 0.71 | yes | no | no |
| prototype 1 (measure split) | measure | 3360511 | 25.46 | 1.13 | 3779416 | 22.64 | 1.06 | yes | no | no |
| prototype 1 `-D 110 KiB` | measure | 3674786 | 23.28 | 1.03 | 3860757 | 22.16 | 1.04 | yes | no | no |

- `xz -9e` gains 4–6 % over zstd: a stronger LZ with a range coder adds little on these logs.
- OpenZL v0.3.0 is behind zstd in every run: `zli` has no JSON support, so it packs the bytes
  generically ([competitors.md](competitors.md#openzl)).
- clp-s is not bit-exact (`json-equal`: same JSON records, other bytes) and packs 0.77× of
  zstd file by file. Its search of the subset took 5.531 s file by file; `zstd -d | grep`
  took 3.945 s file by file and 0.192 s on the one tar (counts differ by design,
  [measuring.md](measuring.md#search)).
- Trained zstd dictionaries make zstd larger on this measure split (0.91–0.98), which is
  mostly one large file; they are meant for small inputs.

## Prototype 1

Image share 0.0 % in every row. `vs zstd` is the ratio over that of `zstd -19 --long=31` on
the same files in the same mode.

| Set | Files | Mode | zstd bytes | Prototype 1 bytes | vs zstd |
| --- | --- | --- | ---: | ---: | ---: |
| whole set | all | tar | 31601055 | 30652763 | 1.03 |
| whole set | all | per-file | 38670718 | 39618557 | 0.98 |
| whole set | measure | tar | 8894208 | 8342851 | 1.07 |
| whole set | measure | per-file | 10670645 | 10499577 | 1.02 |
| whole set, prototype `-D 110 KiB` | measure | tar | 8894208 | 9036331 | 0.98 |
| whole set, prototype `-D 110 KiB` | measure | per-file | 10670645 | 10966802 | 0.97 |
| subset | all | tar | 4937158 | 4510507 | 1.09 |
| subset | all | per-file | 6402123 | 6912587 | 0.93 |

Source: [`results/2026-12-04-public-agents/report.md`](../results/2026-12-04-public-agents/report.md)
and the subset's `report.md`.

### Per source

The same two entries on each source alone; the files keep their paths, so they are the same
files as in the whole set.

| Source | Files | Bytes | Mode | zstd bytes | Prototype 1 bytes | vs zstd |
| --- | ---: | ---: | --- | ---: | ---: | ---: |
| `claude-code-mimo` | 984 | 40062976 | tar | 2925587 | 2914871 | 1.00 |
| `claude-code-mimo` | 984 | 40062976 | per-file | 6318308 | 8169214 | 0.77 |
| `deepswe-kimi-k2` | 1 | 237391034 | tar | 16847764 | 16891149 | 1.00 |
| `deepswe-kimi-k2` | 1 | 237391034 | per-file | 16843926 | 16891030 | 1.00 |
| `openhands-swe-bench-lite` | 3 | 332296057 | tar | 11857101 | 10910443 | 1.09 |
| `openhands-swe-bench-lite` | 3 | 332296057 | per-file | 15508484 | 14558313 | 1.07 |

Sources: `results/2026-12-04-public-agents-<source>/report.md`. The one DeepSWE file is
39 % of the input bytes (237391034 of 609750067) but more than half of what zstd writes as one
tar for the three sources (16847764 bytes, against 2925587 and 11857101 for the other two),
and prototype 1 gains nothing there. The OpenHands runs, long lines with the same metadata on
every line, are where it gains most (1.09× and 1.07×).

### Bit-exactness and fallback

`bench proto` on every file of the whole set: 988 of 988 files bit-exact, 0 of 18367 lines
stored unchanged (fallback 0.00 %); every run of every prototype entry came back `yes` in
both modes. The counts per source:

| Source | Lines | Fallback lines | Value streams | Skeleton bytes | Value bytes | Store bytes | Dedup saved bytes | Code saved bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `claude-code-mimo` | 14658 | 0 | 57633 | 5570906 | 3390045 | 15046656 | 14618337 | 1299834 |
| `deepswe-kimi-k2` | 2809 | 0 | 2 | 5194322 | 3908771 | 206972326 | 22211159 | 0 |
| `openhands-swe-bench-lite` | 900 | 0 | 313 | 27281606 | 17157566 | 214504593 | 75670079 | 372120 |
| whole set | 18367 | 0 | 57948 | 38046834 | 24456382 | 436523575 | 112499575 | 1671954 |

Source: [`results/2026-12-04-public-agents/proto.md`](../results/2026-12-04-public-agents/proto.md).
These are counted per file and per source, before zstd ([measuring.md](measuring.md#valuesjson)).

### Time and memory

Whole set, one thread each, 4 logical cores (indicative, see above):

| Mode | Tool | Pack s | Unpack s | Pack peak MiB | Unpack peak MiB |
| --- | --- | ---: | ---: | ---: | ---: |
| tar | `zstd -19 --long=31` | 222.248 | 0.655 | 1185.7 | 586.8 |
| tar | prototype 1 | 175.291 | 4.249 | 2535.7 | 1874.4 |
| per-file | `zstd -19 --long=31` | 251.937 | 3.232 | 446.1 | 230.1 |
| per-file | prototype 1 | 190.191 | 4.923 | 934.2 | 692.0 |

The search of `zstd -19 --long=31` (`zstd -d | grep -F -c error`) read the whole set in
0.809 s as one tar and in 4.686 s file by file.

## Prototype 1 against the thresholds of ADR 0001

The thresholds apply per class of logs. Every set here has an image share of 0.0 %, so all of
this is about **text-only agent logs**; for **logs with screenshots** this report has no
numbers.

| Threshold of ADR 0001 | Prototype 1 on the public test set |
| --- | --- |
| Go: at least 2× smaller than `zstd -19 --long` | not reached: 1.03× (whole set, tar), 0.98× (whole set, file by file), at best 1.13× (subset, measure split, tar) |
| Go: about the size of OpenZL, with append and search that OpenZL lacks (and clp-s does not already do as well) | size: smaller than both OpenZL entries in both modes (subset), because OpenZL without JSON support is behind zstd here; append and search: prototype 1 has neither |
| No-go: below 1.3× against zstd and no advantage in append or search | met in every run |

On size, prototype 1 does not reach either threshold: against zstd it lies between 0.77× and
1.13×, depending on set and mode. It shows that the structure can be taken apart and put back
bit-exactly on all three formats, with no fallback; that part is reusable by every later
prototype (LP-38).

## What the data say about the levers

1. **Storing long strings once is not a lever against `zstd --long=31`.** It removes 112499575
   of 609750067 input bytes (18 %) before compression, yet the result is 1.03× as one tar:
   zstd's 2 GiB window finds the same repeats. File by file the store is per file, so it has
   nothing zstd does not see either (0.98×). It may still matter where zstd's window does not
   reach, for example blocks of an appendable archive; that is not measured here.
2. **Codes for UUIDs and timestamps are not a lever on this set.** They save 1671954 bytes
   (0.3 % of the input) before compression; UUIDs and timestamps are 0.8 % of the bytes, and
   the UUIDs of `claude-code-mimo` are generated ([testset.md](testset.md#why-these-sources)).
3. **Splitting into streams costs on small files.** The Claude Code-style sessions are 984
   small files with 57633 value streams; each stream is packed as its own zstd frame without
   any shared context. File by file that gives 0.77× of zstd, as one tar 1.00×. The three
   large OpenHands files, 313 streams in all, keep their gain file by file (1.07×). Any
   prototype that packs streams needs context shared across files or blocks (a store, a
   dictionary or a model), or it loses in exactly the mode an appendable archive works in.
4. **The dictionary of prototype 1 does not pay on large files.** With `-D 110 KiB` it is
   0.97–0.98× of zstd on the measure split of the whole set, against 1.02–1.07× without, and
   the zstd dictionaries lose as well (subset). The measure splits are dominated by a few
   large files, so this says nothing about small files or blocks.
5. **What remains is text seen once, and zstd packs it.** After the structure is removed, the
   store of long strings is 436523575 of 609750067 bytes (72 %); skeleton and value streams
   are 6.2 % and 4.0 %. These long strings are tool output, code and text written by a model,
   and `xz -9e`, a stronger LZ, gains only 4–6 % over zstd on them (subset). DeepSWE, 67.6 %
   tool output, is more than half of the packed size ([per source](#per-source)); there
   prototype 1 splits off nothing but 2 value streams and gains 1.00×. The room left is in
   modelling that text better, not in the structure. This report cannot yet say how much of
   the *packed* size each stream is: `bench` counts streams before compression only.

Where this supports or weakens the planned paths:

- **Prototype A** (LP-39, structure + LZ with deltas, target ≥ 1.3×): weakened on size. Exact
  repeats are already covered by zstd's long window and LZMA-class LZ adds 4–6 %, so A's gain
  has to come from near-duplicates, which LP-40 measures first. A's case for append and speed
  stands; point 3 is the problem A has to solve for it.
- **Prototype B** (LP-43, structure + context mixing, target ≥ 1.5×): supported. The bulk of
  the bytes is text that LZ packs about as well as it can; a model of that text is the lever
  with the most bytes behind it. The upper bound of LP-37 (paq8px, cmix) shows how much.
- **Prototype C** (LP-51, language model as predictor): supported as a limit test for the same
  reason: the bytes that decide the size are text seen once (tool output and other values,
  74 % of the whole set).
- **Screenshots** (LP-47): no evidence either way; the public set has no images.
- **Comparison** (LP-38, LP-54): needs the packed size per stream (point 5), shared context
  for small inputs (point 3), and the numbers of the whole set outside the subset, since the
  subset is the set prototypes are tuned on (ADR 0022).

## Limits

- Text-only class only: the public set has no base64 images.
- `claude-code-mimo` was converted from another format and has generated IDs, so its UUIDs and
  structure are more regular than in real logs; the other two sources are evaluation outputs
  and one chat-messages file ([testset.md](testset.md#why-these-sources)).
- The whole set contains the subset. Numbers on data no prototype was tuned on (the whole set
  outside the subset, a second public set, private logs) are for the comparison report.
- OpenZL is measured with what `zli` offers, without its JSON transform
  ([competitors.md](competitors.md#openzl)).
- Times come from a shared machine with 4 logical cores and differ between runs.

## Raw values and commands

| Directory | Written by | Content |
| --- | --- | --- |
| [`results/2026-12-04-public-agents-subset/`](../results/2026-12-04-public-agents-subset/) | `scripts/bench-image.sh --run public-agents-subset` | `values.json`, `report.md`, `analysis.json`, `analysis.md` |
| [`results/2026-12-04-public-agents/`](../results/2026-12-04-public-agents/) | `bench run public-agents --tools results/tools-public-agents.json` in the image (below) | the same, and `proto.json`, `proto.md` from `bench proto testdata/public-agents` |
| `results/2026-12-04-public-agents-<source>/` | `bench run public-agents-<source> --tools results/tools-per-source.json` in the image (below) | `values.json`, `values.md`, `report.md`, `analysis.json`, `analysis.md` |

The `values.json` and `report.md` of the whole set and the subset are from the first run of
the day; `analysis.*` and `proto.*` are from the second, and they do not depend on the run.
All in the benchmark image, from the repository root, with Docker only
([measuring.md](measuring.md)):

```sh
scripts/bench-image.sh --fetch public-agents
scripts/bench-image.sh --fetch public-agents-subset
scripts/bench-image.sh --run public-agents-subset

run() {
  docker run --rm --network none --user "$(id -u):$(id -g)" --volume "$PWD:/work" \
    --volume "$PWD/testdata:/work/testdata:ro" agentar-bench bench "$@"
}
run run public-agents --tools results/tools-public-agents.json
run proto testdata/public-agents > results/"$(date -u +%F)"-public-agents/proto.md
run proto testdata/public-agents --json > results/"$(date -u +%F)"-public-agents/proto.json

# One set per source: the source directory as the only directory of a new set (hard links).
for s in claude-code-mimo deepswe-kimi-k2 openhands-swe-bench-lite; do
  mkdir -p "testdata/public-agents-$s" && cp -al "testdata/public-agents/$s" "testdata/public-agents-$s/"
  run run "public-agents-$s" --tools results/tools-per-source.json
done
```

`bench report results/<dir>` writes any `report.md` again from its `values.json`. The
`values.json` of the whole set and the subset predate the count of base64 images, so their
reports have no image section; their image share is in `analysis.md` of the same directory.
