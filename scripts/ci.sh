#!/usr/bin/env bash
# The only source of checks: same locally, in an agent worktree and in GitHub Actions.
#
# Usage: scripts/ci.sh [all|docs|static|tests|acceptance|changes [<base>]|gate <result>...]
#   all         (default) docs, static, tests, acceptance in this order
#   docs        light checks: no local-only agent files tracked, test set lists (the subset
#               and the sample are exactly their seeded selection, the rest is the set without
#               its subset, a hold-out set shares no file with its set), every
#               coverage exclusion has a reason, no ADR number used twice (xtask
#               check-adr-numbers), every file git tracks keeps to .editorconfig and
#               .gitattributes (xtask check-editorconfig), every relative link in a tracked
#               Markdown file leads to an existing path (xtask check-links; external links are
#               not fetched). The only Rust build is xtask, which has no dependencies (ADR 0007)
#   static      formatting (cargo fmt), the lint gate (cargo clippy with the lints of
#               [workspace.lints] and the limits of clippy.toml, warnings are errors; no lint
#               exception for a whole crate or module; the count of `#[expect(…)]` per lint in
#               non-test code matches scripts/lint-exceptions.txt; the probes show each rule
#               catching its case; ADR 0006) and the dependency gate (cargo deny: licenses, advisories,
#               duplicates, sources; ADR 0004)
#   tests       bench/selftest.sh and scripts/bench-image.sh with stand-ins for the tools of the
#               benchmark image, no Docker needed (ADR 0010, ADR 0013); then all tests of the
#               workspace (bench run among them, with the same stand-ins)
#               under cargo-llvm-cov: red below 100 % of lines, report in coverage/lcov.info
#               (ADR 0002)
#   acceptance  builds bench in release mode, runs it on the invented fixtures and compares
#               every output byte for byte with its golden file (ADR 0005); runs bench fetch
#               on the fixtures as a test set that is in place already, without network
#               (ADR 0011); runs bench run on the fixtures with stand-ins for the tools and
#               checks values.json, values.md and the analysis next to them (ADR 0013,
#               ADR 0016); runs bench report on invented values, compared with its golden
#               file, and on the results of that run (ADR 0015); checks that the benchmark
#               block of README.md and its charts in docs/img/ are what bench report --readme
#               writes from the results it names, also with the runs of each test set in
#               reverse order, and that a changed number or chart and a run on another machine
#               are red (ADR 0027, ADR 0028, ADR 0035, ADR 0044)
#   changes     path filter for the `changes` job (xtask changes, ADR 0008): prints only the
#               line code=false when nothing but documentation changed since <base> (LICENSE-*,
#               Markdown below docs/ except docs/img/bench-*; README.md and results/ are code,
#               ADR 0027), else code=true; always code=true without
#               <base>. The workflow appends it to $GITHUB_OUTPUT; the build and the reason go
#               to standard error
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

# Lint exceptions: how many `#[expect(…)]` each lint may have in non-test code. The counts
# only go down (ADR 0006), see check_lint_exceptions.
EXCEPTIONS="scripts/lint-exceptions.txt"

# Exception probes: sources with a list of what check_exceptions must count in them, see
# check_exception_probes.
EXCEPTION_PROBES="scripts/exception-probes"

# Benchmark image probes: a stand-in for its tools and the self-test's output with it, see
# check_bench_image.
IMAGE_PROBES="scripts/bench-image-probes"

# The fixed subset of a test set (ADR 0016): bench/testsets/<set>-subset.csv holds the rows of
# <set>.csv taken in the order of the SHA-256 of the seed, a newline and the path, each kept
# while the total stays at most the limit (a file that would cross it is skipped), listed in
# path order. See subset_of.
SUBSET_SEED="agentar-subset-1"
SUBSET_MAX_BYTES=100000000

# The fixed sample of a subset (ADR 0023, LP-57): bench/testsets/<set>-subset-sample.csv holds
# whole files of the measure split of <set>-subset.csv (as bench run splits it: the seed and the
# share of bench/src/run/split.rs), taken in the order of the SHA-256 of the seed, a newline and
# the path, each kept while the total stays at most the limit, listed in path order; in total at
# least SAMPLE_MIN_BYTES. See sample_of.
SAMPLE_SEED="agentar-sample-1"
SAMPLE_MAX_BYTES=4000000
SAMPLE_MIN_BYTES=2000000
SPLIT_SOURCE="bench/src/run/split.rs"

# The rest of a test set (ADR 0022, ADR 0026): bench/testsets/<set>-rest.csv holds the rows of
# <set>.csv that are not in <set>-subset.csv, in path order. See rest_of.

# The hold-out set of a test set (ADR 0022, ADR 0026): bench/testsets/<set>-holdout.csv holds
# between HOLDOUT_MIN_BYTES and HOLDOUT_MAX_BYTES of files that <set>.csv does not list, by
# neither URL nor SHA-256. See check_disjoint.
HOLDOUT_MIN_BYTES=200000000
HOLDOUT_MAX_BYTES=600000000

