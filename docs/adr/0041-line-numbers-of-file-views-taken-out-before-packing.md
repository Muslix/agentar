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
  their own. *Done: see the [addendum](#addendum-2026-12-07-wired-into-prototype-1-and-measured-on-the-subset).*

Not taken out, on purpose:

- *One or two numbered lines*: list items and stray numbers would cost a description that is
  longer than what it saves.
- *Other separators and forms*: `grep -n` (`12:`), `|`, `.`, a space, left-aligned numbers,
  leading zeros, numbers that go down or by more than one, the raw tab byte or `\u0009` (raw
  control bytes are not valid JSON), and line breaks other than `\n` (`\r` alone, `\u000a`).
  Each is rare in the logs seen so far, and each would need a form in the description.
- *Line numbers in strings escaped twice* (a tool output holding JSON, where a line break is
  `\\n`) and in diff hunks: other forms of the same content, for other blocks of prototype T.
  *No such block follows: see the [second addendum](#addendum-2026-12-07-prototype-t-ends-with-this-block).*
- *Fields wider than 32*: no tool pads that far; the limit keeps descriptions small and safe.

## Consequences

- The block is pure, like the base64 block: no files, no clock. It costs one pass over the
  lines of a long string, plus the probe.
- A table whose first column counts up with a tab after it (`1\tfoo`) looks like a file view
  and loses its numbers too; it still comes back byte for byte.
- LP-77 wires it into prototype 1, measures it on and off on the subset, and adds the numbers
  to this ADR. *Done: see the [addendum](#addendum-2026-12-07-wired-into-prototype-1-and-measured-on-the-subset).*

## Addendum (2026-12-07): wired into prototype 1 and measured on the subset

- **Wiring.** `bench proto pack --prototype fields-zstd --transforms line-numbers` runs every
  long string of the store through the block before its base64 is decoded; the descriptions go
  to a stream of their own after the two of the store, counted as `line_numbers` in the bytes
  per kind of stream (left out of the JSON when 0, so older results read and render as before).
  The packed file starts with `agentar-lines-1`: `bench proto unpack --prototype fields-zstd`
  tells the two forms of prototype 1 apart by it, and the other prototypes refuse the file and
  the option. A long string without numbers skips the strip and the probe.
- **Measured** with `scripts/bench-image.sh --run public-agents-subset --tools
  results/tools-public-agents-subset-speed.json`, the same on the subset's files of each source
  as a set of its own ([measuring.md](../measuring.md#tools)); reports:
  [subset](../../results/2026-12-07-public-agents-subset-line-numbers/report.md),
  [claude-code-mimo](../../results/2026-12-07-public-agents-subset-claude-code-mimo/report.md),
  [openhands-swe-bench-lite](../../results/2026-12-07-public-agents-subset-openhands-swe-bench-lite/report.md).
  Every run bit-exact.

  Packed bytes of prototype 1 without and with the line numbers taken out (499 files,
  99 997 961 bytes; `vs baseline` against `zstd -19 --long=31` in the same mode):

  | mode | level | without | with | change | vs baseline without / with |
  | :--- | ---: | ---: | ---: | ---: | ---: |
  | tar | 19 | 4 510 507 | 4 131 254 | -8.4 % | 1.09 / 1.20 |
  | tar | 9 | 5 209 629 | 4 772 336 | -8.4 % | 0.95 / 1.03 |
  | per-file | 19 | 6 912 587 | 6 516 718 | -5.7 % | 0.93 / 0.98 |
  | per-file | 9 | 7 501 410 | 7 061 298 | -5.9 % | 0.85 / 0.91 |

  Per source (tar, level 19 / 9): claude-code-mimo (498 files) -9.2 % / -9.5 %,
  openhands-swe-bench-lite (one file) -8.0 % / -7.8 %; per file claude-code-mimo -4.0 % /
  -4.2 %: every file has its own store, so its descriptions take 9 174 bytes instead of 1 220
  and its store shrinks by 7.5 % instead of 12.9 % (level 19).
- **Bytes per kind of stream.** Only the store and the new stream change; skeletons, values,
  codes, tar frame and index stay byte for byte. Tar, level 19: store 3 657 528 to 3 271 319
  bytes (-10.6 %) plus 6 956 bytes of `line_numbers`; level 9: store 4 248 106 to 3 803 555
  (-10.5 %) plus 7 258. Per file the descriptions take 14 586 and 15 202 bytes (0.2 %).
- **Time.** Taking the numbers out is cheap next to zstd: pack on the tar 15.57 to 14.91 s at
  level 19 (zstd gets fewer bytes) and 2.01 to 2.15 s at level 9; unpack 0.46 to 0.44 s and
  0.47 to 0.47 s. Per file 17.23 to 16.68 s and 3.27 to 3.42 s. Times on a shared machine vary
  by more than these differences.
- **Whole set.** On all 988 files of `public-agents` every file came back byte for byte
  through `bench proto pack --prototype fields-zstd --level 3 --transforms line-numbers`, then
  `bench proto unpack --prototype fields-zstd` and `cmp`, file by file in the image; no sizes are
  reported there (ADR 0022).

## Addendum (2026-12-07): prototype T ends with this block

Prototype T was to make three more forms of the same content alike before packing. Each was
first tried in a throwaway spike outside the repository, its way back checked byte for byte:
strings escaped once more and JSON inside strings (LP-84), the prefix column of diff hunks
(LP-85), and the second copy of a tool result that Claude Code sessions write next to the text
the model saw (LP-86). None reached the gain fixed before the spikes ran, an output of
`zstd -19 --long=31` 2 % smaller on the subset or on the text of private logs, so none is
built: under the budget of [ADR 0022](0022-competing-prototypes-the-best-result-wins.md)
prototype T ends with this block. The spikes did not run through `bench`, so their numbers
are not reported here.

With one transform only, `--transforms` takes one, once. `bench proto train` takes it too, so
a dictionary for prototype 1 with the line numbers taken out learns the streams that pack
compresses.
