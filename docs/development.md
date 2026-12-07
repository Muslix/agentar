# Development

Everything needed to build, check and measure agentar. For what agentar is and where it
stands, see the [README](../README.md).

## Requirements

- Rust stable (see `rust-toolchain.toml`) and a C linker (`cc`).
- Docker, only for measuring: the external tools live in an image (below).

## Checks

`scripts/ci.sh` runs every check that CI runs; `scripts/ci.sh static`, `tests` or
`acceptance` runs one part.

| Part | What it checks |
| --- | --- |
| `static` | clippy with the lints of `[workspace.lints]` in `Cargo.toml` and the limits in `clippy.toml`; licenses, advisories and sources of every dependency with cargo-deny |
| `tests` | every test, with line coverage; fails unless every line runs in a test; also the self-test of the benchmark image with stand-ins for its tools |
| `acceptance` | the release build on the invented fixtures, compared with the golden files |
| `docs` | the checks of the repository itself (`xtask`, below) |

### Lint rules

clippy runs with the pedantic group; outside tests there is no `unwrap`, `expect`, `panic`,
indexing or arithmetic that can overflow; functions stay small; clock and environment are
read only at the edge. A lint exception is `#[expect(…, reason = "…")]` on an item, never
`#[allow]` and never for a whole crate or module. `scripts/lint-exceptions.txt` says how many
such exceptions each lint may have outside test code; one more or one less is red, so the
counts only go down. The probes in `scripts/lint-probes/` and `scripts/exception-probes/`
show each rule catching its case ([ADR 0006](adr/0006-lint-gate.md)).

### Dependencies

`scripts/ci.sh static` also checks licenses, advisories and sources of every dependency with
cargo-deny and `deny.toml` ([ADR 0004](adr/0004-dependency-gate-with-cargo-deny.md)).

### Coverage

`scripts/ci.sh tests` measures coverage with cargo-llvm-cov and fails unless every line runs
in a test; the report goes to `coverage/lcov.info`
([ADR 0002](adr/0002-line-coverage-gate.md)). Both tools are installed at a fixed version on
first use.

### Acceptance

`scripts/ci.sh acceptance` runs the release build on the invented fixtures and compares its
output with the golden files in `bench/tests/golden/`
([ADR 0005](adr/0005-property-tests-golden-files-and-acceptance.md)).

## The benchmark image

The external tools to measure against (zstd, xz, OpenZL, clp-s and GNU time for peak memory)
live in a Docker image at fixed versions: `scripts/bench-image.sh` builds it from
`bench/Dockerfile` without root, and `scripts/bench-image.sh --selftest` also packs and
unpacks invented JSONL files with every tool and says which came back byte-identical. The
build takes minutes, so it is not part of `scripts/ci.sh`; run it after changing the image.
Versions and sources: [tools.md](tools.md)
([ADR 0010](adr/0010-benchmark-image-with-pinned-tools.md)).

## The benchmark tool `bench`

`cargo run -p bench -- --help` lists the commands.

### `bench inventory`

`cargo run -p bench -- inventory <dir>` counts files, lines, bytes and line lengths per source
(one subdirectory each) as a Markdown table, or as JSON with `--json`; it prints numbers and
source names only ([ADR 0003](adr/0003-bench-output-tables-and-json.md)).

### `bench analyze`

`cargo run -p bench -- analyze <dir>` sorts every byte of the logs into one class (keys and
syntax, long strings seen before in the same or another file, base64, tool outputs,
timestamps, UUIDs, other values, lines not JSON) and prints the shares per source; the tool
output fields per log format are in `bench/formats.json`
([analysis.md](analysis.md), [ADR 0012](adr/0012-bench-analyze-byte-classes.md)).

### `bench fetch`

Measuring needs Docker only: `scripts/bench-image.sh --fetch public-agents` runs `bench fetch`
in the image, which downloads the public test set with `curl` into `testdata/public-agents/`
and checks every file against the SHA-256 in the committed lock file
`bench/testsets/public-agents.lock`; changed files are reported, never replaced
([testset.md](testset.md), [ADR 0011](adr/0011-bench-fetch-with-curl-and-a-lock-file.md)).

### `bench run`

`scripts/bench-image.sh --run public-agents` then runs `bench run` in the image without
network: it writes the analysis of the test set, and every tool of `bench/tools.json`
(`zstd -19 --long=31`, `xz -9e`, zstd with dictionaries trained on 80 % of the files,
OpenZL, clp-s) packs the test set as one tar and file by file, and `results/<date>-<testset>/`
gets `values.json` and `values.md` with size, times, peak memory, search time and
bit-exactness: byte-identical, only JSON-equal, or neither ([measuring.md](measuring.md),
[ADR 0013](adr/0013-bench-run-measures-in-the-image.md),
[ADR 0014](adr/0014-json-equality-and-search-in-bench-run.md),
[ADR 0016](adr/0016-one-command-per-step-in-the-image.md)). `public-agents-subset` is a fixed
subset of about 100 MB for a shorter run.