# Runs of the built-in list of bench run (bench/tools.json), checked by the acceptance: two per
# tool, one for clp-s, which runs file by file only, and one for each entry that only appends.
RUNS=49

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

  step "docs: test set lists"
  local list full
  for list in bench/testsets/*.csv; do
    [ -e "$list" ] || continue
    case "$list" in
      *-subset.csv)
        full="${list%-subset.csv}.csv"
        check_testset "$list" 1
        if ! subset_of "$full" | diff -u - "$list" >&2; then
          echo "docs: ${list} is not the subset of ${full} (seed ${SUBSET_SEED}, at most" \
            "${SUBSET_MAX_BYTES} bytes), see above (-expected +actual)" >&2
          exit 1
        fi
        echo "docs: ${list} is the subset of ${full}"
        ;;
      *-subset-sample.csv)
        full="${list%-sample.csv}.csv"
        check_testset "$list" "$SAMPLE_MIN_BYTES"
        if ! sample_of "$full" | diff -u - "$list" >&2; then
          echo "docs: ${list} is not the sample of the measure split of ${full} (seed" \
            "${SAMPLE_SEED}, at most ${SAMPLE_MAX_BYTES} bytes), see above (-expected +actual)" >&2
          exit 1
        fi
        echo "docs: ${list} is the sample of the measure split of ${full}"
        ;;
      *-rest.csv)
        full="${list%-rest.csv}.csv"
        check_testset "$list" 1
        if ! rest_of "$full" "${list%-rest.csv}-subset.csv" | diff -u - "$list" >&2; then
          echo "docs: ${list} is not the rows of ${full} outside its subset, see above" \
            "(-expected +actual)" >&2
          exit 1
        fi
        echo "docs: ${list} is the rest of ${full}"
        ;;
      *-holdout.csv)
        full="${list%-holdout.csv}.csv"
        check_testset "$list" "$HOLDOUT_MIN_BYTES" "$HOLDOUT_MAX_BYTES"
        check_disjoint "$full" "$list" || exit 1
        ;;
      *) check_testset "$list" 300000000 ;;
    esac
  done
  check_testset_probes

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

  step "docs: ADR numbers (xtask check-adr-numbers)"
  xtask check-adr-numbers
  check_adr_numbers_probe

  step "docs: encoding, line endings and indentation (xtask check-editorconfig)"
  xtask check-editorconfig
  check_editorconfig_probe

  step "docs: relative Markdown links (xtask check-links)"
  xtask check-links
  check_links_probe
}

# xtask <command> [<arg>...]: runs a check of the crate xtask, built on first use. It has no
# dependencies, so the build takes seconds even without a Rust cache (ADR 0007).
xtask() {
  cargo run --locked --quiet -p xtask -- "$@"
}

# Checks the check: two ADRs with the same number must be red, naming both files.
check_adr_numbers_probe() {
  step "docs: a duplicate ADR number is red"
  local tmp
  tmp="$(mktemp -d)"
  # Expanded now: $tmp is local to this function.
  trap "rm -rf '${tmp}'" EXIT
  : >"${tmp}/0001-first.md"
  : >"${tmp}/0001-second.md"
  expect_xtask_red "ADR number 0001 is used by 0001-first.md, 0001-second.md" \
    check-adr-numbers "$tmp"
  rm -rf "$tmp"
  trap - EXIT
}

# Checks the check: a tracked file indented with a tab where .editorconfig asks for spaces
# must be red, naming the file and the line.
check_editorconfig_probe() {
  step "docs: a tab in the indentation is red"
  local tmp
  tmp="$(mktemp -d)"
  # Expanded now: $tmp is local to this function.
  trap "rm -rf '${tmp}'" EXIT
  printf 'root = true\n\n[*]\nindent_style = space\n' >"${tmp}/.editorconfig"
  printf '* text=auto eol=lf\n' >"${tmp}/.gitattributes"
  printf 'fn main() {\n\tprintln!();\n}\n' >"${tmp}/main.rs"
  git -C "$tmp" init --quiet
  git -C "$tmp" add --all
  expect_xtask_red "main.rs:2: tab in the indentation" check-editorconfig "$tmp"
  rm -rf "$tmp"
  trap - EXIT
}

# Checks the check: a tracked Markdown file with a link to a missing file must be red, naming
# the file, the line and the link.
check_links_probe() {
  step "docs: a broken relative link is red"
  local tmp
  tmp="$(mktemp -d)"
  # Expanded now: $tmp is local to this function.
  trap "rm -rf '${tmp}'" EXIT
  printf '# Probe\n\n[gone](missing.md#anchor)\n' >"${tmp}/README.md"
  git -C "$tmp" init --quiet
  git -C "$tmp" add --all
  expect_xtask_red "README.md:3: broken link missing.md#anchor: missing.md does not exist" \
    check-links "$tmp"
  rm -rf "$tmp"
  trap - EXIT
}

# expect_xtask_red <message> <command> [<arg>...]: the xtask check must fail and print
# <message>.
expect_xtask_red() {
  local message="$1" output
  shift
  if output="$(xtask "$@" 2>&1)"; then
    echo "docs: xtask $1 went green, expected: ${message}" >&2
    exit 1
  fi
  if ! grep -q -F -- "$message" <<<"$output"; then
    echo "docs: expected '${message}', got:" >&2
    echo "$output" >&2
    exit 1
  fi
  echo "docs: red as expected: ${message}"
}

check_static() {
  step "static: cargo fmt --check"
  cargo fmt --all --check
  # The probes belong to no crate, so cargo fmt does not see them.
  rustfmt --edition 2024 --check "$PROBES"/*.rs "$EXCEPTION_PROBES"/*.rs
  check_lint_scope
  check_lint_exceptions
  check_exception_probes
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

# The lint exceptions in non-test code must match $EXCEPTIONS lint by lint. One more is red: fix
# the code instead. One less is red too: lower the count, so a freed exception cannot be taken
# again unnoticed (ADR 0006).
check_lint_exceptions() {
  step "static: lint exceptions in non-test code, counted per lint against ${EXCEPTIONS}"
  local files=() file
  while IFS= read -r -d '' file; do files+=("$file"); done \
    < <(git ls-files -z -- '*.rs' ":!${PROBES}/" ":!${EXCEPTION_PROBES}/")
  # A failing git ls-files does not stop the script here; no file at all would pass silently.
  if [ "${#files[@]}" -eq 0 ]; then
    echo "static: no Rust files found to count lint exceptions in" >&2
    exit 1
  fi
  check_exceptions "$EXCEPTIONS" "${files[@]}" || {
    echo "static: lint exceptions differ from ${EXCEPTIONS}, see above (ADR 0006)" >&2
    exit 1
  }
}

# check_exceptions <list> <file>...: counts the lint exceptions in <file>... and compares them
# with <list>. Prints the result, differences to standard error; returns 1 when they differ.
check_exceptions() {
  local list="$1" result status=0
  shift
  result="$(count_expects "$@" | compare_exceptions "$list")" || status=$?
  if [ "$status" -ne 0 ]; then
    echo "$result" >&2
    return 1
  fi
  echo "$result"
}

# count_expects <file>...: prints `<file>:<line>: <lint>` for every lint named in an `expect(…)`
# of an attribute outside test code: `#[expect(…)]` and `#![expect(…)]`, also inside
# `cfg_attr(…)` and over several lines. For an inner attribute that allows a lint
# (`#![allow(…)]`, also inside `cfg_attr`) it prints `allow:<lint>`, which no list may hold:
# clippy checks outer attributes only. Each line is lexed first: strings, raw strings and char
# literals keep only their quotes, comments go; strings and block comments may span lines.
# Test code, as clippy sees it: a file with `#![cfg(test)]`, and the item after a line
# `#[cfg(test)]` or `#[test]` (code formatted by rustfmt). That item ends at the first line
# where the brackets opened since the attribute are closed again and that ends with `;`, `}`
# or `,` (not a `,` in a `where` clause), or at a bracket that closes more than the item
# opened, whose line is read as code again. The lints of an `expect(` end where `reason = "…"` or
# the closing parenthesis starts. /dev/null keeps awk off standard input when no file is given.
count_expects() {
  awk '
    # code(text): the line without comments; strings, raw strings and char literals keep only
    # their quotes. A string or block comment left open goes on in the next line.
    function code(text,   out, i, c, two, quote) {
      out = ""
      quote = "\047"
      for (i = 1; i <= length(text); i++) {
        c = substr(text, i, 1)
        two = substr(text, i, 2)
        if (comment > 0) {
          if (two == "*/") { comment--; i++ } else if (two == "/*") { comment++; i++ }
        } else if (in_string == 1) {
          if (c == "\\") i++
          else if (c == "\"") { in_string = 0; out = out c }
        } else if (in_string == 2) {
          if (c == "\"" && substr(text, i + 1, length(hashes)) == hashes) {
            in_string = 0
            out = out c
            i += length(hashes)
          }
        } else if (two == "//") {
          break
        } else if (two == "/*") {
          comment = 1
          i++
        } else if (c == "\"") {
          in_string = 1
          out = out c
        } else if (substr(text, i - 1, 1) !~ /[[:alnum:]_]/ && match(substr(text, i), /^[bc]?r#*"/)) {
          hashes = substr(text, i, RLENGTH - 1)
          sub(/^[bc]?r/, "", hashes)
          in_string = 2
          out = out "\""
          i += RLENGTH - 1
        } else if (c == quote && match(substr(text, i), \
            "^" quote "(\\\\.[^" quote "]*|[^" quote "\\\\])" quote)) {
          out = out quote quote
          i += RLENGTH - 1
        } else {
          out = out c
        }
      }
      sub(/[[:space:]]+$/, "", out)
      return out
    }
    # report(attribute, keyword, prefix): prints the lints of each `<keyword>(` in attribute.
    function report(attribute, keyword, prefix,   lints, n, part, k) {
      while (match(attribute, "(^|[^[:alnum:]_:])" keyword "[[:space:]]*[(]")) {
        attribute = substr(attribute, RSTART + RLENGTH)
        lints = attribute
        if (match(lints, /[)"]/)) lints = substr(lints, 1, RSTART - 1)
        n = split(lints, part, ",")
        for (k = 1; k <= n; k++) {
          gsub(/[[:space:]]+/, "", part[k])
          if (part[k] != "" && part[k] !~ /^reason=/) print FILENAME ":" start ": " prefix part[k]
        }
      }
    }
    FNR == 1 { test_file = 0; in_test = 0; depth = 0; in_string = 0; comment = 0 }
    test_file { next }
    /^#!\[cfg\(test\)\]/ { test_file = 1; next }
    { line = code($0) }
    in_test {
      for (i = 1; i <= length(line) && test_depth >= 0; i++) {
        c = substr(line, i, 1)
        if (c ~ /[({[]/) test_depth++
        else if (c ~ /[])}]/) test_depth--
      }
      if (test_depth < 0) {
        in_test = 0
      } else {
        if (test_depth == 0 && line ~ /^[[:space:]]*where$/) in_where = 1
        if (test_depth == 0 && (line ~ /[;}]$/ || (line ~ /,$/ && !in_where))) in_test = 0
        next
      }
    }
    line ~ /^[[:space:]]*#\[(cfg\(test\)|test)\]$/ {
      in_test = 1
      test_depth = 0
      in_where = 0
      next
    }
    {
      rest = line
      while (rest != "") {
        if (depth == 0) {
          if (!match(rest, /#!?\[/)) break
          inner = RLENGTH == 3
          rest = substr(rest, RSTART + RLENGTH - 1)
          attribute = ""
          start = FNR
        }
        for (i = 1; i <= length(rest); i++) {
          c = substr(rest, i, 1)
          if (c == "[") depth++
          else if (c == "]" && --depth == 0) break
        }
        attribute = attribute " " substr(rest, 1, i)
        rest = substr(rest, i + 1)
        if (depth == 0) {
          report(attribute, "expect", "")
          if (inner) report(attribute, "allow", "allow:")
        }
      }
    }' /dev/null "$@"
}

# compare_exceptions <list>: compares the lines of count_expects on standard input with <list>:
# `<lint> <count>` per line, `#` starts a comment, a lint that is not listed allows none, and an
# inner allow (`allow:<lint>`) is never allowed. Prints the result; returns 1 when a count
# differs, an inner allow is found or a line of <list> is malformed.
compare_exceptions() {
  awk -v list="$1" '
    FILENAME == list {
      sub(/#.*/, "")
      if (NF == 0) next
      if (NF != 2 || $2 !~ /^[0-9]+$/ || ($1 in allowed) || $1 ~ /^allow:/) {
        print list ":" FNR ": write `<lint> <count>`, one line per lint (an inner allow cannot be listed)"
        bad = 1
        next
      }
      allowed[$1] = $2 + 0
      next
    }
    {
      found[$NF]++
      where[$NF] = where[$NF] "\n  " $0
    }
    END {
      for (lint in found) if (!(lint in allowed)) allowed[lint] = 0
      for (lint in allowed) {
        count = found[lint] + 0
        total += count
        if (lint ~ /^allow:/) {
          printf "%s: an inner attribute allows it for a whole crate or module; put #[expect(…, reason = \"…\")] on the item instead%s\n",
            lint, where[lint]
          bad = 1
        } else if (count > allowed[lint]) {
          printf "%s: %d exceptions, %d allowed: split the function or fix the cause instead%s\n",
            lint, count, allowed[lint], where[lint]
          bad = 1
        } else if (count < allowed[lint]) {
          printf "%s: %d exceptions, %d allowed: lower its count in %s to %d\n",
            lint, count, allowed[lint], list, count
          bad = 1
        }
      }
      if (!bad) printf "static: %d lint exceptions in non-test code, as listed in %s\n", total, list
      exit bad
    }' "$1" -
}

