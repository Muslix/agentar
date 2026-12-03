#!/usr/bin/env bash
# The only source of checks: same locally, in an agent worktree and in GitHub Actions.
#
# Usage: scripts/ci.sh [all|docs|static|tests|acceptance|changes [<base>]|gate <result>...]
#   all         (default) docs, static, tests, acceptance in this order
#   docs        light checks without a Rust build (no local-only agent files tracked,
#               every coverage exclusion has a reason)
#   static      formatting (cargo fmt), lints (cargo clippy, warnings are errors) and the
#               dependency gate (cargo deny: licenses, advisories, duplicates, sources; ADR 0004)
#   tests       all tests of the workspace under cargo-llvm-cov: red below 100 % of lines,
#               report in coverage/lcov.info (ADR 0002)
#   acceptance  builds bench in release mode, runs it on the invented fixtures and compares
#               every output byte for byte with its golden file (ADR 0005)
#   changes     path filter for the `changes` job: prints code=true|false
#   gate        gate job: green if every result is success or skipped
#
# The jobs in .github/workflows/ci.yml call exactly these modes; agents cannot change the
# workflow, so new checks belong here. CARGO_TARGET_DIR is left alone on purpose: local
# setups may share one target directory via cargo config, GitHub Actions uses ./target.
if [ -z "${BASH_VERSION:-}" ]; then exec bash "$0" "$@"; fi
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

# Pinned cargo tools, installed by `cargo install --locked` when missing or another version.
LLVM_COV_VERSION="0.9.2" # ADR 0002
DENY_VERSION="0.22.3"    # ADR 0004

# Golden files: the exact output of bench on fixed input, also read by bench/tests/golden.rs.
GOLDEN="bench/tests/golden"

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
  install_tool cargo-deny "$DENY_VERSION"
  step "static: cargo deny (licenses, advisories, duplicates, sources; see deny.toml)"
  cargo deny --locked check
}

# install_tool <crate> <version>: installs the cargo subcommand <crate> at exactly <version>
# unless it is there already.
install_tool() {
  local crate="$1" version="$2" installed
  installed="$(cargo "${crate#cargo-}" --version 2>/dev/null || true)"
  if [ "$installed" != "${crate} ${version}" ]; then
    step "install ${crate} ${version}"
    cargo install --locked --version "$version" "$crate"
  fi
}

check_tests() {
  install_tool cargo-llvm-cov "$LLVM_COV_VERSION"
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

# expect_output <golden> <args>...: runs the bench binary $bin with <args> and compares its
# standard output byte for byte with the file <golden>. Red when bench fails, writes to
# standard error or prints anything else. Scratch files go to $out.
expect_output() {
  local golden="$1" status=0
  shift
  "$bin" "$@" >"$out/stdout" 2>"$out/stderr" || status=$?
  if [ "$status" -ne 0 ] || [ -s "$out/stderr" ]; then
    echo "acceptance: bench $* exited with status ${status}, standard error:" >&2
    cat "$out/stderr" >&2
    return 1
  fi
  if ! diff -u "$golden" "$out/stdout" >&2; then
    echo "acceptance: output of bench $* differs from ${golden} (-expected +actual)" >&2
    return 1
  fi
  echo "acceptance: bench $* matches ${golden}"
}

check_acceptance() {
  step "acceptance: cargo build --release (bench)"
  # Cargo names the binary it built, so a target directory from cargo config is found too.
  local bin out
  bin="$(cargo build --release --locked -p bench --bin bench \
    --message-format=json-render-diagnostics |
    sed -n 's/.*"executable":"\([^"]*\)".*/\1/p')"
  if [ ! -x "$bin" ]; then
    echo "acceptance: cargo did not name a bench binary" >&2
    exit 1
  fi
  out="$(mktemp -d)"
  # Expanded now: $out is local to this function.
  trap "rm -rf '${out}'" EXIT

  step "acceptance: bench on the invented fixtures, compared with ${GOLDEN}/"
  expect_output "${GOLDEN}/help.stdout" --help
  expect_output "${GOLDEN}/inventory-table.stdout" inventory bench/fixtures/
  expect_output "${GOLDEN}/inventory-json.stdout" inventory bench/fixtures/ --json

  step "acceptance: a wrong output is red"
  # Checks the check: a golden file with one byte more than bench prints must fail.
  { cat "${GOLDEN}/inventory-table.stdout"; printf '\n'; } >"$out/wrong"
  if expect_output "$out/wrong" inventory bench/fixtures/ 2>/dev/null; then
    echo "acceptance: a wrong golden file went unnoticed" >&2
    exit 1
  fi
  echo "acceptance: a wrong output is caught"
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
