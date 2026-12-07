# 0021: Base64 images counted and every set measured again without them

- Status: accepted; the rule of the first point superseded by [0036](0036-images-found-by-their-file-signature.md)
- Date: 2026-12-04

## Context

A first manual count on real Claude Code sessions (shell commands, numbers only) found that
3 to 51 % of their bytes, 27.5 % on average, are base64 screenshots, and that in
screenshot-heavy folders they were about half of what `zstd -19 --long` wrote. A packer that only
packs the text better cannot get far past 2× against zstd there, whatever it does with the
text. The public test set holds no such images ([testset.md](../testset.md)). A ratio measured
on one kind of set says little about the other, and the go/no-go of ADR 0001 needs both.

## Decision

- One rule finds images everywhere: the string value of `"data":"…"` with at least 1000
  characters of `A-Z a-z 0-9 + / =`, matched on the bytes of every line like the regular
  expression of the manual count (`bench/src/images.rs`, [measuring.md](../measuring.md#base64-images)).
  It is not a class of `bench analyze`, whose classes stay as they were, but a count next to them.
- `bench analyze` shows the images of every source: count, bytes, share.
- `bench run` counts the images of every file and, when there are any, writes the files again
  with every image emptied to `"data":""` and measures every tool of the list on them too.
  `values.json` gets the fields `images` and `runs_without_images`; both are new and optional,
  so its `format` stays 1, and `bench report` still reads an older `values.json`.
- `bench report` shows the share of the images in the files and in the output of the baseline,
  and every ratio and ratio against the baseline with and without images.

Rejected:

- *Detecting images by parsing JSON or by the base64 class of `bench analyze`:* the manual count
  could not be repeated exactly, and the base64 class (any key, 64 characters) also takes hashes
  of tool output and other base64 that is not an image.
- *Measuring only the baseline without images:* the share in the zstd output needs only zstd,
  but the decision needs the ratio of the prototype, OpenZL and clp-s on text alone too.
- *Measuring again also when there is no image:* the files would be the same; the public set
  would take twice as long for the same numbers.

## Consequences

- A set with images takes about twice as long to measure, and the files without images need
  as much scratch space again as the set.
- The go/no-go thresholds of ADR 0001 are read per class: text-only agent logs on the runs
  without images, agent logs with screenshots on the runs with them (addendum to ADR 0001).
- Images are only counted and left out; turning base64 into binary or recoding images is the
  later work of the packer.

## Addendum (2026-12-07): opaque base64

Images are not the only base64 that a packer of text cannot shrink: thinking blocks carry a
`signature` of random bytes as base64, and other fields carry hashes and binary data so. Opaque
base64 is a JSON string value that the class base64 of `bench analyze` takes (64 characters or
more, see [analysis.md](../analysis.md)) and that holds no image by the rule of the images
(`bench/src/analyze/opaque.rs`, [measuring.md](../measuring.md#opaque-base64)). `bench analyze`
counts it per source below the images, every string, also one seen before. `bench run` counts it
per file and, when there is any, measures only the baseline again, in both modes, on the files
with every image and every opaque base64 string emptied (`"signature":""`); its share of the
output is `(without images - without both) / with`. The other tools are not measured a third
time: the share needs only zstd, and a set with screenshots already takes twice as long. The new
field `opaque_base64` of `values.json` is optional, so its `format` stays 1, and the report of an
older `values.json` stays as it was. The prototypes already keep such strings as bytes
([0037](0037-base64-block-forms-and-images-inside-strings.md)).
