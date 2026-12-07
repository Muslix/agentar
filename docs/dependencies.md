# Third-party dependencies

Every direct dependency of the workspace: what it is for, where it comes from and its license.
Exact versions of all crates, transitive ones included, are pinned in `Cargo.lock`, and every
check in `scripts/ci.sh` runs with `--locked`.

Only permissive licenses compatible with "MIT OR Apache-2.0" are allowed: MIT, Apache-2.0,
BSD-2-Clause, BSD-3-Clause, ISC, Zlib and Unicode-3.0. This holds for transitive and
dev-dependencies too, and `scripts/ci.sh static` enforces it with cargo-deny and `deny.toml`
([ADR 0004](adr/0004-dependency-gate-with-cargo-deny.md)). Tools used only for measuring run in
the benchmark Docker image and are never linked or vendored; their versions, sources and licenses
are in [tools.md](tools.md).

| Crate | Used by | Purpose | License | Source |
| --- | --- | --- | --- | --- |
| `clap` 4.6 (feature `derive`) | `bench`, `lm-spike` | command line parsing, help texts and errors | MIT OR Apache-2.0 | <https://crates.io/crates/clap> |
| `serde` 1.0 (feature `derive`) | `bench`, `lm-spike` | derives serialization for the JSON output ([ADR 0003](adr/0003-bench-output-tables-and-json.md)) and reads the model files of `lm-spike` | MIT OR Apache-2.0 | <https://crates.io/crates/serde> |
| `serde_json` 1.0 (feature `float_roundtrip`) | `bench`, `lm-spike` | writes the JSON output (`--json`), escapes names correctly; with `float_roundtrip` every float reads back as the float written, so `bench report` sees the times of `values.json` bit for bit (no extra crate); reads `config.json`, `vocab.json` and the safetensors header in `lm-spike` | MIT OR Apache-2.0 | <https://crates.io/crates/serde_json> |
| `sha2` 0.10 (no default features) | `bench` | SHA-256 of test set files for `bench fetch` ([ADR 0011](adr/0011-bench-fetch-with-curl-and-a-lock-file.md)) and of long strings for `bench analyze` ([ADR 0012](adr/0012-bench-analyze-byte-classes.md)) | MIT OR Apache-2.0 | <https://crates.io/crates/sha2> |
| `blake3` 1.8.3 (no default features; features `std`, `pure`) | `bench` | BLAKE3 of every file, to check the way back of the field-stream prototype ([ADR 0019](adr/0019-field-streams-on-bytes.md)), and of every long string, to find it in the store ([ADR 0017](adr/0017-long-strings-stored-once-per-source.md)) | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception, used under Apache-2.0 | <https://crates.io/crates/blake3> |
| `zstd` 0.13 (no default features; feature `zdict_builder`) | `bench` | compresses every stream of the prototype and trains its dictionary ([ADR 0020](adr/0020-prototype-streams-each-compressed-with-zstd.md)) | MIT | <https://crates.io/crates/zstd> |
| `brotli` 9.1 (no default features; feature `std`) | `bench` | brotli at quality 11, one of the methods prototype A chooses from per stream ([ADR 0030](adr/0030-best-lz-method-per-stream-and-an-ordered-store.md)); pure Rust | BSD-3-Clause AND MIT | <https://crates.io/crates/brotli> |
| `lzma-rust2` 0.26 (no default features; features `std`, `encoder`, `optimization`) | `bench` | LZMA2, the method of `xz`, one of the methods prototype A chooses from per stream ([ADR 0030](adr/0030-best-lz-method-per-stream-and-an-ordered-store.md)); pure Rust, a port of XZ for Java | Apache-2.0 | <https://crates.io/crates/lzma-rust2> |
| `memchr` 2.8 (no default features; feature `std`) | `bench` | finds a fixed text in values and long strings for `bench proto search` ([ADR 0043](adr/0043-an-archive-of-prototype-1-that-grows-one-segment-per-file.md)), with SIMD chosen at run time; pure Rust, already in the tree through `serde_json` | Unlicense OR MIT, used under MIT | <https://crates.io/crates/memchr> |
| `proptest` 1.11 (no default features, feature `std`) | `bench`, `lm-spike`, `xtask` (tests only) | property tests for round trips ([ADR 0005](adr/0005-property-tests-golden-files-and-acceptance.md)) | MIT OR Apache-2.0 | <https://crates.io/crates/proptest> |

