#!/usr/bin/env bash
# Self-test of the benchmark image, run inside it by `scripts/bench-image.sh --selftest`.
#
# Packs and unpacks two small invented JSONL files with every tool, using the commands of
# docs/competitors.md, and prints Markdown: the version of each tool and whether each file came
# back byte-identical. zstd, xz, brotli, bsc, 7-Zip (PPMd), zpaq and paq8px compress bytes, so
# a file that comes back different means a broken image (red); for OpenZL and clp-s "differs" is
# a result, not an error. A tool that
# fails is red, and so is GNU time when it reports no peak memory. Works in a temporary
# directory only and prints no line content (ADR 0010).
set -euo pipefail

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
failed=0

# write_inputs: the invented files to round-trip, in $work/in/, and training samples in
# $work/train/. compact.jsonl is written the way JavaScript and Rust write JSON; formatted.jsonl
# the way Python's json.dumps does, with a CRLF line and no final newline. Single quotes keep
# every backslash as written.
write_inputs() {
  mkdir "$work/in" "$work/train"
  printf '%s\n' \
    '{"type":"user","session":"s1","n":1,"timestamp":"2026-11-01T10:00:00.123Z"}' \
    '{"z":1,"a":2,"m":{"y":true,"b":null},"o":{},"l":[],"s":""}' \
    '{"content":[{"type":"text","text":"café ☃"},{"type":"tool_use","input":{"cmd":"ls"}}]}' \
    '{"x":1.50,"y":1e5,"z":1E+05,"w":-0.0,"f":0.30000000000000004,"c":"\u001b[0m"}' \
    '{"i":2}' >"$work/in/compact.jsonl"
  {
    printf '%s\r\n' '{"type": "user", "text": "café ☃", "path": "a\/b"}'
    printf '%s\n' '{"a": 1, "b": [1, 2], "e": "😀"}'
    printf '%s' '{"n": 3}'
  } >"$work/in/formatted.jsonl"
  local i
  for i in $(seq 1 200); do
    {
      printf '{"type":"assistant","session":"s%d","message":{"content":[%s]}}\n' "$i" \
        "{\"type\":\"tool_use\",\"name\":\"Bash\",\"input\":{\"cmd\":\"ls src/${i}\"}}"
      printf '{"type":"user","session":"s%d","message":{"content":[%s]}}\n' "$i" \
        "{\"type\":\"tool_result\",\"content\":\"total ${i}\"}"
    } >"$work/train/sample-$i.jsonl"
  done
}

# first_match <regex> <command>...: the first part of the command's output that matches.
first_match() {
  local regex="$1" output
  shift
  output="$("$@" 2>&1)"
  if [[ ! $output =~ $regex ]]; then
    echo "selftest: no version in the output of $*" >&2
    return 1
  fi
  printf '%s' "${BASH_REMATCH[0]}"
}

# versions: the versions the image holds. zstd, zli, bsc and paq8px are built from source, so
# they say it themselves (bsc and paq8px in the first line of their usage, which ends with an
# error status); xz, brotli, 7-Zip, zpaq, GNU time and clp-s are packages, so their package
# version is the pinned one.
versions() {
  local zstd_version zli_version bsc_version paq8px_version xz_version brotli_version
  local sevenzip_version zpaq_version clp_version time_version
  zstd_version="$(first_match 'v[0-9]+(\.[0-9]+)+' zstd -V)"
  zli_version="$(first_match '[0-9]+(\.[0-9]+)+' zli --version)"
  bsc_version="$(first_match '[0-9]+(\.[0-9]+)+' sh -c 'bsc 2>&1 | head -n 1')"
  paq8px_version="$(first_match 'v[0-9]+' sh -c 'paq8px 2>&1 | head -n 1')"
  xz_version="$(dpkg-query -W -f '${Version}' xz-utils)"
  brotli_version="$(dpkg-query -W -f '${Version}' brotli)"
  sevenzip_version="$(dpkg-query -W -f '${Version}' 7zip)"
  zpaq_version="$(dpkg-query -W -f '${Version}' zpaq)"
  clp_version="$(dpkg-query -W -f '${Version}' clp-core)"
  time_version="$(dpkg-query -W -f '${Version}' time)"
  printf '%s\n' '| Tool | Version |' '| --- | --- |'
  printf '| %s | %s |\n' zstd "$zstd_version" 'xz (xz-utils)' "$xz_version" \
    brotli "$brotli_version" 'bsc (libbsc)' "$bsc_version" '7-Zip (7zip)' "$sevenzip_version" \
    zpaq "$zpaq_version" paq8px "$paq8px_version" \
    'OpenZL (zli)' "$zli_version" 'clp-s (clp-core)' "$clp_version" 'GNU time' "$time_version"
}

# peak_memory: GNU time must report the peak memory (kilobytes) of a command.
peak_memory() {
  local peak
  env time -f %M -o "$work/peak" xz -9e -c "$work/in/compact.jsonl" >/dev/null
  peak="$(cat "$work/peak")"
  if [[ ! $peak =~ ^[1-9][0-9]*$ ]]; then
    echo "selftest: GNU time reported no peak memory" >&2
    return 1
  fi
  echo "GNU time reports the peak memory of a command: yes"
}

