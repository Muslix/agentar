#!/usr/bin/env bash
# The only source of checks: same locally, in an agent worktree and in GitHub Actions.
#
# Usage: scripts/ci.sh [all|docs|static|tests|acceptance|changes [<base>]|gate <result>...]
#   all         (default) docs, static, tests, acceptance in this order
#   docs        light checks without a Rust build (no local-only agent files tracked,
#               every coverage exclusion has a reason)
#   static      formatting (cargo fmt), the lint gate (cargo clippy with the lints of
#               [workspace.lints] and the limits of clippy.toml, warnings are errors; no lint
#               exception for a whole crate or module; the lint probes show each rule catching
#               its case) and the dependency gate (cargo deny: licenses, advisories,
#               duplicates, sources; ADR 0004)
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

# Lint probes: small sources that must raise exactly the lints marked in them, see
# check_lint_probes.
PROBES="scripts/lint-probes"

# An inner attribute (`#![…]`) that allows or expects a lint for a whole crate or module.
# clippy's allow_attributes sees outer attributes only, so this check does it.
INNER_LINT_ATTRIBUTE='#!\[(.*[^[:alnum:]_])?(allow|expect)[[:space:]]*\('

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
  # The probes belong to no crate, so cargo fmt does not see them.
  rustfmt --edition 2024 --check "$PROBES"/*.rs
  check_lint_scope
  step "static: cargo clippy (warnings are errors)"
  cargo clippy --workspace --all-targets --locked -- -D warnings
  check_lint_probes
  install_tool cargo-deny "$DENY_VERSION"
  step "static: cargo deny (licenses, advisories, duplicates, sources; see deny.toml)"
  cargo deny --locked check
}

# The lints apply everywhere: every crate inherits [workspace.lints], and no lint is allowed
# or expected for a whole crate or module. Exceptions are `#[expect(…, reason = "…")]` on items.
check_lint_scope() {
  step "static: every crate inherits the workspace lints"
  local manifest missing=""
  while IFS= read -r manifest; do
    awk '/^\[/ { section = $0 }
      section == "[lints]" && /^workspace[[:space:]]*=[[:space:]]*true/ { found = 1 }
      END { exit !found }' "$manifest" || missing+="${manifest}"$'\n'
  done < <(git ls-files -- '*/Cargo.toml')
  if [ -n "$missing" ]; then
    echo "crates without '[lints]' 'workspace = true' in their Cargo.toml:" >&2
    printf '%s' "$missing" >&2
    exit 1
  fi
  echo "static: every crate inherits the workspace lints"

  step "static: no lint exception for a whole crate or module"
  local inner
  inner="$(git grep -n -E "$INNER_LINT_ATTRIBUTE" -- '*.rs' ":!${PROBES}/" || true)"
  if [ -n "$inner" ]; then
    echo "#![allow(…)] or #![expect(…)] found; put #[expect(…, reason = \"…\")] on the item:" >&2
    echo "$inner" >&2
    exit 1
  fi
  echo "static: no #![allow] or #![expect]"
}

# Checks the lint gate itself: every file in $PROBES becomes src/lib.rs of a throwaway crate
# that inherits the lint tables of Cargo.toml and clippy.toml, and is linted like the workspace
# (all targets, so its tests too). Each `// lint: <code>` comment in a probe marks one
# diagnostic it must raise; every marked code must be raised exactly that often, other codes
# do not count. A probe without marks must raise nothing. `inner_lint_attribute` is the code of
# the check for `#![allow]` and `#![expect]` above.
check_lint_probes() {
  step "static: lint probes, each rule catches its case (${PROBES}/)"
  local ws probe failed=0
  ws="$(mktemp -d)"
  # Expanded now: $ws is local to this function.
  trap "rm -rf '${ws}'" EXIT
  probe_workspace "$ws"
  for probe in "$PROBES"/*.rs; do
    cp "$probe" "$ws/probe/src/lib.rs"
    check_probe "$ws" "$probe" || failed=1
  done
  rm -rf "$ws"
  trap - EXIT
  if [ "$failed" -ne 0 ]; then
    echo "static: a lint probe did not raise what it marks, see above" >&2
    exit 1
  fi
}

# probe_workspace <dir>: writes a workspace with the [workspace.package] and [workspace.lints]
# tables of Cargo.toml, clippy.toml, rust-toolchain.toml and the crate `probe` inheriting them.
probe_workspace() {
  local ws="$1"
  {
    printf '[workspace]\nmembers = ["probe"]\nresolver = "3"\n\n'
    awk '/^\[/ { keep = /^\[workspace\.(package|lints)/ } keep' Cargo.toml
  } >"${ws}/Cargo.toml"
  cp clippy.toml rust-toolchain.toml "${ws}/"
  mkdir -p "${ws}/probe/src"
  printf '%s\n' '[package]' 'name = "lint-probe"' 'version = "0.0.0"' \
    'edition.workspace = true' 'rust-version.workspace = true' 'publish = false' '' \
    '[lints]' 'workspace = true' >"${ws}/probe/Cargo.toml"
}

# check_probe <workspace> <probe>: lints the probe copied into <workspace> and compares the
# raised codes with the marked ones. Prints the result; returns 1 when they differ.
check_probe() {
  local ws="$1" probe="$2" status=0 raised marked code want got
  (cd "$ws" && cargo clippy --offline --all-targets --message-format=json -- -D warnings) \
    >"${ws}/clippy.json" 2>"${ws}/clippy.stderr" || status=$?
  raised="$(raised_codes "${ws}/clippy.json" "$probe")"
  marked="$(sed -n 's|.*// lint: \([[:alnum:]_:]*\).*|\1|p' "$probe" | sort)"
  if [ -z "$marked" ]; then
    if [ "$status" -eq 0 ] && [ -z "$raised" ]; then
      echo "lint probe ${probe}: clean"
      return 0
    fi
    echo "lint probe ${probe}: must be clean, raised: ${raised:-(none)}" >&2
    cat "${ws}/clippy.stderr" >&2
    return 1
  fi
  for code in $(uniq <<<"$marked"); do
    want="$(grep -c -x -F "$code" <<<"$marked")"
    got="$(grep -c -x -F "$code" <<<"$raised" || true)"
    if [ "$want" -ne "$got" ]; then
      echo "lint probe ${probe}: ${code} raised ${got} times, marked ${want} times" >&2
      echo "raised:" ${raised:-(none)} >&2
      grep -q '"reason":"compiler-message"' "${ws}/clippy.json" || cat "${ws}/clippy.stderr" >&2
      return 1
    fi
  done
  echo "lint probe ${probe}: raised" $(uniq -c <<<"$marked" | awk '{ print $2 "×" $1 }')
}

# raised_codes <clippy.json> <probe>: the code of every diagnostic, one per line, sorted. The
# lib and its test build report the same diagnostic as the same JSON line, counted once.
raised_codes() {
  {
    grep '"reason":"compiler-message"' "$1" | sort -u |
      grep -o '"code":{"code":"[^"]*"' | sed 's/.*:"//; s/"$//'
    grep -E "$INNER_LINT_ATTRIBUTE" "$2" | sed 's/.*/inner_lint_attribute/'
  } | sort || true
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
