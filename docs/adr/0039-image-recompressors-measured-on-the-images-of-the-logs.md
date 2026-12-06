# 0039: Image recompressors measured on the images of the logs

- Status: accepted
- Date: 2026-12-06

## Context

Base64 images are 65.3 % of the bytes of `public-agents-screens` and about 84 % of what
zstd and every prototype keep of it ([measuring.md](../measuring.md#the-logs-with-screenshots)).
The base64 block stores them as bytes (ADR 0037), but PNG and JPEG files are compressed already:
zstd, LZ and context mixing gain only a few percent on them. Tools exist that repack such files
losslessly and give them back byte for byte: preflate-rs rebuilds the deflate stream of a PNG
from its data and a little reconstruction information, Lepton and JPEG XL (`cjxl` with JPEG
reconstruction) code the DCT coefficients of a JPEG better than Huffman coding. Whether that is
worth building into a packer of its own is a question for the planning of a later,
separate recompressor, which needs numbers on the images of real agent logs first. agentar
itself does not repack images in phase L0.

## Decision

- `bench proto images --format <png|jpeg|gif|webp> <DIR> <OUT>` writes every distinct image of
  one format that the base64 block decodes in `<DIR>`, once each (by BLAKE3), byte for byte as
  it was encoded, into the new directory `<OUT>`, and prints their number and bytes. The images
  are data of the logs: `<OUT>` belongs under `testdata/`, which git ignores, like the logs.
- The image directories are measured like any test set: `bench run` with a list of tools per
  format (`results/tools-public-agents-screens-png.json`, `-jpeg.json`), so sizes, times, peak
  memory and the bit-exact check per file come from the same code as every other number. Each
  list starts with `zstd -19 --long=31` as the baseline; the image tools run per file only,
  because they take one image, not a tar archive.
- The benchmark image gets the tools at fixed versions ([tools.md](../tools.md)): `cjxl` and
  `djxl` from Debian, `lepton_jpeg_util` and preflate-rs built from pinned commits with their
  own `Cargo.lock`. preflate-rs has no command line tool that packs one file into another; its
  container crate has an empty `main.rs`, which the Dockerfile replaces with
  `bench/image/preflate-container.rs` (pack, unpack, version; about 70 lines). That file is not
  part of the workspace and never linked into agentar, as the other measuring tools.

Rejected: precomp, which also rebuilds deflate streams but has had no release since 2019 and
would need a larger C++ build; running the tools from inside `bench` on images held in memory,
which avoids writing the images but needs its own measuring and report code beside `bench run`;
`cjxl -d 0` on PNG, which keeps the pixels but not the file, so a PNG would not come back byte
for byte.

## Consequences

- The potential of repacking the images is measured and reproducible with the commands in
  [analysis.md](../analysis.md#lossless-image-recompression); the numbers feed the planning of
  the recompressor, not the prototypes of L0.
- The reports of the image sets show the classes and prototype counts of binary files, which
  say nothing there; only their sizes and times matter.
- The self-test of the image (`bench/selftest.sh`) round-trips JSONL, not images; the image
  tools are checked by the bit-exact check of `bench run` on the images.
- The extracted images are content of the logs. On private logs the command writes the
  screenshots of those logs to disk; keep them under `testdata/` and delete them after the run.
