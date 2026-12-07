# Tools in the benchmark image

The benchmark image holds every external tool that agentar is measured against, each at a
fixed version, so that anyone can rebuild the same tools with one command, and `bench` itself,
built from the repository. It is defined in [`bench/Dockerfile`](../bench/Dockerfile); why it
looks the way it does: [ADR 0010](adr/0010-benchmark-image-with-pinned-tools.md) and
[ADR 0013](adr/0013-bench-run-measures-in-the-image.md). Which commands the benchmark runs with
these tools: [competitors](competitors.md) and [measuring](measuring.md).

```sh
scripts/bench-image.sh                   # builds the image agentar-bench (Docker, no root)
scripts/bench-image.sh --selftest        # builds it and round-trips invented JSONL with every tool
scripts/bench-image.sh --fetch <testset> # builds it and runs bench fetch <testset> in it, with network
scripts/bench-image.sh --run <testset>   # builds it and runs bench run <testset> in it, without network
scripts/bench-image.sh --run <testset> --tools <file>  # the same with the list of tools in <file>
```

The first build compiles OpenZL and xgboost and takes several minutes; later builds come from
Docker's cache. The image is for amd64.

The image also holds three tools that repack images losslessly: preflate-rs (its container, with
a small command line tool from this repository), Lepton and the JPEG XL tools. They are not in
the built-in list: they run on the images taken out of the logs, with their own lists
([analysis.md](analysis.md#lossless-image-recompression),
[ADR 0039](adr/0039-image-recompressors-measured-on-the-images-of-the-logs.md)).

The image also holds paq8px, a context-mixing compressor, which is not in the built-in list of
`bench run`: it packs and unpacks a few kilobytes per second on one core, so it is only for a
measurement on a small sample ([ADR 0023](adr/0023-stronger-text-compressors-in-the-bar.md)), with
its own list of tools ([testset.md](testset.md#fixed-sample)).

## Versions and sources

Retrieved and checked 2026-12-04. Tools used only for measuring may have any open-source
license: they are run, never linked into agentar or copied into this repository.

| Tool | Version | Pinned by | Source | License |
| --- | --- | --- | --- | --- |
| Base image | Debian 13 (trixie) slim, `debian:trixie-20261123-slim` | digest `sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0` | <https://hub.docker.com/_/debian> | Debian main (DFSG-free) |
| Debian packages | as of `20261123T000000Z` | apt reads snapshot.debian.org at the date of the base image | <https://snapshot.debian.org/archive/debian/20261123T000000Z/> | per package |
| zstd | v1.6.0 | release tarball `zstd-1.6.0.tar.gz`, SHA-256 `2ba599ae2a257976278e7e71e998433a387bfd18aa7b78678229fd5d84f5e9b8`; built with `make zstd-release` (includes `--train`) | <https://github.com/facebook/zstd/releases/tag/v1.6.0> | BSD-3-Clause OR GPL-2.0-only |
| xz (xz-utils) | 5.8.1-1+deb13u2 (upstream 5.8.1) | Debian package version, from the snapshot | <https://snapshot.debian.org/package/xz-utils/5.8.1-1%2Bdeb13u2/> | 0BSD (xz, liblzma); GPL-2.0-or-later (helper scripts) |
| brotli | 1.1.0-2+deb13u1 (upstream 1.1.0) | Debian package version, from the snapshot | <https://snapshot.debian.org/package/brotli/1.1.0-2%2Bdeb13u1/> | MIT |
| bsc (libbsc) | 3.4.1 | commit `6542faafd0c235975e77e219c77f8227f770fe91` (tag v3.4.1); built with its CMake file without OpenMP, CUDA and `-march=native`, so it runs in one thread | <https://github.com/IlyaGrebnov/libbsc/releases/tag/v3.4.1> | Apache-2.0 |
| 7-Zip (package 7zip) | 25.01+dfsg-1~deb13u2 (upstream 25.01) | Debian package version, from the snapshot; the command is `7z` | <https://snapshot.debian.org/package/7zip/25.01%2Bdfsg-1~deb13u2/> | LGPL-2.1-or-later; BSD-3-Clause (some codecs) |
| zpaq | 7.15+repack-1 (upstream 7.15) | Debian package version, from the snapshot | <https://snapshot.debian.org/package/zpaq/7.15%2Brepack-1/> | public domain; MIT (libzpaq) |
| paq8px | v217 | commit `c84f576fc2c522194cd320743708652a154daf6b` (tag v217); built with its CMake file for any amd64 CPU (`-DNATIVECPU=OFF`), against Debian's zlib1g-dev | <https://github.com/hxim/paq8px/releases/tag/v217> | GPL-2.0-or-later; measuring only, never linked or copied |
| OpenZL (`zli`) | 0.3.0 | commit `32246b48faee46807f84183dac4db479089f5445` (tag v0.3.0); built with `make zli` | <https://github.com/facebook/openzl/releases/tag/v0.3.0> | BSD-3-Clause |
| OpenZL submodule zstd | v1.5.7 | commit `f8745da6ff1ad1e7bab384bd1f9d742439278e99`, recorded by the OpenZL commit | <https://github.com/facebook/zstd/tree/f8745da6ff1ad1e7bab384bd1f9d742439278e99> | BSD-3-Clause OR GPL-2.0-only |
| OpenZL submodule lz4 | v1.10.0 | commit `ebb370ca83af193212df4dcbadcc5d87bc0de2f0`, recorded by the OpenZL commit | <https://github.com/lz4/lz4/tree/ebb370ca83af193212df4dcbadcc5d87bc0de2f0> | BSD-2-Clause (library) |
| OpenZL submodule xgboost | v3.1.0 | commit `ccb511768e13d1670c10be07dea89d0edca138f3`, recorded by the OpenZL commit; its submodules dmlc-core `8986b0598df709117570984571476c3614f55724` and gputreeshap `40eae8c4c45974705f8053e4d3d05b88e3cfaefd` | <https://github.com/dmlc/xgboost/tree/ccb511768e13d1670c10be07dea89d0edca138f3> | Apache-2.0 |
| clp-s (package clp-core) | 0.14.1-1 | release package `clp-core_0.14.1-1_amd64.deb`, SHA-256 `b04653c8e4ccc6fcdbda37e1d8f626e2d0e9af2b8b54fa6dc00c629871a47a7f` | <https://github.com/y-scope/clp/releases/tag/v0.14.1> | Apache-2.0 (bundles its own shared libraries) |
| JPEG XL tools (package libjxl-tools) | 0.11.2-0.1~deb13u3 (upstream 0.11.2) | Debian package version, from the snapshot; the commands are `cjxl` and `djxl` | <https://snapshot.debian.org/package/jpeg-xl/0.11.2-0.1~deb13u3/> | BSD-3-Clause |
| GNU time | 1.9-0.2 | Debian package version, from the snapshot; `/usr/bin/time -f %M` reports the peak memory in KiB | <https://snapshot.debian.org/package/time/1.9-0.2/> | GPL-3.0-or-later |
| curl | 8.14.1-2+deb13u7 | Debian package version, from the snapshot; downloads the test sets for `bench fetch` ([ADR 0011](adr/0011-bench-fetch-with-curl-and-a-lock-file.md), [ADR 0016](adr/0016-one-command-per-step-in-the-image.md)) | <https://snapshot.debian.org/package/curl/8.14.1-2%2Bdeb13u7/> | curl (MIT-style) |
| ca-certificates | 20250419+deb13u1 | Debian package version, from the snapshot; the CA certificates curl checks HTTPS against | <https://snapshot.debian.org/package/ca-certificates/20250419%2Bdeb13u1/> | MPL-2.0 (certificates), GPL-2.0-or-later (scripts) |

`bench` is built in its own stage from the files git tracks (the build context), with the Rust
of a pinned image on the same Debian release:

| Tool | Version | Pinned by | Source | License |
| --- | --- | --- | --- | --- |
| Rust image (build stage only) | Rust 1.100.1, Debian 13 (trixie) slim | digest `sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578` (retrieved as `rust:1-slim`); `RUSTUP_TOOLCHAIN` keeps rust-toolchain.toml from downloading another compiler; crates from `Cargo.lock` | <https://hub.docker.com/_/rust> | MIT OR Apache-2.0 (Rust) |

The two image tools written in Rust are built in a stage of their own with the same Rust image,
each with the crates of its own `Cargo.lock` at the pinned commit:

| Tool | Version | Pinned by | Source | License |
| --- | --- | --- | --- | --- |
| preflate-rs (`preflate-container`) | 0.8.0 (not released yet) | commit `4c1c8332eac4dd2b19fbd083907cab080cb017de`; the empty `container/src/main.rs` is replaced by [`bench/image/preflate-container.rs`](../bench/image/preflate-container.rs), which packs and unpacks one file with the container at its default settings and zstd level 9 | <https://github.com/microsoft/preflate-rs/tree/4c1c8332eac4dd2b19fbd083907cab080cb017de> | Apache-2.0 |
| lepton_jpeg_rust (`lepton_jpeg_util`) | 0.5.9 | commit `ce9584042c4c23abd40e71af21f74992458b29d2` (tag v0.5.9) | <https://github.com/microsoft/lepton_jpeg_rust/releases/tag/v0.5.9> | Apache-2.0 |

Only the build stages have a compiler: `build-essential`, `cmake`, `git`, `curl` and
`ca-certificates` from the same snapshot, and `zlib1g-dev` in the stage of paq8px. The image itself has the tools above and their
runtime libraries; curl and the CA certificates are in it at the versions above, for
`bench fetch`.

To change a version: change its `ARG` in `bench/Dockerfile` and its row here in the same pull
request, run `scripts/bench-image.sh --selftest`, and replace the result below.

## Self-test

`scripts/bench-image.sh --selftest` runs [`bench/selftest.sh`](../bench/selftest.sh) in the
image without network. It writes two invented files: `compact.jsonl` as JavaScript or Rust write
JSON, and `formatted.jsonl` as Python's `json.dumps` does (spaces, `\u` escapes, `\/`), with a
CRLF line and no final newline. Each tool packs and unpacks both, the dictionaries and trained
OpenZL compressors are trained on invented samples, and the output says whether each file came
back byte-identical. A tool that fails is red, and so is a byte compressor (zstd, xz, brotli,
bsc, 7-Zip, zpaq, paq8px) changing a byte; for OpenZL and clp-s "differs" is a result, not an
error. The image tools are not in it: they take images, and `bench run` checks them file by
file on the images of the logs. `scripts/ci.sh tests` runs the same script with
stand-ins for the tools (no Docker), so its logic is checked on every change.

Result on 2026-12-04:

| Tool | Version |
| --- | --- |
| zstd | v1.6.0 |
| xz (xz-utils) | 5.8.1-1+deb13u2 |
| brotli | 1.1.0-2+deb13u1 |
| bsc (libbsc) | 3.4.1 |
| 7-Zip (7zip) | 25.01+dfsg-1~deb13u2 |
| zpaq | 7.15+repack-1 |
| paq8px | v217 |
| OpenZL (zli) | 0.3.0 |
| clp-s (clp-core) | 0.14.1-1 |
| GNU time | 1.9-0.2 |

| Command | File | Result |
| --- | --- | --- |
| `zstd -19 --long=31` | compact.jsonl | identical |
| `zstd -19 --long=31` | formatted.jsonl | identical |
| `zstd -19 --long=31 -D <trained>` | compact.jsonl | identical |
| `zstd -19 --long=31 -D <trained>` | formatted.jsonl | identical |
| `xz -9e` | compact.jsonl | identical |
| `xz -9e` | formatted.jsonl | identical |
| `brotli -q 11 --large_window=30` | compact.jsonl | identical |
| `brotli -q 11 --large_window=30` | formatted.jsonl | identical |
| `bsc -b1024 -e2` | compact.jsonl | identical |
| `bsc -b1024 -e2` | formatted.jsonl | identical |
| `7z -m0=PPMd -mx=9` | compact.jsonl | identical |
| `7z -m0=PPMd -mx=9` | formatted.jsonl | identical |
| `zpaq -m5` | compact.jsonl | identical |
| `zpaq -m5` | formatted.jsonl | identical |
| `paq8px -8` | compact.jsonl | identical |
| `paq8px -8` | formatted.jsonl | identical |
| `zli --profile serial -l 9` | compact.jsonl | identical |
| `zli --profile serial -l 9` | formatted.jsonl | identical |
| `zli --profile lz <trained>` | compact.jsonl | identical |
| `zli --profile lz <trained>` | formatted.jsonl | identical |
| `zli --profile zstd <trained> -D` | compact.jsonl | identical |
| `zli --profile zstd <trained> -D` | formatted.jsonl | identical |
| `clp-s c --single-file-archive --compression-level 19 / x --ordered` | compact.jsonl | identical |
| `clp-s c --single-file-archive --compression-level 19 / x --ordered` | formatted.jsonl | differs |

GNU time reported a peak memory. clp-s returns the compact file byte for byte but not the
Python-style one, as [competitors](competitors.md#round-trip-check) found by hand.