# train: the dictionaries and trained compressors, from the samples in $work/train/.
train() {
  zstd -q --train -r "$work/train" --maxdict=112640 -o "$work/zstd.dict" &&
    zli train --profile lz "$work/train" -o "$work/lz.zli" &&
    zli train --profile zstd "$work/train" -o "$work/zstd.zli" -O "$work/zstd.zd"
}

# One function per command: <input> <directory> packs <input> and unpacks it to <directory>/out.
# Chained with && because errexit does not hold inside a function called in a condition.
zstd_long() {
  zstd -q -19 --long=31 "$1" -o "$2/packed" &&
    zstd -q -d --long=31 "$2/packed" -o "$2/out"
}

zstd_dict() {
  zstd -q -19 --long=31 -D "$work/zstd.dict" "$1" -o "$2/packed" &&
    zstd -q -d --long=31 -D "$work/zstd.dict" "$2/packed" -o "$2/out"
}

xz_9e() {
  xz -9e -c "$1" >"$2/packed" &&
    xz -d -c "$2/packed" >"$2/out"
}

brotli_11() {
  brotli -c -q 11 --large_window=30 "$1" >"$2/packed" &&
    brotli -d -c "$2/packed" >"$2/out"
}

bsc_e2() {
  bsc e "$1" "$2/packed" -b1024 -e2 &&
    bsc d "$2/packed" "$2/out"
}

ppmd() {
  7z a -t7z -m0=PPMd -mx=9 -mmt=1 -bso0 -bsp0 "$2/packed.7z" "$1" &&
    7z e -so -bsp0 "$2/packed.7z" >"$2/out"
}

# zpaq stores the path it was given; the one file below the target directory is the output.
zpaq_m5() {
  zpaq a "$2/packed.zpaq" "$1" -m5 -t1 &&
    zpaq x "$2/packed.zpaq" -to "$2/x" -t1 &&
    find "$2/x" -type f -exec mv {} "$2/out" \;
}

paq8px_8() {
  paq8px -8 "$1" "$2/packed" &&
    paq8px -d "$2/packed" "$2/out"
}

zli_serial() {
  zli compress --profile serial -l 9 "$1" -o "$2/packed" &&
    zli decompress "$2/packed" -o "$2/out"
}

zli_lz() {
  zli compress --compressor "$work/lz.zli" "$1" -o "$2/packed" &&
    zli decompress "$2/packed" -o "$2/out"
}

zli_zstd() {
  zli compress --compressor "$work/zstd.zli" -D "$work/zstd.zd" "$1" -o "$2/packed" &&
    zli decompress -D "$work/zstd.zd" "$2/packed" -o "$2/out"
}

# clp-s writes one file per archive; a fresh archive directory holds exactly one archive.
clp_s() {
  local outs
  clp-s c --single-file-archive --compression-level 19 "$2/archives" "$1" &&
    clp-s x --ordered "$2/archives" "$2/x" &&
    outs=("$2"/x/*.jsonl) &&
    [ "${#outs[@]}" -eq 1 ] && [ -f "${outs[0]}" ] &&
    mv "${outs[0]}" "$2/out"
}

# roundtrip <command as shown> <bytes|any> <function>: runs <function> on every input and
# prints one row each. With `bytes`, a file that comes back different is red.
roundtrip() {
  local shown="$1" expect="$2" run="$3" input name dir result
  for input in "$work"/in/*.jsonl; do
    name="${input##*/}"
    dir="$(mktemp -d "$work/run.XXXXXX")"
    if ! "$run" "$input" "$dir" >"$dir/log" 2>&1; then
      result=failed
      echo "selftest: ${shown} failed on ${name}:" >&2
      cat "$dir/log" >&2
      failed=1
    elif cmp -s "$input" "$dir/out"; then
      result=identical
    else
      result=differs
      if [ "$expect" = bytes ]; then
        echo "selftest: ${shown} must return ${name} byte-identical" >&2
        failed=1
      fi
    fi
    printf '| `%s` | %s | %s |\n' "$shown" "$name" "$result"
  done
}

write_inputs
echo "## Versions"
echo
versions
echo
peak_memory
echo
if ! train >"$work/train.log" 2>&1; then
  echo "selftest: training failed:" >&2
  cat "$work/train.log" >&2
  exit 1
fi
echo "## Round trip of invented JSONL files"
echo
printf '%s\n' '| Command | File | Result |' '| --- | --- | --- |'
roundtrip 'zstd -19 --long=31' bytes zstd_long
roundtrip 'zstd -19 --long=31 -D <trained>' bytes zstd_dict
roundtrip 'xz -9e' bytes xz_9e
roundtrip 'brotli -q 11 --large_window=30' bytes brotli_11
roundtrip 'bsc -b1024 -e2' bytes bsc_e2
roundtrip '7z -m0=PPMd -mx=9' bytes ppmd
roundtrip 'zpaq -m5' bytes zpaq_m5
roundtrip 'paq8px -8' bytes paq8px_8
roundtrip 'zli --profile serial -l 9' any zli_serial
roundtrip 'zli --profile lz <trained>' any zli_lz
roundtrip 'zli --profile zstd <trained> -D' any zli_zstd
roundtrip 'clp-s c --single-file-archive --compression-level 19 / x --ordered' any clp_s
exit "$failed"