Base64 screenshots (runs of 1000 or more base64 characters that decode to the start of a PNG,
JPEG, GIF or WebP file, [ADR 0036](adr/0036-images-found-by-their-file-signature.md)) are counted
apart: `bench analyze` shows their share per source, and when a set holds any, `bench run`
measures every tool again on the files with every image emptied, so the report shows each
ratio with and without them and the share of the images in the output of zstd
([ADR 0021](adr/0021-base64-images-counted-and-measured-apart.md)).

### `bench report`

At its end `bench run` writes `report.md` as `bench report results/<date>-<testset>` does:
machine, tool versions, and per mode the size, the ratio against `zstd -19 --long=31` on the
same files, times, peak memory and bit-exactness of every tool
([ADR 0015](adr/0015-bench-report-from-values-json.md)).

The benchmark block of the README, between `<!-- bench:start -->` and `<!-- bench:end -->`, and
its charts `docs/img/bench-*.svg` are never edited by hand: `cargo run -p bench -- report
--readme README.md <run>...` writes them from directories under `results/`, one part per test
set, the runs on one test set merged (the newest run wins), and the block names the command it
was written with. `scripts/ci.sh acceptance` runs that command on a copy and is red when the
block or a chart differs
([ADR 0027](adr/0027-readme-benchmark-block-from-checked-in-results.md),
[ADR 0028](adr/0028-readme-charts-drawn-by-bench-report.md),
[ADR 0035](adr/0035-readme-block-from-several-runs-on-the-subset.md),
[ADR 0044](adr/0044-readme-block-per-test-set-with-speed-and-the-archive-scenario.md)). In the same way it merges
the runs that every merged `values.json` under `results/` names again with `bench report --merge`
and is red when `values.json` or `report.md` differs
([ADR 0038](adr/0038-several-runs-merged-into-one.md)).

### `bench proto`

`cargo run -p bench -- proto <dir>` runs the field-stream prototype: it splits every JSON line
into a skeleton and one stream of values per field path, builds every file again from the
streams and checks its BLAKE3; lines that are not JSON are stored unchanged and counted as
fallback lines ([ADR 0019](adr/0019-field-streams-on-bytes.md)).

A string value with at least 64 bytes between its quotes is stored once per source, shared
by all its lines and files, and its value stream holds a reference; `dedup saved bytes` is
what the value streams and the store hold less than the value streams alone would, negative
when long strings do not repeat
([ADR 0017](adr/0017-long-strings-stored-once-per-source.md)). A UUID becomes its 16 bytes
and an RFC 3339 timestamp the difference to the timestamp before it in its path, in a code
stream per path, but only when the code gives the value back as written; `code saved bytes`
is what value and code streams hold less than the value streams would without codes
([ADR 0018](adr/0018-uuids-and-timestamps-as-codes-checked-on-the-way-back.md)). Base64 in
stored strings, a whole value or an image inside a longer string, in either alphabet, with or
without padding, `\/` or line breaks, counts before and after decoding and per image format
([ADR 0037](adr/0037-base64-block-forms-and-images-inside-strings.md)). The line number block
(`bench/src/proto/views.rs`) takes the numbers of file views (`cat -n` and the forms of agent
file reads) out of a long string and puts them back byte for byte; prototype 1 uses it on
every long string of its store with `bench proto pack --transforms line-numbers`, the
descriptions in a stream of their own and the packed file with a magic of its own
([ADR 0041](adr/0041-line-numbers-of-file-views-taken-out-before-packing.md)). With `bench proto pack --store-coder bsc`,
prototype 1 codes the frames of its store with the external tool bsc in place of zstd: the
packer is given a store coder, as it is given the clock, and `bench/src/proto/bsc.rs` runs the
tool at the edge
([ADR 0042](adr/0042-bwt-for-the-store-measured-through-the-external-tool.md)).