# Checks the exception count itself: the probes in $EXCEPTION_PROBES hold exactly what their
# list exceptions.txt names; one `#[expect(…)]` more is red, one less is red with the hint to
# lower the list, a malformed list is red, and an inner allow is red and cannot be listed.
check_exception_probes() {
  step "static: exception probes, the count catches one more and one less (${EXCEPTION_PROBES}/)"
  local list="${EXCEPTION_PROBES}/exceptions.txt" tmp
  tmp="$(mktemp -d)"
  # Expanded now: $tmp is local to this function.
  trap "rm -rf '${tmp}'" EXIT
  if ! check_exceptions "$list" "$EXCEPTION_PROBES"/*.rs; then
    echo "exception probes: the count differs from ${list}, see above" >&2
    exit 1
  fi
  cp "$EXCEPTION_PROBES"/*.rs "$tmp/"
  printf '\n#[expect(clippy::unwrap_used, reason = "one more")]\npub fn one_more() {}\n' \
    >>"$tmp/counted.rs"
  expect_red "$list" "clippy::unwrap_used: 2 exceptions, 1 allowed: split" "$tmp"/*.rs
  awk '!done && /^#\[expect\(clippy::unwrap_used,/ { done = 1; next } 1' \
    "$EXCEPTION_PROBES/counted.rs" >"$tmp/counted.rs"
  expect_red "$list" "clippy::unwrap_used: 0 exceptions, 1 allowed: lower its count" "$tmp"/*.rs
  { cat "$list"; echo "clippy::panic one"; } >"$tmp/malformed.txt"
  expect_red "$tmp/malformed.txt" "write \`<lint> <count>\`" "$EXCEPTION_PROBES"/*.rs
  # An inner attribute that allows a lint over several lines, as rustfmt writes a long one.
  printf '%s\n' '#![cfg_attr(' '    not(test),' \
    '    allow(clippy::unwrap_used, reason = "an inner allow over several lines")' ')]' \
    >"$tmp/inner_allow.rs"
  expect_red "$list" "allow:clippy::unwrap_used: an inner attribute allows it" \
    "$EXCEPTION_PROBES"/*.rs "$tmp/inner_allow.rs"
  { cat "$list"; echo "allow:clippy::unwrap_used 1"; } >"$tmp/allow.txt"
  expect_red "$tmp/allow.txt" "an inner allow cannot be listed" "$EXCEPTION_PROBES"/*.rs
  rm -rf "$tmp"
  trap - EXIT
}

# expect_red <list> <message> <file>...: check_exceptions on <file>... with <list> must be red
# and print <message>.
expect_red() {
  local list="$1" message="$2" output
  shift 2
  if output="$(check_exceptions "$list" "$@" 2>&1)"; then
    echo "exception probes: went unnoticed, expected: ${message}" >&2
    exit 1
  fi
  if ! grep -q -F -- "$message" <<<"$output"; then
    echo "exception probes: expected '${message}', got:" >&2
    echo "$output" >&2
    exit 1
  fi
  echo "exception probes: red as expected: ${message}"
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

# The self-test of the benchmark image and the script that builds it, checked without Docker:
# ${IMAGE_PROBES}/fake-tool stands in for every tool and packs by copying (ADR 0010). The image
# itself is built and tested by hand with `scripts/bench-image.sh --selftest`.
check_bench_image() {
  step "tests: bench/selftest.sh and scripts/bench-image.sh with stand-ins for the tools"
  local tmp tool clp_row
  tmp="$(mktemp -d)"
  # Expanded now: $tmp is local to this function.
  trap "rm -rf '${tmp}'" EXIT
  mkdir "${tmp}/bin"
  for tool in zstd xz brotli bsc 7z zpaq paq8px zli clp-s dpkg-query time docker; do
    ln -s "${PWD}/${IMAGE_PROBES}/fake-tool" "${tmp}/bin/${tool}"
  done

  # Every tool returns every file: the whole output is known, and nothing goes to stderr.
  expect_fake_run "$tmp" 0 "| \`xz -9e\` | formatted.jsonl | identical |" bash bench/selftest.sh
  if [ -s "${tmp}/stderr" ] || ! diff -u "${IMAGE_PROBES}/selftest.stdout" "${tmp}/stdout" >&2; then
    echo "tests: bench/selftest.sh differs from ${IMAGE_PROBES}/selftest.stdout (-expected +actual)" >&2
    exit 1
  fi
  # OpenZL and clp-s may change bytes: a result, not an error. The byte compressors may not.
  clp_row="| \`clp-s c --single-file-archive --compression-level 19 / x --ordered\` | compact.jsonl"
  expect_fake_run "$tmp" 0 "${clp_row} | differs |" FAKE_CHANGE=clp-s bash bench/selftest.sh
  expect_fake_run "$tmp" 0 "| \`zli --profile serial -l 9\` | compact.jsonl | differs |" \
    FAKE_CHANGE=zli bash bench/selftest.sh
  expect_fake_run "$tmp" 1 "selftest: zstd -19 --long=31 must return compact.jsonl byte-identical" \
    FAKE_CHANGE=zstd bash bench/selftest.sh
  expect_fake_run "$tmp" 1 "selftest: xz -9e must return formatted.jsonl byte-identical" \
    FAKE_CHANGE=xz bash bench/selftest.sh
  expect_fake_run "$tmp" 1 "selftest: paq8px -8 must return compact.jsonl byte-identical" \
    FAKE_CHANGE=paq8px bash bench/selftest.sh
  # A tool that fails is red, for OpenZL and clp-s too, and so is a missing peak memory.
  expect_fake_run "$tmp" 1 "selftest: zli --profile lz <trained> failed on compact.jsonl" \
    FAKE_FAIL=zli bash bench/selftest.sh
  expect_fake_run "$tmp" 1 \
    "selftest: clp-s c --single-file-archive --compression-level 19 / x --ordered failed on" \
    FAKE_FAIL=clp-s bash bench/selftest.sh
  expect_fake_run "$tmp" 1 "selftest: GNU time reported no peak memory" \
    FAKE_CHANGE=time bash bench/selftest.sh

  # The build script builds with the tracked files as context and runs the self-test, bench
  # fetch or bench run only when asked, as the calling user. Only bench fetch has network, and
  # it may write only to testdata/ and bench/testsets/ (ADR 0016).
  local build="docker build --file bench/Dockerfile --tag agentar-bench -"
  local user="--rm --user $(id -u):$(id -g)"
  local offline="--rm --network none --user $(id -u):$(id -g)"
  expect_fake_run "$tmp" 0 "" scripts/bench-image.sh
  expect_docker_calls "$tmp" "$build"
  expect_fake_run "$tmp" 0 "" scripts/bench-image.sh --selftest
  expect_docker_calls "$tmp" "$build" \
    "docker run ${offline} --volume ${PWD}/bench/selftest.sh:/selftest.sh:ro agentar-bench bash /selftest.sh"
  expect_fake_run "$tmp" 0 "" scripts/bench-image.sh --fetch public-agents
  expect_docker_calls "$tmp" "$build" \
    "docker run ${user} --volume ${PWD}:/work:ro --volume ${PWD}/testdata:/work/testdata --volume ${PWD}/bench/testsets:/work/bench/testsets agentar-bench bench fetch public-agents"
  expect_fake_run "$tmp" 0 "" scripts/bench-image.sh --run public-agents
  expect_docker_calls "$tmp" "$build" \
    "docker run ${offline} --volume ${PWD}:/work --volume ${PWD}/testdata:/work/testdata:ro agentar-bench bench run public-agents"
  expect_fake_run "$tmp" 0 "" scripts/bench-image.sh --run public-agents-subset \
    --tools results/tools-built-in-bar.json
  expect_docker_calls "$tmp" "$build" \
    "docker run ${offline} --volume ${PWD}:/work --volume ${PWD}/testdata:/work/testdata:ro agentar-bench bench run public-agents-subset --tools results/tools-built-in-bar.json"
  local wrong
  for wrong in "--selftest --other" "--fetch" "--fetch a b" "--fetch a --tools b" "--run" \
    "--run a b" "--run a --tools" "--run a --other b" "--run a --tools b c" "--other"; do
    # Word splitting on purpose: each case is a list of arguments.
    # shellcheck disable=SC2086
    expect_fake_run "$tmp" 2 \
      "usage: scripts/bench-image.sh [--selftest | --fetch <testset> | --run <testset> [--tools <file>]]" \
      scripts/bench-image.sh $wrong
    expect_docker_calls "$tmp"
  done
  rm -rf "$tmp"
  trap - EXIT
}

# expect_fake_run <dir> <status> <text> [<VAR=value>...] <command>...: runs <command> with the
# stand-ins in <dir>/bin first on PATH and the variables set; it must end with <status> and
# print <text> (unless empty) to standard output or error, kept in <dir>/stdout and <dir>/stderr.
# The calls of the docker stand-in go to <dir>/docker.log, emptied first.
expect_fake_run() {
  local dir="$1" want="$2" text="$3" status=0
  shift 3
  : >"${dir}/docker.log"
  env -u FAKE_CHANGE -u FAKE_FAIL PATH="${dir}/bin:${PATH}" FAKE_LOG="${dir}/docker.log" "$@" \
    >"${dir}/stdout" 2>"${dir}/stderr" || status=$?
  if [ "$status" -ne "$want" ] ||
    { [ -n "$text" ] && ! grep -q -F -- "$text" "${dir}/stdout" "${dir}/stderr"; }; then
    echo "tests: $* ended with status ${status}, expected ${want} and '${text}', output:" >&2
    cat "${dir}/stdout" "${dir}/stderr" >&2
    exit 1
  fi
  echo "tests: as expected: $*"
}

# expect_docker_calls <dir> [<call>...]: the docker stand-in was called exactly so, in order.
expect_docker_calls() {
  local dir="$1"
  shift
  if ! printf '%s\n' "$@" | sed '/^$/d' | diff -u - "${dir}/docker.log" >&2; then
    echo "tests: unexpected docker calls (-expected +actual)" >&2
    exit 1
  fi
}

check_tests() {
  check_bench_image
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
  expect_output "${GOLDEN}/proto-table.stdout" proto bench/fixtures/
  expect_output "${GOLDEN}/proto-json.stdout" proto bench/fixtures/ --json
  expect_output "${GOLDEN}/proto-bits.stdout" proto bits bench/fixtures/agent-a/session-1.jsonl
  expect_output "${GOLDEN}/analyze-table.stdout" analyze bench/fixtures/
  expect_output "${GOLDEN}/analyze-json.stdout" analyze bench/fixtures/ --json
  expect_output "${GOLDEN}/analyze-near-table.stdout" analyze bench/fixtures/ --near-duplicates
  expect_output "${GOLDEN}/analyze-near-json.stdout" analyze bench/fixtures/ --near-duplicates --json

  check_fetch_acceptance
  check_run_acceptance
  check_readme_acceptance
  check_merged_acceptance

  step "acceptance: a wrong output is red"
  # Checks the check: a golden file with one byte more than bench prints must fail.
  { cat "${GOLDEN}/inventory-table.stdout"; printf '\n'; } >"$out/wrong"
  if expect_output "$out/wrong" inventory bench/fixtures/ 2>/dev/null; then
    echo "acceptance: a wrong golden file went unnoticed" >&2
    exit 1
  fi
  echo "acceptance: a wrong output is caught"
}

# bench run with the release binary $bin on the invented fixtures as the test set `fixtures`,
# with the stand-ins in $IMAGE_PROBES for zstd, xz, brotli, bsc, 7z, zpaq, zli, clp-s,
# dpkg-query and GNU time first on PATH; they pack by copying (ADR 0013, ADR 0014). The
# prototype entries call $bin itself as `bench` (ADR 0020). It must succeed without a word on
# standard error, print exactly the values.md it wrote, write a values.json with format 1 and $RUNS runs
# that each got every file back, write the analysis of bench analyze (the golden files) next to
# them (ADR 0016), and name no fixture file in any of them (the analysis names its sources, the
# directories, as bench analyze does). Then the check of values.json is checked: a run in which
# xz changes a byte must be red. Scratch files go to $out.
check_run_acceptance() {
  step "acceptance: bench run on the invented fixtures, with stand-ins for the tools"
  local root="$out/run" tool results
  mkdir -p "$root/testdata" "$root/bin"
  cp -R bench/fixtures "$root/testdata/fixtures"
  for tool in zstd xz brotli bsc 7z zpaq zli clp-s dpkg-query time; do
    ln -s "${PWD}/${IMAGE_PROBES}/fake-tool" "$root/bin/${tool}"
  done
  ln -s "$bin" "$root/bin/bench"
  run_fixtures "$root"
  results=("$root"/results/*-fixtures)
  if [ "${#results[@]}" -ne 1 ] || ! diff -u "${results[0]}/values.md" "$out/stdout" >&2; then
    echo "acceptance: bench run fixtures did not print the values.md it wrote" >&2
    exit 1
  fi
  check_run_values "${results[0]}/values.json"
  if ! diff -u "${GOLDEN}/analyze-table.stdout" "${results[0]}/analysis.md" >&2 ||
    ! diff -u "${GOLDEN}/analyze-json.stdout" "${results[0]}/analysis.json" >&2; then
    echo "acceptance: the analysis of bench run fixtures is not that of bench analyze" >&2
    exit 1
  fi
  # `archive/` is a fixture directory; clp-s has an option `--single-file-archive`.
  if grep -E 'agent-a|agent-b|session-|trace-|archive/' \
    "${results[0]}/values.json" "${results[0]}/values.md" "${results[0]}/report.md" >&2 ||
    grep -E 'session-|trace-|archive/|"type"' \
      "${results[0]}/analysis.json" "${results[0]}/analysis.md" >&2; then
    echo "acceptance: a fixture name is in the results of bench run, see above" >&2
    exit 1
  fi
  echo "acceptance: bench run fixtures wrote the analysis, values.json, values.md and" \
    "report.md, every file came back"

  check_report_acceptance "${results[0]}"

  step "acceptance: a tool that changes a byte is red"
  run_fixtures "$root" FAKE_CHANGE=xz
  if check_run_values "${results[0]}/values.json" 2>/dev/null; then
    echo "acceptance: xz changing a byte went unnoticed in values.json" >&2
    exit 1
  fi
  echo "acceptance: a changed byte is caught"
}

# check_report_acceptance <dir>: bench report with the release binary $bin. On a copy of each
# set of invented values in $GOLDEN (<name>-values.json) it must print and write exactly the
# golden <name>.md. On <dir>, the results of bench run on the fixtures, it must print and write
# the report.md bench run wrote, compare with both baselines of the built-in list and name no
# fixture file. Scratch files go to $out.
check_report_acceptance() {
  local dir="$1" name
  for name in report report-speed report-appended; do
    step "acceptance: bench report on invented values, compared with ${GOLDEN}/${name}.md"
    mkdir -p "$out/${name}"
    cp "${GOLDEN}/${name}-values.json" "$out/${name}/values.json"
    expect_output "${GOLDEN}/${name}.md" report "$out/${name}"
    if ! diff -u "${GOLDEN}/${name}.md" "$out/${name}/report.md" >&2; then
      echo "acceptance: bench report did not write the report it printed" >&2
      exit 1
    fi
  done

  step "acceptance: bench report on the results of bench run fixtures"
  # bench run wrote report.md; bench report must print and write the same.
  cp "${dir}/report.md" "$out/run-report.md"
  expect_output "$out/run-report.md" report "$dir"
  if ! diff -u "$out/run-report.md" "${dir}/report.md" >&2; then
    echo "acceptance: bench report wrote another report than bench run" >&2
    exit 1
  fi
  local baselines='Baseline of `vs baseline`: `zstd -19 --long=31` (files: all), `zstd -19 --long=31 (measure split)` (files: measure).'
  if ! grep -qxF "$baselines" "${dir}/report.md"; then
    echo "acceptance: the report of bench run fixtures does not name both baselines" >&2
    exit 1
  fi
  if grep -E 'agent-a|agent-b|session-|trace-|archive/' "${dir}/report.md" >&2; then
    echo "acceptance: a fixture name is in the report of bench run, see above" >&2
    exit 1
  fi
  echo "acceptance: bench report wrote the report of bench run fixtures"
}

# The benchmark block of README.md and its charts (ADR 0027, ADR 0028, ADR 0035): bench report
# --readme with the release binary $bin, run on a copy of README.md with the directories the
# block names, must give README.md and docs/img/bench-* byte for byte, and the same with the
# runs of each test set named in reverse order. Then the check is checked: a README with one
# number changed in the block, one whose block names no command, one that names a run on
# another machine too, a chart with one value changed and a chart missing must each be red.
# Scratch files go to $out.
check_readme_acceptance() {
  step "acceptance: the benchmark block of README.md and its charts are what bench report --readme writes"
  check_readme README.md || exit 1
  check_readme_order

  step "acceptance: a run on the first test set from another machine is not merged"
  local first
  first="$(sed -n 's/.*`bench report --readme README\.md \([^ `]*\) .*/\1/p' README.md)"
  mkdir -p "$out/probe/machine"
  sed 's/"logical_cores": \([0-9]*\)/"logical_cores": 1\1/' "${first}/values.json" \
    >"$out/probe/machine/values.json"
  sed "s|\`bench report --readme README\.md ${first} |&${out}/probe/machine |" README.md \
    >"$out/probe/README.md"
  expect_readme_red "${out}/probe/machine: another machine than"

  step "acceptance: a changed number in the benchmark block or its charts is red"
  mkdir -p "$out/probe/docs/img"
  cp docs/img/bench-* "$out/probe/docs/img/"
  awk '/^<!-- bench:start -->$/ { inside = 1 }
    inside && !done && / 1\.00 \|/ { sub(/ 1\.00 \|/, " 1.01 |"); done = 1 }
    /^<!-- bench:end -->$/ { inside = 0 }
    { print }' README.md >"$out/probe/README.md"
  if cmp -s README.md "$out/probe/README.md"; then
    echo "acceptance: the probe found no 1.00 in the benchmark block of README.md to change" >&2
    exit 1
  fi
  expect_readme_red "differs from what bench report --readme writes"
  sed 's/`bench report --readme README\.md [^`]*`/`bench report`/' README.md >"$out/probe/README.md"
  expect_readme_red "the benchmark block must name its command once"

  cp README.md "$out/probe/README.md"
  local chart="$out/probe/docs/img/bench-size-tar-light.svg"
  # The value at the end of the first bar gets a digit more: 1.09× becomes 11.09×.
  sed -E '0,/paint-order="stroke">[0-9]/s/(paint-order="stroke">)([0-9])/\11\2/' \
    docs/img/bench-size-tar-light.svg >"$chart"
  if cmp -s docs/img/bench-size-tar-light.svg "$chart"; then
    echo "acceptance: the probe found no value in docs/img/bench-size-tar-light.svg to change" >&2
    exit 1
  fi
  expect_readme_red "docs/img/bench-size-tar-light.svg differs from what bench report --readme writes"
  rm "$chart"
  expect_readme_red "are not the ones bench report --readme writes"
}

