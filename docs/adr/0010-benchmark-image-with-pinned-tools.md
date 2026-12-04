# 0010: Benchmark image with pinned tools

- Status: accepted
- Date: 2026-12-04

## Context

Phase L0 measures against zstd (also with a trained dictionary), xz, OpenZL and clp-s
([ADR 0001](0001-measure-before-building.md), [competitors](../competitors.md)). Every number
must be reproducible by anyone with one command, so every tool needs a fixed version. The tools
do not come from one place: Debian ships zstd 1.5.7 while the benchmark uses 1.6.0, OpenZL has
no release binaries and needs a C++ build that also builds xgboost, and clp-s comes as a release
package. The machines that run the benchmark have Docker but no root, and the build of OpenZL
takes several minutes, too long for every CI run.

## Decision

1. **One Docker image**, `bench/Dockerfile`, in stages: build stages compile, the last stage
   holds the tools and no compiler. `scripts/bench-image.sh` builds it as `agentar-bench`
   without a build context.
2. **Everything is pinned:** the base image by digest; Debian packages through
   snapshot.debian.org at the date of that image, and the measured ones (xz-utils, time) also
   by exact version; zstd and clp-s by release file and SHA-256; OpenZL by full commit, with its
   submodules at the commits that commit records. The submodules are fetched explicitly, so the
   Makefile's fallback to an unpinned tarball never runs. [tools](../tools.md) lists every
   version and source; a new version changes the Dockerfile and that page in one pull request.
3. **Self-test:** `scripts/bench-image.sh --selftest` runs `bench/selftest.sh` in the image,
   without network. It packs and unpacks two invented JSONL files with every tool, using the
   commands of [competitors](../competitors.md), and prints the versions and whether each file
   came back byte-identical. It is red when a tool fails or when zstd or xz change a byte; for
   OpenZL and clp-s "differs" is a result.
4. **Not in `scripts/ci.sh`:** the image is built and self-tested by hand after a change to the
   Dockerfile or the self-test, and the output goes into the pull request and
   [tools](../tools.md). `scripts/ci.sh tests` runs the self-test and the build script with
   stand-ins for the tools and for docker (`scripts/bench-image-probes/`), so their logic is
   checked on every change without Docker.

Rejected: tools from the Debian archive only (zstd too old, no OpenZL, no clp-s); installing
tools on the host (needs root, and nobody else gets the same versions); building clp-s from
source (a long build with many dependencies, while the release package runs on any glibc 2.28
or newer); building the image in every CI run (minutes of build for a check that only matters
when the image changes).

## Consequences

- Anyone with Docker gets the same tools with one command; the first build needs network
  access to GitHub and snapshot.debian.org and takes several minutes, later builds come from
  Docker's cache.
- The image is for amd64 only, because the Dockerfile downloads the amd64 package of clp-s.
- The benchmark tool `bench` is not in the image yet; how it runs there is decided when the
  measurements (`bench run`) are built.
- A change to `bench/Dockerfile` or `bench/selftest.sh` needs a run of
  `scripts/bench-image.sh --selftest` before the pull request, with its output in the
  description; `scripts/ci.sh` cannot notice a broken image.