`bench proto pack`, `unpack` and `train` run a prototype, named by `--prototype`, as a packer
that `bench run` measures next to the other tools. Every prototype implements one trait
(`bench/src/proto/prototype.rs`): pack, unpack, train, and the packed bytes per kind of stream,
which `bench run` keeps in `values.json` and `bench report` shows
([ADR 0025](adr/0025-one-interface-for-the-prototypes-and-their-bytes-per-stream.md)).
Prototype 1, `fields-zstd`, compresses every stream with zstd -19 on its own, with or without
a trained dictionary, and `values.json` gets its counts on the test set
([measuring.md](measuring.md#prototype),
[ADR 0020](adr/0020-prototype-streams-each-compressed-with-zstd.md)). Prototype A,
`fields-delta`, also keeps a long string close to an earlier one as a delta against it
(`bench/src/proto/delta.rs`, the MinHash index shared with `bench analyze` in
`bench/src/minhash.rs`,
[ADR 0029](adr/0029-near-duplicate-long-strings-as-deltas.md)), and `fields-lz` keeps the
store ordered by field path and similarity and packs each stream with the smallest of zstd,
LZMA2 and brotli (`bench/src/proto/lz.rs`,
[ADR 0030](adr/0030-best-lz-method-per-stream-and-an-ordered-store.md)). Prototype B codes
the streams of a kind one after the other through one model of that kind
(`bench/src/proto/cm.rs`, `bench/src/proto/cm/`): a binary arithmetic coder on 32-bit
integers, contexts chosen by the kind (field path, record before, words, orders up to 6), a
match model for long repeats, a mixer that learns its weights and two APM stages, integers
only ([ADR 0031](adr/0031-context-mixing-core-for-prototype-b.md),
[ADR 0032](adr/0032-models-per-kind-of-stream-and-a-learning-mixer.md)).
`bench proto bits <file>` splits as `fields-zstd`, codes the streams of each kind with that
model and each stream with zstd -19, and prints bits per byte per kind of stream.
`fields-cm` packs with it as a prototype of its own (`bench/src/proto/mixing.rs`), and
`fields-cm-small` and `fields-cm-orders` turn its two knobs, the table size and the contexts
(`cm::Settings`, [ADR 0033](adr/0033-prototype-b-in-bench-run.md)); the two variants are listed
in `results/tools-public-agents-subset-cm.json`, not in the built-in list.
A new prototype is a
type that implements the trait, a name in `Name`, and entries in `bench/tools.json`; a test
fails until it has entries that pack, unpack and train through it (prototype B, which takes no
dictionary, needs no train entry).

### Prototype C spike (`lm-spike`)

The crate `lm-spike` is the feasibility spike of prototype C: a small language model run in
integer arithmetic only, measured on the text strings of the sample
([ADR 0034](adr/0034-prototype-c-feasibility-of-a-small-language-model.md)). It is not part of
`bench` and `bench` does not depend on it; its model weights stay in `testdata/`. How to fetch
the model and measure is in [lm-spike/README.md](../lm-spike/README.md). Prototype C ends with
this spike: no coder and no entry in `bench run` are built on it
([ADR 0040](adr/0040-prototype-c-stops-after-the-feasibility-spike.md)).

## Checks of the repository (`xtask`)

Checks of the repository itself are subcommands of the crate `xtask`, run by
`scripts/ci.sh docs`; `cargo run -p xtask -- help` lists them.

| Check | Fails when |
| --- | --- |
| `check-adr-numbers` | two ADRs share a number ([ADR 0007](adr/0007-xtask.md)) |
| `check-editorconfig` | a file that git tracks breaks `.editorconfig` (UTF-8, LF, final newline, trailing whitespace, tabs in the indentation); files marked `binary` in `.gitattributes` are skipped, and a file with a NUL byte must be marked so |
| `check-links` | a relative link or image in a tracked Markdown file leads to a path that does not exist; anchors are ignored, links with a scheme (`https:`, `mailto:`) or to an anchor only are neither checked nor fetched |

## CI path filter

In CI, `scripts/ci.sh changes <base>` (`xtask changes`) prints `code=false` when only
`LICENSE-*` or Markdown below `docs/` changed since the base, and the workflow then skips the
jobs `static`, `cargo-test` and `acceptance`; without a base, or when in doubt, it prints
`code=true` ([ADR 0008](adr/0008-path-filter-for-documentation-only-changes.md)).
`README.md`, `results/` and `docs/img/bench-*` count as code, because the acceptance checks
the benchmark block of the README and its charts against the results
([ADR 0027](adr/0027-readme-benchmark-block-from-checked-in-results.md),
[ADR 0028](adr/0028-readme-charts-drawn-by-bench-report.md)).

## Releases

`cargo run -p xtask -- release-version` proposes the next version from the Conventional
Commits since the last tag `vX.Y.Z` (breaking: major, before 1.0.0 minor; `feat`: minor;
anything else: patch), and `cargo run -p xtask -- release-notes <version>` prints the release
notes of that version as Markdown, grouped by kind. Squash merges count with the commits
listed in their body. Both only print; tags and releases are set by hand
([ADR 0009](adr/0009-release-helpers-from-conventional-commits.md)).
