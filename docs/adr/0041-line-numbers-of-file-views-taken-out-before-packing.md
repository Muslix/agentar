# 0041: Line numbers of file views are taken out before packing

- Status: accepted
- Date: 2026-12-07

## Context

Tool outputs in agent logs hold the same content in slightly different forms. The most common
one is a file shown with a number in front of every line: `cat -n` right-aligns it to six
places with spaces and ends it with a tab, file reads of coding agents write it without spaces
(`12\t`) or end it with an arrow (`     12→`). Every line of such a view differs from the same
line of the file shown without numbers, in an edit, a diff or another view starting at another
line, so zstd, the store of long strings and the deltas of prototype A
([ADR 0029](0029-near-duplicate-long-strings-as-deltas.md)) find only short matches between
them. A transform that takes the numbers out, and puts them back on the way back, makes the
contents the same bytes before they are packed. This is the first block of prototype T, the
transforms before packing, a new method under the rules of
[ADR 0022](0022-competing-prototypes-the-best-result-wins.md). How much it gains is measured
when it is wired into prototype 1 (LP-77); this ADR fixes the method.

## Decision

- **Where.** The block (`bench/src/proto/views.rs`) reads a string value as written, with its
  quotes and its escapes as in the JSON. Its lines end at the JSON escape `\n`, read escape by
  escape, so `\\n` (a backslash, then `n`) does not end a line; the first line starts right
  after the opening quote and counts like every other.
- **Forms.** A line number is written exactly as `printf("%*d")` writes it, then a separator:
  as many spaces as its width exceeds its digits (none when the digits fill the width, so width
  0 is the form without spaces), its digits without a sign or leading zeros, then the JSON
  escape `\t`, the arrow `→` in UTF-8 or the escape `\u2192`. The width of a run is read from
  its first line: spaces and digits together, 0 without spaces; at most 32.
- **Runs of at least three lines.** A run is at least 3 lines in a row whose numbers go up by
  one in the same width and separator. A number that does not go on (a jump, a gap, a line
  without a number) ends the run; the next run may start on that line. A wider number that
  fills the width goes on in the same run (`    99\t`, `   100\t` with width 6).
- **Output.** The value without the numbers of its runs, and a description of the runs: their
  number, then per run the lines before it (since the line after the run before), the first
  number, its width, the separator (0 `\t`, 1 `→`, 2 `\u2192`) and the number of lines, each
  number a LEB128 as in the other blocks. A value without runs costs one byte, 0. The format is
  pinned by the golden file `bench/tests/golden/proto-views.txt`.
- **Probe.** The block keeps its result only when putting the numbers back gives the value
  byte for byte; otherwise the value stays as it is, with no runs. Reading a description
  refuses a width above 32, an unknown separator, a run past the last line and numbers past
  the largest one, so a broken description cannot ask for unbounded output.
- **Not wired yet.** The block is compiled for its tests only until LP-77 puts it into
  prototype 1 behind a switch, with the descriptions in a stream of their own and a magic of
  their own.

Not taken out, on purpose:

- *One or two numbered lines*: list items and stray numbers would cost a description that is
  longer than what it saves.
- *Other separators and forms*: `grep -n` (`12:`), `|`, `.`, a space, left-aligned numbers,
  leading zeros, numbers that go down or by more than one, the raw tab byte or `\u0009` (raw
  control bytes are not valid JSON), and line breaks other than `\n` (`\r` alone, `\u000a`).
  Each is rare in the logs seen so far, and each would need a form in the description.
- *Line numbers in strings escaped twice* (a tool output holding JSON, where a line break is
  `\\n`) and in diff hunks: other forms of the same content, for other blocks of prototype T.
- *Fields wider than 32*: no tool pads that far; the limit keeps descriptions small and safe.

## Consequences

- The block is pure, like the base64 block: no files, no clock. It costs one pass over the
  lines of a long string, plus the probe.
- A table whose first column counts up with a tab after it (`1\tfoo`) looks like a file view
  and loses its numbers too; it still comes back byte for byte.
- LP-77 wires it into prototype 1, measures it on and off on the subset, and adds the numbers
  to this ADR.
