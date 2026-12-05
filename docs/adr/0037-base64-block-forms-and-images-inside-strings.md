# 0037: The base64 block takes every common form of base64 and images inside longer strings

- Status: accepted
- Date: 2026-12-05

## Context

Every prototype keeps its long strings in one store ([ADR 0017](0017-long-strings-stored-once-per-source.md)),
and the store keeps base64 as the bytes it decodes to
([ADR 0020](0020-prototype-streams-each-compressed-with-zstd.md)); prototype B codes the same
streams ([ADR 0033](0033-prototype-b-in-bench-run.md)). Until now that took only a whole string
value, alone or after `data:…;base64,`, written in the standard alphabet with padding. Agents
write base64 in more ways: without padding, in the URL alphabet (`-_`), with `/` escaped as `\/`,
in lines of a fixed width broken by `\n` inside the JSON string, and, as Codex does, as an image
inside a longer string: JSON escaped inside a tool output (`\"data\":\"…\"`) or a data URL inside
Markdown. All of these stayed text, and an image kept as text costs its base64 size, a third more
than its bytes. The image rule of [ADR 0036](0036-images-found-by-their-file-signature.md) only
counts images; it does not turn them into bytes.

## Decision

- **Forms.** Base64 is read in any combination of: the standard or the URL alphabet; with or
  without padding; `/` written as `\/` or not; one line, or lines of a fixed width broken by the
  JSON escape `\n` or `\r\n`, with or without a break after the last line. The form is read from
  the text itself (the alphabet from `-` or `_`, the width from the first break, and so on).
- **Exact or text.** The bytes, written again in that form, must give back exactly the text as
  written; otherwise it stays text. Nothing is guessed or normalised.
- **Where.** As before, the whole text of a string value (alone or after `data:…;base64,`, at
  least 64 bytes, with an uppercase letter, a lowercase letter and a digit) in any form, whatever
  it encodes. Otherwise every image inside the string, found in a longest run of base64
  characters, `\/` and line breaks (breaks at either end stay text): it starts with the first
  line of the run whose first 16 characters decode to the start of a PNG, JPEG, GIF or WebP
  file (the signatures of ADR 0036), and it ends with its lines: lines as wide as its first
  line, then a shorter last line, or a line ending in `=` once the characters so far make whole
  groups of four (padding split over two lines takes the next line too). Lines of other text
  before or after it stay text (`shot.png\n<base64>`, `<base64>\nDone`); a shorter line right
  after the first line counts as such text, unless it goes on with the padding, so an image of
  only two lines keeps its second line as text. It needs at least 64 bytes. Inside a longer
  string the signature is needed, so that words, paths and identifiers stay text. An image cut
  off in the middle of a group of four (tool outputs truncate long output) keeps as bytes the
  first of these that comes back as written: all of it (when the cut happens to leave base64
  without padding), its whole lines, its whole groups. So in lines it keeps its whole lines, and
  its cut-off last line stays text; on one line, also with `\/`, it keeps its whole groups, and
  its last one to three characters stay text. Whole lines that end inside a group (a width that
  is not a multiple of four) seldom come back as written; the image then keeps its whole groups.
- **Stream layout.** An entry of the store with base64 is the marker byte, then the entry
  without its base64 in the text stream; the binary stream holds per entry the number of pieces
  and per piece the bytes of text before it, its form (one byte of flags, then the width of a
  line if there are lines) and its bytes. The magic of every prototype goes up by one version
  (`agentar-proto-2`, `agentar-delta-2`, `agentar-lz-2`, `agentar-cm-2`, `agentar-cm-small-2`,
  `agentar-cm-orders-2`); the old versions are refused.
- **Counted per format.** `bench proto` counts the pieces whose bytes start a PNG, JPEG, GIF or
  WebP file (`base64 png`, `base64 jpeg`, `base64 gif`, `base64 webp`). The new fields of
  `values.json` are optional, so its `format` stays 1 and older results still read.

Rejected:

- *Any base64 inside a longer string, without a signature*: runs of letters and digits in text
  (identifiers, words joined by `\n`) would turn into bytes that compress worse than the text.
- *Normalising the form* (adding padding, joining lines): the file would not come back bit for
  bit, or the form would have to be stored next to the text anyway; storing the form is one byte.
- *Line breaks inside JSON escaped twice (`\\n`) and raw newlines*: raw newlines cannot occur
  inside a line, and none of the public sets writes base64 the other way.

## Consequences

- On `public-agents-screens` (`bench proto testdata/public-agents-screens --json`) the store
  holds base64 in 7 655 entries instead of 7 147: 315 552 486 bytes of base64 become 236 656 717
  bytes (before 311 333 344 and 233 492 830), with 549 PNG and 167 JPEG files. Per source that
  is every distinct image the rule of ADR 0036 counts, and a few smaller ones. On `public-agents`
  (`bench proto testdata/public-agents --json`) 6 entries with 11 small PNG files inside longer
  strings are new (184 197 bytes of base64 become 135 755 bytes); it had none before. These are
  the numbers of the final code (c88f448, the last commit of pull request #56), the same as
  before its fix for padding split over two lines.
- All six prototypes give back every file of both sets bit for bit (as of c88f448): 137 of 137
  files of `public-agents-screens` and 988 of 988 of `public-agents` with `fields-zstd`,
  `fields-delta`, `fields-lz`, `fields-cm`, `fields-cm-small` and `fields-cm-orders`. Each file
  was packed on its own with `bench proto pack --prototype <prototype>`, which unpacks and
  compares byte for byte; `fields-zstd`, `fields-delta` and `fields-lz` were also unpacked with
  `bench proto unpack` and compared with the original.
- `fields-zstd` packs `public-agents-screens` file by file (`bench proto pack --prototype
  fields-zstd`, sizes summed) into 249 527 622 bytes instead of 249 990 103: the base64 text of
  an image is close to its bytes after zstd, so the gain is small there; it is the stores of a
  prototype that see the bytes.
- Base64 joined to other base64-like text without a break, or an image whose last line is
  followed by a short line that is base64 too, can come out as one piece: it still comes back
  bit for bit, only its bytes are not the image file alone.
- Packed files of the old versions do not unpack with this version; nothing keeps them (the
  prototypes are measuring aids, not the archive format).
- The image rule of `bench analyze` and `bench run` (ADR 0036) is unchanged: a character outside
  the standard alphabet still ends an image run there.