# check_merged_acceptance: every merged values.json under results/, one with `merged`, and its
# report.md are what `bench report --merge` writes from the runs it names (ADR 0038). Then a
# changed number in a copy of the first one, and a changed line in its report, must be red.
check_merged_acceptance() {
  step "acceptance: the merged runs under results/ are what bench report --merge writes"
  local values dir merged=()
  for values in results/*/values.json; do
    if grep -q '^  "merged": \[$' "$values"; then
      merged+=("$(dirname "$values")")
    fi
  done
  if [ "${#merged[@]}" -eq 0 ]; then
    echo "acceptance: no merged runs under results/"
    return
  fi
  for dir in "${merged[@]}"; do
    check_merged "$dir" || exit 1
  done

  step "acceptance: a changed number in merged runs or their report is red"
  local probe="$out/probe-merged/${merged[0]##*/}"
  mkdir -p "$probe"
  cp "${merged[0]}/report.md" "$probe/"
  # The first total of bytes gets a digit more: 123 becomes 1123.
  sed -E '0,/^      "total_bytes": [0-9]/s/^(      "total_bytes": )/\11/' \
    "${merged[0]}/values.json" >"$probe/values.json"
  if cmp -s "${merged[0]}/values.json" "$probe/values.json"; then
    echo "acceptance: the probe found no total of bytes in ${merged[0]}/values.json to change" >&2
    exit 1
  fi
  expect_merged_red "$probe" "values.json differs from what bench report --merge writes"
  cp "${merged[0]}/values.json" "$probe/"
  printf 'one line more\n' >>"$probe/report.md"
  expect_merged_red "$probe" "report.md differs from what bench report --merge writes"
}

