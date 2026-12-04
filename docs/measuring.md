# Measuring: `bench run`

`bench run <testset>` measures every tool of a list on a test set and writes the numbers that
every later table and report is made from
([ADR 0013](adr/0013-bench-run-measures-in-the-image.md)). It runs in the benchmark image,
where the tools are at fixed versions ([tools.md](tools.md)):

```sh
cargo run --release -p bench -- fetch public-agents   # the test set, into testdata/public-agents/
scripts/bench-image.sh --run public-agents            # builds the image, runs bench run in it
```

`scripts/bench-image.sh --run <testset>` builds the image with `bench` in it and runs
`bench run <testset>` without network, as the calling user, with the repository as working
directory and `testdata/` read-only. `bench run` reads `testdata/<testset>/`, works in
`results/raw/<date>-<testset>/` (git-ignored, removed at the end) and writes
`results/<date>-<testset>/values.json` and `values.md`; a second run on the same day replaces
them. It prints the Markdown table, and it fails when a run failed or an input file is no
longer what it was before the run (the results are written then too).

The output holds numbers, tool names, versions and commands only, never a file name or line
content, so it can run on private logs and be posted.

## Tools

The built-in list is [`bench/tools.json`](../bench/tools.json); `--tools <FILE>` reads another
file with the same layout. Later tools (OpenZL, clp-s, the prototype) are added to the list.

| Tool | Files | What it is |
| --- | --- | --- |
| `zstd -19 --long=31` | all | the bar to beat |
| `xz -9e` | all | the strongest common byte compressor |
| `zstd -19 --long=31 (measure split)` | measure | the same as the first, on the files the dictionaries are measured on |
| `zstd -19 --long=31 -D 110 KiB` | measure | with a dictionary of 110 KiB (the zstd default) |
| `zstd -19 --long=31 -D 1 MiB` | measure | with a dictionary of 1 MiB |

Each entry has these fields; the commands run with `sh -c` and find their paths in
environment variables:

