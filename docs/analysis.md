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
JSON). An image is a `"data":"…"` string of 1000 or more base64 characters, in any line, JSON or
not; the rule is in [measuring.md](measuring.md#base64-images). Its bytes are also in a class,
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
