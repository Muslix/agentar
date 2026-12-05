# Structure analysis: `bench analyze`

`bench analyze <dir>` counts where the bytes of agent logs are, so we know what a
structure-aware packer can gain over zstd ([ADR 0012](adr/0012-bench-analyze-byte-classes.md)).
Sources and file order are those of `bench inventory`: every subdirectory of `<dir>` is one
source, files directly in `<dir>` form the source `.`, and files are read in sorted path order.
The output holds numbers and source names only, never file names or line content, so it can be
run on private logs and posted.

```sh
cargo run --release -p bench -- analyze testdata/public-agents/          # Markdown table
cargo run --release -p bench -- analyze testdata/public-agents/ --json   # byte counts
```

`bench run <testset>` writes both into `results/<date>-<testset>/analysis.md` and
`analysis.json`, next to its measurement, so `scripts/bench-image.sh --run <testset>` analyses
and measures in the image with one command ([measuring.md](measuring.md),
[ADR 0016](adr/0016-one-command-per-step-in-the-image.md)). In the image, `bench analyze` runs
alone as `docker run --rm --network none --volume "$PWD:/work:ro" agentar-bench bench analyze
testdata/<testset>`.

## Classes

Every byte of every line lands in exactly one class; the shares of a column add up to 100 %
(give or take rounding). Lines end with a newline byte; a last line without one counts too.

| Class | Bytes |
| --- | --- |
| keys and syntax | keys with their quotes, the quotes of string values, `{}[]:,`, whitespace and the newline of every JSON line |
| long strings seen before in the same file | string values of 64 bytes or more (between the quotes, escapes as written) that occurred earlier in the same file |
| long strings seen before in another file | the same, when they occurred earlier only in another file of the run |
| base64 | strings of at least 64 base64 characters (standard or URL-safe alphabet, padding optional), alone or after `data:<type>;base64,`; they must contain an uppercase letter, a lowercase letter and a digit, so hex digests and long words do not count |
| tool outputs | string, number, `true`, `false` and `null` values below a tool output field (see below) |
| timestamps | ISO 8601 date and time strings (`2026-11-02T09:14:03.120Z`, space instead of `T`, optional fraction and offset), and numbers that read as a Unix time in seconds, milliseconds, microseconds or nanoseconds (10, 13, 16 or 19 digits, up to the year 2100) |
| UUIDs | strings of 8-4-4-4-12 hex digits, either case |
| other values | every other value |
| lines not JSON | every byte of a line that is not valid UTF-8 JSON (RFC 8259), is empty, or is nested deeper than 128 levels |

For a value, the first class in this order that fits wins: seen before (same file, then
another file), base64, timestamp, UUID, tool output, other. So a tool output that repeats an
earlier one counts as repeated, and only its first occurrence as tool output.

Below the classes, the table shows the bytes, files and lines of each source, the lines that
are not JSON and the **lines without a format**: JSON lines that no format in the list matched.
Their tool outputs count as other values; a high number there means the formats list needs an
entry for those logs.

