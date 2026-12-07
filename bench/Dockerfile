# syntax=docker/dockerfile:1
# Benchmark image: every external tool the benchmark measures, at a fixed version, built only
# from pinned sources (ADR 0010, versions and sources in docs/tools.md), and `bench` itself
# (ADR 0013). Build it with `scripts/bench-image.sh`; `--selftest` also runs bench/selftest.sh in
# it, `--fetch <testset>` runs `bench fetch`, `--run <testset>` runs `bench run` (ADR 0016). The
# build context is the files git tracks; only the stage `bench-build` reads it. Test sets and
# results are mounted at run time.
#
# Pinned: the base image by digest, Debian packages through snapshot.debian.org at the date of
# that image, zstd and clp-s by release file and SHA-256, OpenZL, libbsc, paq8px, preflate-rs and
# lepton_jpeg_rust by commit (OpenZL's submodules by that commit, the crates of the two Rust tools
# by their Cargo.lock). A new version means changing the ARG here and docs/tools.md together.

# Debian 13 (trixie), slim, as published on 2026-11-23.
ARG DEBIAN=debian:trixie-20261123-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0
# The Debian snapshot the base image was built from (see its /etc/apt/sources.list.d).
ARG SNAPSHOT=20261123T000000Z
# Rust 1.100.1 on Debian 13 (trixie), slim, the same glibc as the image: builds `bench`.
ARG RUST=rust:1.100.1-slim-trixie@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578

FROM ${DEBIAN} AS base
ARG SNAPSHOT
# Every apt-get reads the archive as it was on $SNAPSHOT, so a rebuild gets the same packages.
RUN printf '%s\n' \
      'Types: deb' \
      "URIs: http://snapshot.debian.org/archive/debian/${SNAPSHOT}" \
      'Suites: trixie trixie-updates' \
      'Components: main' \
      'Signed-By: /usr/share/keyrings/debian-archive-keyring.pgp' \
      '' \
      'Types: deb' \
      "URIs: http://snapshot.debian.org/archive/debian-security/${SNAPSHOT}" \
      'Suites: trixie-security' \
      'Components: main' \
      'Signed-By: /usr/share/keyrings/debian-archive-keyring.pgp' \
      >/etc/apt/sources.list.d/debian.sources \
 && echo 'Acquire::Check-Valid-Until "false";' >/etc/apt/apt.conf.d/10snapshot

# Compilers and download tools, only for the build stages below; their versions are fixed by
# the snapshot.
FROM base AS build
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      build-essential ca-certificates cmake curl git \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /src

# zstd from the release tarball; `zstd-release` includes the dictionary builder (`--train`).
FROM build AS zstd
ARG ZSTD_VERSION=1.6.0
ARG ZSTD_SHA256=2ba599ae2a257976278e7e71e998433a387bfd18aa7b78678229fd5d84f5e9b8
RUN curl -fsSL -o zstd.tar.gz \
      "https://github.com/facebook/zstd/releases/download/v${ZSTD_VERSION}/zstd-${ZSTD_VERSION}.tar.gz" \
 && printf '%s  %s\n' "${ZSTD_SHA256}" zstd.tar.gz >zstd.tar.gz.sha256 \
 && sha256sum -c zstd.tar.gz.sha256 \
 && tar -xzf zstd.tar.gz \
 && make -C "zstd-${ZSTD_VERSION}/programs" -j"$(nproc)" zstd-release \
 && install -D -m 0755 "zstd-${ZSTD_VERSION}/programs/zstd" /out/zstd

# OpenZL's command line tool `zli`, built with `make zli` as its README says. The submodules
# (zstd, lz4, xgboost) are fetched explicitly at the commits OpenZL pins, so the Makefile never
# falls back to an unpinned download. One layer per step keeps a failed build resumable.
FROM build AS openzl
ARG OPENZL_COMMIT=32246b48faee46807f84183dac4db479089f5445
WORKDIR /src/openzl
RUN git init -q . \
 && git fetch -q --depth 1 https://github.com/facebook/openzl.git "${OPENZL_COMMIT}" \
 && git checkout -q FETCH_HEAD \
 && git submodule update -q --init --recursive --depth 1 deps/zstd deps/lz4 deps/xgboost
