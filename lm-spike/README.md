# lm-spike: can a small language model predict agent logs?

A feasibility spike for prototype C (LP-52), kept apart from `bench`: its own crate, no
dependency in either direction. It answers whether a small language model, run on the CPU in
integer arithmetic only, predicts the text strings of agent logs well enough and fast enough
to be worth building a coder on. The result is in
[ADR 0034](../docs/adr/0034-prototype-c-feasibility-of-a-small-language-model.md). Prototype C
ends with this spike: no coder is built on it, and its numbers are those of ADR 0034
([ADR 0040](../docs/adr/0040-prototype-c-stops-after-the-feasibility-spike.md)).

What it does:

- `lm-spike strings <dir> <out>` writes every JSON string value (not keys) of at least 64
  bytes of every `*.jsonl` below `<dir>` to `<out>`, one per line, escapes kept. These "text
  strings" are what prototype C would code with the model; the rest of a line would go the
  way of prototype A.
- `lm-spike bits <model> <text>` tokenizes `<text>` (byte-level BPE), cuts it into windows of
  `--window` tokens, measures `--windows` of them spread evenly over the text (each from an
  empty context), and prints the bits a range coder would need with the model's integer
  frequencies, bits per byte, tokens per second and a digest of every frequency table. It
  prints numbers only.

The model runs a Llama-style decoder (`src/model.rs`) with int8 weights, 13-bit activations and
fixed-point arithmetic (`src/fixed.rs`): no float operation decides a probability, so packing
and unpacking on different CPUs get the same frequency tables. The test in `tests/cli.rs` pins
the digest of an invented tiny model; CI checks it on other machines.

## Model

`SmolLM2-135M` (Llama architecture, 30 layers, 576 dimensions, vocabulary 49152), Apache-2.0,
from <https://huggingface.co/HuggingFaceTB/SmolLM2-135M> at revision
`93efa2f097d58c2a74874c7e644dbc9b0cee75a2`. The weights are not in the repository; fetch the
four files into `testdata/` (git-ignored) and check them against `model.sha256`:

```sh
mkdir -p testdata/models/smollm2-135m && cd testdata/models/smollm2-135m
for f in config.json vocab.json merges.txt model.safetensors; do
  curl -fsSL -o "$f" "https://huggingface.co/HuggingFaceTB/SmolLM2-135M/resolve/93efa2f097d58c2a74874c7e644dbc9b0cee75a2/$f"
done
sha256sum -c ../../../lm-spike/model.sha256
```

## Measuring

On the fixed sample of LP-57 (`bench fetch public-agents-subset-sample`), as in the ADR:

```sh
cargo run --release -p lm-spike -- strings testdata/public-agents-subset-sample testdata/lm-spike/strings.txt
cargo run --release -p lm-spike -- bits testdata/models/smollm2-135m testdata/lm-spike/strings.txt \
  --window 1024 --windows 64 --threads 3 --selected testdata/lm-spike/selected.txt
```

`--selected` writes the bytes of the measured windows, so other tools can be measured on
exactly the same bytes. zstd, xz and paq8px run in the benchmark image (built by
`scripts/bench-image.sh`), each checked for a bit-exact round trip; sizes in bytes:

```sh
docker run --rm --network none --user "$(id -u):$(id -g)" -v "$PWD/testdata/lm-spike:/data:ro" \
  agentar-bench bash -c 'cd /tmp && for f in /data/selected.txt /data/strings.txt; do
    zstd -q -19 --long=31 "$f" -o z && zstd -q -d --long=31 z -o zd && cmp zd "$f" && echo "$f zstd $(stat -c %s z)"
    xz -9e -c "$f" > x && xz -d -c x | cmp - "$f" && echo "$f xz $(stat -c %s x)"
    paq8px -8 "$f" p > /dev/null 2>&1 && paq8px -d p pd > /dev/null 2>&1 && cmp pd "$f" && echo "$f paq8px $(stat -c %s p)"
    rm -f z zd x p pd; done'
```