| Field | Meaning |
| --- | --- |
| `name` | shown in the results; unique |
| `version` | prints the version; the first line that is not empty is kept |
| `threads` | threads the tool is told to use, as `$THREADS` (all built-in entries: 1) |
| `files` | `all` or `measure` (see [Split](#split)) |
| `train` | optional: writes the dictionary `$DICT` from the samples in the directory `$SAMPLES`; only with `"files": "measure"` |
| `pack` | packs `$IN` into `$OUT` (`$DICT` is set too) |
| `unpack` | unpacks `$IN` into `$OUT` |

Threads split the input into blocks, which costs size, and xz 5.6 and later use all cores
unless told otherwise. The built-in entries say `-T1` through `$THREADS`, training included,
so every number is single-threaded and comparable. Training also gets `-19`, so zstd tunes the
dictionary for the level it is used with.

In per-file mode `$IN` is the original file. A command must leave it as it is: in the image
`testdata/` is read-only, and outside it `bench run` checks the size and SHA-256 of every input
again after the last tool and fails when one changed (`inputs_changed`).

## Modes

Every tool runs twice:

- **tar**: the files as one tar archive (POSIX ustar, files in path order, mode 0644, owner 0,
  time 0, so the same files always give the same bytes), packed and unpacked once. Paths up to
  255 bytes fit; a longer one fails the run.
- **per-file**: every file packed and unpacked on its own. Sizes and times are added up; the peak
  memory is the largest of all calls.

After unpacking, the SHA-256 of every file is compared with the original; in tar mode the
unpacked archive must also end exactly where it ended before. A tool that changes a byte is
counted in `files_identical`, never hidden.

## Split

Tools that train a dictionary train on 80 % of the files and are measured on the other 20 %,
so they never see the files they are measured on. The files are ordered by the SHA-256 of the
seed `agentar-split-1`, a newline and their path below `testdata/<testset>/`; the first
⌈20 %⌉ are the measure split, the rest trains. The split depends on the paths only, not on the
order or the contents of the files. Training files are cut at line boundaries into samples of
at most 64 KiB (a longer line is one sample), written to `$SAMPLES`. The dictionary counts in
the size of every run of its tool.

zstd needs many samples to train: on the invented fixtures (two training files) it stops with
`nb of samples too low`, and the dictionary runs fail. The public test set has enough.

## What is measured

| Value | How |
| --- | --- |
| size | the bytes of the packed output, plus the dictionary |
| pack and unpack time | wall clock from start to end of each call, measured by `bench`; it includes starting GNU time and `sh` (about a millisecond per call) |
| peak memory | the largest resident set of the call, from GNU time (`time -f %M`) |
| threads | as given in the list |
| bit-exactness | SHA-256 of every file after unpacking against the original |

## `values.json`

An example with every field, from invented values:
[`bench/tests/golden/run-values.json`](../bench/tests/golden/run-values.json), and the table
made from it: [`run-values.md`](../bench/tests/golden/run-values.md). The layout:

```json
{
  "format": 1,
  "testset": "public-agents",
  "date": "2026-12-04",
  "machine": { "cpu": "…", "logical_cores": 4, "memory_kib": 8000000 },
  "split": {
    "seed": "agentar-split-1", "measure_percent": 20,
    "train_files": 790, "train_bytes": 0, "measure_files": 198, "measure_bytes": 0
  },
  "inputs_changed": 0,
  "tools": [
    { "name": "xz -9e", "version": "xz (XZ Utils) 5.8.1", "threads": 1, "files": "all",
      "train": null, "pack": "…", "unpack": "…" }
  ],
  "runs": [
    { "tool": "xz -9e", "mode": "tar", "files": "all", "file_count": 988,
      "original_bytes": 0, "threads": 1,
      "packed_bytes": 0, "dictionary_bytes": 0, "total_bytes": 0,
      "train_seconds": null, "train_peak_kib": null,
      "pack_seconds": 0.0, "pack_peak_kib": 0, "unpack_seconds": 0.0, "unpack_peak_kib": 0,
      "files_identical": 988 }
  ]
}
```

| Field | Meaning |
| --- | --- |
| `format` | version of this layout; raised when a field changes its meaning or goes |
| `testset`, `date` | the test set and the day of the run (UTC) |
| `machine` | CPU model (`/proc/cpuinfo`), threads the process may use (as `nproc`), `MemTotal` of `/proc/meminfo` in KiB; `null` where unknown |
| `split` | the seed, the measured share and the files and bytes on each side |
| `inputs_changed` | input files whose size or SHA-256 differed after the run; anything but 0 spoils the run |
| `tools` | every entry of the list as run, with the version it printed (`null` when that failed) |
| `runs` | one per tool and mode, in the order of the list, tar before per-file |
| `file_count`, `original_bytes` | the files the run measured and the sum of their sizes, the base of every ratio |
| `packed_bytes`, `dictionary_bytes`, `total_bytes` | packed output, dictionary (0 without one) and both together: what is compared |
| `train_seconds`, `train_peak_kib` | the training of the tool's dictionary (the same in both modes), `null` without one |
| `pack_seconds`, `pack_peak_kib`, `unpack_seconds`, `unpack_peak_kib` | wall-clock seconds and peak memory in KiB |
| `files_identical` | files whose SHA-256 after unpacking is the original's |
| `error` | instead of the numbers, when a step failed: `version`, `train`, `tar`, `pack` or `unpack`, and why |

`values.md` has the same numbers as Markdown tables: machine, tools with versions and
commands, split and changed inputs, and one row per run with the ratio
`original bytes / total bytes`.

`scripts/ci.sh tests` runs `bench run` on the fixtures with stand-ins for the tools, and
`scripts/ci.sh acceptance` does the same with the release build and checks `values.json`
and `values.md`.