RUN make -j"$(nproc)" deps/xgboost/lib/libxgboost.a
RUN make -j"$(nproc)" zli \
 && install -D -m 0755 zli /out/zli

# clp-s comes in the release package clp-core (glibc >= 2.28, needs only libc6 and libstdc++6).
FROM build AS clp
ARG CLP_VERSION=0.14.1
ARG CLP_SHA256=b04653c8e4ccc6fcdbda37e1d8f626e2d0e9af2b8b54fa6dc00c629871a47a7f
RUN curl -fsSL -o clp-core.deb \
      "https://github.com/y-scope/clp/releases/download/v${CLP_VERSION}/clp-core_${CLP_VERSION}-1_amd64.deb" \
 && printf '%s  %s\n' "${CLP_SHA256}" clp-core.deb >clp-core.deb.sha256 \
 && sha256sum -c clp-core.deb.sha256 \
 && install -D -m 0644 clp-core.deb /out/clp-core.deb

# bsc, the command line tool of libbsc (block sorting), built with its CMake file without
# OpenMP, CUDA and -march=native: one thread, and the same binary on every amd64 machine.
FROM build AS bsc
ARG BSC_COMMIT=6542faafd0c235975e77e219c77f8227f770fe91
WORKDIR /src/libbsc
RUN git init -q . \
 && git fetch -q --depth 1 https://github.com/IlyaGrebnov/libbsc.git "${BSC_COMMIT}" \
 && git checkout -q FETCH_HEAD \
 && cmake -S . -B build -DCMAKE_BUILD_TYPE=Release -DBSC_ENABLE_NATIVE_COMPILATION=OFF \
      -DBSC_ENABLE_OPENMP=OFF -DBSC_ENABLE_CUDA=OFF \
 && cmake --build build -j"$(nproc)" \
 && install -D -m 0755 build/bsc /out/bsc

