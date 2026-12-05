# Public test set `public-agents`

A public set of real agent trajectories that anybody can download and measure. The repo
holds only the list `bench/testsets/public-agents.csv`; the files go to
`testdata/public-agents/` (git-ignored) with `bench fetch public-agents` (LP-9). Prototypes are
tuned on its [fixed subset](#fixed-subset) only and judged on the [rest of the
set](#rest-of-the-set) and a second public set, the [hold-out set](#hold-out-set)
([ADR 0026](adr/0026-hold-out-test-sets-pinned-as-lists.md)).

Retrieved 2026-12-03 through the Hugging Face API (`/api/datasets?search=…`,
`/api/datasets/<id>`, `/api/datasets/<id>/tree/main?recursive=true`) and the dataset cards.
Every URL is pinned to a commit of the dataset repository, so the bytes cannot change
under the same URL.

## Selection

| Short name | Dataset (revision) | License | Format | Files | Agent |
| --- | --- | --- | --- | --- | --- |
| `claude-code-mimo` | [choucsan/mimo-claude-code-traces-1k][1] (`39cc3fc`) | MIT | `claude-code-session-jsonl`: one file per session, one event per line | 984 | Claude Code-style harness, model `mimo-v2.5-pro` |
| `openhands-swe-bench-lite` | [OpenHands/openhands-evaluation-outputs][2] (`aa89778`) | MIT | `openhands-eval-output-jsonl`: one line per task with the full event history | 3 | OpenHands CodeActAgent on SWE-bench Lite (three runs: function calling, non-function calling, older v1.9) |
| `deepswe-kimi-k2` | [SWE-Factory/DeepSWE-Agent-Kimi-K2-Trajectories-2.8K][3] (`2a2175e`) | MIT | `chat-messages-jsonl`: one line per trajectory, `{"messages": [...]}` | 1 | DeepSWE agent, model Kimi K2 |

Three different formats, all plain JSONL as published (no Parquet, no conversion on our
side). The total is between 300 and 800 MB; sizes per format and in total come from the
list itself:

```sh
awk -F, 'NR>1 {s[$5]+=$6; t+=$6} END {for (f in s) print f, s[f]; print "total", t}' \
  bench/testsets/public-agents.csv
```

### Columns of the list

`path,url,source,license,format,size_bytes,sha256,retrieved_at`

- `path`: target path below `testdata/public-agents/`; `<short name>/<path in the dataset>`,
  so files with the same name (`output.jsonl`) do not collide.
- `url`: direct download URL, pinned to the dataset revision.
- `source`: the dataset page.
- `license`: SPDX identifier from the dataset card.
- `format`: one of the three format names above.
- `size_bytes`, `sha256`: from the Hugging Face file tree (the LFS object id is the SHA-256
  of the file); for the files of `claude-code-mimo`, which are not stored in LFS, the
  SHA-256 was computed after a download. `bench fetch` checks every download against it.
- `retrieved_at`: date the entry was checked.

`scripts/ci.sh docs` checks the list: header, field count, unique relative paths, https
URLs, allowed licenses, size, SHA-256, date and the 300 to 800 MB total.

## Why these sources

- **`claude-code-mimo`** is the closest public data to real Claude Code transcripts: the
  same event envelope (`type`, `uuid`, `parentUuid`, `sessionId`, `timestamp`, `message`,
  `toolUseResult`, …), `tool_use` and `tool_result` blocks, one session per file. Limits:
  the card says the traces were converted and that `uuid`, `parentUuid`, `requestId`,
  `cwd`, `version` and `gitBranch` are generated deterministically, so these fields are more
  regular than in real logs. The files contain no image blocks, every file ends with a newline
  and none contains a CR. The smallest part of the set by bytes, but many short files, which
  tests per-file overhead and dictionaries.
- **`openhands-swe-bench-lite`** are evaluation outputs written by OpenHands itself, not
  converted for training: very long lines (one task with its whole history, tool calls,
  command outputs and `metadata` including `llm_config` repeated on every line). Three runs
  with different agent versions and models give variation in the same format.
- **`deepswe-kimi-k2`** is the common chat-messages format (`system`, `user`, `assistant`
  roles) used by many SWE agent datasets. The system prompt with the tool descriptions is
  repeated on every line, which is the main redundancy in Claude Code transcripts as well.
  Tool outputs are `user` messages.

None of the three contains base64 images, so this set says nothing about images in
transcripts; that has to be checked on private data (LP-15) and on the
[set with screenshots](#logs-with-screenshots-public-agents-screens).

## Candidates not selected

- **Parquet only** (not real logs for bit-exactness, would count only for size):
  `nebius/SWE-agent-trajectories`, `nebius/SWE-rebench-openhands-trajectories`,
  `nebius/SWE-rebench-leaderboard-trajectories`, `SWE-bench/SWE-smith-trajectories`,
  `nvidia/SWE-Zero-openhands-trajectories`, `nvidia/SWE-Hero-openhands-trajectories`,
  `SWE-Gym/OpenHands-SFT-Trajectories`, `SWE-Gym/OpenHands-Sampled-Trajectories`. They
  are licensed CC-BY-4.0 or MIT and could be added later as a size-only set, but they are
  table exports, so a byte-exact round trip on them proves nothing about logs.
- **License does not clearly allow it:** datasets with no license or `other`
  (for example `nlile/misc-merged-claude-code-traces-v1`, `lukakuma/web-trajectories-*`)
  and non-commercial share-alike sets (`search-swe/trajectories`, CC-BY-NC-SA-4.0).
- **Too large:** the other OpenHands runs in the same dataset, in particular two single
  files of 640 MB and 2.2 GB; three runs already cover the format.

## Downloading and checking

In the benchmark image, with Docker only ([tools.md](tools.md)):

```sh
scripts/bench-image.sh --fetch public-agents
```

It runs `bench fetch public-agents` in the image, the only step with network: the repository
is mounted read-only, and only `testdata/` and `bench/testsets/` (for the lock file) are
writable ([ADR 0016](adr/0016-one-command-per-step-in-the-image.md)). Without the image,
`cargo run --release -p bench -- fetch public-agents` does the same from the repository root,
with `curl` on `PATH`. It puts every file of the list into `testdata/public-agents/` and keeps a download only when
its SHA-256 matches. The lock file `bench/testsets/public-agents.lock` (committed, one line
`<sha256>  <path>` per file) was written by the first run; every run checks list, lock file
and the files on disk against each other. A file that is missing is downloaded again, a file
that changed is reported and never replaced, and the command then fails. The same check without
`bench` ([ADR 0011](adr/0011-bench-fetch-with-curl-and-a-lock-file.md)):

```sh
cd testdata/public-agents && sha256sum -c ../../bench/testsets/public-agents.lock
```

`cargo run --release -p bench -- inventory testdata/public-agents` then counts files, lines and
bytes per source.

## Fixed subset

`bench/testsets/public-agents-subset.csv` is a fixed subset of about 100 MB, for a
measurement that must stay short: the rows of `public-agents.csv` in the order of the SHA-256
of the seed `agentar-subset-1`, a newline and the path
(`printf 'agentar-subset-1\n%s' <path> | sha256sum`), each kept while the total stays at most
100 000 000 bytes (a file that would cross it is skipped), listed in path order. It holds 498
files of the Claude Code sessions and one OpenHands run, 99 997 961 bytes, so two of the three
formats. `scripts/ci.sh docs` checks that the list is exactly this selection; a change to
`public-agents.csv` needs a new subset, a new [rest](#rest-of-the-set) and new lock files in the
same change.

```sh
scripts/bench-image.sh --fetch public-agents-subset   # into testdata/public-agents-subset/
scripts/bench-image.sh --run public-agents-subset
```

## Fixed sample

`bench/testsets/public-agents-subset-sample.csv` is a fixed sample of whole files from the
measure split of the subset, for tools too slow for the subset: paq8px, the upper bound from
context mixing ([ADR 0023](adr/0023-stronger-text-compressors-in-the-bar.md)). It is the
measure split that `bench run public-agents-subset` measures (seed `agentar-split-1`, the first
⌈20 %⌉ of the 499 files, [measuring.md](measuring.md#split)), its rows in the order of the
SHA-256 of the seed `agentar-sample-1`, a newline and the path
(`printf 'agentar-sample-1\n%s' <path> | sha256sum`), each kept while the total stays at most
4 000 000 bytes (a file that would cross it is skipped), listed in path order.

| | Files | Bytes |
| --- | --- | --- |
| measure split of the subset | 100 | 85 563 382 |
| of them Claude Code-style sessions | 99 | 3 525 169 |
| of them the OpenHands run | 1 | 82 038 213 |
| **sample** | **99** | **3 525 169** |

The OpenHands file alone crosses the limit, so the sample is every session of the measure
split: 99 files from 10 task categories of the dataset, 2 355 to 267 865 bytes each, about
3.5 MB, one format (`claude-code-session-jsonl`), no base64 images. The limit is not reached, so
the seed only decides which sessions stay when the limit is lowered (not below 2 MB, if a
paq8px run no longer fits 30 minutes). On a machine with an Intel Core i3-12100, `paq8px -8`
packed the sample in 601 s and unpacked it in 539 s, 19 minutes together
([report](../results/2026-12-04-public-agents-subset-sample/report.md)), so the limit stays. Being part of the measure split, no dictionary that
`bench run public-agents-subset` trains has seen these files. `scripts/ci.sh docs` checks that the list is
exactly this selection, reading the split seed and share from `bench/src/run/split.rs`, and that
it holds at least 2 000 000 bytes; a change to the subset needs a new sample and lock file in the
same change.

The tools for it are [`results/tools-public-agents-subset-sample.json`](../results/tools-public-agents-subset-sample.json):
the bar `zstd -19 --long=31`, `xz -9e`, the four text compressors of ADR 0023 with the
settings of the built-in list, and `paq8px -8` as one tar only. In the benchmark image, from
the repository root:

```sh
scripts/bench-image.sh --fetch public-agents-subset-sample
scripts/bench-image.sh --run public-agents-subset-sample \
  --tools results/tools-public-agents-subset-sample.json
```

## Rest of the set

`bench/testsets/public-agents-rest.csv` holds the files of `public-agents` outside the fixed
subset: the rows of `public-agents.csv` that are not in `public-agents-subset.csv`, in path
order. No prototype is tuned on them ([ADR 0022](adr/0022-competing-prototypes-the-best-result-wins.md),
rule 4). `scripts/ci.sh docs` checks that the list is exactly this selection; its lock file
holds the lines of `public-agents.lock` that are not in `public-agents-subset.lock`.

| | Files | Bytes |
| --- | --- | --- |
| `claude-code-mimo` | 486 | 22 103 228 |
| `openhands-swe-bench-lite` | 2 | 250 257 844 |
| `deepswe-kimi-k2` | 1 | 237 391 034 |
| **rest** | **489** | **509 752 106** |

`scripts/bench-image.sh --fetch public-agents-rest` downloads it into
`testdata/public-agents-rest/`. When `testdata/public-agents/` is there already, hard links save
the download, and the fetch then only checks:

```sh
tail -n +2 bench/testsets/public-agents-rest.csv | cut -d, -f1 | while read -r path; do
  mkdir -p "testdata/public-agents-rest/${path%/*}"
  ln "testdata/public-agents/${path}" "testdata/public-agents-rest/${path}"
done
scripts/bench-image.sh --fetch public-agents-rest
```

`scripts/bench-image.sh --run public-agents-rest` measures it like any other test set, but only
for the comparison report of all prototypes ([ADR 0026](adr/0026-hold-out-test-sets-pinned-as-lists.md)).

## Hold-out set

`bench/testsets/public-agents-holdout.csv` is a second public test set that no prototype is
developed or tuned on ([ADR 0022](adr/0022-competing-prototypes-the-best-result-wins.md),
rule 4). It was chosen on 2026-12-05, before the first prototype was tuned, and is measured only
by the comparison report of all prototypes
([ADR 0026](adr/0026-hold-out-test-sets-pinned-as-lists.md)). Found like `public-agents`,
through the Hugging Face API and the dataset cards; every URL is pinned to a commit.

| Short name | Dataset (revision) | License | Format | Files | Agent and model |
| --- | --- | --- | --- | --- | --- |
| `cooperbench-claude-code` | [CooperBench/qwen9b-solo-claude-code][4] (`7394d24`) | MIT | `claude-code-session-jsonl` | 345 | Claude Code itself, model Qwen3.5-9B, coding tasks in 26 open-source repositories |
| `kernelbench-hard` | [Infatoshi/kernelbench-hard-traces][5] (`c2c764c`) | MIT | `claude-code-session-jsonl` | 244 | 16 harness and model routes (Claude Code with Claude, GLM, DeepSeek, MiniMax, Kimi and other models; Codex, Gemini, Grok, Cursor) writing GPU kernels |
| `pi-mono-sessions` | [thomasmustier/pi-mono-sessions][6] (`c69a50c`) | MIT | `pi-session-jsonl` | 150 | Pi coding agent with models of Anthropic, OpenAI, Google and Moonshot |

The files are taken by rule, not one by one:

- `cooperbench-claude-code`: every `solo/<repo>/<task>/<features>/solo_session.jsonl` that is not
  empty (23 are). Not the `solo_stream.jsonl` next to them: the same runs again, as streamed
  output.
- `kernelbench-hard`: every `.jsonl` in the folders `h100/`, `b200/` and `rtx3090/`. The 496 runs
  at the top level (386 MB) would cross 600 MB.
- `pi-mono-sessions`: every session file, not `manifest.jsonl` (the index of the upload tool).

Why these sources:

- **`cooperbench-claude-code`** are the session files as Claude Code writes them, not converted:
  the event types and fields of the real tool (`queue-operation`, `last-prompt`,
  `toolUseResult`, …), which the converted `claude-code-mimo` traces only imitate. Another model
  (Qwen3.5-9B) and other tasks.
- **`kernelbench-hard`** has many models and harnesses in one format, with long sessions in
  another domain (CUDA and Triton kernels, compiler and benchmark output). The card says the
  runs of harnesses other than Claude Code were converted to the Claude Code session format and
  secrets redacted.
- **`pi-mono-sessions`** is another harness with its own format: entries linked as a tree
  through `id` and `parentId`, with model changes and compaction summaries. Real sessions on one
  open-source project, redacted and reviewed by the uploader, images removed from the shared
  copy.

No dataset is in both sets, and `scripts/ci.sh docs` checks that no file of the hold-out list is
in `public-agents.csv` (same URL or SHA-256) and that it holds 200 to 600 MB. Every file ends
with a newline, none contains a CR and every line is valid JSON (checked once after the
download). Files, lines and bytes per source
(`cargo run --release -p bench -- inventory testdata/public-agents-holdout`):

| source | files | lines | bytes |
| :--- | ---: | ---: | ---: |
| `cooperbench-claude-code` | 345 | 70 441 | 189 961 636 |
| `kernelbench-hard` | 244 | 127 504 | 229 641 924 |
| `pi-mono-sessions` | 150 | 12 680 | 60 568 262 |
| **total** | **739** | **210 625** | **480 171 822** |

```sh
scripts/bench-image.sh --fetch public-agents-holdout   # into testdata/public-agents-holdout/
```

Not selected for the hold-out set:

- the `solo_stream.jsonl` files of the same CooperBench runs (361 MB), see above;
- `jedisct1/security-audits` (Swival agent, MIT): 35 000 files and 1.7 GB, no folder that fits;
- `Inferact/codex_swebenchpro_traces` (Codex, MIT): one JSON file, not JSONL;
- `thomasmustier/codex-computer-use-mcp-sessions`: Pi sessions as well, 3.6 MB;
- Parquet only: `Kwai-Klear/SWE-smith-mini_swe_agent_plus-trajectories-66k`,
  `lambda/hermes-agent-reasoning-traces`, `JetBrains-Research/agent-trajectories-*`;
- no license, `other` or gated: `armand0e/kimi-k2.6-claude-code-traces`,
  `ChrisDing1105/unified-agent-trajectories`, `LANA-research/LANA-Code-Agent-Trajectories`;
- archives: `agent-evals/hal_traces` (zip files, 113 GB).

## Logs with screenshots: `public-agents-screens`

The sets above hold almost no images, but agent sessions can carry screenshots as base64 inside
the JSON, and then the screenshots are a large part of the bytes
([measuring.md](measuring.md#base64-images)). `public-agents-screens` is a third public set for
this class of logs: surveyed in LP-48, pinned as the list `bench/testsets/public-agents-screens.csv`
and its lock file in LP-49. Surveyed 2026-12-05 through the Hugging Face API and the dataset
cards, like the other sets; every URL of the list is pinned to the commit of the dataset
repository given below.

```sh
scripts/bench-image.sh --fetch public-agents-screens   # into testdata/public-agents-screens/
cd testdata/public-agents-screens && sha256sum -c ../../bench/testsets/public-agents-screens.lock
```

The list has the [columns of `public-agents`](#columns-of-the-list). `size_bytes` and, for the
files stored in LFS, the SHA-256 come from the Hugging Face file tree of the pinned revision;
the SHA-256 of every other file was computed from a download of it, and the LFS ones were
checked the same way. The lock file was written by the first `bench fetch public-agents-screens`,
which downloaded all 137 files in about a minute. `scripts/ci.sh docs` checks the list like the
other full sets: header, fields, pinned https URLs, allowed licenses and 300 to 800 MB in total.

### How the sources were found

- Searches for browser and computer-use agent data (`computer-use`, `browser-use`, `osworld`,
  `webarena`, `gui-agent`, `playwright`, `web-trajectories`, `screenshot`, …), and all 711
  datasets tagged `format:agent-traces`. Of these, 130 carry a license that the test set lists
  allow (MIT, Apache-2.0, BSD-3-Clause, CC-BY-4.0, CC0-1.0).
- Of each such dataset with at least 2 MB of JSONL, up to five files were sampled (their first
  3 MB) and the base64 strings counted that start with the signature of a PNG, JPEG, WebP or GIF
  file. 25 datasets held images; the strongest were downloaded whole and counted completely.
- Most public browser and computer-use benchmarks do not fit: they store screenshots as separate
  files (image folders, zip or tar archives, videos) or as Parquet tables, or have no license.
  The agents that do embed screenshots in their logs are mostly coding agents that look at their
  own work: renders, web apps in a headless browser, the desktop.

### Sources

| Short name | Dataset (revision) | License | Format | Files | Agent and images |
| --- | --- | --- | --- | --- | --- |
| `oneshot-3d` | [cfahlgren1/oneshot-3d-bench-traces][7] (`509ee41`) | CC-BY-4.0 | `claude-code-session-jsonl` (8 files below `*/claude-code/`), `codex-session-jsonl` (8 files below `*/codex/`) | 16 | Claude Code and Codex with eight models building a 3D model in one shot, checking their own renders as screenshots |
| `neurips26-repro` | [chans/neurips26-repro-traces][8] (`d3c870e`) | CC-BY-4.0 | `claude-code-session-jsonl` (24 files), `hub-session-trace-jsonl` (6 files in the Hub's Session Trace Simple Format, which start with a line of `"type":"session"`) | 30 | long sessions reproducing machine learning papers; screenshots of web apps and figures between text work |
| `pine-of-glass` | [thomasmustier/pine-of-glass-sessions][9] (`6a335bc`) | MIT | `pi-session-jsonl` | 84 | Pi (and five Amp threads converted to Pi's format) building a web app; screenshots of the app |
| `pi-computer-use` | [thomasmustier/pi-computer-use-sessions][10] (`8353644`) | MIT | `pi-session-jsonl` | 6 | Pi with a computer-use tool; full-desktop screenshots |
| `fable-5-boeing-747` | [victor/fable-5-boeing-747-trace][11] (`e146afb`) | MIT | `claude-code-session-jsonl` | 1 | one long Claude Code session in a loop of headless screenshots of a Three.js scene |

The files are taken by rule:

- `oneshot-3d`: every `.jsonl` below `*/claude-code/` and `*/codex/`, not the twelve Pi sessions
  below `*/pi/` (406.5 MB, 97 % images): they would push the set above 800 MB, and
  `pine-of-glass` and `pi-computer-use` already cover Pi's format.
- `pine-of-glass` and `pi-computer-use`: every session file, not `manifest.jsonl`.
- `neurips26-repro`: every `.jsonl`; `fable-5-boeing-747`: `trace.jsonl`.

As in the other lists, the path of a file is `<short name>/<path in the dataset>`, so each source
is one folder of `testdata/public-agents-screens/`. None of these datasets is in `public-agents`
or `public-agents-holdout`. Every file ends with a newline, none contains a CR, and every line is
valid JSON (checked once after the download). Files, lines and bytes per source
(`cargo run --release -p bench -- inventory testdata/public-agents-screens`):

| source | files | lines | bytes |
| :--- | ---: | ---: | ---: |
| `fable-5-boeing-747` | 1 | 1 311 | 31 572 932 |
| `neurips26-repro` | 30 | 24 150 | 165 923 026 |
| `oneshot-3d` | 16 | 5 608 | 256 615 587 |
| `pi-computer-use` | 6 | 62 | 2 972 090 |
| `pine-of-glass` | 84 | 21 279 | 146 387 719 |
| **total** | **137** | **52 410** | **603 471 354** |

Images, counted once during the survey (every base64 run of at least 1000 characters that
starts with the signature of an image file, whatever its key):

| source | PNG | JPEG | distinct images | image bytes | image share | of them repeated |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `fable-5-boeing-747` | 180 | 88 | 134 | 29 377 016 | 93.0 % | 46.5 % |
| `neurips26-repro` | 338 | 22 | 171 | 79 646 568 | 48.0 % | 24.5 % |
| `oneshot-3d` | 232 | 299 | 302 | 233 701 410 | 91.1 % | 14.5 % |
| `pi-computer-use` | 12 | 0 | 10 | 2 895 784 | 97.4 % | 16.0 % |
| `pine-of-glass` | 90 | 0 | 83 | 48 229 132 | 32.9 % | 5.5 % |
| **total** | **852** | **409** | **700** | **393 849 910** | **65.3 %** | **16.8 %** |

"Repeated" is the share of all bytes taken by copies of an image seen before in the same source.
No source holds WebP or GIF images. Most images are between about 600×340 and 2000×1600 pixels; the
computer-use sessions hold full-desktop screenshots of 1920×1080.

Why these sources:

- **`oneshot-3d`** is the largest permissively licensed source of real sessions with
  screenshots, and holds two native formats with eight models; the agents inspect their own
  results through screenshots again and again, as agents that test user interfaces do.
- **`neurips26-repro`** is the closest to a mixed working transcript: long sessions where
  screenshots come between reading, coding and command output, about half of the bytes.
- **`pine-of-glass`** adds Pi's format with a lower image share (a third), from real work on one
  open-source project; some images were removed from the shared copy by the uploader.
- **`pi-computer-use`** are the only permissively licensed computer-use sessions found with the
  screenshots inside the log; small, but the real case of full-desktop screenshots.
- **`fable-5-boeing-747`** is one long session with many small screenshots, each stored twice.

### What the formats mean for packing and measuring

- **Claude Code** writes an image as `{"type":"image","source":{"type":"base64",…,"data":"…"}}`
  in the tool result and then again in `toolUseResult` as `{"type":"image","file":{"base64":"…",
  …}}`, in the same line: every screenshot is stored twice.
- **Codex** writes `{"type":"input_image","image_url":"data:image/png;base64,…"}`, and its tool
  outputs can hold images as escaped JSON inside a string (`\"data\":\"…\"`).
- **Pi** writes `{"type":"image","data":"…","mimeType":"image/png"}`.
- In `fable-5-boeing-747` and in 27 of the 30 files of `neurips26-repro`, the JSON is written with
  a space after `,` and `:`, not compact as Claude Code writes it: the uploaders wrote the lines
  again. Bit-exactness holds on them as on any file, but their syntax bytes differ from native
  logs.
- The first image rule of `bench` (`"data":"…"`, compact, [ADR 0021](adr/0021-base64-images-counted-and-measured-apart.md))
  found only part of these images: 333 images with 90 677 764 bytes, 15.0 % of the set. It
  missed data URLs (Codex), the second copy under `file.base64` (Claude Code) and every image
  in spaced JSON. Since LP-63 an image is found by the signature of its file, whatever its key
  ([ADR 0036](adr/0036-images-found-by-their-file-signature.md)), and `bench analyze` counts
  the images of the table above: 1 261 images with 393 849 910 bytes, 65.3 %, the same per
  source (`cargo run --release -p bench -- analyze testdata/public-agents-screens`). The base64
  class of `bench analyze` (any key, 64 characters or more) holds 52.2 % of the bytes, and most
  second copies land in "long strings seen before in the same file".

### Candidates not selected

- `Valen-Team/Roller-WildClawBench-Trajectories` (MIT, 6.9 GB of JSONL): its images are inputs
  of the tasks (photos, posters, puzzles), not screenshots; 65 % images in a sample of eight
  files. A possible later set for "images, not screenshots".
- `armand0e/claude-fable-5-claude-code` (MIT, 75 MB, also uploaded again under three other
  names) and `AlinCiocan/fable-5-claude-code-traces` (CC-BY-4.0, 50 MB): 41 % and 24 % images,
  mostly small (320×180 is the most common size), sessions pooled from several people.
- `thomasmustier/codex-computer-use-mcp-sessions` (MIT, 3.6 MB): images in one of five sessions.
- `woxQAQ/pi-web` (MIT, 61 MB): 0.2 % images in the sample.
- `pedroreoli/argos-computer-use-mcp` (Apache-2.0): computer-use tool calls without images.
- Screenshots as separate files, archives, videos or Parquet:
  `xlangai/ubuntu_osworld_verified_trajs` (zip files, 495 GB),
  `Hongliang1997/WebVoyager-Trajectories-GPT-4V`, `mlfoundations-cua-dev/osworld-trajectories`,
  `webarena-x/webarena-infinity-trajectories`, `AGuyWithAnAI/computer-use-large` (videos),
  `gui-wm/agentnet-success-v1` (Parquet).
- No license or `other`: `OpenHandsCommunity/eval-output-webarena` (three single files of 9 to
  12 GB), `WebArena-Pro/neurips_2026_traces_generic_agent` (tar files), `lukakuma/web-trajectories-*`.

## Using the data

The datasets of `public-agents` and the hold-out set are MIT-licensed, which allows downloading,
copying and measuring. The set with screenshots adds two CC-BY-4.0 datasets, which allow the
same with attribution: its list names the source of every file.
The trajectories contain text from public GitHub repositories (SWE-bench tasks and other
open-source projects) and model outputs; some sessions of the hold-out set also hold paths and
host names of the machines they ran on, as their cards say. Nothing from these files goes into
the repo, reports or logs: `bench` prints numbers only.

[1]: https://huggingface.co/datasets/choucsan/mimo-claude-code-traces-1k
[2]: https://huggingface.co/datasets/OpenHands/openhands-evaluation-outputs
[3]: https://huggingface.co/datasets/SWE-Factory/DeepSWE-Agent-Kimi-K2-Trajectories-2.8K
[4]: https://huggingface.co/datasets/CooperBench/qwen9b-solo-claude-code
[5]: https://huggingface.co/datasets/Infatoshi/kernelbench-hard-traces
[6]: https://huggingface.co/datasets/thomasmustier/pi-mono-sessions
[7]: https://huggingface.co/datasets/cfahlgren1/oneshot-3d-bench-traces
[8]: https://huggingface.co/datasets/chans/neurips26-repro-traces
[9]: https://huggingface.co/datasets/thomasmustier/pine-of-glass-sessions
[10]: https://huggingface.co/datasets/thomasmustier/pi-computer-use-sessions
[11]: https://huggingface.co/datasets/victor/fable-5-boeing-747-trace