# expect_merged_red <dir> <message>: check_merged on <dir> must be red and print <message>.
expect_merged_red() {
  local output
  if output="$(check_merged "$1" 2>&1)"; then
    echo "acceptance: the probe went unnoticed, expected: $2" >&2
    exit 1
  fi
  if ! grep -q -F -- "$2" <<<"$output"; then
    echo "acceptance: expected '$2', got:" >&2
    echo "$output" >&2
    exit 1
  fi
  echo "acceptance: red as expected: $2"
}

# check_merged <dir>: `bench report --merge` with $bin, from the runs that <dir>/values.json
# names in `merged`, in that order, as directories in results/, must succeed without a word on
# standard error and write the values.json and report.md of <dir>. Prints the result, what
# differs to standard error; returns 1 when it differs. Scratch files go to $out.
check_merged() {
  local dir="$1" runs status=0 file
  runs="$(sed -n 's/^      "run": "\(.*\)",$/results\/\1/p' "$dir/values.json" | paste -sd ' ')"
  rm -rf "$out/merged"
  # Word splitting on purpose: the directories of the runs.
  # shellcheck disable=SC2086
  "$bin" report "$out/merged" --merge $runs >/dev/null 2>"$out/stderr" || status=$?
  if [ "$status" -ne 0 ] || [ -s "$out/stderr" ]; then
    echo "acceptance: bench report --merge for ${dir} exited with status ${status}:" >&2
    cat "$out/stderr" >&2
    return 1
  fi
  for file in values.json report.md; do
    if ! diff -u "${dir}/${file}" "${out}/merged/${file}" >&2; then
      echo "acceptance: ${dir}/${file} differs from what bench report --merge writes" \
        "(-${dir} +bench); write it again with:" \
        "cargo run -p bench -- report ${dir} --merge ${runs}" >&2
      return 1
    fi
  done
  echo "acceptance: ${dir} is what bench report --merge writes from ${runs}"
}

