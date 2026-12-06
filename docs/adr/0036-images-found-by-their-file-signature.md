# 0036: Base64 images found by the signature of their file, whatever their key

- Status: accepted
- Date: 2026-12-05

## Context

[ADR 0021](0021-base64-images-counted-and-measured-apart.md) counts an image only as the value
of `"data":"…"`, written compact, with at least 1000 base64 characters. That is how Claude Code
writes the copy it sends to the model, and it was the rule of the first manual count. The public
set with screenshots (`public-agents-screens`, [testset.md](../testset.md#logs-with-screenshots-public-agents-screens))
writes images in other forms too: Claude Code stores every image a second time under
`file.base64`, Codex writes data URLs (`"image_url":"data:image/png;base64,…"`) and images in
JSON escaped inside a tool output (`\"data\":\"…\"`), and two sources were rewritten with a
space after `,` and `:`. On that set the rule of ADR 0021 finds 333 images, 15.0 % of the bytes,
while the survey of the set counted 1 261 images, 65.3 %, by the signature of the image file
at the start of every base64 run. Measured "without images", such a set would keep three
quarters of its images.

A wider list of keys and forms would have to grow with every agent and every way of writing
JSON. Taking any long base64 under any key, without looking at what it encodes, takes other
data too: on the same set, 5 526 runs of 1000 base64 characters or more (20.7 MB, 3.4 % of the
set) are not images, and 5 488 of them (19.9 MB) are signatures of thinking blocks
(`signature`, `thinkingSignature`), counted once while deciding this, numbers only.

## Decision

The rule of ADR 0021 (its first point) is replaced; the rest of ADR 0021 stays.

- **An image** is a run of at least 1000 characters of `A-Z a-z 0-9 + / =` with no such
  character right before or after it (the matches of `[A-Za-z0-9+/=]{1000,}`, leftmost first,
  each as long as it goes), in every line, JSON or not, whose first 16 characters decode as
  base64 to the start of a PNG (`89 50 4E 47 0D 0A 1A 0A`), JPEG (`FF D8 FF`), GIF (`GIF87a`,
  `GIF89a`) or WebP file (`RIFF`, four bytes of size, `WEBP`). Its bytes are the characters of
  the run (`bench/src/images.rs`, [measuring.md](../measuring.md#base64-images)).
- Key, spaces, escapes and a `data:…;base64,` prefix do not matter. Leaving an image out keeps
  everything around it: `"data":""`, `"base64":""`, `"data:image/png;base64,"`,
  `\"data\":\"\"`.
- **The signature is needed.** It replaces the key as the sign of an image: without it, the
  rule would count the 20.7 MB above as images. It costs decoding 16 characters per
  run of 1000 or more, nothing measurable next to reading the line. WebP and GIF are in the
  rule although the public sets hold none, because agents send them too, and a signature is all
  it takes.
- `bench analyze` and `bench run` (the count and the files without images) use the rule as
  before; their output keeps its fields, so `values.json` stays at `format` 1.

Rejected:

- *A list of keys and forms* (`data`, `base64`, data URLs, with spaces, escaped): it finds the
  images of this set, but every new agent or encoder needs another entry, and it still counts
  any long base64 under those keys.
- *Any key without a signature*: counts 20.7 MB that are not images on this set, nearly all
  of it thinking signatures.
- *Decoding the whole run or checking the file behind it*: a truncated image (tool outputs cut
  off long base64, 34 such runs on this set) is still image data in the log, and checking every
  byte costs time for no change in the count.

## Consequences

- On `public-agents-screens`, `bench analyze` counts 1 261 images with 393 849 910 bytes,
  65.3 %, the same per source as the survey. On `public-agents`, its analysis is byte for
  byte the one checked in under `results/2026-12-04-public-agents/`: no images there, before
  and after, so no measurement of the public set changes.
- A character outside the standard alphabet ends a run: base64 of the URL alphabet, with
  escaped slashes (`\/`) or with line breaks counts only up to the first such character, and
  only when that piece is still 1000 characters long. None of the public sets writes images
  that way; turning those forms into binary is the work of the base64 block (LP-64).
- Results written before this rule (`results/*/report.md`) keep its old description in their
  legend; none of them holds an image.
