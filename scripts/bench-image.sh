#!/usr/bin/env bash
# Builds the benchmark image from bench/Dockerfile: zstd, xz, OpenZL (zli), clp-s and GNU time
# at fixed versions (ADR 0010, versions and sources in docs/tools.md). Needs Docker, no root.
#
# Usage: scripts/bench-image.sh [--selftest]
#   (no option)  builds the image agentar-bench
#   --selftest   builds it, then runs bench/selftest.sh in it without network: every tool packs
#                and unpacks small invented JSONL files, and the Markdown it prints says which
#                file came back byte-identical. Red when a tool fails or zstd or xz change a byte
#
# The first build compiles OpenZL and takes about ten minutes on four cores; later builds come
# from Docker's cache in seconds. The build needs no context, the self-test mounts its script.
# Not part of scripts/ci.sh: run it by hand after changing bench/Dockerfile or bench/selftest.sh.
if [ -z "${BASH_VERSION:-}" ]; then exec bash "$0" "$@"; fi
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

IMAGE="agentar-bench"

usage() {
  echo "usage: scripts/bench-image.sh [--selftest]" >&2
  exit 2
}

selftest=0
case "$#:${1:-}" in
  0:) ;;
  1:--selftest) selftest=1 ;;
  *) usage ;;
esac

docker build --tag "$IMAGE" - <bench/Dockerfile
if [ "$selftest" -eq 1 ]; then
  docker run --rm --network none --user "$(id -u):$(id -g)" \
    --volume "${PWD}/bench/selftest.sh:/selftest.sh:ro" \
    "$IMAGE" bash /selftest.sh
fi