# expect_readme_red <message>: check_readme on $out/probe/README.md must be red and print
# <message>.
expect_readme_red() {
  local output
  if output="$(check_readme "$out/probe/README.md" 2>&1)"; then
    echo "acceptance: the probe went unnoticed, expected: $1" >&2
    exit 1
  fi
  if ! grep -q -F -- "$1" <<<"$output"; then
    echo "acceptance: expected '$1', got:" >&2
    echo "$output" >&2
    exit 1
  fi
  echo "acceptance: red as expected: $1"
}

# check_readme_order: bench report --readme with the runs of each test set that the block of
# README.md names in reverse order, the test sets in their order, gives the same README but for
# the command, and the same charts: a tool in several runs counts from the newest run, not from
# the one named last.
check_readme_order() {
  local runs dir testset reordered="" sets=()
  local -A of=()
  runs="$(sed -n 's/.*`bench report --readme README\.md \([^`]*\)`.*/\1/p' README.md)"
  for dir in $runs; do
    testset="$(sed -n 's/^  "testset": "\(.*\)",$/\1/p' "${dir}/values.json")"
    if [ -z "${of[$testset]+named}" ]; then
      sets+=("$testset")
      of[$testset]="$dir"
    else
      of[$testset]="${dir} ${of[$testset]}"
    fi
  done
  for testset in "${sets[@]}"; do reordered="${reordered}${of[$testset]} "; done
  rm -rf "$out/order"
  mkdir -p "$out/order"
  cp README.md "$out/order/README.md"
  # Word splitting on purpose: the directories.
  # shellcheck disable=SC2086
  "$bin" report --readme "$out/order/README.md" $reordered >/dev/null || exit 1
  if ! diff -u <(grep -v 'This block is written by' README.md) \
    <(grep -v 'This block is written by' "$out/order/README.md") >&2; then
    echo "acceptance: the runs of each test set in reverse order give another block" \
      "(-README.md +reverse order); the newest run must win" >&2
    exit 1
  fi
  for dir in $(charts "$out/order"); do
    cmp "$dir" "$out/order/$dir" || exit 1
  done
  echo "acceptance: the runs of each test set in reverse order (${reordered% }) give the same block"
}

