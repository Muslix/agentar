#!/usr/bin/env bash
# The only source of checks: same locally, in an agent worktree and in GitHub Actions.
#
# Usage: scripts/ci.sh [all|docs|static|tests|acceptance|changes [<base>]|gate <result>...]
#   all         (default) docs, static, tests, acceptance in this order
#   docs        light checks without a Rust build (no local-only agent files tracked,
#               every coverage exclusion has a reason)
#   static      formatting (cargo fmt) and lints (cargo clippy, warnings are errors)
#   tests       all tests of the workspace under cargo-llvm-cov: red below 100 % of lines,
#               report in coverage/lcov.info (ADR 0002)
#   acceptance  end-to-end run of the command line tool (placeholder until LP-20)
#   changes     path filter for the `changes` job: prints code=true|false
#   gate        gate job: green if every result is success or skipped
#
# The jobs in .github/workflows/ci.yml call exactly these modes; agents cannot change the
# workflow, so new checks belong here. CARGO_TARGET_DIR is left alone on purpose: local
# setups may share one target directory via cargo config, GitHub Actions uses ./target.
if [ -z "${BASH_VERSION:-}" ]; then exec bash "$0" "$@"; fi
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

# Pinned coverage tool, installed by `cargo install --locked` when missing (ADR 0002).
LLVM_COV_VERSION="0.9.2"

usage() {
  echo "usage: scripts/ci.sh [all|docs|static|tests|acceptance|changes [<base>]|gate <result>...]" >&2
  exit 2
}

step() { printf '\n==> %s\n' "$*"; }

check_docs() {
  step "docs: local-only agent files"
  # Agent instructions are local only and must never be committed to this public repo.
  local tracked
  tracked="$(git ls-files -- CLAUDE.md CLAUDE.local.md .claude)"
  if [ -n "$tracked" ]; then
    echo "local-only agent files are tracked, remove them with 'git rm --cached':" >&2
    echo "$tracked" >&2
    exit 1
  fi
  echo "docs: no agent files tracked"

  step "docs: coverage exclusions have a reason"
  # Code may only leave the coverage build (cfg(coverage), cfg!(coverage), coverage(off))
  # with `// reason: <why>` in the same line (ADR 0002).
  local bare
  bare="$(git grep -n -E \
    '(#!?\[|cfg!\()(.*[^[:alnum:]_])?coverage(_nightly)?[[:space:]]*[(),]' -- '*.rs' |
    grep -v -E '// reason: [^[:space:]]' || true)"
  if [ -n "$bare" ]; then
    echo "coverage exclusions without '// reason: <why>' in the same line:" >&2
    echo "$bare" >&2
    exit 1
  fi
  echo "docs: no coverage exclusion without a reason"
}

check_static() {
  step "static: cargo fmt --check"
  cargo fmt --all --check
  step "static: cargo clippy (warnings are errors)"
  cargo clippy --workspace --all-targets --locked -- -D warnings
}

install_llvm_cov() {
  local installed
  installed="$(cargo llvm-cov --version 2>/dev/null || true)"
  if [ "$installed" != "cargo-llvm-cov ${LLVM_COV_VERSION}" ]; then
    step "tests: install cargo-llvm-cov ${LLVM_COV_VERSION}"
    cargo install --locked --version "$LLVM_COV_VERSION" cargo-llvm-cov
  fi
}

check_tests() {
  install_llvm_cov
  step "tests: cargo llvm-cov (all tests, report in coverage/lcov.info)"
  # The report is written before the gate decides, so CI uploads it even when red. Files are
  # excluded only with --ignore-filename-regex here, reason in the same line; none so far.
  mkdir -p coverage
  cargo llvm-cov --workspace --locked --lcov --output-path coverage/lcov.info
  step "tests: coverage gate (100 % of lines)"
  cargo llvm-cov report --show-missing-lines --fail-under-lines 100 || {
    echo "tests: coverage gate red: every line must run in a test, see above (ADR 0002)" >&2
    exit 1
  }
}

check_acceptance() {
  step "acceptance"
  echo "acceptance: placeholder, nothing to check yet (LP-20)"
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
  all)
    [ "$#" -eq 0 ] || usage
    check_docs
    check_static
    check_tests
    check_acceptance
    ;;
  docs | static | tests | acceptance)
    [ "$#" -eq 0 ] || usage
    "check_${mode}"
    ;;
  *) usage ;;
esac
