#!/usr/bin/env bash
# Builds the benchmark image from bench/Dockerfile: zstd, xz, OpenZL (zli), clp-s and GNU time
# at fixed versions (ADR 0010, versions and sources in docs/tools.md) and bench itself
# (ADR 0013). Needs Docker, git and GNU tar, no root.
#
# Usage: scripts/bench-image.sh [--selftest | --run <testset>]
#   (no option)      builds the image agentar-bench
#   --selftest       builds it, then runs bench/selftest.sh in it without network: every tool
#                    packs and unpacks small invented JSONL files, and the Markdown it prints
#                    says which file came back byte-identical. Red when a tool fails or zstd or
#                    xz change a byte
#   --run <testset>  builds it, then runs `bench run <testset>` in it without network, with the
#                    repository mounted as its working directory and testdata/ read-only:
#                    reads testdata/<testset>/, writes results/<date>-<testset>/
#                    (docs/measuring.md)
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
  echo "usage: scripts/bench-image.sh [--selftest | --run <testset>]" >&2
  exit 2
}

case "$#:${1:-}" in
  0:) ;;
  1:--selftest) ;;
  2:--run) ;;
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
  --run)
    # The test set is read-only inside, so a tool that deletes or rewrites its input cannot
    # spoil it; the directory must exist, or Docker would create it as root.
    mkdir -p testdata
    docker run --rm --network none --user "$(id -u):$(id -g)" \
      --volume "${PWD}:/work" --volume "${PWD}/testdata:/work/testdata:ro" \
      "$IMAGE" bench run "$2"
    ;;
esac
