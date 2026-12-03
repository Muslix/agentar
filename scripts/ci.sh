#!/usr/bin/env bash
# The only source of checks: same locally, in an agent worktree and in GitHub Actions.
#
# Usage: scripts/ci.sh [all|docs|static|tests|acceptance|changes [<base>]|gate <result>...]
#   all         (default) docs, static, tests, acceptance in this order
#   docs        light checks without a Rust build (Markdown, CLAUDE.md, ADRs, EditorConfig)
#   static      formatting, lints, dependency and license policy
#   tests       all tests with coverage; reports go to coverage/
#   acceptance  end-to-end run of the command line tool
#   changes     path filter for the `changes` job: prints code=true|false
#   gate        gate job: green if every result is success or skipped
#
# Placeholder until the scaffold item (LP-4) fills in docs, static, tests and acceptance.
# The jobs in .github/workflows/ci.yml call exactly these modes; agents cannot change the
# workflow, so new checks belong here.
if [ -z "${BASH_VERSION:-}" ]; then exec bash "$0" "$@"; fi
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

usage() {
  echo "usage: scripts/ci.sh [all|docs|static|tests|acceptance|changes [<base>]|gate <result>...]" >&2
  exit 2
}

# Test set lists (bench/testsets/*.csv): fixed header, eight fields, pinned https URL, SPDX
# license, size, SHA-256, date, unique relative paths, total between 300 and 800 MB.
check_testset() {
  awk -F, -v list="$1" '
    function bad(msg) { printf "%s:%d: %s\n", list, NR, msg > "/dev/stderr"; failed = 1 }
    NR == 1 {
      if ($0 != "path,url,source,license,format,size_bytes,sha256,retrieved_at") bad("unexpected header")
      next
    }
    NF != 8 { bad("expected 8 fields, got " NF); next }
    $1 !~ /^[A-Za-z0-9._-]+(\/[A-Za-z0-9._@-]+)+$/ || $1 ~ /(^|\/)\.\.?(\/|$)/ { bad("bad path") }
    seen[$1]++ { bad("duplicate path") }
    $2 !~ /^https:\/\/[^ ]+$/ || $3 !~ /^https:\/\/[^ ]+$/ { bad("url and source must be https") }
    $4 !~ /^(MIT|Apache-2\.0|BSD-[23]-Clause|ISC|Zlib|CC-BY-4\.0|CC0-1\.0)$/ { bad("license not allowed: " $4) }
    $5 !~ /^[a-z0-9-]+$/ { bad("bad format name") }
    $6 !~ /^[1-9][0-9]*$/ { bad("bad size") }
    length($7) != 64 || $7 ~ /[^0-9a-f]/ { bad("bad sha256") }
    $8 !~ /^[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]$/ { bad("bad date") }
    { total += $6 }
    END {
      if (total < 300000000 || total > 800000000) bad("total size " total " bytes outside 300-800 MB")
      if (failed) exit 1
      printf "docs: %s ok (%d files)\n", list, NR - 1
    }' "$1"
}

mode="${1:-all}"
[ "$#" -gt 0 ] && shift

case "$mode" in
  changes)
    [ "$#" -le 1 ] || usage
    # No filter yet: every change runs the heavy checks.
    echo "code=true"
    ;;
  gate)
    [ "$#" -gt 0 ] || { echo "gate: no results given" >&2; exit 1; }
    failed=0
    for result in "$@"; do
      case "$result" in
        success | skipped) echo "gate: ${result}" ;;
        *) echo "gate: ${result} (red)" >&2; failed=1 ;;
      esac
    done
    [ "$failed" -eq 0 ] && echo "gate: green"
    exit "$failed"
    ;;
  all | docs | static | tests | acceptance)
    [ "$#" -eq 0 ] || usage
    if [ "$mode" = docs ] || [ "$mode" = all ]; then
      # Agent instructions are local only and must never be committed to this public repo.
      tracked="$(git ls-files -- CLAUDE.md CLAUDE.local.md .claude)"
      if [ -n "$tracked" ]; then
        echo "local-only agent files are tracked, remove them with 'git rm --cached':" >&2
        echo "$tracked" >&2
        exit 1
      fi
      echo "docs: no agent files tracked"
      for list in bench/testsets/*.csv; do
        [ -e "$list" ] || continue
        check_testset "$list"
      done
    fi
    echo "ci.sh ${mode}: placeholder, nothing else to check yet (LP-4)"
    ;;
  *) usage ;;
esac
