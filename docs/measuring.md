# Measuring: `bench run` and `bench report`

`bench run <testset>` analyses a test set, measures every tool of a list on it and writes the
numbers that every later table and report is made from
([ADR 0013](adr/0013-bench-run-measures-in-the-image.md),
[ADR 0014](adr/0014-json-equality-and-search-in-bench-run.md),
[ADR 0016](adr/0016-one-command-per-step-in-the-image.md)). Both steps run in the benchmark
image, where the tools are at fixed versions ([tools.md](tools.md)); only Docker, git and GNU
tar are needed on the machine:

```sh
scripts/bench-image.sh --fetch public-agents   # the test set, into testdata/public-agents/
scripts/bench-image.sh --run public-agents     # analysis, values and report in results/<date>-public-agents/
```

`scripts/bench-image.sh --fetch <testset>` runs `bench fetch <testset>` in the image, with
network, the repository read-only and only `testdata/` and `bench/testsets/` writable
([testset.md](testset.md#downloading-and-checking)). `scripts/bench-image.sh --run <testset>`
builds the image with `bench` in it and runs `bench run <testset>` without network, as the
calling user, with the repository as working directory and `testdata/` read-only;
`--run <testset> --tools <file>` measures the list in `<file>` (a path in the repository, such
as `results/tools-built-in-bar.json`) instead of the built-in list ([Tools](#tools)).

`bench run` reads `testdata/<testset>/`, works in `results/raw/<date>-<testset>/`
(git-ignored, removed at the end) and writes into `results/<date>-<testset>/`:

| File | What |
| --- | --- |
| `analysis.json`, `analysis.md` | the structure analysis of the test set, exactly what `bench analyze testdata/<testset> --json` and `bench analyze testdata/<testset>` print ([analysis.md](analysis.md)), with the built-in formats |
| `values.json`, `values.md` | the measurement (below) |
| `report.md` | the report of `bench report` on that `values.json` ([Report](#report-bench-report)) |

A second run on the same day replaces them. It prints the Markdown table of `values.md`, and it
fails when a run failed or an input file is no longer what it was before the run (the results
are written then too).

When the whole test set takes too long, measure its fixed subset `public-agents-subset`
(about 100 MB, [testset.md](testset.md#fixed-subset)), as the two lists that together are the
built-in list ([Tools](#tools)); the second run of a day replaces the results of the first, so
move them aside in between:

```sh
scripts/bench-image.sh --fetch public-agents-subset
scripts/bench-image.sh --run public-agents-subset --tools results/tools-built-in-bar.json
mv results/<date>-public-agents-subset results/<date>-public-agents-subset-bar
scripts/bench-image.sh --run public-agents-subset --tools results/tools-built-in-prototypes.json
```

paq8px, too slow even for the subset, is
measured on a fixed sample of about 3.5 MB from the measure split of the subset with a list of
its own ([testset.md](testset.md#fixed-sample)).

Prototypes are tuned on the subset and the fixtures only. `public-agents-rest` (the files of
`public-agents` outside the subset) and `public-agents-holdout` (a second public set,
[testset.md](testset.md#hold-out-set)) are measured the same way, but only by the comparison
report of all prototypes ([ADR 0026](adr/0026-hold-out-test-sets-pinned-as-lists.md)).

The output holds numbers, tool names, versions and commands only, never a file name or line
content, so it can run on private logs and be posted.

## Tools

The built-in list is [`bench/tools.json`](../bench/tools.json); `--tools <FILE>` reads another
file with the same layout. The commands are those of [competitors](competitors.md); the last
twelve entries are the field-stream prototypes of this repository (`bench proto`, see
[Prototype](#prototype)). brotli, bsc, PPMd and zpaq are strong text compressors that know
nothing about JSON: reference points for the size
([ADR 0023](adr/0023-stronger-text-compressors-in-the-bar.md)). zpaq unpacks as slowly as it
packs and is the slowest entry, so a run of the built-in list on the whole set takes long;
measure the subset, or the whole set with a shorter list. Even on the subset the built-in list
takes about 73 minutes since prototype B (the times of its steps in the reports of
`results/`, [ADR 0033](adr/0033-prototype-b-in-bench-run.md)), more than one measurement run of
an hour; measure it there as two lists that together are the built-in list, a test keeps them
so: [`results/tools-built-in-bar.json`](../results/tools-built-in-bar.json), the tools of the
bar (about 45 minutes), and
[`results/tools-built-in-prototypes.json`](../results/tools-built-in-prototypes.json), the
prototypes with the two zstd baselines (about 30 minutes).

| Tool | Files | What it is |
| --- | --- | --- |
| `zstd -19 --long=31` | all | the bar to beat; also searched (`zstd -d` piped into `grep`) |
| `zstd -3 --long=31` | all | zstd's default level with the same window: packs many times faster |
| `zstd -9 --long=31` | all | a middle level with the same window, between the two in speed and size |
| `xz -9e` | all | the strongest common byte compressor |
| `brotli -q 11 --large_window=30` | all | LZ77 with context-modelled literals, window of 1 GiB |
| `bsc -b1024 -e2` | all | block sorting (BWT), blocks up to 1 GiB, adaptive coder |
| `7z -m0=PPMd -mx=9` | all | PPM of order 32 with 192 MB of model memory (7-Zip) |
| `zpaq -m5` | all | context mixing, zpaq's strongest built-in method |
| `zstd -19 --long=31 (measure split)` | measure | the same as the first, on the files the dictionaries are measured on |
| `zstd -19 --long=31 -D 110 KiB` | measure | with a dictionary of 110 KiB (the zstd default) |
| `zstd -19 --long=31 -D 1 MiB` | measure | with a dictionary of 1 MiB |
| `zli --profile serial -l 9` | all | OpenZL, generic compression (zstd inside OpenZL) |
| `zli --profile lz (trained)` | measure | OpenZL, its trainable LZ, trained on the training split |
| `clp-s --compression-level 19` | all | clp-s, file by file only; also searched (KQL) |
| `bench proto, zstd -19 per stream` | all | the prototype: field streams, long strings stored once, codes, base64 as binary, each stream zstd -19 on its own |
| `bench proto, zstd -19 per stream (measure split)` | measure | the same, on the files the dictionary is measured on |
| `bench proto, zstd -19 per stream -D 110 KiB` | measure | the same, every stream with one dictionary of at most 110 KiB trained on the streams of the samples |
| `bench proto deltas, zstd -19 per stream` | all | prototype A: as the prototype, and a long string close to an earlier one as a delta against it |
| `bench proto deltas, zstd -19 per stream (measure split)` | measure | the same, on the files the dictionary is measured on |
| `bench proto deltas, zstd -19 per stream -D 110 KiB` | measure | the same, with one dictionary of at most 110 KiB trained on its streams |
| `bench proto lz, best of zstd, LZMA2, brotli per stream` | all | prototype A: as deltas, the store by field path and similarity, each stream the smallest of zstd, LZMA2 and brotli |
| `bench proto lz, best of zstd, LZMA2, brotli per stream (measure split)` | measure | the same, on the files the dictionary is measured on |
| `bench proto lz, best of zstd, LZMA2, brotli per stream -D 110 KiB` | measure | the same, zstd with one dictionary of at most 110 KiB trained on its streams |
| `bench proto cm, context mixing per kind of stream` | all | prototype B: the streams of the prototype, those of a kind coded together by context mixing; no dictionary |
| `bench proto archive, zstd -19 per stream` | all | the prototype as an archive of one segment per file, measured in the mode appended only ([Archive of segments](#archive-of-segments)) |
| `bench proto archive, zstd -9 per stream` | all | the same at zstd level 9 (`--level 9`) |

zstd at levels 3 and 9 are points of comparison for speed: level 19 packs only a few MB/s, and
each prototype is also compared with the smallest tool of the bar that packs at least as fast
([ADR 0001](adr/0001-measure-before-building.md#addendum-2026-12-06-speed-read-and-archive-tier-archive-scenario),
rule 2). On the subset they are measured with bsc and prototype 1, which is there also with
its streams at zstd levels 3 and 9 (`bench proto, zstd -3 per stream` and `-9`, see
[Prototype](#prototype)), with the line numbers of file views taken out at levels 19 and 9
(`bench proto, zstd -19 per stream, line numbers out` and `-9`), and at level 9 with its store
coded by bsc, without and with the line numbers taken out
(`bench proto, zstd -9 per stream, store bsc` and `…, line numbers out, store bsc`), as
[`results/tools-public-agents-subset-speed.json`](../results/tools-public-agents-subset-speed.json)
(about 3 minutes, [report](../results/2026-12-07-public-agents-subset-bsc-store/report.md);
before the store coded by bsc:
[report](../results/2026-12-07-public-agents-subset-line-numbers/report.md),
and per source on the subset's files of
[claude-code-mimo](../results/2026-12-07-public-agents-subset-claude-code-mimo/report.md) and
[openhands-swe-bench-lite](../results/2026-12-07-public-agents-subset-openhands-swe-bench-lite/report.md);
before the line numbers:
[report](../results/2026-12-06-public-agents-subset-speed-levels/report.md);
the first run, before the two prototype entries at other levels:
[report](../results/2026-12-06-public-agents-subset-speed/report.md)). A set of one source of the
subset is its directory linked under its own name, for example
`mkdir testdata/public-agents-subset-claude-code-mimo && cp -al testdata/public-agents-subset/claude-code-mimo testdata/public-agents-subset-claude-code-mimo/`,
then `scripts/bench-image.sh --run public-agents-subset-claude-code-mimo --tools results/tools-public-agents-subset-speed.json`.

The archive scenario (mode appended) is measured on the subset with the baseline and both
archive entries, as
[`results/tools-public-agents-subset-appended.json`](../results/tools-public-agents-subset-appended.json):
`scripts/bench-image.sh --run public-agents-subset --tools results/tools-public-agents-subset-appended.json`
(about 2 minutes, [report](../results/2026-12-07-public-agents-subset-appended/report.md), the
table [appended](#the-table-appended)).

OpenZL's trained compressor (`$DICT.zli`) is only needed to pack, so the `lz` entry writes an
empty `$DICT` and its dictionary counts 0 bytes. Its training runs on one thread for at most
300 seconds (`--max-time-secs`), so its result depends a little on the speed of the machine.
OpenZL's `zstd` profile is not in the list: its dictionary training ignores the time limit and
did not finish within minutes on a few MB of invented samples with one thread; zstd
dictionaries are measured with zstd itself. clp-s compresses each file into a fresh archive
directory and moves the single archive file to `$OUT`; unpacking writes one file per archive,
which is moved to `$OUT`. 7-Zip and zpaq write archives with the file in them: the 7-Zip entry
reads the one file back to standard output; zpaq wants archive names ending in `.zpaq`, so the
entry renames the archive and, to unpack, links it under such a name and moves the one file it
extracts to `$OUT`. `zli`, clp-s and brotli take no thread option; their `threads` of 1 says only
that they were not told to use more. bsc is built without OpenMP, so it runs in one thread.

Each entry has these fields; the commands run with `sh -c` and find their paths in
environment variables:

| Field | Meaning |
| --- | --- |
| `name` | shown in the results; unique |
| `version` | prints the version; the first line that is not empty is kept |
| `threads` | threads the tool is told to use, as `$THREADS` (all built-in entries: 1) |
| `files` | `all` or `measure` (see [Split](#split)) |
| `modes` | optional: some of `tar`, `per-file` and `appended` (see [Modes](#modes)); by default every mode the entry has commands for: `tar` and `per-file` with `pack` and `unpack`, `appended` with the four commands of the archive |
| `train` | optional: writes the dictionary `$DICT` from the samples in the directory `$SAMPLES`; only with `"files": "measure"` |
| `pack` | packs `$IN` into `$OUT` (`$DICT` is set too); may write its packed bytes per kind of stream to `$STREAMS` (see [Prototype](#prototype)); needed for `tar` and `per-file`, together with `unpack` |
| `unpack` | unpacks `$IN` into `$OUT` |
| `search` | optional: searches the packed output `$IN` for the fixed pattern and writes the number of matches to `$OUT` (see [Search](#search)) |
| `append` | appends the file `$IN` to the archive directory `$ARCHIVE` under the name `$NAME`, its path below the test set; `$ROOT` is the directory it is under by that name, so `cd "$ROOT"` and then `$NAME` is the file; needed for `appended`, together with the next three |
| `unpack_archive` | unpacks every file of `$ARCHIVE` into the directory `$OUT`, each under its name |
| `fetch` | writes the one file named `$NAME` of `$ARCHIVE` to `$OUT` and the number of bytes it read from the archive to `$READ` |
| `search_archive` | searches `$ARCHIVE` for the fixed pattern and writes the number of matches to `$OUT` |

Threads split the input into blocks, which costs size, and xz 5.6 and later use all cores
unless told otherwise. The built-in entries say `-T1` through `$THREADS`, training included,
so every number is single-threaded and comparable. Training also gets `-19`, so zstd tunes the
dictionary for the level it is used with.

In per-file mode `$IN` is the original file. A command must leave it as it is: in the image
`testdata/` is read-only, and outside it `bench run` checks the size and SHA-256 of every input
again after the last tool and fails when one changed (`inputs_changed`).

## Modes

Every tool that packs runs twice, unless its entry names one mode only; a tool with the
commands of an archive also runs in the mode appended:

- **tar**: the files as one tar archive (POSIX ustar, files in path order, mode 0644, owner 0,
  time 0, so the same files always give the same bytes), packed and unpacked once. Paths up to
  255 bytes fit; a longer one fails the run.
- **per-file**: every file packed and unpacked on its own. Sizes and times are added up; the peak
  memory is the largest of all calls. A file whose packing or unpacking fails is counted in
  `files_failed` and left out of the sizes and times; the other files are still measured, and
  the run fails only when no file is left.
- **appended**: every file appended on its own to an archive, a directory that starts empty, in
  path order, one call of `append` per file: the total bytes are the bytes of all files in the
  directory after the last call, the pack time and peak are those of all calls (times added,
  the largest peak). Then `unpack_archive` writes every file back at once (the unpack time and
  peak) and each is compared as in the other modes. Then three files are fetched one at a time
  with `fetch`, the files sorted by size, ties in path order: the first (`smallest`), the one in
  the middle (`median`, the lower one of two) and the last (`largest`); each must come back byte
  for byte, and its time, peak and the bytes it read are kept in `fetched`. Last, the archive is
  searched once with `search_archive` (see [Search](#search)). Any step that fails ends the run
  with its error, as does a fetched file with other bytes or a `$READ` without a number. All
  paths are absolute, so a command may change its directory. The built-in list measures
  prototype 1 so at zstd levels 19 and 9; zstd file by file, the comparison of the archive
  scenario, is the baseline in mode per-file of the same run.

clp-s runs per file only: unpacking a tar of many files gives one file with all their records,
so no file could be compared with its original.

## Bit-exactness

After unpacking, the SHA-256 of every file is compared with the original; in tar mode the
unpacked archive must also end exactly where it ended before. A file whose bytes differ is
compared again as JSON: it is **JSON-equal** when, after dropping blank lines (only spaces,
tabs, carriage returns), it has as many lines as the original and each pair of lines is
byte-identical or both parse as JSON and give the same value. Values compare as `serde_json`
reads them: object keys in any order (a key given twice keeps its last value), strings after
decoding escapes, integers exactly up to 64 bits, other numbers as the nearest 64-bit float
(`1.50` equals `1.5`; `18446744073709551615` does not equal `-1`). A carriage return before the
newline and a missing final newline do not count where both lines parse as JSON; a line that
does not must come back byte-identical, including those. In tar mode a file is compared as
JSON only when the unpacked archive reads back and holds it under its path.

Each tool gets one verdict over its measured runs, `bit_exact` in `values.json`:

| Verdict | Meaning |
| --- | --- |
| `yes` | every file byte-identical |
| `json-equal` | every file byte-identical or JSON-equal, at least one only JSON-equal |
| `no` | at least one file neither, or failed to pack or unpack |
| `null` | no run tells: every run failed before packing (version, training, tar) or while searching |

A tool that changes a byte is counted, never hidden: `json-equal` is not bit-exact. A file
that fails to pack or unpack did not come back either: one such file in per-file mode, or a
failed pack or unpack in tar mode, makes the verdict `no`; so does, in mode appended, a failed
append, unpack or fetch, or a fetched file with other bytes.

## Search

Tools with a `search` command search their packed output for the fixed pattern `error` after
each round trip, without writing the unpacked data to a file: `zstd -d -c | grep -F -c error`
for zstd, and `clp-s s --count` with the KQL query `*: "*error*"` (any value that contains
`error`) for clp-s, whose counts per archive are added up with `awk`. The command writes the
number of matches to `$OUT`, a file in the work directory; `bench run` reads it back as
`search_count` (summed over the files in per-file mode) and fails the run when `$OUT` holds no
number. Writing the count to a file matters: GNU `grep -c` stops at the first match when its
output is `/dev/null`, and the search would then end early. The zstd command also fails when
`zstd` fails, not only when `grep` does. The two tools count different things (`grep` counts
lines whose raw bytes match, keys included; KQL counts records with a matching decoded value),
so compare the times of the same mode, and the counts only between runs of the same tool.

`bench proto search ARCHIVE TEXT` searches an archive of prototype 1
([Archive of segments](#archive-of-segments)) and counts like clp-s, not like `grep -c`: a line
counts when one of its string values holds TEXT between its quotes, its bytes as written
(escapes are not decoded, so `\u0065rror` is not `error`). A key never counts, nor a number or
a literal, nor TEXT across the end of one value and the start of the next (`"err","or"`), all of
which `grep -c` counts. A line that prototype 1 keeps unchanged because it is not JSON counts
when it holds TEXT anywhere, as with `grep -c`. On `public-agents-subset` that gives 783 lines
with `error`, the count of clp-s, where `grep -c` counts 2826.

## Split

Tools that train a dictionary train on 80 % of the files and are measured on the other 20 %,
so they never see the files they are measured on. The files are ordered by the SHA-256 of the
seed `agentar-split-1`, a newline and their path below `testdata/<testset>/`; the first
⌈20 %⌉ are the measure split, the rest trains. The split depends on the paths only, not on the
order or the contents of the files. Training files are cut at line boundaries into samples of
at most 64 KiB (a longer line is one sample), written to `$SAMPLES`. The dictionary counts in
the size of every run of its tool.

zstd needs many samples to train: on the invented fixtures (four training files)
`zstd --train` stops with `nb of samples too low`, and the runs of the zstd dictionary entries
fail. The entry `bench proto, zstd -19 per stream -D 110 KiB` makes a dictionary there, because
each stream of each sample is a sample of its own. The public test set has enough for both.

## Base64 images

Agent sessions can carry screenshots as base64 inside the JSON, and they can be a large part of
the bytes and of what zstd writes. A packer that only packs text better gains little on them, so
every measurement shows how much of a set they are and every ratio with and without them
([ADR 0021](adr/0021-base64-images-counted-and-measured-apart.md)).

**The rule** ([ADR 0036](adr/0036-images-found-by-their-file-signature.md)). An image is a run of
at least 1000 characters of `A-Z a-z 0-9 + / =` with no such character right before or after it
(the matches of the extended regular expression `[A-Za-z0-9+/=]{1000,}`, leftmost first, each as
long as it goes), in every line, JSON or not, whose first 16 characters decode as base64 to the
start of a PNG, JPEG, GIF or WebP file. Its bytes are the characters of the run. The key, spaces,
escapes and a `data:…;base64,` prefix around it do not matter, so every form of the
[logs with screenshots](testset.md#what-the-formats-mean-for-packing-and-measuring) counts:

| Agent | Written as |
| --- | --- |
| Claude Code | `"data":"…"` in the tool result and again `"file":{"base64":"…",…}` in `toolUseResult` |
| Codex | `"image_url":"data:image/png;base64,…"`, and `\"data\":\"…\"` in JSON escaped inside a tool output |
| Pi | `"data":"…","mimeType":"image/png"` |
| rewritten logs | `"data": "…"`, JSON with a space after `,` and `:` |

Long base64 that is not an image does not count: signatures of thinking blocks, for example, are
base64 of 1000 characters and more too. A character outside the standard alphabet ends a run, so
base64 of the URL alphabet (`-_`), with escaped slashes (`\/`) or with line breaks counts only up
to the first such character, and only when that piece is long enough; none of the public sets
writes images that way. The base64 class of `bench analyze` and the base64 strings of the
prototype are wider (any base64 of 64 characters, see [analysis.md](analysis.md)); images are
counted apart from them. The prototypes keep base64 as bytes in all of these forms, also images
inside longer strings ([ADR 0037](adr/0037-base64-block-forms-and-images-inside-strings.md)).

`bench analyze` shows per source and in total the number of images, their bytes and their share
of all bytes. `bench run` counts them in every file and writes them to `values.json`. When a file
holds an image, it then writes every file again with the characters of every image left out
(`"data":"…"` becomes `"data":""`, `"data:image/png;base64,…"` becomes
`"data:image/png;base64,"`, every other byte stays) and measures
**every tool of the list again** on those files, in the same modes, splits and training as on the
files themselves; so a run on a set with images takes about twice as long. When no file holds an
image, the files without images are the files themselves, and nothing is measured again.

### The logs with screenshots

[`public-agents-screens`](testset.md) holds images in 65.3 % of its bytes, so every tool runs on
it twice, and the slow prototypes take most of an hour per mode with images. It is therefore
measured as nine lists, each a run under an hour that starts with the baseline
`zstd -19 --long=31` in its mode; their entries are those of the built-in list with fewer modes,
and a test keeps them so. Together they measure the four prototypes, zstd, OpenZL and clp-s in
every mode of the built-in list, with and without images:

| List `results/tools-public-agents-screens-<list>.json` | Tools | Modes | Took |
| --- | --- | --- | --- |
| `tar`, `per-file` | zstd, `zli --profile serial`, `fields-zstd` | one each | 7 and 5 minutes |
| `deltas-tar`, `deltas-per-file` | zstd, `fields-delta` | one each | 7 and 5 minutes |
| `clp-s` | zstd and clp-s file by file, zstd and the trained `zli --profile lz` on the measure split | both | 21 minutes |
| `lz-tar`, `lz-per-file` | zstd, `fields-lz` | one each | 24 and 16 minutes |
| `cm-tar`, `cm-per-file` | zstd, `fields-cm` | one each | 53 and 54 minutes |

Each run writes `results/<day>-public-agents-screens/`, named by the UTC day it starts on, and
overwrites it without asking. The merged runs lie under the same pattern, named by the day of
the first run, so the loop notes the day before each run, moves only `report.md` and
`values.json` of each run aside at once and stops at the first error. `bench report --merge`
(see [Report](#report-bench-report)) then merges the nine runs into one `values.json` and its
report:

```sh
scripts/bench-image.sh --fetch public-agents-screens
r=results/$(date -u +%F)-public-agents-screens   # the merged runs, by the day of the first
for list in tar per-file deltas-tar deltas-per-file clp-s lz-tar lz-per-file cm-tar cm-per-file; do
  dir=results/$(date -u +%F)-public-agents-screens   # the day this run starts on
  scripts/bench-image.sh --run public-agents-screens --tools results/tools-public-agents-screens-$list.json || break
  mkdir "$r-$list" && mv "$dir/report.md" "$dir/values.json" "$r-$list/" && rm -r "$dir" || break
done
cargo run -p bench -- report $r --merge $r-tar $r-per-file $r-deltas-tar $r-deltas-per-file \
  $r-clp-s $r-lz-tar $r-lz-per-file $r-cm-tar $r-cm-per-file
```

The runs of 2026-12-06, merged in
[`results/2026-12-06-public-agents-screens/`](../results/2026-12-06-public-agents-screens/report.md),
are all bit-exact with and without images, clp-s JSON-equal as always. The size against zstd in
the same mode (`vs baseline`; the trained OpenZL against zstd on the measure split):

| Tool | tar | tar, without images | per file | per file, without images |
| --- | ---: | ---: | ---: | ---: |
| `zli --profile serial -l 9` | 0.92 | 0.84 | 0.96 | 0.94 |
| `zli --profile lz (trained)`, measure split | 0.97 | 0.89 | 0.98 | 0.94 |
| `clp-s --compression-level 19` | | | 0.90 | 0.87 |
| `fields-zstd` | 1.03 | 1.02 | 1.03 | 0.99 |
| `fields-delta` | 1.03 | 1.02 | 1.03 | 0.99 |
| `fields-lz` | 1.04 | 1.05 | 1.03 | 1.03 |
| `fields-cm` | 1.06 | 1.09 | 1.06 | 1.11 |

The images are 84.3 % of what zstd writes as one tar (82.2 % file by file). Taken as the
difference of the runs with and without images, they cost `fields-cm` 195.8 MB and `fields-zstd`
199.0 MB against 205.6 MB for zstd as one tar: keeping base64 as bytes and modelling it saves
3 to 5 % of them, so on these logs the size depends mostly on how well the images themselves
are packed. The first four lists ran on one machine and the other five on a second one; the
merged report names the machine of every run, and the report of each list has zstd measured on
the same machine as its tools, for comparing their times.

How much smaller the images get when tools repack them losslessly, measured on the images taken
out of these logs with `bench proto images`: [analysis.md](analysis.md#lossless-image-recompression).

## Opaque base64

Sessions also carry long base64 that is not an image, such as the `signature` of every thinking
block: random bytes that no packer makes much smaller, whatever it does with the text. So, as for
the images, every measurement shows how much of the files and of the output of the baseline they
are; only then does a ratio against zstd say how much a packer of text can still gain
([ADR 0021](adr/0021-base64-images-counted-and-measured-apart.md#addendum-2026-12-07-opaque-base64)).

**The rule** (`bench/src/analyze/opaque.rs`). Opaque base64 is a JSON string value that the class
base64 of `bench analyze` takes ([analysis.md](analysis.md)): at least 64 characters of the
standard or the URL alphabet with optional padding, alone or after a `data:…;base64,` prefix,
with an uppercase letter, a lowercase letter and a digit; and in which the rule of the images
finds no image. Every such string counts, also one seen before, which the classes count as a
repeated long string. Its bytes are its base64 characters, without the prefix. Only lines that
are JSON hold any, and only whole values count: base64 in a key, in a longer text or in JSON
escaped inside a string does not.

`bench analyze` shows per source and in total the number of opaque base64 strings, their bytes and
their share of all bytes, below the images. `bench run` counts them in every file and writes them
to `values.json`. When a file holds any, it writes every file again with the characters of every
image **and** of every opaque base64 string left out (`"signature":"…"` becomes
`"signature":""`, a `data:…;base64,` prefix stays) and measures **the baseline only** again on
those files, in both modes: the share in the output of zstd needs only zstd, and the other tools
are not measured a third time. When no file holds opaque base64, those files are the files
without images, and nothing is measured again. The prototypes keep these strings as bytes
already, as every base64 of the class ([ADR 0037](adr/0037-base64-block-forms-and-images-inside-strings.md)).

The public subset holds none: `bench analyze testdata/public-agents-subset` counts 0 strings, and
the run of the baseline alone,
`scripts/bench-image.sh --run public-agents-subset --tools results/tools-public-agents-subset-opaque.json`,
measured nothing again ([results](../results/2026-12-07-public-agents-subset-opaque/report.md)).

## What is measured

| Value | How |
| --- | --- |
| size | the bytes of the packed output, plus the dictionary |
| pack and unpack time | wall clock from start to end of each call, measured by `bench`; it includes starting GNU time and `sh` (about a millisecond per call) |
| peak memory | the largest resident set of the call, from GNU time (`time -f %M`) |
| threads | as given in the list |
| bit-exactness | SHA-256 of every file after unpacking against the original, then JSON equality (see [Bit-exactness](#bit-exactness)) |
| search time and matches | wall clock of the search command, like pack and unpack, and the number it wrote to `$OUT` |

## Prototype

Every prototype packs through one interface
([ADR 0025](adr/0025-one-interface-for-the-prototypes-and-their-bytes-per-stream.md)):
`bench proto pack --prototype NAME [--dict FILE] [--level N] [--transforms line-numbers]
[--store-coder bsc] [--streams FILE] [--timings FILE] IN OUT`, `bench proto unpack --prototype NAME [--dict FILE] [--timings FILE] IN OUT` and
`bench proto train --prototype NAME [--transforms line-numbers] SAMPLES DICT`; `bench proto pack --help` lists the names.
With `--streams`, pack writes its packed bytes per kind of stream as JSON; the built-in entries
pass `$STREAMS`, so their runs in `values.json` have them (see `streams` below). `--timings`
writes the time of each step, for prototype 1 only (see [Time per step](#time-per-step)).

Prototype 1, `fields-zstd`, splits its input as `bench proto <dir>` does
([ADR 0019](adr/0019-field-streams-on-bytes.md),
[ADR 0017](adr/0017-long-strings-stored-once-per-source.md),
[ADR 0018](adr/0018-uuids-and-timestamps-as-codes-checked-on-the-way-back.md)) and compresses
every stream with zstd -19 on its own, the dictionary if given
([ADR 0020](adr/0020-prototype-streams-each-compressed-with-zstd.md)), with long-distance
matching and a window of up to 2 GiB like `zstd -19 --long=31`. In tar mode `$IN` is the tar
archive: its files are split as one text, so a value stream and the store of long strings
cover every file, and the tar headers and padding are a stream of their own. Unlike
`bench proto <dir>`, which keeps a store per source and a timestamp delta state per file, tar
mode keeps one store and one delta state for all files of all sources. A long string
that is base64 (alone or after `data:…;base64,`) is kept as the bytes it decodes to, when they
encode back to the same text; nothing else happens to images. `bench proto unpack` gives the
input back; packing unpacks again and fails if the input would not come back, so `bench run`
counts the file or the run as failed.
`bench proto train` trains one zstd dictionary on the streams of the samples; it
writes an empty one when zstd finds the samples too few, so `dictionary_bytes` shows it. Pack,
unpack and train run in one thread, like the other entries.

`bench proto pack --level N`, N from 1 to 19, packs every zstd frame at level N instead of 19;
long-distance matching and the window stay as above, so level N compares with
`zstd -N --long=31`. The split, the store, the codes and every stream before compression are
the same at every level: only how hard zstd searches for matches changes, so a lower level packs
faster and larger. Unpacking reads every level alike and takes no `--level`, and a dictionary of
`bench proto train` serves every level. Whatever the level, packing splits the whole input and
unpacks it again to compare, so the pack time of a low level stays well above that of zstd alone
at the same level. `fields-delta` and `fields-lz` take `--level` too (for `fields-lz` only its
zstd candidates; LZMA2 and brotli keep their settings); `fields-cm` has no zstd frames and
refuses it.

`bench proto pack --transforms line-numbers`, prototype 1 only, takes the line numbers of file
views out of every long string of the store before its base64 is decoded and before zstd: runs
of at least three lines that start with consecutive numbers as `cat -n` or the file reads of
coding agents write them
([ADR 0041](adr/0041-line-numbers-of-file-views-taken-out-before-packing.md)). A file shown
with numbers is then the same text as the file shown without. What puts the numbers back is a
stream of its own after the two of the store, counted as `line_numbers`; it costs one byte per
long string without numbers. The packed file starts with a magic of its own
(`agentar-lines-1`), so `bench proto unpack --prototype fields-zstd` reads it without an option
and the other prototypes refuse it; they refuse `--transforms` as well. The option takes one
transform, once. `bench proto train --transforms line-numbers` trains the dictionary on the
streams with the numbers taken out, the ones pack then compresses; the entries measured so far
take no dictionary. Pack and unpack times with the transform include taking the numbers out
(with the probe that puts them back) and putting them back; `--timings` counts that as part of
`base64`.

`bench proto pack --store-coder bsc`, prototype 1 only, codes the frames of the store with the
tool bsc in place of zstd, with the settings of the `bsc -b1024 -e2` entry: `bsc e IN OUT
-b1024 -e2` and `bsc d IN OUT`
([ADR 0042](adr/0042-bwt-for-the-store-measured-through-the-external-tool.md)). The other
frames stay zstd at `--level`. A frame stays stored when bsc does not make it smaller. It works
with and without `--transforms line-numbers`, and the packed file starts with a magic of its
own (`agentar-bsc-1`, `agentar-lines-bsc-1`), so `bench proto unpack --prototype fields-zstd`
reads it without an option, running `bsc d`; the other prototypes refuse the option and the
file. bsc must be on the PATH, as in the benchmark image; without it, or when it fails, pack
and unpack fail and say so. Each call writes the frame to `OUT.bsc-in` and bsc's result to
`OUT.bsc-out` and removes both. Pack and unpack times include bsc as a process, and packing
runs `bsc d` once more for its check; `--timings` counts bsc as part of `compress` and
`decompress`.

Prototype A, `fields-delta`, packs as prototype 1, but keeps a long string close to an earlier
one as a delta against it ([ADR 0029](adr/0029-near-duplicate-long-strings-as-deltas.md)): the
most similar earlier long string of the store is found with MinHash as in
`bench analyze --near-duplicates`, and the string becomes copies of at least 128 bytes from it
and the bytes between them, if the copies hold at least half of it. The bytes between go to the
text of the store, the copies to a third stream of the store; both count as `store`. A
reference always points back, so new strings could be appended. Strings with base64 stay as
in prototype 1.

Prototype A, `fields-lz`, packs as `fields-delta`, with two changes
([ADR 0030](adr/0030-best-lz-method-per-stream-and-an-ordered-store.md)). Each frame (every
stream, the store and the tar headers) is compressed with zstd -19 as above, with LZMA2 (the
method of `xz`, preset 9 with the match search of `xz -9e`, a dictionary of up to 64 MiB) and
with brotli (quality 11, a window of up to 1 GiB as `--large_window=30`), and the smallest is
kept; the dictionary of `bench proto train` serves only zstd. The store keeps its long strings
by field path instead of in the order first seen: the strings each path refers to first, path
by path, and inside a path each string after the most similar earlier one (MinHash, as for the
deltas); the value streams name them by their new numbers. The kind byte of each frame says
which method packed it, so unpacking needs no choice of its own.

Prototype B, `fields-cm`, splits as prototype 1 and codes the frames of each kind of stream
(skeletons, values, store, codes, fallback, tar headers) one after the other through one
context-mixing model of that kind, the index on its own
([ADR 0031](adr/0031-context-mixing-core-for-prototype-b.md),
[ADR 0032](adr/0032-models-per-kind-of-stream-and-a-learning-mixer.md),
[ADR 0033](adr/0033-prototype-b-in-bench-run.md)). The model learns while it codes, so B takes
no dictionary: it has no `-D` entry, `bench proto train` writes an empty one and pack and unpack
refuse a non-empty one. `fields-cm-small` allows tables of up to 2^18 instead of 2^22 slots per
context, `fields-cm-orders` predicts only from the last 0 to 6 bytes and the match model; their
packed files start with their own magic. B is slow (a few minutes per mode on the subset), so
the built-in list has it only on all files; the measure split and the two variants are in
[`results/tools-public-agents-subset-cm.json`](../results/tools-public-agents-subset-cm.json),
the list of its measurement. Packing codes, then decodes again to compare, so it
takes about twice as long as unpacking.

### Archive of segments

`bench proto append --prototype fields-zstd ARCHIVE FILE…` appends files to an archive of
prototype 1, one segment per file
([ADR 0043](adr/0043-an-archive-of-prototype-1-that-grows-one-segment-per-file.md)). ARCHIVE
is a directory, created when missing, with the segments `00000000.seg`, `00000001.seg`, … in
the order appended. A segment holds the streams of its file and the long strings no earlier
segment holds, each frame packed on its own with zstd -19 as prototype 1 packs it; a long
string an earlier segment holds is only referred to. `append` first reads the store of the
segments the archive has, so files appended in one call or in several give the same segments.
It names each file by its path as given, which must be relative without `..`, refuses a name
the archive holds, reads every new segment back and fails if its file does not come back with
its BLAKE3. It prints the number of segments of the archive and their bytes, the size of the
archive. `bench proto unpack-archive ARCHIVE OUT` writes every file under OUT by its name,
checking its BLAKE3, and never overwrites a file. Other prototypes refuse to append.

`bench proto fetch ARCHIVE PATH OUT` writes the one file the archive holds under the name PATH,
as it was appended, to OUT, a new file, checking its BLAKE3, without unpacking the others. The
archive has no index, so it reads the head of each segment from the first on until it finds the
name, then the rest of that segment, and of the earlier segments only the store frames of those
that hold a long string the file refers to; it never reads the streams of another file. Each
segment is read only as far as needed. It prints one row:

| column | what it counts |
| :--- | :--- |
| `heads read` | segments whose head it read, up to and with the segment of the file |
| `segments read` | segments it read more of than the head: the file's own and the earlier ones whose store frames it needed |
| `bytes read` | bytes it read from the archive, the heads included |
| `archive bytes` | bytes of all segments of the archive |
| `share` | `bytes read` of `archive bytes` |

`append --level N` packs the new segments at zstd level N (1 to 19, default 19); unpacking,
fetching and searching need no level. For `bench run`, `fetch --read FILE` also writes the bytes
it read to FILE and `search --count FILE` the lines with the text, each as a number.

#### Fetching one file, against zstd

`bench run` measures fetching in the mode appended ([Modes](#modes)), one call each and with the
time of the whole command. The numbers of the development notes were taken by hand, on an
archive of a test set appended in path order, with every file in the page cache and the tools of
the benchmark image:

1. The files sorted by size, ties by path: the first (smallest), the one in the middle (median,
   the 250th of 499) and the last (largest).
2. Prototype 1: `bench proto fetch ARCHIVE PATH OUT`, `bytes read` as it prints it.
3. `zstd -19 --long=31` as one tar: the files in path order as a ustar tar with fixed metadata
   (`tar --format=ustar --owner=0 --group=0 --numeric-owner --mtime=@0 --mode=0644
   --no-recursion -cf SET.tar -T LIST`), packed with `zstd -q -19 --long=31 -T1`, fetched with
   `zstd -q -d -c --long=31 SET.tar.zst | tar -xOf - PATH > OUT`. That unpacks the whole
   archive, so the bytes read are those of `SET.tar.zst`.
4. `zstd -19 --long=31` file by file: `zstd -q -19 --long=31 -T1 PATH -o ONE.zst`, fetched with
   `zstd -q -d -c --long=31 ONE.zst > OUT`; the bytes read are those of `ONE.zst`.

Each fetch runs five times; the time is the median of the wall clock around the command, the
start of the processes included. Every fetched file is compared byte for byte with the original.

#### Searching the archive, against zstd

`bench proto search ARCHIVE TEXT` counts the lines of the archive with TEXT in a string value,
as [Search](#search) says, without rebuilding a line. It reads every segment whole. The long
strings of its store frames are searched once each, in the segment that brings them, which
gives one bit per entry of the store. Then the value streams are read along the skeletons, which
name the path of each value, without writing the line: a reference to a long string takes the
bit of its entry, a UUID or a timestamp is decoded from its code and searched, and every other
string value is searched as its value stream holds it. It prints one row:

| column | what it counts |
| :--- | :--- |
| `segments` | segments of the archive, all of them read |
| `lines` | lines of all files of the archive |
| `long strings` | entries of the store, each searched once |
| `lines with the text` | lines with TEXT in a string value, or anywhere in a line kept unchanged |

`bench run` measures it once in the mode appended (`search_archive`, the fixed pattern `error`
as for zstd). By hand, on the archive and the files of
[Fetching one file](#fetching-one-file-against-zstd), each search five times, the time the
median of the wall clock around the command:

1. Prototype 1: `bench proto search ARCHIVE error`.
2. `zstd -19 --long=31` as one tar: `zstd -q -d -c --long=31 SET.tar.zst | grep -F -c error`.
3. `zstd -19 --long=31` file by file: the same for every `ONE.zst` in path order, one after the
   other, the counts added up.

Steps 2 and 3 are what `bench run` measures as the search of zstd in its two modes.

### Time per step

`bench proto pack --timings FILE` and `bench proto unpack --timings FILE` write the time each
step of prototype 1 takes as JSON, numbers only: per step its `seconds` and its `share` of the
total, then `total_seconds`, `clock_reads` and `clock_seconds`. Other prototypes refuse
`--timings`. The steps of packing:

| step | what it times |
| :--- | :--- |
| `read` | reading the input and the dictionary |
| `split` | the tar members joined to one text; every line split into skeleton and values and filled again to check that it comes back (the line check); every value put into the stream of its path |
| `codes` | every value that is no long string tried as a UUID or timestamp, and coded when it is one |
| `store` | every long string found again by its BLAKE3 and replaced by a reference |
| `checksum` | the BLAKE3 of the whole text |
| `base64` | the store written as its streams: every entry searched for base64, which is decoded; with `--transforms line-numbers` its line numbers taken out first |
| `compress` | the index built and every frame compressed with zstd |
| `check` | the packed bytes unpacked again in memory and compared with the input |
| `write` | writing the packed file (and `--streams`) |

Unpacking has the counterparts: `read`, `decompress` (every zstd frame), `base64` (the entries
of the store read back, base64 encoded again, line numbers put back), `store` (every entry hashed with BLAKE3 into the
lookup of the store), `join` (the index read, every skeleton filled with its values, those
without a code taken from the store or as written, the files cut out and the tar put together),
`codes` (every UUID and timestamp decoded), `checksum` and `write`. Prototype 1 keeps no
checksum in its packed file: with `--timings`, unpack takes the BLAKE3 of the unpacked file only
to time what checking one would cost.

Split, codes and store take turns value by value, so the timer reads the clock twice per value
when packing and once or twice when unpacking: about 1.7 and 0.9 million times on the subset.
Before it starts, it reads the clock 1000 times to estimate what one read costs; `clock_seconds`
is that estimate times the reads, spread over the steps they timed. The clock is the one
`bench run` measures with; the pure code gets it passed in.

Measured on the subset as one tar, at zstd level 3 and 19, two runs each (the four `timed`
entries of
[`results/tools-public-agents-subset-timings.json`](../results/tools-public-agents-subset-timings.json),
under a minute):

```sh
scripts/bench-image.sh --run public-agents-subset --tools results/tools-public-agents-subset-timings.json
```

The entries write their JSON to `results/raw/timings/`, which git ignores; `--timings` creates
the directory, so every pack command starts with `bench proto` and `bench report` counts the
entries as prototypes. To keep a run, copy `values.json` and `report.md` from the directory
`bench run` writes (`results/<DATE>-public-agents-subset/`) and the JSON files into a `timings/`
directory next to them; the run below is kept that way in
[`results/2026-12-06-public-agents-subset-timings/`](../results/2026-12-06-public-agents-subset-timings/report.md),
the JSON files in [`timings/`](../results/2026-12-06-public-agents-subset-timings/timings/). The
times of a shared machine vary, so only shares are compared here. Share of each step in packing:

| step | level 3, run 1 | level 3, run 2 | level 19, run 1 | level 19, run 2 |
| :--- | ---: | ---: | ---: | ---: |
| read | 2.2 % | 2.3 % | 0.3 % | 0.3 % |
| split | 27.3 % | 27.2 % | 3.0 % | 2.9 % |
| codes | 5.5 % | 5.4 % | 0.6 % | 0.6 % |
| store | 5.2 % | 5.3 % | 0.6 % | 0.6 % |
| checksum | 2.2 % | 2.2 % | 0.2 % | 0.2 % |
| base64 | 18.5 % | 19.0 % | 2.0 % | 2.1 % |
| compress | 13.5 % | 13.7 % | 90.5 % | 90.5 % |
| check | 25.3 % | 24.7 % | 2.8 % | 2.7 % |
| write | 0.2 % | 0.2 % | 0.0 % | 0.0 % |

In unpacking (the level does not matter; each column is the unpack of the pack before it):

| step | level 3, run 1 | level 3, run 2 | level 19, run 1 | level 19, run 2 |
| :--- | ---: | ---: | ---: | ---: |
| read | 0.4 % | 0.5 % | 0.3 % | 0.3 % |
| decompress | 9.4 % | 9.5 % | 9.2 % | 9.4 % |
| base64 | 6.9 % | 6.7 % | 6.7 % | 6.8 % |
| store | 7.2 % | 7.5 % | 7.2 % | 7.2 % |
| join | 56.6 % | 56.2 % | 56.9 % | 56.8 % |
| codes | 5.8 % | 5.8 % | 5.8 % | 6.0 % |
| checksum | 8.5 % | 8.6 % | 8.6 % | 8.5 % |
| write | 5.1 % | 5.2 % | 5.2 % | 5.0 % |

The shares are the `share` of the JSON files in percent, rounded to one decimal. By its own
estimate (`clock_seconds` of `total_seconds`) the timer's reads of the clock are about 2 % of
packing at level 3, 0.2 % at level 19 and about 4 % of unpacking, mostly counted in split,
codes and store, and in join and codes.

At level 19, zstd is about 90 % of packing. At level 3 it is about 14 %: the own code is the
rest, led by the split with its line check and the check after packing (each about a quarter),
then writing the store with its search for base64 (18 to 19 %, although the subset holds no
base64). The check is a whole unpack in memory, so it costs what unpacking costs, where filling
the skeletons (`join`) is more than half and hashing every entry of the store about 7 %.

## `values.json`

An example with every field, from invented values:
[`bench/tests/golden/run-values.json`](../bench/tests/golden/run-values.json), and the table
made from it: [`run-values.md`](../bench/tests/golden/run-values.md). The layout:

```json
{
  "format": 1,
  "testset": "public-agents",
  "date": "2026-12-04",
  "machine": { "cpu": "…", "logical_cores": 4, "memory_kib": 8000000 },
  "split": {
    "seed": "agentar-split-1", "measure_percent": 20,
    "train_files": 790, "train_bytes": 0, "measure_files": 198, "measure_bytes": 0
  },
  "inputs_changed": 0,
  "tools": [
    { "name": "xz -9e", "version": "xz (XZ Utils) 5.8.1", "bit_exact": "yes", "threads": 1,
      "files": "all", "modes": ["tar", "per-file"], "train": null, "pack": "…",
      "unpack": "…", "search": null }
  ],
  "runs": [
    { "tool": "xz -9e", "mode": "tar", "files": "all", "file_count": 988,
      "original_bytes": 0, "threads": 1,
      "packed_bytes": 0, "dictionary_bytes": 0, "total_bytes": 0,
      "train_seconds": null, "train_peak_kib": null,
      "pack_seconds": 0.0, "pack_peak_kib": 0, "unpack_seconds": 0.0, "unpack_peak_kib": 0,
      "search_seconds": null, "search_peak_kib": null, "search_count": null,
      "files_identical": 988, "files_json_equal": 0,
      "files_failed": 0, "failed_bytes": 0, "failure": null }
  ]
}
```

| Field | Meaning |
| --- | --- |
| `format` | version of this layout; raised when a field changes its meaning or goes |
| `testset`, `date` | the test set and the day of the run (UTC) |
| `machine` | CPU model (`/proc/cpuinfo`), threads the process may use (as `nproc`), `MemTotal` of `/proc/meminfo` in KiB; `null` where unknown |
| `split` | the seed, the measured share and the files and bytes on each side |
| `inputs_changed` | input files whose size or SHA-256 differed after the run; anything but 0 spoils the run |
| `tools` | every entry of the list as run, with the version it printed (`null` when that failed) and the verdict `bit_exact`; `pack` and `unpack` are empty for an entry that only appends, and `append`, `unpack_archive`, `fetch` and `search_archive` are there only for an entry that has them |
| `runs` | one per tool and mode, in the order of the list, tar before per-file before appended |
| `file_count`, `original_bytes` | the files of the run and the sum of their sizes; less `failed_bytes`, the base of every ratio |
| `packed_bytes`, `dictionary_bytes`, `total_bytes` | packed output, dictionary (0 without one) and both together: what is compared |
| `train_seconds`, `train_peak_kib` | the training of the tool's dictionary (the same in both modes), `null` without one |
| `pack_seconds`, `pack_peak_kib`, `unpack_seconds`, `unpack_peak_kib` | wall-clock seconds and peak memory in KiB; seconds are written with the shortest decimal that reads back as the same 64-bit float, so `bench report` sees exactly the times `bench run` measured |
| `search_seconds`, `search_peak_kib` | the same for the search, `null` for a tool without one |
| `search_count` | the matches the search counted, summed over the files; `null` for a tool without a search |
| `files_identical` | files whose SHA-256 after unpacking is the original's |
| `files_json_equal` | files that came back with other bytes but JSON-equal |
| `files_failed`, `failed_bytes` | per-file mode: files whose packing or unpacking failed, and their bytes; sizes, times and searches leave them out |
| `failure` | the first of those failures (`pack` or `unpack`, and why), `null` without one |
| `error` | instead of the numbers, when a step failed: `version`, `train`, `tar`, `pack`, `unpack`, `search`, `append`, `unpack_archive`, `fetch` or `search_archive`, and why |
| `fetched` | only in mode appended: the three files fetched one at a time, each as `file` (`smallest`, `median` or `largest`), `original_bytes`, `seconds`, `peak_kib` and `read_bytes` (what the fetch wrote to `$READ`) |
| `streams` | only for a pack that wrote them to `$STREAMS`: the packed bytes per kind of stream, `skeleton`, `values`, `store` (long strings), `codes`, `fallback`, `tar` (the tar frame), `index` and, only when not 0, `line_numbers` (what puts back the line numbers of `--transforms line-numbers`), each with its framing, summed over the files; they add up to `packed_bytes` |

`images` holds the base64 images ([Base64 images](#base64-images)) of all files (`all`) and of
the measure split (`measure`), each as `strings` and `bytes` (absent in an older `values.json`).
`runs_without_images` holds every run again, in the order of `runs` and with the same fields, on
the files with every image left out: `original_bytes` there are the bytes of those files. It is
absent when the files hold no image.

`opaque_base64` holds the opaque base64 ([Opaque base64](#opaque-base64)) of all files (`all`)
and of the measure split (`measure`), each as `strings` and `bytes`, and in `runs` the runs of the
baseline again, in the order of `runs` and with the same fields, on the files with every image
and every opaque base64 string left out; `runs` is absent when the files hold no opaque base64.
The field is new and optional, so `format` stays 1; it is absent in an older `values.json`.

`merged` holds, only in the values of `bench report --merge`, every run they were merged from:
its directory name as `run`, its `date`, its `machine` and the runs taken from it as `taken`
(`<tool> (<mode>)`).

`proto` holds what the prototype finds in every file of the test set, the numbers of
`bench proto --json` summed over the sources (absent in an older `values.json`): `lines` and
`fallback_lines` (stored unchanged; the fallback rate is their quotient), `files_bit_exact`,
`long_strings`, `stored_strings`, `store_bytes` and `dedup_saved_bytes` (what the store saves,
negative when long strings do not repeat), `timestamps`, `uuids` and `code_saved_bytes`, and
the base64 among the stored strings: `base64_strings`, `base64_bytes` (the text, before
unpacking) and `base64_binary_bytes` (after), and the pieces of it that are image files,
`base64_png`, `base64_jpeg`, `base64_gif` and `base64_webp` (0 in an older `values.json`, which
did not count them). They are counted per source and per file as
`bench proto <dir>` does, so they do not describe the packed run in tar mode, which shares one
store and one delta state across all files. Sizes, times and peak memory of the prototype are
in its runs like those of every tool.

In mode appended a run has the fields of the other modes: `packed_bytes` and `total_bytes` are
the bytes of the archive directory, `pack_*` the appends, `unpack_*` the unpack of the whole
archive, `search_*` the search of the archive, and `streams` is absent. These fields are new and
optional, so `format` stays 1.

`values.md` has the same numbers as Markdown tables: machine, tools with versions, verdicts and
commands, split and changed inputs, and one row per run with the ratio
`(original bytes - failed bytes) / total bytes`, the matches and the failed files; when a tool
appends, the commands of the archive and the files fetched; then the
images and, when there are any, the runs without them in the same table; then the opaque base64
and, when there is any, the runs of the baseline without images and opaque base64.

`scripts/ci.sh tests` runs `bench run` on the fixtures with stand-ins for the tools, and
`scripts/ci.sh acceptance` does the same with the release build and checks `values.json`,
`values.md` and that the analysis is that of `bench analyze` on the fixtures.

## Report: `bench report`

`bench report results/<date>-<testset>` reads the `values.json` of one run and writes
`report.md` next to it, and prints it
([ADR 0015](adr/0015-bench-report-from-values-json.md)). `bench run` does the same at its end,
so it is needed only to write a report again, for example from a `values.json` measured
elsewhere. It needs no tools and no test set, so it runs anywhere, in the image too
(`docker run --rm --volume "$PWD:/work" agentar-bench bench report results/<date>-<testset>`). Every number in it is from `values.json`, read with the
same types `bench run` writes it with; a `values.json` of another `format` is refused. Like
`values.json`, it holds numbers, tool names and versions only, and it does not rate: no
go or no-go, that is the phase 0 report.

An example from invented values: [`report-values.json`](../bench/tests/golden/report-values.json)
gives [`report.md`](../bench/tests/golden/report.md). The sections:

| Section | What it shows |
| --- | --- |
| Machine | CPU model, logical cores, memory in GiB; for merged values every run with its day, its machine numbered in the column **machine** (runs of the same number are compared in speed), CPU, logical cores, memory and the runs taken from it ([below](#merged-runs-bench-report---merge)) |
| Tools | name, version, threads, files, modes and the verdict `bit_exact` of every tool |
| Test set | files and bytes of all files, of the measure split and of the train split; the seed; changed inputs |
| Sizes and times | one table per mode: original and total bytes, ratio, bits per byte, ratio against the baseline and against the smallest third-party tool as fast (`vs equally fast`), pack and unpack time and throughput, the tier, peak memory of each, and per run whether every file came back; when a run is in mode appended, also the table appended ([below](#the-table-appended)) |
| Base64 images | the images of all files and of the measure split: count, bytes, share of all bytes; for each baseline and mode its total bytes with and without images and the share of the images in its output (`(with - without) / with`); one table per mode with the total bytes, the ratio and the ratio against the baseline of every tool, each with and without images, and whether the files without images came back. Without images, a tool is compared with the baseline on the files without images. When the files hold no image, the numbers without images are those with them and the share is 0.0 %; a `values.json` older than the count says so. With a count of opaque base64, also its count, bytes and share, and next to the share of the images, per baseline and mode, its total bytes without images and opaque base64 and the share of the opaque base64 in its output (`(without images - without both) / with`); 0.0 % when the files hold none. A `values.json` older than that count shows none of it |
| Training | per tool that trains: training time, its peak memory and the dictionary bytes |
| Search | per run with a search: its time, peak memory and the matches |
| Columns | what the columns mean |

**ratio** is `(original bytes - failed bytes) / total bytes`, as in `values.md`, and
**bits/byte** its inverse in bits: `total bytes * 8 / (original bytes - failed bytes)`, with three
decimals, the measure that context-mixing compressors are usually compared by. **vs
baseline** is that ratio divided by the ratio of the baseline's run in the same mode on the
same files: 2.00 means half the size of the baseline. The baseline is the first tool of the
list (`zstd -19 --long=31`); on the other set of files it is the first tool that packs and
unpacks with the same commands and trains nothing (`zstd -19 --long=31 (measure split)`). A
tool on the measure split is compared with zstd on the measure split, never with zstd on all
files. The cell stays empty when the baseline has no measured run in that mode.

Three columns rate speed, by the rules of the addendum of 2026-12-06 to
[ADR 0001](adr/0001-measure-before-building.md#addendum-2026-12-06-speed-read-and-archive-tier-archive-scenario),
from the values `values.json` already has:

- **pack MB/s** and **unpack MB/s**: the throughput, `(original bytes - failed bytes) / seconds`
  in MB per second (1 MB = 1,000,000 bytes), two decimals as Rust's `{:.2}` rounds; `-` for a
  time of 0.
- **vs equally fast**: the ratio of the run over the ratio of the smallest *other* third-party
  tool (any tool whose pack command does not start with `bench proto`) that packed the same
  files in the same mode at least as fast; computed like **vs baseline**, so above 1.00 means
  smaller than every third-party tool that is as fast. `-` when no such tool is in the run:
  nothing packs as fast. As rule 2 says, every third-party tool counts, also one that gave its
  files back only as the same JSON or lost some: the column never favours a prototype, and
  **bit-exact** shows the verdict of each tool.
- **tier**: `read` when the run took at most 10 times as long to unpack as the baseline in the
  same mode on the same files, else `archive`; `-` when the baseline has no measured run there.

"As fast" and "as long" compare seconds per byte of the files that came back, so a run with
failed files is compared by the bytes it did pack; with no failed files, that is comparing
seconds. The training of a dictionary is not part of the pack time. The cells of a failed run
stay empty. In merged runs (below), `vs equally fast` and **tier** compare only runs taken from
runs of the same machine, so that times of different machines are never compared; a run with no
such tool or baseline from its machine gets `-`. The invented values
[`report-speed-values.json`](../bench/tests/golden/report-speed-values.json) give
[`report-speed.md`](../bench/tests/golden/report-speed.md): a prototype that packs faster and
smaller than a third-party tool, one slower than every tool, one beaten in size and speed by a
third-party tool, and one faster than every tool.

### The table appended

When a run is in mode appended, "Sizes and times" ends with the table `appended`: the archive
scenario of rule 4 of the same addendum. It has one row per run in mode appended and, before
them, the baseline of the same files as one tar and file by file from the same run, for
comparison. Its columns:

- **total bytes**: of the archive directory, in mode appended.
- **vs zstd file by file**: the ratio of the run over the ratio of the baseline in mode per-file
  on the same files, computed like **vs baseline**; with no failed files that is the total bytes
  of `zstd -19 --long=31` file by file divided by those of the archive, so the rule's "at least
  1.3× smaller" is 1.30 or more. The baseline as one tar shows what one archive without
  appending gets.
- **pack s**: in mode appended, the appends of all files, added up; **unpack s**: the whole
  archive unpacked at once; **search s**: one search of the archive.
- **tier**: for a run in mode appended, its unpack against the baseline file by file, the
  comparison of the scenario (there is no baseline in mode appended); for the rows of the
  baseline, as in their own mode.
- **bit-exact**: as in the other tables; a failed run has only its error.

A second table lists the files each run fetched one at a time, the smallest, the median and the
largest: original bytes, **fetch s**, **fetch peak MiB**, **bytes read** (what the fetch wrote to
`$READ`) and **share of the archive**, bytes read over the total bytes of the run. The search
of each run is also in "Search". The invented values
[`report-appended-values.json`](../bench/tests/golden/report-appended-values.json) give
[`report-appended.md`](../bench/tests/golden/report-appended.md): an archive smaller than zstd
file by file, one larger, one of the archive tier and one whose fetch failed. A report of values
without a run in mode appended has no such table, so it reads as before.

Per run, **bit-exact** is `yes`, `json-equal` or `no` as defined in
[Bit-exactness](#bit-exactness), computed from the run's counts; `(N failed)` adds the files
that failed to pack or unpack, which the sizes and times leave out; `failed: <step>: <why>` is a
run without numbers. Memory is in MiB with one decimal and ratios have two decimals, both
rounded half up; times are in seconds with three decimals, rounded as Rust's `{:.3}` does.

`scripts/ci.sh tests` and `scripts/ci.sh acceptance` check that the invented values give
exactly `report.md`, `report-speed.md` and `report-appended.md`, and the acceptance also checks that `bench report` on
the results of its `bench run` on the fixtures writes the same `report.md` as `bench run` did.

### Merged runs: `bench report --merge`

`bench report <dir> --merge <run> <run>...` merges the `values.json` of several runs on the same
test set into `<dir>/values.json` and writes its `report.md` there
([ADR 0038](adr/0038-several-runs-merged-into-one.md)): a list that takes longer than one run
is measured as several shorter lists, on one machine or on several. The runs must have the
same test set, split, counts of images and opaque base64 and prototype counts, no changed input,
and must not be merged themselves. Each tool keeps its entry of the first run that lists it, and a later run must list
it the same way but for its modes; each tool and mode takes its run, with and without images,
from the first run that has it, and a later run of it must have been measured with the same
total bytes, else the runs disagree and nothing is written; so must a run of the baseline
without images and opaque base64. The runs are ordered as the tools,
tar before per file, so the baseline is the first tool of the first run. The date is the latest,
`machine` that of the first run, and `merged` names every run with its day, its machine and the
runs taken from it; the report shows them instead of the machine. The verdict of each
tool is the worst of its runs taken, as `bench run` gives it.

The report compares speeds (`vs equally fast`, **tier**) only between runs taken from runs of the
same machine ([ADR 0038](adr/0038-several-runs-merged-into-one.md#addendum-2026-12-07-speeds-compared-per-machine)):
the same CPU, logical cores and memory (`MemTotal`), with the CPU and the memory known; runs of
an unknown machine are compared only within themselves. So a prototype measured in a later list
is compared with the fast third-party tools and the baseline of an earlier list from the same
machine, as in one run. Its table of merged runs numbers the machines in the column **machine**:
runs with the same number are compared. `values.json` does not show whether a machine had other
load during a run, so the report does not say that it had none; lists run side by side on one
machine are comparable among themselves, and what load they ran under belongs next to the
results. The tests in
[`bench/src/report/speed.rs`](../bench/src/report/speed.rs) merge the invented speed values from
lists of one machine, of two machines and of an unknown machine.
`scripts/ci.sh acceptance` merges the runs that every merged `values.json` under `results/` names
again, in its order, and is red when `values.json` or `report.md` differs from the one kept.

### The benchmark block of the README

`bench report --readme README.md <dir>...` writes no `report.md`. It reads the `values.json` of
one or more runs, often runs merged by `bench report --merge`, and replaces the lines from
`<!-- bench:start -->` to `<!-- bench:end -->` of the README with a block made from them
([ADR 0027](adr/0027-readme-benchmark-block-from-checked-in-results.md)). The runs are grouped
by test set, and each test set gets its own tables, in the order its first run is named in
([ADR 0044](adr/0044-readme-block-per-test-set-with-speed-and-the-archive-scenario.md)). Runs on
one test set are merged only when they share the machine and the split, no input changed and
each is of another day; a tool in several of them counts from the newest run, whatever the
order they are named in, and every run is compared with the baseline of its own run
([ADR 0035](adr/0035-readme-block-from-several-runs-on-the-subset.md)):

| Part | What it shows |
| --- | --- |
| Charts | for the first test set, bars of the packed size against the baseline as one tar and file by file (best first, lines at the thresholds 1.3× and 2×), and of the pack time and peak memory as one tar (lowest first); prototypes highlighted, a note under a name for a prototype, the baseline, a tool that is not bit-exact and failed files; variants of a prototype (its name before the first comma is that of a prototype listed before it in its run) only in the tables |
| Intro | CPU and logical cores of the first test set and of every test set on another machine, the threads, the baseline, what the columns mean, and the command that wrote the block |
| In short | per prototype (a tool that packs with `bench proto`), variants left out, its ratio against the baseline in each mode, on each test set |
| Per test set, one tar and file by file | every run on all files in that mode, best ratio first, failed runs last: packed size in MB, ratio, ratio against the baseline, `vs equally fast`, pack and unpack throughput in MB/s, tier, peak memory while packing, and whether every file came back (✅, ❌ same JSON only, ❌, with the failed files); `vs equally fast`, throughput and tier as in the report ([Report](#report-bench-report)), within the run each row comes from |
| Per test set, appended | with runs in mode appended: the baseline file by file of their run, then each appended run: packed size, ratio against that baseline, throughput, one search, the files fetched one at a time (smallest, median, largest), the tier against that baseline and whether every file came back |
| Trained dictionaries | per test set with runs on the measure split: the split, then per tool its ratio and ratio against the baseline in each mode and its training time |
| Search | per tool with a search on all files of the test set its search time in each mode |

Ratios are rounded to one decimal and the ratio against the baseline to two, sizes are in MB
(10^6 bytes) and memory in whole MiB, times in seconds with two decimals below one second and
one above; prototypes are in bold. The charts use the same names and rounding; each is
written as `docs/img/bench-<chart>-light.svg` and `-dark.svg` next to the README, and the
`<picture>` element that shows it has an alternative text with the same numbers
([ADR 0028](adr/0028-readme-charts-drawn-by-bench-report.md)). The block names its command with
the directories as given; run it from the directory of the README, so that the links to the
reports and charts work. An example from invented values:
[`readme-block.stdout`](../bench/tests/golden/readme-block.stdout) and its charts in
[`readme-img/`](../bench/tests/golden/readme-img/), and with a later run merged,
[`readme-block-merged.stdout`](../bench/tests/golden/readme-block-merged.stdout).
`scripts/ci.sh acceptance` runs the command the block of `README.md` names on a copy and
compares the block and the charts byte for byte, also with the runs of each test set in reverse
order; a changed number or chart and a run from another machine are red.