`blake3` brings `arrayref` (BSD-2-Clause), `arrayvec`, `cfg-if` and `cpufeatures` (MIT OR
Apache-2.0), `constant_time_eq` (CC0-1.0 OR MIT-0 OR Apache-2.0, used under Apache-2.0) and, at
build time only, `cc` with `find-msvc-tools` and `shlex` (MIT OR Apache-2.0); with the feature
`pure` no C code is compiled. It is pinned to 1.8.3: later versions need `cpufeatures` 0.3,
which would be a second version next to the 0.2 of `sha2` 0.10.

`zstd` brings `zstd-safe` and `zstd-sys` (MIT OR Apache-2.0); `zstd-sys` 2.2.0 builds the C
library zstd 1.6.0, the version of the `zstd` in the benchmark image, which is BSD-3-Clause OR
GPL-2.0-only and used under BSD-3-Clause. At build time it needs a C compiler and brings `cc`,
`jobserver`, `libc` and `pkg-config` (MIT OR Apache-2.0).

`brotli` brings `brotli-decompressor` (BSD-3-Clause OR MIT), `alloc-no-stdlib` and
`alloc-stdlib` (BSD-3-Clause). `lzma-rust2` brings nothing without its default features (the
`xz` and `lzip` containers and their checksums are left out: the prototype writes raw LZMA2).
Both are pure Rust, so their packed bytes do not depend on a system library.

`memchr` brings no crate of its own; `serde_json` depended on it before `bench` did, so the
lock file only gains the edge from `bench` to it.

`xtask` has no other dependencies on purpose ([ADR 0007](adr/0007-xtask.md)).

`proptest` 1.11 is the newest version that builds with the workspace's `rust-version` (1.85).
It brings `rand`, `rand_chacha`, `rand_core`, `rand_xorshift`, `regex-syntax`, `num-traits`,
`bitflags`, `unarray`, `ppv-lite86`, `zerocopy`, `getrandom`, `libc`, `cfg-if` and `autocfg`
(MIT and/or Apache-2.0; `zerocopy` also offers BSD-2-Clause) and, only for UEFI and WASI
targets, `r-efi`, `wasip2` and `wit-bindgen` (each offers MIT or Apache-2.0 among its
choices).

`sha2` 0.10 is the newest line that builds with the workspace's `rust-version` (1.85). It
brings `digest`, `block-buffer`, `crypto-common`, `cpufeatures`, `typenum` (MIT OR Apache-2.0),
`generic-array` (MIT) and, at build time, `version_check` (MIT OR Apache-2.0).

## Tools

Command line tools that `scripts/ci.sh` installs at a fixed version, and `curl`, which
`bench fetch` expects on `PATH`. They are run, never linked into agentar.

| Tool | Used by | Purpose | License | Source |
| --- | --- | --- | --- | --- |
| `cargo-llvm-cov` 0.9.2 | `scripts/ci.sh tests` | line coverage and its 100 % gate ([ADR 0002](adr/0002-line-coverage-gate.md)) | Apache-2.0 OR MIT | <https://crates.io/crates/cargo-llvm-cov> |
| `cargo-deny` 0.22.3 | `scripts/ci.sh static` | licenses, advisories, duplicate versions and sources of all crates ([ADR 0004](adr/0004-dependency-gate-with-cargo-deny.md)) | MIT OR Apache-2.0 | <https://crates.io/crates/cargo-deny> |
| `curl` | `bench fetch` | downloads the files of a test set; any version with `--retry` and `--proto` ([ADR 0011](adr/0011-bench-fetch-with-curl-and-a-lock-file.md)) | curl (MIT-style) | <https://curl.se> |

## Models

Model weights used only for measuring. They are fetched by hand into `testdata/` (git-ignored),
checked against the SHA-256 sums in [lm-spike/model.sha256](../lm-spike/model.sha256), and never
committed, vendored or linked into agentar; the tests use an invented tiny model instead.

| Model | Used by | Purpose | License | Source |
| --- | --- | --- | --- | --- |
| `SmolLM2-135M`, revision `93efa2f097d58c2a74874c7e644dbc9b0cee75a2` (`config.json`, `vocab.json`, `merges.txt`, `model.safetensors`) | `lm-spike` | the language model of the prototype C spike ([ADR 0034](adr/0034-prototype-c-feasibility-of-a-small-language-model.md), [ADR 0040](adr/0040-prototype-c-stops-after-the-feasibility-spike.md)); how to fetch it is in [lm-spike/README.md](../lm-spike/README.md#model) | Apache-2.0 | <https://huggingface.co/HuggingFaceTB/SmolLM2-135M> |