# paq8px (context mixing), built with its CMake file for any amd64 CPU. GPL-3.0: it is only run
# here to measure an upper bound, never linked into agentar or copied into the repository.
FROM build AS paq8px
ARG PAQ8PX_COMMIT=c84f576fc2c522194cd320743708652a154daf6b
WORKDIR /src/paq8px
RUN apt-get update \
 && apt-get install -y --no-install-recommends zlib1g-dev \
 && rm -rf /var/lib/apt/lists/*
RUN git init -q . \
 && git fetch -q --depth 1 https://github.com/hxim/paq8px.git "${PAQ8PX_COMMIT}" \
 && git checkout -q FETCH_HEAD \
 && cmake -S . -B build -DCMAKE_BUILD_TYPE=Release -DNATIVECPU=OFF \
 && cmake --build build -j"$(nproc)" \
 && install -D -m 0755 build/paq8px /out/paq8px

# The sources of the image recompressors, measured on the images of the logs only (ADR 0039):
# preflate-rs (its container: deflate reconstruction, WebP for PNG pixels, Lepton for JPEG) with
# the small command line tool bench/image/preflate-container.rs in place of the crate's empty
# main.rs, and lepton_jpeg_rust with its own tool. Both Apache-2.0.
FROM build AS recompress-src
ARG PREFLATE_COMMIT=4c1c8332eac4dd2b19fbd083907cab080cb017de
ARG LEPTON_COMMIT=ce9584042c4c23abd40e71af21f74992458b29d2
RUN git init -q preflate-rs \
 && git -C preflate-rs fetch -q --depth 1 https://github.com/microsoft/preflate-rs.git "${PREFLATE_COMMIT}" \
 && git -C preflate-rs checkout -q FETCH_HEAD \
 && git init -q lepton \
 && git -C lepton fetch -q --depth 1 https://github.com/microsoft/lepton_jpeg_rust.git "${LEPTON_COMMIT}" \
 && git -C lepton checkout -q FETCH_HEAD
COPY bench/image/preflate-container.rs preflate-rs/container/src/main.rs

# Both tools with the Rust of the pinned image and the crates of their own Cargo.lock.
FROM ${RUST} AS recompress
ARG PREFLATE_COMMIT=4c1c8332eac4dd2b19fbd083907cab080cb017de
COPY --from=recompress-src /src /src
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    cd /src/preflate-rs \
 && PREFLATE_COMMIT="${PREFLATE_COMMIT}" RUSTUP_TOOLCHAIN="${RUST_VERSION}" \
      cargo build --release --locked -p preflate-container --bin preflate-container \
 && install -D -m 0755 target/release/preflate-container /out/preflate-container \
 && cd /src/lepton \
 && RUSTUP_TOOLCHAIN="${RUST_VERSION}" cargo build --release --locked -p lepton_jpeg_util \
 && install -D -m 0755 target/release/lepton_jpeg_util /out/lepton_jpeg_util

# bench from the repository, with the Rust of the pinned image: RUSTUP_TOOLCHAIN overrides
# rust-toolchain.toml, which would download the newest stable. Crates come from Cargo.lock; only
# the workspace manifests and the two crates are copied, so a change to the docs keeps the cache.
FROM ${RUST} AS bench-build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY bench/ bench/
COPY xtask/ xtask/
COPY lm-spike/ lm-spike/
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    RUSTUP_TOOLCHAIN="${RUST_VERSION}" cargo build --release --locked -p bench \
 && install -D -m 0755 target/release/bench /out/bench

# The image: the tools and nothing to build with. xz, brotli, 7-Zip (PPMd), zpaq, the JPEG XL
# tools cjxl and djxl, GNU time, curl and the CA certificates come from Debian at fixed versions;
# GNU time (`/usr/bin/time -f %M`)
# reports the peak memory of a command, curl downloads the test sets for `bench fetch`
# (ADR 0011, ADR 0016).
FROM base AS bench
ARG XZ_VERSION=5.8.1-1+deb13u2
ARG BROTLI_VERSION=1.1.0-2+deb13u1
ARG SEVENZIP_VERSION=25.01+dfsg-1~deb13u2
ARG ZPAQ_VERSION=7.15+repack-1
ARG LIBJXL_VERSION=0.11.2-0.1~deb13u3
ARG TIME_VERSION=1.9-0.2
ARG CURL_VERSION=8.14.1-2+deb13u7
ARG CA_CERTIFICATES_VERSION=20250419+deb13u1
COPY --from=clp /out/clp-core.deb /tmp/clp-core.deb
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      "xz-utils=${XZ_VERSION}" "brotli=${BROTLI_VERSION}" "7zip=${SEVENZIP_VERSION}" \
      "zpaq=${ZPAQ_VERSION}" "libjxl-tools=${LIBJXL_VERSION}" \
      "time=${TIME_VERSION}" "curl=${CURL_VERSION}" \
      "ca-certificates=${CA_CERTIFICATES_VERSION}" libstdc++6 /tmp/clp-core.deb \
 && rm -rf /var/lib/apt/lists/* /tmp/clp-core.deb
COPY --from=zstd /out/zstd /usr/local/bin/zstd
COPY --from=openzl /out/zli /usr/local/bin/zli
COPY --from=bsc /out/bsc /usr/local/bin/bsc
COPY --from=paq8px /out/paq8px /usr/local/bin/paq8px
COPY --from=recompress /out/preflate-container /usr/local/bin/preflate-container
COPY --from=recompress /out/lepton_jpeg_util /usr/local/bin/lepton_jpeg_util
COPY --from=bench-build /out/bench /usr/local/bin/bench
WORKDIR /work
