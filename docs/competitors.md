# Competitors: OpenZL, clp-s, zstd dictionaries, text compressors, Parquet/DuckDB

What the strongest alternatives can do with JSONL agent logs, and the exact commands the
benchmark (`bench run`, LP-11 and LP-12) uses to measure them. This page contains no
sizes or timings: every number comes from `bench` later.

Retrieved 2026-12-03. Sources are the official repositories, release pages and the
`--help` output of the released binaries (see [Sources](#sources)). Round-trip behaviour
was checked by hand on invented one-line JSONL files, see [Round-trip check](#round-trip-check).

## Findings that matter for go/no-go

- **clp-s searches compressed JSON and can add data, but it is not bit-exact.** It
  re-serializes every record: whitespace is removed, `\uXXXX` and `\/` escapes are decoded,
  a missing final newline or CRLF is normalized, blank lines are dropped, and original file
  names and file boundaries are lost. Integers beyond 64 bits are rejected, and
  `18446744073709551615` comes back as `-1` without any error. A line with a duplicate key
  compresses but makes decompression fail. Key order, float formatting and (with
  `x --ordered`) line order are kept. So clp-s is a strong competitor for *search*, but it
  cannot be used as an archive that returns the original files.
- **OpenZL is bit-exact (it compresses bytes), but v0.3.0 has no JSON support you can use
  from the command line.** The `zli` profiles cover numbers, CSV, Parquet, PyTorch and
  binary formats described in SDDL; SDDL describes binary layouts only. A JSON tokenizer
  transform (`json_extract`) exists in the source tree but is built only with Buck and not
  exposed in `zli`. For JSONL the usable profiles are `serial` (zstd), `lz` (trainable LZ)
  and `zstd` (trained zstd dictionary). OpenZL has no search, and two concatenated frames
  do not decompress, so there is no cheap append.
- **zstd with a trained dictionary is bit-exact and appendable** (concatenated frames
  decompress to the concatenated input), but cannot search. Dictionaries help mostly for
  small inputs, so they matter for a block-based archive, not for whole large files.
- **brotli, bsc, PPMd, zpaq and paq8px are the upper bound of what general text models do**
  (a large LZ window, block sorting, PPM, context mixing). They are bit-exact byte
  compressors without search; zpaq can append to an archive. They are reference points for
  the size, not competitors for an archive of agent logs, see
  [Stronger text compressors](#stronger-text-compressors).
- **Parquet/DuckDB is neither bit-exact nor appendable**; it is listed only to explain why
  it is not a competitor for archives.

## Summary

| Tool | License | Version | Bit-exact | Append | Search compressed | Commands | Source (retrieved) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| zstd | BSD-3-Clause or GPL-2.0 (dual) | v1.6.0 (2026-11-23), to be pinned in the benchmark image (LP-8); commands also checked with 1.5.7 | yes (byte compressor) | yes: concatenated frames | no | [zstd](#zstd-with-a-trained-dictionary) | [1], [2] (2026-12-03) |
| OpenZL (`zli`) | BSD-3-Clause | v0.3.0 (2026-09-29), commit `32246b48` | yes (byte compressor) | no: concatenated frames fail | no | [OpenZL](#openzl) | [3], [4], [5], [6] (2026-12-03) |
| clp-s (CLP for JSON logs) | Apache-2.0 | v0.14.1 (2026-10-27) | **no** (see findings) | yes: each call adds a new archive to the archive directory | **yes**: KQL queries, `--count`, `--min`/`--max`, time ranges | [clp-s](#clp-s) | [7], [8] (2026-12-03) |
| brotli | MIT | 1.1.0 (Debian 1.1.0-2+deb13u1) | yes (byte compressor) | no | no | [text compressors](#stronger-text-compressors) | [11] (2026-12-04) |
| bsc (libbsc) | Apache-2.0 | 3.4.1 (2026-11-19), commit `6542faaf` | yes (byte compressor) | no | no | [text compressors](#stronger-text-compressors) | [12] (2026-12-04) |
| 7-Zip with PPMd | LGPL-2.1-or-later | 25.01 (Debian 25.01+dfsg-1~deb13u2) | yes (byte compressor) | as new files in a `.7z` archive | no | [text compressors](#stronger-text-compressors) | [13] (2026-12-04) |
| zpaq | public domain, MIT (libzpaq) | 7.15 (Debian 7.15+repack-1) | yes (byte compressor) | yes: journaling, each `add` appends a version | no | [text compressors](#stronger-text-compressors) | [14] (2026-12-04) |
| paq8px | GPL-2.0-or-later (measuring only) | v217 (2026-09-28), commit `c84f576f` | yes (byte compressor) | no | no | [text compressors](#stronger-text-compressors) | [15] (2026-12-04) |
| Parquet via DuckDB | Apache-2.0 (format), MIT (DuckDB) | Parquet format 2.14.0, DuckDB v2.0.1 | no: values are re-serialized | no: files are immutable | yes, by column (SQL), on the converted data | [Parquet/DuckDB](#parquet-and-duckdb) | [9], [10] (2026-12-03) |

## zstd with a trained dictionary

- Training expects many small samples (more than 100) and about 100 times the dictionary
  size in total; of larger samples only the first 128 KiB are used. The default dictionary
  size is 112640 bytes (110 KiB). [2]
- Version: the benchmark image (LP-8) pins zstd v1.6.0, built from the release tarball
  `zstd-1.6.0.tar.gz` (SHA-256
  `2ba599ae2a257976278e7e71e998433a387bfd18aa7b78678229fd5d84f5e9b8`). [1]
- Agent logs are large files, so the training set is cut into samples at line boundaries
  first. v1.6.0 has `--split=#` for training [2], but it cuts into fixed-size chunks and older
  versions (1.5.7) lack it, so the benchmark cuts with `split -C` instead.
- Training uses the 80 % training split of the test set (by file, fixed seed); measurement
  uses the other 20 %. The dictionary size is counted once in the total size.
- Sizes to measure: 110 KiB (default) and 1 MiB.
- `-D` and `--long=31` work together; `--long=31` must also be given when decompressing. [2]
- Concatenated `.zst` files decompress to the concatenated input, which is the cheapest
  form of append. [2]

The block below runs in bash from a directory with `train/*.jsonl` (training split) and
`file.jsonl` (one file to measure). Every run writes into a fresh directory, so it can be
repeated; each `cmp` prints nothing when the round trip is bit-exact.

```sh
work=$(mktemp -d)
mkdir "$work/samples" "$work/blocks"

# Samples: cut each training file into chunks of at most 64 KiB at line boundaries.
for f in train/*.jsonl; do split -C 64K -d -a 6 "$f" "$work/samples/$(basename "$f")."; done

# Train two dictionaries.
zstd -q --train -r "$work/samples" --maxdict=112640 -o "$work/agents-110k.dict"
zstd -q --train -r "$work/samples" --maxdict=1048576 -o "$work/agents-1m.dict"

# Baseline: whole file, no dictionary.
zstd -q -19 --long=31 file.jsonl -o "$work/file.zst"
zstd -q -d --long=31 "$work/file.zst" -o "$work/file.out"
cmp file.jsonl "$work/file.out"

# Whole file with each dictionary.
for d in 110k 1m; do
  zstd -q -19 --long=31 -D "$work/agents-$d.dict" file.jsonl -o "$work/file.$d.zst"
  zstd -q -d --long=31 -D "$work/agents-$d.dict" "$work/file.$d.zst" -o "$work/file.$d.out"
  cmp file.jsonl "$work/file.$d.out"
done

# Blocks of at most 1 MiB, each compressed on its own (what an appendable archive does),
# then decompressed in order and compared with the original.
split -C 1M -d -a 6 file.jsonl "$work/blocks/b."
for b in "$work"/blocks/b.*; do zstd -q -19 -D "$work/agents-110k.dict" "$b" -o "$b.zst"; done
for z in "$work"/blocks/b.*.zst; do zstd -q -d -c -D "$work/agents-110k.dict" "$z"; done \
  | cmp file.jsonl -
```

## OpenZL

- OpenZL builds a compressor from a description of the data; the command line tool is
  `zli`. The compressed format may change between releases; payloads from release-tagged
  versions stay decompressible for several years. [3]
- Building `zli` needs a C11/C++17 compiler, `make`, `cmake`, `curl` and `git` (the build
  downloads and builds xgboost). `make zli` at tag v0.3.0 takes several minutes; the image
  for LP-8 should build it once in its own stage.
- Profiles in v0.3.0 (`zli list-profiles`): integer types, `csv`, `parquet`, `pytorch`,
  `sao`, `sddl`, `sddl2`, `numeric-ml-selector-64`, `serial`, `lz`, `zstd`. None parses
  JSON. [4] SDDL is "a domain-specific language for describing binary file formats". [6]
- Trainable profiles (`lz`, `zstd`) must be trained before use: `zli train` writes a
  serialized compressor (`.zli`); the `zstd` profile also writes a dictionary bundle
  (`.zd`) that decompression needs (`-D`), otherwise decompression fails. `--train-inline`
  trains on the input itself (works for `lz`, not for `zstd`). [5]
- `zli compress` is permissive by default: if a graph does not fit the data it falls back
  to generic compression; `--strict` makes it fail instead. [5]
- Not evaluated: the `json_extract` custom transform (`custom_transforms/json_extract/`),
  which splits JSON-like input into structure, integer, float and string streams and
  round-trips any input. It is built only with Buck and needs a program that registers it
  on both sides. Measuring it would mean writing such a program for the image; LP-12 left it
  out, so `bench run` measures only what `zli` offers.

Same inputs as for zstd (`train/`, `file.jsonl`), again in a fresh directory per run:

```sh
work=$(mktemp -d)

# Generic (zstd inside OpenZL); -l sets the level (default 6, higher favors ratio).
zli compress --profile serial -l 9 file.jsonl -o "$work/file.serial.zl"
zli decompress "$work/file.serial.zl" -o "$work/file.serial.out"
cmp file.jsonl "$work/file.serial.out"

# Trainable LZ, trained on the training split.
zli train --profile lz train/ -o "$work/lz.zli"
zli compress --compressor "$work/lz.zli" file.jsonl -o "$work/file.lz.zl"
zli decompress "$work/file.lz.zl" -o "$work/file.lz.out"
cmp file.jsonl "$work/file.lz.out"

# zstd dictionary trained by OpenZL; the .zd bundle is needed to decompress. Not in bench run:
# this training ignores --max-time-secs and is slow with one thread (docs/measuring.md).
zli train --profile zstd train/ -o "$work/zstd.zli" -O "$work/zstd.zd"
zli compress --compressor "$work/zstd.zli" -D "$work/zstd.zd" file.jsonl -o "$work/file.zstd.zl"
zli decompress -D "$work/zstd.zd" "$work/file.zstd.zl" -o "$work/file.zstd.out"
cmp file.jsonl "$work/file.zstd.out"
```

## clp-s

- `clp-s` is the JSON part of CLP; release packages contain `clp-s` in `clp-core`
  (`.deb`, `.rpm`, `.apk`). Input is NDJSON (also gzip or zstd compressed, or a tarball).
  [7], [8]
- An archive is a directory of several files unless `--single-file-archive` is given; with
  it every compress call writes one archive file into the archive directory. Searching and
  decompressing take the directory (all archives) or one archive. [7]
- Options that matter for measuring (`clp-s c --help`): `--compression-level 1..19`
  (default 3), `--target-encoded-size` (default 8 GiB; splits archives and strongly affects
  the ratio [7]), `--timestamp-key`, `--structurize-arrays`. Float formatting is kept by
  default (`--no-retain-float-format` turns it off); log order is recorded by default
  (`--disable-log-order` turns it off).
- Decompression writes one file per archive named `<archive-id>_<first>_<last>.jsonl`;
  `--ordered` restores the input order of the records. [8]
- Documented limitations: only valid JSON, time zone information is not preserved, order is
  not preserved (without `--ordered`), directory structure is not preserved and all files are
  written to the same file. [7]
- Search takes a KQL query: field matches (`level: ERROR`), nested paths
  (`content.input.cmd: ls`, also inside arrays), wildcards (`timestamp: "2026-11*"`),
  comparisons (`ts >= 1649923037`) and a value anywhere (`*: "*ls*"`). Results are printed
  as re-serialized JSON, not as the original bytes. [7]

In bash, from a directory with `file.jsonl`; every run uses a fresh directory, so the
archive directory holds exactly one archive and the output exactly one file:

```sh
work=$(mktemp -d)

# Pack into one single-file archive.
clp-s c --single-file-archive --compression-level 19 "$work/archives" file.jsonl

# Unpack in input order; check that there is exactly one output file, then compare.
clp-s x --ordered "$work/archives" "$work/out"
outs=("$work"/out/*.jsonl)
[ "${#outs[@]}" -eq 1 ] && cmp file.jsonl "${outs[0]}"
# If not identical: compare as JSON, line by line, in bench (not with jq, which reformats).

# Search on the compressed archive (bench run uses the pattern `error`), and the zstd baseline.
clp-s s "$work/archives" '*: "*pattern*"'
clp-s s --count "$work/archives" '*: "*pattern*"'
zstd -q -19 --long=31 file.jsonl -o "$work/file.zst"
zstd -q -d -c --long=31 "$work/file.zst" | grep -F -c 'pattern'
```

The two searches answer different questions: `grep -F` matches the raw line bytes, including
keys and text that is still escaped, while the KQL query matches decoded values. `bench run`
records the time and the count of both; the counts may differ, so only the times compare. How `bench run` calls each tool, and
how it tells byte-identical from JSON-equal files: [measuring](measuring.md).

Appending means another `clp-s c` call into the same archive directory, which adds a second
archive; `clp-s s` then searches both, and `clp-s x` writes one output file per archive.
For several input files `clp-s x` writes all records into one file per archive, so bench
compresses each input file into its own archive directory to compare file by file.

## Stronger text compressors

Retrieved 2026-12-04 ([ADR 0023](adr/0023-stronger-text-compressors-in-the-bar.md)). These
tools know nothing about JSON; they show how far a strong model of the bytes alone gets, which
is the bar for the prototypes that model text (context mixing, a language model). All of them
return every file byte for byte (self-test in [tools](tools.md#self-test)) and none can search
without unpacking everything; zpaq and paq8px unpack as slowly as they pack, so a search there
costs a full decode.

- **brotli** is LZ77 with context modelling of the literals and a built-in dictionary of web
  text. `--large_window=30` raises the largest window from 16 MiB (`-w 24`) to 1 GiB, which
  the decoder of the same tool accepts; the stream is then no longer standard RFC 7932. [11]
- **bsc** sorts blocks (Burrows-Wheeler transform) and codes them with QLFC; `-b1024` makes
  blocks of up to 1 GiB, so a set below that size is one block, and `-e2` is the adaptive coder,
  which the tool calls its best compression. [12]
- **PPMd** (7-Zip, `-m0=PPMd -mx=9`) predicts each byte from the longest context seen before,
  up to order 32, with 192 MB of model memory. [13]
- **zpaq** `-m5` is context mixing with its strongest built-in model; an archive is a journal,
  so new data is appended as a new version without repacking. [14]
- **paq8px** is the strongest open context-mixing compressor in this list, with models for text,
  JSON-like structure and many binary formats, and very slow. It is in the image but not in the
  built-in list; it is measured on a small fixed sample only. GPL: run, never linked or copied. [15]

Commands as in [`bench/tools.json`](../bench/tools.json) (`$IN` the input, `$OUT` the output,
one thread):

```sh
brotli -c -q 11 --large_window=30 "$IN" > "$OUT"
brotli -d -c "$IN" > "$OUT"

bsc e "$IN" "$OUT" -b1024 -e2
bsc d "$IN" "$OUT"

# 7-Zip writes a .7z archive with the file in it and reads the one file back to stdout.
7z a -t7z -m0=PPMd -mx=9 -mmt=1 -bso0 -bsp0 "$OUT.7z" "$IN" && mv "$OUT.7z" "$OUT"
7z e -so -bsp0 "$IN" > "$OUT"

# zpaq wants archive names ending in .zpaq and stores the path it was given.
zpaq a "$OUT.zpaq" "$IN" -m5 -t1 && mv "$OUT.zpaq" "$OUT"
ln "$IN" "$OUT.zpaq" && zpaq x "$OUT.zpaq" -to "$OUT.d" -t1 &&
  find "$OUT.d" -type f -exec mv {} "$OUT" \;

# Not in the built-in list (a sample only):
paq8px -8 "$IN" "$OUT"
paq8px -d "$IN" "$OUT"
```

## Parquet and DuckDB

One line each, for completeness:

- **Parquet** stores typed column values, not the source text: whitespace, escapes and
  number formats are lost, and records without a key get `null` for it. Files are written
  once; appending means writing new files. [9]
- **DuckDB** (`read_json` then `COPY ... TO 'x.parquet'`) shows exactly that: in the
  round-trip check `1.50` became `1.5`, `1e5` became `100000.0`, `\u00e9` became `é`,
  whitespace was dropped and a missing key came back as `"k":null`. [10]

Round trip as used for the table below (JSONL → Parquet → JSONL):

```sh
work=$(mktemp -d)
duckdb -c "COPY (SELECT * FROM read_json('file.jsonl')) TO '$work/file.parquet'"
duckdb -c "COPY (SELECT * FROM '$work/file.parquet') TO '$work/file.out.jsonl' (FORMAT json)"
cmp file.jsonl "$work/file.out.jsonl"
```

## Round-trip check

Each case is one invented file. "identical" means `cmp` found no difference after packing
and unpacking. OpenZL was checked with the profiles `serial`, `lz` and `zstd` (trained).
zstd 1.5.7 and 1.6.0 (`-19 --long=31`, with and without a dictionary) returned every case
identical; the table has no zstd column for that reason.

| Case | Content (bytes as written) | clp-s v0.14.1 (`x --ordered`) | OpenZL v0.3.0 | DuckDB → Parquet → JSON |
| --- | --- | --- | --- | --- |
| plain | `{"type":"user","session":"s1","n":1}` | identical | identical | not run |
| key order | `{"z":1,"a":2,"m":{"y":true,"b":null}}` | identical | identical | identical |
| whitespace | `{"a": 1, "b" : [1, 2]}` | differs: spaces outside arrays removed | identical | differs |
| Python-style separators | `{"a": 1, "b": "x"}` | differs: spaces removed | identical | not run |
| Unicode escapes | `{"t":"caf\u00e9 \u2603","e":"\ud83d\ude00"}` | differs: decoded to UTF-8 | identical | differs |
| control escapes | `{"c":"\u001b[0m","d":"\u0000"}` | identical | identical | not run |
| slash escape | `{"p":"a\/b","q":"tab\tnl\n"}` | differs: `\/` becomes `/` | identical | not run |
| raw UTF-8 | `{"t":"café ☃"}` | identical | identical | not run |
| float format | `{"x":1.50,"y":1e5,"z":1E+05,"w":-0.0}` | identical | identical | differs |
| float precision | `{"f":0.30000000000000004,"g":1.0,"h":5e-324}` | identical | identical | not run |
| 64-bit limits | `{"n":-9223372036854775808,"m":18446744073709551615}` | **differs: `m` becomes `-1`** | identical | not run |
| big integer | `{"id":123456789012345678901234567890}` | compress error (`BIGINT_ERROR`) | identical | not run |
| duplicate key | `{"a":1,"a":2}` | compresses, decompress error | identical | not run |
| empty values | `{"o":{},"l":[],"s":""}` | identical | identical | not run |
| nested array | `{"content":[{"type":"text","text":"hi"},{"type":"tool_use","input":{"cmd":"ls"}}]}` | identical | identical | not run |
| timestamp string | `{"timestamp":"2026-11-01T10:00:00.123Z","msg":"x"}` | identical | identical | not run |
| line order, missing key | three lines `{"i":1,"k":"b"}`, `{"i":2}`, `{"i":3,"k":"a"}` | identical with `--ordered`, reordered without | identical | differs: `"k":null` added |
| CRLF | `{"a":1}` + CRLF | differs: becomes LF | identical | not run |
| no final newline | `{"a":1}` | differs: newline added | identical | not run |
| blank line | `{"a":1}`, empty line, `{"a":2}` | differs: blank line dropped | identical | not run |
| top-level array | `[1,2]` | compress error | identical | not run |

Two concatenated OpenZL frames (`cat a.zl a.zl`) fail to decompress ("Source size too
large"); two concatenated zstd frames decompress to the doubled input.

What to check on private transcripts (a human, locally): how many lines clp-s returns
byte-identical, and how many only JSON-equal. Transcripts written by JavaScript or Rust
usually have no spaces and no `\u` escapes for non-ASCII text, so clp-s may come closer
there than on test sets written by Python (`json.dumps` adds spaces and escapes non-ASCII
by default).

## Sources

Sources 1 to 10 retrieved 2026-12-03, 11 to 15 on 2026-12-04.

1. zstd releases and license: <https://github.com/facebook/zstd/releases/tag/v1.6.0>,
   <https://github.com/facebook/zstd/blob/v1.6.0/LICENSE>
2. zstd manual (dictionary builder, `--long`, concatenation):
   <https://github.com/facebook/zstd/blob/v1.6.0/programs/zstd.1.md>
3. OpenZL README (build, status, license):
   <https://github.com/facebook/openzl/blob/v0.3.0/README.md>,
   release <https://github.com/facebook/openzl/releases/tag/v0.3.0>
4. OpenZL `zli` profiles at v0.3.0:
   <https://github.com/facebook/openzl/blob/v0.3.0/cli/utils/compress_profiles.cpp>
   and `zli list-profiles`
5. OpenZL CLI guide (profiles, strict mode, training):
   <https://github.com/facebook/openzl/blob/v0.3.0/doc/mkdocs/doc/getting-started/cli.md>
   and `zli --help`
6. OpenZL SDDL overview:
   <https://github.com/facebook/openzl/blob/v0.3.0/doc/mkdocs/doc/sddl/index.md>
7. CLP for JSON logs (clp-s compress, decompress, search, limitations):
   <https://github.com/y-scope/clp/blob/v0.14.1/docs/src/user-docs/core-clp-s.md>
8. CLP release v0.14.1 (`clp-core_0.14.1-1_amd64.deb`, SHA-256
   `b04653c8e4ccc6fcdbda37e1d8f626e2d0e9af2b8b54fa6dc00c629871a47a7f`) and
   `clp-s c|x|s --help`: <https://github.com/y-scope/clp/releases/tag/v0.14.1>
9. Parquet format: <https://github.com/apache/parquet-format/releases/tag/apache-parquet-format-2.14.0>
10. DuckDB CLI v2.0.1: <https://github.com/duckdb/duckdb/releases/tag/v2.0.1>
11. brotli 1.1.0 (`--large_window`, license):
    <https://github.com/google/brotli/releases/tag/v1.1.0> and `brotli --help`
12. libbsc 3.4.1 (options, license): <https://github.com/IlyaGrebnov/libbsc/releases/tag/v3.4.1>
    and the usage of `bsc`
13. 7-Zip 25.01 (PPMd parameters of `-mx`, license): <https://www.7-zip.org/> and
    <https://snapshot.debian.org/package/7zip/25.01%2Bdfsg-1~deb13u2/>
14. zpaq 7.15 (methods, journaling, license): <https://mattmahoney.net/dc/zpaq.html>
15. paq8px v217 (levels, license): <https://github.com/hxim/paq8px/releases/tag/v217> and
    `paq8px -help`