The last rows count the **base64 images** of each source apart from the classes: their number,
their bytes and their share of all bytes (`base64_images` with `strings` and `bytes` in the
JSON). An image is a run of 1000 or more base64 characters, under any key, whose start decodes to
a PNG, JPEG, GIF or WebP file, in any line, JSON or not; the rule is in
[measuring.md](measuring.md#base64-images). Its bytes are also in a class,
usually base64 or, when the same image came before, a long string seen before.

## Tool output fields per format

Which fields hold tool outputs depends on the agent. The built-in list is
[`bench/formats.json`](../bench/formats.json); `--formats <FILE>` reads another file with the
same layout:

```json
{
  "formats": [
    {
      "name": "claude-code-session",
      "detect": ["sessionId"],
      "tool_output": [
        { "field": "toolUseResult" },
        { "field": "content", "sibling": "type", "equals": "tool_result" }
      ]
    }
  ]
}
```

- `detect`: a line belongs to the first format whose keys are all at the top level of the line.
- `tool_output`: the value of a member named `field`, at any depth, is a tool output. With
  `sibling`, the same object must also have that key; with `equals` as well, its value must be
  that JSON string. Keys and strings are compared as written in the line.

The built-in list covers the formats of the public test set ([testset.md](testset.md)) and
OpenTelemetry GenAI spans:

| Format | Detected by | Tool outputs |
| --- | --- | --- |
| `claude-code-session` | `sessionId` | `toolUseResult`, and `content` of blocks with `"type":"tool_result"` |
| `openhands-eval-output` | `instance_id`, `history` | `content` of events with an `observation` key |
| `chat-messages` | `messages` | `content` of messages with role `tool` or `user`; the task in the first user message counts with them |
| `otel-genai-span` | `trace_id`, `span_id` | the attribute `gen_ai.tool.call.result` |

## Limits

- The classes are patterns on the bytes, not knowledge of the format: hex IDs without dashes
  (trace and span IDs), JWTs and base64 inside prose count as other values or tool outputs.
- A string with escapes counts with the escapes; the same text written with different escapes
  is not seen as repeated.
- Repeated means the same complete string value; repeated parts of strings (a file read once
  in full and once in part) are not found. zstd and the later prototype measure that.

## Near duplicates: `bench analyze --near-duplicates`

The classes above only see a long string that repeats exactly. Agent logs also hold long
strings that almost repeat an earlier one: a file before and after an edit, a test run started
again. `--near-duplicates` shows how many bytes of the long strings those are and what a simple
delta against the earlier string saves, before deltas are built
([ADR 0024](adr/0024-near-duplicates-found-with-minhash.md)). It prints this instead of the
classes; `--json` prints the counts, and `--formats` does not apply. `bench run` does not run it.

```sh
cargo run --release -p bench -- analyze testdata/public-agents-subset --near-duplicates
cargo run --release -p bench -- analyze testdata/public-agents-subset --near-duplicates --json
```

Each source is read on its own, files in sorted path order, as the store of long strings of
the prototype does ([ADR 0017](adr/0017-long-strings-stored-once-per-source.md)). A long string
is a string value of 64 bytes or more between its quotes, escapes as written. Each one goes
into the first tier that fits:

| Tier | Long strings |
| --- | --- |
| exact duplicates | the same bytes as an earlier long string of the source |
| difference under 10 % | the most similar earlier long string differs by less than 10 % |
| difference 10 to 30 % | it differs by 10 % to less than 30 % |
| new | nothing earlier is that close, or there is no earlier string |

The **difference** of two strings is one minus the Jaccard similarity of their sets of 8-byte
shingles (every window of 8 bytes): the shingles only one of them has, divided by the shingles
of both. The most similar earlier string is found with MinHash: 64 hash functions, an index of
16 bands of 4 places, the 8 newest strings per bucket; the candidate whose signature agrees in
the most places, at least half of them, is compared exactly.

Every long string that is not an exact duplicate is compressed with **zstd -19 alone**, one zstd
frame each. A near one is also compressed with the earlier string as prefix; its **delta** is
the smaller of the two, as a packer would choose per string. A new string's delta is zstd alone;
exact duplicates are not compressed (`-` in the table, 0 in the JSON), the prototype stores
them once. **Saved** is zstd alone minus the deltas, as a share of zstd alone; in the row
`all`, of every long string that is not an exact duplicate.

Each section names the files and bytes of the source and the share of long strings in those
bytes; the shares of the tiers are of the bytes of all long strings.

### On the subset

`public-agents-subset` ([testset.md](testset.md#fixed-subset)), written to
[`results/2026-12-04-public-agents-subset/near-duplicates.md`](../results/2026-12-04-public-agents-subset/near-duplicates.md)
and `near-duplicates.json` by the commands above:

**`claude-code-mimo`:** 498 files, 17959748 bytes, long strings 72.5 % of them.

| long strings          | strings |    bytes |   share | zstd alone | zstd with deltas |  saved |
| :-------------------- | ------: | -------: | ------: | ---------: | ---------------: | -----: |
| exact duplicates      |    3070 |  5653066 |  43.4 % |          - |                - |      - |
| difference under 10 % |     170 |   788817 |   6.1 % |     262454 |             9578 | 96.4 % |
| difference 10 to 30 % |     651 |   440362 |   3.4 % |     173641 |            33079 | 80.9 % |
| new                   |    4792 |  6145269 |  47.2 % |    2242028 |          2242028 |  0.0 % |
| all                   |    8683 | 13027514 | 100.0 % |    2678123 |          2284685 | 14.7 % |

**`openhands-swe-bench-lite`:** 1 file, 82038213 bytes, long strings 77.9 % of them.

| long strings          | strings |    bytes |   share | zstd alone | zstd with deltas |  saved |
| :-------------------- | ------: | -------: | ------: | ---------: | ---------------: | -----: |
| exact duplicates      |   58043 | 23731454 |  37.1 % |          - |                - |      - |
| difference under 10 % |    2993 | 18109779 |  28.3 % |    2636073 |           306469 | 88.4 % |
| difference 10 to 30 % |    5791 |  4885514 |   7.6 % |    1633910 |           305357 | 81.3 % |
| new                   |   10153 | 17156078 |  26.9 % |    4771569 |          4771569 |  0.0 % |
| all                   |   76980 | 63882825 | 100.0 % |    9041552 |          5383395 | 40.5 % |

**Total:** 499 files, 99997961 bytes, long strings 76.9 % of them.

| long strings          | strings |    bytes |   share | zstd alone | zstd with deltas |  saved |
| :-------------------- | ------: | -------: | ------: | ---------: | ---------------: | -----: |
| exact duplicates      |   61113 | 29384520 |  38.2 % |          - |                - |      - |
| difference under 10 % |    3163 | 18898596 |  24.6 % |    2898527 |           316047 | 89.1 % |
| difference 10 to 30 % |    6442 |  5325876 |   6.9 % |    1807551 |           338436 | 81.3 % |
| new                   |   14945 | 23301347 |  30.3 % |    7013597 |          7013597 |  0.0 % |
| all                   |   85663 | 76910339 | 100.0 % |   11719675 |          7668080 | 34.6 % |

What the numbers say, each from the tables above:

- Near duplicates are 9.5 % of the long-string bytes of `claude-code-mimo` (6.1 % + 3.4 %) and
  35.9 % of `openhands-swe-bench-lite` (28.3 % + 7.6 %).
- Where a string is near, a delta is 80.9 % to 96.4 % smaller than the same string packed
  alone. Over all long strings that are not exact duplicates, deltas save 14.7 % of zstd alone
  on `claude-code-mimo` and 40.5 % on `openhands-swe-bench-lite`.
- New strings keep most of the zstd bytes: 2242028 of 2284685 with deltas on
  `claude-code-mimo`, 4771569 of 5383395 on `openhands-swe-bench-lite`.

On the subset the run took 34.66 s and 122800 KiB of peak memory, one thread on the machine of
[phase0-report.md](phase0-report.md#how-it-was-measured), measured with GNU time in the
benchmark image after `scripts/bench-image.sh` built it:

```sh
docker run --rm --network none --volume "$PWD:/work:ro" agentar-bench \
  /usr/bin/time -f "%e s, %M KiB" bench analyze testdata/public-agents-subset --near-duplicates
```

### Limits

- **Against zstd alone, per string.** zstd over a whole stream, as in the prototype, finds many
  of the same repeats in its window, as long as both strings are in one stream. The saving here
  is therefore not what deltas add to the prototype; the prototype with deltas measures that.
- **The most similar string is an estimate.** A closer earlier string can be missed when none
  of its bands matches, or when it was dropped from a full bucket; the tier uses the exact
  difference to the string that was found.
- **Jaccard punishes different lengths.** A short string that is part of a much longer earlier
  one (a file read in part after it was read in full) counts as new, although a delta would
  pay.
- Only string values count, as written: the same text with other escapes is a different string.
