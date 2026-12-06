#!/usr/bin/env bash
# Builds the benchmark image from bench/Dockerfile: zstd, xz, brotli, bsc, 7-Zip, zpaq, paq8px,
# OpenZL (zli), clp-s, the image tools preflate-rs, Lepton and JPEG XL, GNU time and curl at fixed
# versions (ADR 0010, ADR 0023, ADR 0039, versions and sources in docs/tools.md) and bench itself
# (ADR 0013). Needs Docker, git and GNU tar, no root.
#
# Usage: scripts/bench-image.sh [--selftest | --fetch <testset> | --run <testset> [--tools <file>]]
#   (no option)        builds the image agentar-bench
#   --selftest         builds it, then runs bench/selftest.sh in it without network: every tool
#                      packs and unpacks small invented JSONL files, and the Markdown it prints
#                      says which file came back byte-identical. Red when a tool fails or zstd
#                      or xz change a byte
#   --fetch <testset>  builds it, then runs `bench fetch <testset>` in it, the only step with
#                      network: the repository is mounted read-only as its working directory,
#                      only testdata/ (the files) and bench/testsets/ (the lock file) writable
#                      (docs/testset.md)
#   --run <testset>    builds it, then runs `bench run <testset>` in it without network, with
#                      the repository mounted as its working directory and testdata/ read-only:
#                      reads testdata/<testset>/, writes results/<date>-<testset>/ with the
#                      analysis, the values and the report (docs/measuring.md, ADR 0016)
#   --tools <file>     with --run: measures the list in <file>, a path relative to the
#                      repository (results/tools-*.json), instead of the built-in list
#
# The first build compiles OpenZL and takes about ten minutes on four cores; later builds come
# from Docker's cache in seconds. The build context is the files git tracks (bench is built
# from them); the self-test mounts its script. Not part of scripts/ci.sh: run it by hand after
# changing bench/Dockerfile or bench/selftest.sh, and for every measurement.
if [ -z "${BASH_VERSION:-}" ]; then exec bash "$0" "$@"; fi
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

IMAGE="agentar-bench"

usage() {
  echo "usage: scripts/bench-image.sh [--selftest | --fetch <testset> | --run <testset> [--tools <file>]]" >&2
  exit 2
}

case "$#:${1:-}:${3:-}" in
  0::) ;;
  1:--selftest:) ;;
  2:--fetch: | 2:--run:) ;;
  4:--run:--tools) ;;
  *) usage ;;
esac

# The context: every file git tracks, as it is in the working tree (no test data, no results).
git ls-files -z | tar --null -T - -cf - | docker build --file bench/Dockerfile --tag "$IMAGE" -
case "${1:-}" in
  --selftest)
    docker run --rm --network none --user "$(id -u):$(id -g)" \
      --volume "${PWD}/bench/selftest.sh:/selftest.sh:ro" \
      "$IMAGE" bash /selftest.sh
    ;;
  --fetch)
    # Docker would create a missing mount point as root.
    mkdir -p testdata
    docker run --rm --user "$(id -u):$(id -g)" \
      --volume "${PWD}:/work:ro" --volume "${PWD}/testdata:/work/testdata" \
      --volume "${PWD}/bench/testsets:/work/bench/testsets" \
      "$IMAGE" bench fetch "$2"
    ;;
  --run)
    # The test set is read-only inside, so a tool that deletes or rewrites its input cannot
    # spoil it; the directory must exist, or Docker would create it as root.
    mkdir -p testdata
    tools=()
    if [ "$#" -eq 4 ]; then tools=(--tools "$4"); fi
    docker run --rm --network none --user "$(id -u):$(id -g)" \
      --volume "${PWD}:/work" --volume "${PWD}/testdata:/work/testdata:ro" \
      "$IMAGE" bench run "$2" "${tools[@]}"
    ;;
esac