# check_readme <file>: the benchmark block of <file> names the command that writes it,
# `bench report --readme README.md <run>...`; that command, run with $bin on a copy
# named README.md in an empty directory, must succeed without a word on standard error and leave
# the copy equal to <file>, and the charts it writes there, docs/img/bench-*, equal to those
# next to <file>, no more and no fewer. Prints the result, what differs to standard error;
# returns 1 when it differs. Scratch files go to $out.
check_readme() {
  local readme="$1" runs status=0 dir chart
  dir="$(dirname "$readme")"
  runs="$(sed -n 's/.*`bench report --readme README\.md \([^`]*\)`.*/\1/p' "$readme")"
  if [ -z "$runs" ] || [ "$(wc -l <<<"$runs")" -ne 1 ]; then
    echo "acceptance: ${readme}: the benchmark block must name its command once:" \
      "\`bench report --readme README.md <run>...\`" >&2
    return 1
  fi
  rm -rf "$out/readme"
  mkdir -p "$out/readme"
  cp "$readme" "$out/readme/README.md"
  # Word splitting on purpose: the directories the block names.
  # shellcheck disable=SC2086
  "$bin" report --readme "$out/readme/README.md" $runs >/dev/null 2>"$out/stderr" || status=$?
  if [ "$status" -ne 0 ] || [ -s "$out/stderr" ]; then
    echo "acceptance: bench report --readme README.md ${runs} exited with status ${status}:" >&2
    cat "$out/stderr" >&2
    return 1
  fi
  if ! diff -u "$readme" "$out/readme/README.md" >&2; then
    echo "acceptance: the benchmark block of ${readme} differs from what bench report --readme" \
      "writes (-${readme} +bench); write it again with:" \
      "cargo run -p bench -- report --readme README.md ${runs}" >&2
    return 1
  fi
  if ! diff -u <(charts "$dir") <(charts "$out/readme") >&2; then
    echo "acceptance: the charts next to ${readme} are not the ones bench report --readme" \
      "writes (-kept +bench); write them again with:" \
      "cargo run -p bench -- report --readme README.md ${runs}" >&2
    return 1
  fi
  for chart in $(charts "$out/readme"); do
    if ! diff -u "${dir}/${chart}" "${out}/readme/${chart}" >&2; then
      echo "acceptance: ${chart} differs from what bench report --readme writes" \
        "(-${dir}/${chart} +bench); write it again with:" \
        "cargo run -p bench -- report --readme README.md ${runs}" >&2
      return 1
    fi
  done
  echo "acceptance: the benchmark block of ${readme} and its charts are what" \
    "bench report --readme writes from ${runs}"
}

# charts <dir>: the charts of the benchmark block below <dir>, docs/img/bench-*, one path
# relative to <dir> per line, sorted; nothing when there are none.
charts() {
  (cd "$1" && for chart in docs/img/bench-*; do
    if [ -e "$chart" ]; then echo "$chart"; fi
  done)
}

# run_fixtures <root> [<VAR=value>...]: runs `bench run fixtures` from <root> with the
# stand-ins in <root>/bin first on PATH and the variables set; it must succeed and write
# nothing to standard error. Output goes to $out/stdout and $out/stderr.
run_fixtures() {
  local root="$1" status=0
  shift
  (cd "$root" && env -u FAKE_CHANGE -u FAKE_FAIL PATH="${root}/bin:${PATH}" "$@" "$bin" run fixtures) \
    >"$out/stdout" 2>"$out/stderr" || status=$?
  if [ "$status" -ne 0 ] || [ -s "$out/stderr" ]; then
    echo "acceptance: bench run fixtures $* exited with status ${status}, standard error:" >&2
    cat "$out/stderr" >&2
    exit 1
  fi
}

# check_run_values <values.json>: format 1 and $RUNS runs, each with files_identical equal to
# file_count. Reads the pretty-printed layout bench writes, one field per line.
check_run_values() {
  awk -v want="$RUNS" '
    /^  "format": 1,$/ { format = 1 }
    /^      "file_count": / { count = $2 + 0; runs++ }
    /^      "files_identical": / { if ($2 + 0 == count) back++ }
    END {
      if (format && runs == want && back == want) exit 0
      printf "acceptance: %s: format 1: %s, runs: %d, runs with every file back: %d; expected yes, %d, %d\n", \
        FILENAME, (format ? "yes" : "no"), runs, back, want, want > "/dev/stderr"
      exit 1
    }' "$1"
}

# bench fetch with the release binary $bin on a test set made of the invented fixtures, every
# file in place already, so nothing is downloaded: the first run writes the lock file, which
# sha256sum accepts; the next run checks against it; a changed file is red and left as it is.
# Scratch files go to $out.
check_fetch_acceptance() {
  step "acceptance: bench fetch on the invented fixtures as a test set, without network"
  local root="$out/fetch"
  mkdir -p "$root/bench/testsets" "$root/testdata"
  cp -R bench/fixtures "$root/testdata/fixtures"
  {
    echo "path,url,source,license,format,size_bytes,sha256,retrieved_at"
    (cd "$root/testdata/fixtures" && find . -type f | sed 's|^\./||' | LC_ALL=C sort |
      while read -r file; do
        printf '%s,https://example.org/%s,https://example.org,MIT,fixture-jsonl,%s,%s,2026-12-04\n' \
          "$file" "$file" "$(wc -c <"$file" | tr -d ' ')" "$(sha256sum "$file" | cut -d' ' -f1)"
      done)
  } >"$root/bench/testsets/fixtures.csv"

  expect_fetch "$root" 0 "fixtures: 5 files in testdata/fixtures match bench/testsets/fixtures.csv (0 fetched, 5 present)
wrote bench/testsets/fixtures.lock"
  if ! (cd "$root/testdata/fixtures" && sha256sum --quiet -c ../../bench/testsets/fixtures.lock); then
    echo "acceptance: sha256sum does not accept the lock file that bench fetch wrote" >&2
    exit 1
  fi
  echo "acceptance: sha256sum accepts the lock file"
  expect_fetch "$root" 0 "fixtures: 5 files in testdata/fixtures match bench/testsets/fixtures.lock (0 fetched, 5 present)"

  printf '\n' >>"$root/testdata/fixtures/agent-b/trace-1.jsonl"
  cp "$root/testdata/fixtures/agent-b/trace-1.jsonl" "$out/changed"
  expect_fetch "$root" 1 ""
  if ! grep -q -F "bench fetch: agent-b/trace-1.jsonl: changed: " "$out/stderr" ||
    ! grep -q -F "bench fetch: fixtures: 1 of 5 files missing or wrong" "$out/stderr" ||
    ! cmp -s "$out/changed" "$root/testdata/fixtures/agent-b/trace-1.jsonl"; then
    echo "acceptance: bench fetch did not report the changed file or touched it:" >&2
    cat "$out/stderr" >&2
    exit 1
  fi
  echo "acceptance: a changed file is reported and left as it is"
}

# expect_fetch <root> <status> <stdout>: runs `bench fetch fixtures` from <root>; it must end
# with <status> and print exactly <stdout> (plus a newline unless empty), and nothing to
# standard error when it succeeds. Output goes to $out/stdout and $out/stderr.
expect_fetch() {
  local root="$1" want="$2" expected="$3" status=0
  (cd "$root" && "$bin" fetch fixtures) >"$out/stdout" 2>"$out/stderr" || status=$?
  if [ "$status" -ne "$want" ] || { [ "$want" -eq 0 ] && [ -s "$out/stderr" ]; } ||
    ! diff -u <(if [ -n "$expected" ]; then printf '%s\n' "$expected"; fi) "$out/stdout" >&2; then
    echo "acceptance: bench fetch fixtures ended with status ${status}, expected ${want}:" >&2
    cat "$out/stderr" >&2
    exit 1
  fi
  echo "acceptance: bench fetch fixtures ended with status ${status} as expected"
}

# subset_of <list>: the subset of the test set list <list> with $SUBSET_SEED and
# $SUBSET_MAX_BYTES, header first, as bench/testsets/<set>-subset.csv must hold it.
subset_of() {
  head -n 1 "$1"
  tail -n +2 "$1" | seeded_order "$SUBSET_SEED" | at_most "$SUBSET_MAX_BYTES" | LC_ALL=C sort
}

# sample_of <list>: the sample of the measure split of the test set list <list> with
# $SAMPLE_SEED and $SAMPLE_MAX_BYTES, header first, as bench/testsets/<set>-subset-sample.csv
# must hold it. The split is bench run's: the first ⌈MEASURE_PERCENT %⌉ of the rows in the order
# of its SEED, both read from $SPLIT_SOURCE so that they cannot drift apart.
sample_of() {
  local seed percent rows measured
  seed="$(sed -n 's/^pub const SEED: &str = "\([^"]*\)";$/\1/p' "$SPLIT_SOURCE")"
  percent="$(sed -n 's/^pub const MEASURE_PERCENT: usize = \([0-9][0-9]*\);$/\1/p' "$SPLIT_SOURCE")"
  if [ -z "$seed" ] || [ -z "$percent" ]; then
    echo "docs: no SEED or MEASURE_PERCENT in ${SPLIT_SOURCE}" >&2
    return 1
  fi
  rows=$(($(wc -l <"$1") - 1))
  measured=$(((rows * percent + 99) / 100))
  head -n 1 "$1"
  tail -n +2 "$1" | seeded_order "$seed" | awk -v n="$measured" 'NR <= n' |
    seeded_order "$SAMPLE_SEED" | at_most "$SAMPLE_MAX_BYTES" | LC_ALL=C sort
}

# rest_of <list> <subset>: the rows of the test set list <list> that are not in its subset
# <subset>, header first, in path order, as bench/testsets/<set>-rest.csv must hold it.
rest_of() {
  head -n 1 "$1"
  LC_ALL=C comm -23 <(tail -n +2 "$1" | LC_ALL=C sort) <(tail -n +2 "$2" | LC_ALL=C sort)
}

# check_disjoint <list> <holdout>: no file of the hold-out list <holdout> is in the test set
# list <list>, neither by URL nor by SHA-256. Prints the rows that are, and fails.
check_disjoint() {
  local shared
  shared="$(awk -F, '
    NR == FNR { if (FNR > 1) { url[$2] = 1; sha[$7] = 1 } next }
    FNR > 1 && ($2 in url || $7 in sha) { print FILENAME ":" FNR ": " $1 }' "$1" "$2")"
  if [ -n "$shared" ]; then
    echo "docs: ${2} lists files of ${1} (same URL or SHA-256):" >&2
    echo "$shared" >&2
    return 1
  fi
  echo "docs: ${2} shares no file with ${1}"
}

# Checks the checks: a rest that misses a row, a rest that holds a row of the subset and a
# hold-out list that shares a file with its set (same SHA-256 or same URL) must all be red.
check_testset_probes() {
  step "docs: a wrong rest and a hold-out set sharing a file are red"
  local tmp wrong
  tmp="$(mktemp -d)"
  # Expanded now: $tmp is local to this function.
  trap "rm -rf '${tmp}'" EXIT
  { echo header; probe_row c c 3; probe_row a a 1; probe_row b b 2; } >"${tmp}/set.csv"
  { echo header; probe_row b b 2; } >"${tmp}/subset.csv"
  { echo header; probe_row a a 1; probe_row c c 3; } >"${tmp}/rest.csv"
  { echo header; probe_row a a 1; } >"${tmp}/rest-missing.csv"
  { echo header; probe_row a a 1; probe_row b b 2; probe_row c c 3; } >"${tmp}/rest-subset.csv"
  { echo header; probe_row d d 3; } >"${tmp}/holdout-sha256.csv"
  { echo header; probe_row d c 4; } >"${tmp}/holdout-url.csv"
  if ! rest_of "${tmp}/set.csv" "${tmp}/subset.csv" | diff -q - "${tmp}/rest.csv" >/dev/null; then
    echo "docs: the rest of the probe set is wrong" >&2
    exit 1
  fi
  for wrong in rest-missing rest-subset; do
    if rest_of "${tmp}/set.csv" "${tmp}/subset.csv" | diff -q - "${tmp}/${wrong}.csv" >/dev/null; then
      echo "docs: ${wrong}.csv went green as the rest of the probe set" >&2
      exit 1
    fi
  done
  for wrong in holdout-sha256 holdout-url; do
    if check_disjoint "${tmp}/set.csv" "${tmp}/${wrong}.csv" 2>/dev/null; then
      echo "docs: ${wrong}.csv went green as a hold-out set of the probe set" >&2
      exit 1
    fi
  done
  echo "docs: red as expected: a wrong rest, a hold-out file with a known SHA-256 or URL"
  rm -rf "$tmp"
  trap - EXIT
}

# probe_row <name> <url name> <number>: a row of a probe test set list, the SHA-256 made of
# <number>.
probe_row() {
  printf '%s.jsonl,https://example.org/%s,https://example.org,MIT,x,1,%064d,2026-12-05\n' "$@"
}

# seeded_order <seed>: the rows of a test set list on standard input, in the order of the
# SHA-256 of <seed>, a newline and the path (the first field).
seeded_order() {
  local row
  while IFS= read -r row; do
    printf '%s %s\n' "$(printf '%s\n%s' "$1" "${row%%,*}" | sha256sum | cut -c1-64)" "$row"
  done | LC_ALL=C sort | cut -d' ' -f2-
}

# at_most <bytes>: the rows on standard input in their order, each kept while the total of their
# sizes stays at most <bytes>; a row that would cross it is skipped.
at_most() {
  awk -F, -v max="$1" 'total + $6 <= max { total += $6; print }'
}

# check_testset <list> <min bytes> [<max bytes>]: a test set list (bench/testsets/*.csv): fixed
# header, eight fields, pinned https URL, SPDX license, size, SHA-256, date, unique relative
# paths, total between <min bytes> and <max bytes> (default 800 MB).
check_testset() {
  awk -F, -v list="$1" -v min="$2" -v max="${3:-800000000}" '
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
      if (total < min || total > max) bad("total size " total " bytes outside " min "-" max)
      if (failed) exit 1
      printf "docs: %s ok (%d files)\n", list, NR - 1
    }' "$1"
}

mode="${1:-all}"
[ "$#" -gt 0 ] && shift

case "$mode" in
  changes)
    [ "$#" -le 1 ] || usage
    # Standard output is the one line for $GITHUB_OUTPUT: the build writes to standard error.
    # In doubt every check runs, also when xtask cannot be built or fails.
    if ! { cargo build --locked --quiet -p xtask >&2 && xtask changes "$@"; }; then
      echo "changes: xtask changes failed, every check runs" >&2
      echo "code=true"
    fi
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
