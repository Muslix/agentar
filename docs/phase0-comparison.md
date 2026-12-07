# Phase 0 comparison report: the prototypes per class of logs

The basis for the go/no-go of phase 0: every prototype and the bar of third-party tools on data
no prototype was tuned on, set against the criteria fixed in advance in
[ADR 0001](adr/0001-measure-before-building.md) (size thresholds per class of logs, and the
[addendum of 2026-12-06](adr/0001-measure-before-building.md#addendum-2026-12-06-speed-read-and-archive-tier-archive-scenario):
`vs equally fast`, read and archive tier, archive scenario) under the rules of
[ADR 0022](adr/0022-competing-prototypes-the-best-result-wins.md). The decision is not made
here; it was made on 2026-12-07: no-go for both classes
([ADR 0045](adr/0045-phase-0-ends-with-a-no-go.md)). The first report, on prototype 1 alone, is [phase0-report.md](phase0-report.md).

Every number below is in a file under [`results/`](../results/), listed at the end with the
command that writes it. Byte counts, ratios, `vs equally fast` and tiers are copied as
`bench report` writes them. A number that is not in those files is the quotient of numbers that
are, and the numbers are named next to it.

## Summary

- **Bit-exact:** every entry came back byte for byte on all three hold-out sets, with and
  without images.
- **Text-only logs:** the best prototype is 1.18× (`public-agents-rest`), 1.24×
  (`public-agents-holdout`) and 1.09× (`public-agents-screens` without images) smaller than
  `zstd -19 --long=31` as one tar. That is prototype B, archive tier, and at most 1.02 `vs equally
  fast`. In the read tier the best is 1.12×, 1.08× and 1.05×. Every value is below the 1.3× of
  the no-go threshold, and far from the 2× of a go. No third-party tool reaches 2× either:
  `zpaq -m5` is 1.23–1.31× on the two text-only hold-out sets.
- **Logs with screenshots:** the best prototype is 1.06× (B, archive tier) and 1.03–1.04× in the
  read tier. Images and opaque base64 are 91.5 % of what zstd writes for this set as one tar. A
  packer that only packs text better cannot get beyond 1.09× here.
- **Archive scenario:** prototype 1 as an archive of segments searches 1.4–4.4× faster than
  `zstd -d | grep` file by file. It fetches a single file in at most 0.416 s on two sets and
  1.113 s on the third. It is 1.00–1.04× of zstd file by file in size, not the 1.3× that rule 4
  asks for. The second way to a go is not met.
- **Tuning on the subset did not carry over:** B is 1.33× on the subset and 1.18–1.23× on the
  hold-out sets. Prototype 1 with line numbers taken out is 1.20× on the subset and 1.05–1.12×
  on the hold-out sets.
- **Recommendation:** no-go for both classes on the public data, see
  [Recommendation](#recommendation). The private logs are measured locally and come into the
  decision there.

## How it was measured

| Set | Role | Files | Bytes | Image share | Sources |
| --- | --- | ---: | ---: | ---: | --- |
| `public-agents-rest` | hold-out | 489 | 509752106 | 0.0 % | the files of `public-agents` outside the subset ([testset.md](testset.md#rest-of-the-set)) |
| `public-agents-holdout` | hold-out | 739 | 480171822 | 0.5 % | three sources chosen before tuning started ([testset.md](testset.md#hold-out-set)) |
| `public-agents-screens` | logs with screenshots | 137 | 603471354 | 65.3 % | five sources with screenshots ([testset.md](testset.md#logs-with-screenshots-public-agents-screens)) |
| `public-agents-subset` | development only | 499 | 99997961 | 0.0 % | the set the prototypes were tuned on |

- **Entries.** The bar is `zstd -19 --long=31` (the baseline), `zstd -3` and `-9` (each
  `--long=31`), `bsc -b1024 -e2`, `xz -9e`, `brotli -q 11 --large_window=30` and `zpaq -m5`. The
  prototypes are:
  - prototype 1 (`bench proto, zstd -N per stream`) at zstd levels 3, 9 and 19;
  - prototype 1 with line numbers taken out of file views (`line numbers out`,
    [ADR 0041](adr/0041-line-numbers-of-file-views-taken-out-before-packing.md));
  - prototype 1 with its store coded by bsc (`store bsc`,
    [ADR 0042](adr/0042-bwt-for-the-store-measured-through-the-external-tool.md));
  - prototype A with deltas (`deltas`, [ADR 0029](adr/0029-near-duplicate-long-strings-as-deltas.md));
  - prototype A with the best of three LZ methods (`lz`,
    [ADR 0030](adr/0030-best-lz-method-per-stream-and-an-ordered-store.md));
  - prototype B, context mixing (`cm`, [ADR 0033](adr/0033-prototype-b-in-bench-run.md));
  - the archive of segments of prototype 1 (`archive`,
    [ADR 0043](adr/0043-an-archive-of-prototype-1-that-grows-one-segment-per-file.md)).
- **Runs.** 15 lists per set, each its own `bench run` that starts with the baseline in the same
  mode, merged per set by `bench report --merge`
  ([measuring.md](measuring.md#merged-runs-bench-report---merge)). OpenZL and clp-s are not in
  these lists; their numbers are from earlier runs ([below](#competitors-openzl-and-clp-s)).
- **Machine and load.** All 45 runs ran on one machine (Intel Core Ultra 9 285K, 24 logical
  cores, 44.1 GiB), one thread per tool. They ran side by side, up to 20 at a time. Sizes and
  ratios are exact. Times, throughput and peak memory compare only among these runs, and they
  are **not** the times of a machine without other load that rule 5 of the addendum asks for.
  `vs equally fast` and the tier are computed from these times. Where an entry is close to a
  limit, that is said below.
- **Classes.** Text-only logs are judged by the ratios without images, logs with screenshots by
  the ratios with them (first addendum of ADR 0001). All three sets count for text-only logs.
  `public-agents-screens` is the only set for logs with screenshots. Ratios without images are
  in the tables *with and without images* of each report. Times, and with them
  `vs equally fast` and the tier, are measured with images only.
- **`public-agents-screens` is not a strict hold-out set.** The image rules
  ([ADR 0036](adr/0036-images-found-by-their-file-signature.md),
  [ADR 0037](adr/0037-base64-block-forms-and-images-inside-strings.md)) were developed on it,
  and the prototypes were measured on it on 2026-12-06. The two text-only hold-out sets were
  measured for the first time here.

## Size against the thresholds

`vs zstd` is the ratio over that of `zstd -19 --long=31` on the same files in the same mode.
**Go** needs 2.00 or more, **no-go** applies below 1.30. `vs equally fast` (rule 2): above 1.00
means no third-party tool that packs at least as fast is as small. An entry at 1.00 or below is
marked **✗** and does not count for the decision. **Read** tier: unpacks in at most 10 times
the time of the baseline (rule 3). The best entries per set, mode and tier are listed. The best
third-party tool of the same tier is listed for comparison.

### Text-only logs

Ratios without images. On `public-agents-rest` they are the ratios with images, because it holds
no image.

| Set | Mode | Tier | Best prototype entry | vs zstd | vs equally fast | Best third-party tool, same tier |
| --- | --- | --- | --- | ---: | ---: | --- |
| rest | tar | read | prototype 1, -19, line numbers out | 1.12 | 1.04 | brotli 1.10 |
| rest | tar | archive | B (cm) | 1.18 | 0.91 ✗ | zpaq 1.29 |
| rest | tar | archive | prototype 1, -9, line numbers out, store bsc | 1.18 | 1.09 | zpaq 1.29 |
| rest | per-file | read | prototype 1, -9, line numbers out, store bsc | 1.13 | 1.04 | bsc, brotli 1.09 |
| rest | per-file | archive | B (cm) | 1.18 | 0.90 ✗ | zpaq 1.31 |
| holdout | tar | read | A (lz) | 1.08 | 0.99 ✗ | brotli 1.07 |
| holdout | tar | read | prototype 1, -19, line numbers out | 1.05 | 0.97 ✗ | brotli 1.07 |
| holdout | tar | archive | B (cm) | 1.24 | 0.97 ✗ | zpaq 1.28 |
| holdout | tar | archive | prototype 1, -9, line numbers out, store bsc | 1.11 | 1.01 | zpaq 1.28 |
| holdout | per-file | read | prototype 1, -9, line numbers out, store bsc | 1.08 | 1.01 | bsc, brotli 1.07 |
| holdout | per-file | archive | B (cm) | 1.24 | 1.01 | zpaq 1.24 |
| screens | tar | read | A (lz) | 1.05 | 1.04 | brotli 1.05 |
| screens | tar | archive | B (cm) | 1.09 | 1.02 | zpaq 1.10 |
| screens | per-file | read | A (lz) | 1.03 | 1.03 | brotli 1.06 |
| screens | per-file | archive | B (cm) | 1.11 | 1.02 | zpaq 1.12 |

- No entry reaches 1.30. The highest is B on `public-agents-holdout` with 1.24, and at most 1.01
  `vs equally fast`: `zpaq -m5` packs in 1253.572 s instead of B's 1851.914 s (tar) and is
  smaller there (45249275 against 46788877 bytes).
- On `public-agents-holdout` as one tar, no read-tier prototype is both smaller than zstd and
  above 1.00 `vs equally fast`: `bsc -b1024 -e2` packs in 28.540 s to 52735856 bytes, smaller
  than prototype 1 with line numbers out (54637374 bytes in 175.569 s) and A (53458152 bytes in
  1070.115 s).
- Two prototype entries stay above 1.00 `vs equally fast` on every set in both modes. Both take
  the line numbers out and use zstd level 9. The first is read tier, but not smaller than zstd -19:
  0.90, 0.95 and 1.00× as one tar. The second also codes its store with bsc and is 1.18, 1.11
  and 1.02× as one tar. It is archive tier as one tar, because bsc unpacks slowly, and read tier
  file by file on the two text-only sets.
- Some values are close to a limit under the load described above. A (lz) at 0.99 on
  `public-agents-holdout` as one tar is one example. So is the tier of the bsc entries on the
  two text-only sets: file by file they unpack in 5.7–7.2 times the time of zstd, as one tar in
  18.8–20.5 times. None of these changes the size verdict, which depends on no time.

### Logs with screenshots

`public-agents-screens`, ratios with images.

| Mode | Tier | Best prototype entry | vs zstd | vs equally fast | Best third-party tool, same tier |
| --- | --- | --- | ---: | ---: | --- |
| tar | read | A (lz) | 1.04 | 1.04 | brotli 1.02 |
| tar | read | prototype 1, -19, line numbers out | 1.03 | 1.05 | brotli 1.02 |
| tar | archive | B (cm) | 1.06 | 1.02 | zpaq 1.04 |
| per-file | read | prototype 1, -19, line numbers out | 1.03 | 1.04 | brotli 1.02 |
| per-file | archive | B (cm) | 1.06 | 1.02 | zpaq 1.04 |
| per-file | archive | prototype 1, -9, line numbers out, store bsc | 1.04 | 1.05 | zpaq 1.04 |

Every prototype stores base64 images as bytes
([ADR 0037](adr/0037-base64-block-forms-and-images-inside-strings.md)). Even so, the gain stays at
3–6 %: the images are compressed files already ([next section](#images-and-opaque-base64-what-a-text-packer-can-reach)).

### Development values on the subset

The subset is where the prototypes were tuned, so these values are not used for the decision
(ADR 0022, rule 4). They show how much of the tuning carried over to data not seen before.

| Entry | Subset, tar | Subset, per-file | rest, tar | holdout, tar |
| --- | ---: | ---: | ---: | ---: |
| prototype 1, -19 | 1.09 | 0.93 | 1.02 | 1.03 |
| prototype 1, -19, line numbers out | 1.20 | 0.98 | 1.12 | 1.05 |
| prototype 1, -9, line numbers out, store bsc | 1.18 | 0.97 | 1.18 | 1.11 |
| A (deltas) | 1.10 | 0.93 | 1.03 | 1.03 |
| A (lz) | 1.17 | 1.01 | 1.11 | 1.08 |
| B (cm) | 1.33 | 1.18 | 1.18 | 1.23 |

Sources: subset runs
[2026-12-05-public-agents-subset-deltas](../results/2026-12-05-public-agents-subset-deltas/report.md),
[-lz](../results/2026-12-05-public-agents-subset-lz/report.md),
[-cm](../results/2026-12-05-public-agents-subset-cm/report.md) and
[2026-12-07-public-agents-subset-bsc-store](../results/2026-12-07-public-agents-subset-bsc-store/report.md),
which also holds the line numbers. The hold-out columns are the ratios with images from the
merged reports.

## Images and opaque base64: what a text packer can reach

Opaque base64 is base64 that is not an image: signatures, encrypted reasoning, other binary
data ([measuring.md](measuring.md#opaque-base64)). Neither it nor a compressed image gets
smaller under a text model. The baseline was measured once more without images, and once more
without images or opaque base64. That shows how much of what zstd writes is such bytes:

| Set | Mode | zstd bytes | Images in the output | Opaque base64 in the output | zstd bytes without images or opaque base64 |
| --- | --- | ---: | ---: | ---: | ---: |
| rest | tar | 28929623 | 0.0 % | 0.0 % | 28929623 |
| rest | per-file | 32268595 | 0.0 % | 0.0 % | 32268595 |
| holdout | tar | 57586944 | 2.7 % | 5.0 % | 53116800 |
| holdout | per-file | 70527489 | 2.2 % | 4.1 % | 66048107 |
| screens | tar | 244002232 | 84.3 % | 7.2 % | 20796583 |
| screens | per-file | 255801988 | 82.2 % | 6.9 % | 27971156 |

Suppose a packer left the images and the opaque base64 as zstd keeps them and packed the rest
to nothing. It would then reach the zstd bytes divided by the bytes of images and opaque base64
in that output. To reach a threshold `T`, the rest has to shrink by
`(1 - s) / (1/T - s)`, where `s` is the share of images and opaque base64 in the output:

| Set | Mode | Class | Share `s` | Upper limit | Rest must shrink for 1.3× | for 2× |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| holdout | tar | text-only | 5.2 % | 19.39× | 1.32× | 2.12× |
| holdout | per-file | text-only | 4.2 % | 23.83× | 1.32× | 2.09× |
| screens | tar | text-only | 45.8 % | 2.18× | 1.74× | 12.91× |
| screens | per-file | text-only | 38.7 % | 2.59× | 1.60× | 5.42× |
| screens | tar | with screenshots | 91.5 % | 1.09× | not reachable | not reachable |
| screens | per-file | with screenshots | 89.1 % | 1.12× | not reachable | not reachable |

The shares are quotients of the zstd bytes in the reports. Text-only: the zstd bytes without
images less the bytes without images or opaque base64, over the bytes without images. The bytes
without images are 56005445 (tar) and 68941754 (per-file) on `public-agents-holdout`, and
38372608 and 45611482 on `public-agents-screens`. With screenshots: the zstd bytes less the bytes
without images or opaque base64, over the zstd bytes.

- **Logs with screenshots:** a text packer cannot pass the no-go threshold on this set, however
  good it is. B already reaches 1.06 of the 1.09 that are possible as one tar. Only smaller
  images can move this class, and that is the recompressor of the next section.
- **Text-only logs:** on the two text-only hold-out sets the opaque base64 is 0 % and 5 % of the
  output, so it hardly limits the thresholds. On `public-agents-screens` without images, it is
  nearly half of what is left. There even 1.3× as one tar needs the text packed 1.74× smaller
  than zstd packs it, and 2× needs 12.91×. The best text model measured here, B, is 1.18–1.24×
  smaller than zstd on the two text-only hold-out sets (above).

## Archive scenario

Rule 4 of the addendum. Sessions are appended one segment per file, one file is fetched back,
and the archive is searched. The comparison is `zstd -19 --long=31` file by file. All appended
entries are read tier and bit-exact.

| Set | Entry | Bytes | vs zstd file by file (≥ 1.30) | Fetch s: smallest, median, largest (≤ 1 s) | Search s (zstd file by file) |
| --- | --- | ---: | ---: | --- | --- |
| rest | archive, -19 | 32153671 | 1.00 ✗ | 0.006, 0.009, 1.113 ✗ | 1.078 (2.951) |
| rest | archive, -9 | 38757483 | 0.83 ✗ | 0.007, 0.010, 1.085 ✗ | 1.177 (2.951) |
| holdout | archive, -19 | 68532807 | 1.03 ✗ | 0.011, 0.014, 0.099 | 1.124 (4.892) |
| holdout | archive, -9 | 72787430 | 0.97 ✗ | 0.010, 0.013, 0.089 | 1.025 (4.892) |
| screens | archive, -19 | 245348862 | 1.04 ✗ | 0.011, 0.082, 0.416 | 1.538 (2.193) |
| screens | archive, -9 | 252039191 | 1.01 ✗ | 0.007, 0.067, 0.414 | 1.388 (2.193) |
| subset (development) | archive, -19 | 6771293 | 0.95 ✗ | 0.007, 0.008, 0.272 | 0.249 (1.087) |

- **Size: missed** on every set, by far: 1.00–1.04 instead of 1.30.
- **Fetch one file: met** on two sets. It is missed on `public-agents-rest` by its largest file
  (237391034 bytes, for which the fetch reads 53.5 % of the archive), at 1.113 s under the load
  described above.
- **Search: met** on every set: 2.7×, 4.4× and 1.4× faster than `zstd -d | grep` file by file
  (quotients of the search seconds above). As one tar, zstd searches faster than the archive on
  all three sets (0.964, 0.747 and 1.105 s).
- **The cost of file by file:** zstd as one tar is 1.12×, 1.22× and 1.05× smaller than zstd file
  by file (28929623 against 32268595, 57586944 against 70527489 and 244002232 against 255801988
  bytes). That is the context shared across files. An archive of segments gives it up, and the
  archive of prototype 1 does not win it back: its segments share only the store of long
  strings (ADR 0043).

Prototype 1 is the only prototype with an archive. A and B are not built as archives. On these
sets they are 1.03–1.24× file by file, which would also miss 1.30.

## Competitors: OpenZL and clp-s

OpenZL and clp-s are not in the 45 hold-out runs. Their numbers come from earlier runs on the
subset and on `public-agents-screens`:

| Tool | Set | Mode | vs zstd | Bit-exact | Search s (zstd file by file) |
| --- | --- | --- | ---: | --- | --- |
| OpenZL `zli --profile serial -l 9` | subset | tar | 0.68 | yes | |
| OpenZL `zli --profile serial -l 9` | subset | per-file | 0.75 | yes | |
| OpenZL `zli --profile lz` (trained) | subset, measure split | tar | 0.68 | yes | |
| clp-s `--compression-level 19` | subset | per-file | 0.77 | no, same JSON only | 5.531 (3.945) |
| clp-s `--compression-level 19` | screens | per-file | 0.90 (0.87 without images) | no, same JSON only | 3.733 (1.143) |

Sources: [2026-12-04-public-agents-subset](../results/2026-12-04-public-agents-subset/report.md)
and [2026-12-06-public-agents-screens-clp-s](../results/2026-12-06-public-agents-screens-clp-s/report.md),
each in one run with its own zstd baseline. Neither competitor packs smaller than zstd on
these sets. OpenZL v0.3.0 is measured without a JSON transform, which `zli` does not offer
([competitors.md](competitors.md#openzl)). clp-s searches, but more slowly than
`zstd -d | grep` file by file, and gives the same JSON records back, not the same bytes. So
neither competitor sets the bar here; zstd does. A run of both on the two text-only hold-out
sets is still missing.

## Cost: time, throughput and memory

`public-agents-rest` as one tar, one thread per tool, under the load described above. The other
sets and modes are in the reports.

| Entry | Tier | Pack s | Unpack s | Pack MB/s | Unpack MB/s | Pack peak MiB | Unpack peak MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `zstd -19 --long=31` | read | 223.511 | 0.680 | 2.28 | 749.46 | 834.4 | 490.8 |
| `zstd -9 --long=31` | read | 7.030 | 0.717 | 72.51 | 711.21 | 563.7 | 491.1 |
| prototype 1, -9, line numbers out | read | 16.809 | 3.244 | 30.33 | 157.15 | 2681.5 | 1723.4 |
| prototype 1, -19, line numbers out | read | 187.834 | 3.370 | 2.71 | 151.28 | 2674.9 | 1717.7 |
| prototype 1, -9, line numbers out, store bsc | archive | 37.441 | 13.289 | 13.61 | 38.36 | 2673.8 | 1716.4 |
| A (deltas) | read | 206.845 | 3.041 | 2.46 | 167.63 | 2706.3 | 1725.8 |
| A (lz) | read | 1143.552 | 4.320 | 0.45 | 118.01 | 4423.4 | 1690.8 |
| B (cm) | archive | 1776.330 | 909.649 | 0.29 | 0.56 | 2597.3 | 1703.2 |
| `zpaq -m5` | archive | 1154.836 | 1102.000 | 0.44 | 0.46 | 974.8 | 908.8 |

- **Prototype 1** unpacks at about a fifth of zstd's speed, about 150 MB/s, and needs about three
  times its peak memory as one tar: the whole tar is held in memory. At level 9 it packs about
  11 times faster than at level 19, and is 0.90 instead of 1.12 of zstd -19 in size
  (31995947 against 25769797 bytes).
- **B** unpacks 1338 times as slowly as zstd (909.649 against 0.680 s), about 0.5 MB/s. That is
  archive tier on every set, whatever the load.
- **Time per step of prototype 1** ([measuring.md](measuring.md#time-per-step), subset as one tar,
  run on 2026-12-06 on another machine,
  [results](../results/2026-12-06-public-agents-subset-timings/report.md)). At level 19, zstd
  takes 90.5 % of the time of packing. At level 3 the work around it shows: splitting lines into
  skeleton and values and checking each line takes 27.3 %, checking the packed bytes 25.3 %,
  decoding base64 18.5 % and zstd only 13.5 %. When unpacking, joining skeletons and values
  takes 56.6 % (`timings/level-3-run-1-unpack.json`). A faster tier of prototype 1 has to speed
  up the split, the check and base64, not the compressor.

## Methods that lost

ADR 0022, rule 7: every method keeps its numbers. As one tar, `public-agents-rest`,
`public-agents-holdout` and `public-agents-screens` in that order.

- **A, deltas for near-duplicate strings** (LP-41,
  [ADR 0029](adr/0029-near-duplicate-long-strings-as-deltas.md)): 1.03, 1.03 and 1.03×, at most
  0.9 % smaller than prototype 1 at the same level (28142193 against 28396908 bytes on
  `public-agents-rest`). `vs equally fast` is 0.95, 0.94 and 1.05. zstd's long window already
  finds what the deltas find.
- **A, the best of zstd, LZMA2 and brotli per stream** (LP-42,
  [ADR 0030](adr/0030-best-lz-method-per-stream-and-an-ordered-store.md)): 1.11, 1.08 and 1.04×.
  `vs equally fast` is 1.01, 0.99 and 1.04. It packs at 0.45 MB/s, 6 to 9 times as long as
  prototype 1 at level 19 with line numbers out. That entry is smaller on `public-agents-rest`
  (25769797 against 25955091 bytes) and 2 % larger on `public-agents-holdout`.
- **B, context mixing as the archive tier** (LP-43,
  [ADR 0033](adr/0033-prototype-b-in-bench-run.md)): the smallest prototype, at 1.18, 1.23 and
  1.06×, but `vs equally fast` 0.91, 0.97 and 1.02 against `zpaq -m5`, which packs faster and is
  smaller as one tar on both text-only sets. Prototype 1 with line numbers out and store bsc is as small on
  `public-agents-rest` (24596157 against 24588022 bytes) and unpacks 68 times faster
  (13.289 against 909.649 s). B is 10 % smaller on `public-agents-holdout`.
- **C, a small language model as predictor** (LP-52,
  [ADR 0034](adr/0034-prototype-c-feasibility-of-a-small-language-model.md),
  [ADR 0040](adr/0040-prototype-c-stops-after-the-feasibility-spike.md)): only the feasibility
  spike, no entry in `bench run`. On 64 windows of text strings of the sample: 0.837 bits per
  byte, against 1.232 for `paq8px -8` on the same bytes. The model runs at about 87 bytes per
  second per core (AVX2 build), four orders of magnitude slower than B unpacks. Text is the
  minor part of the output wherever screenshots are in the logs (above).
- **Transforms** (prototype T, LP-75): only taking out the line numbers of file views was kept.
  It makes prototype 1 9.3 %, 2.5 % and 0.1 % smaller (25769797 against 28396908, 54637374
  against 56012026 and 236542063 against 236719182 bytes).

## Repacking the images (LP-50)

Measured on the distinct images that the base64 block decodes from `public-agents-screens`, each
image once, file by file
([ADR 0039](adr/0039-image-recompressors-measured-on-the-images-of-the-logs.md)):

| Images | Count | Bytes | zstd -19 bytes | Best tool | Its bytes | vs zstd | Bit-exact |
| --- | ---: | ---: | ---: | --- | ---: | ---: | --- |
| PNG | 539 | 202454531 | 190100730 | preflate-rs | 119102297 | 1.60 | yes |
| JPEG | 167 | 17093801 | 15780414 | preflate-rs | 11890737 | 1.33 | yes |
| JPEG | 167 | 17093801 | 15780414 | Lepton | 11581854 | 1.34 | no (1 failed) |
| JPEG | 167 | 17093801 | 15780414 | JPEG XL (`cjxl --lossless_jpeg=1`) | 13159924 | 1.20 | yes |

Sources: [PNG](../results/2026-12-06-public-agents-screens-png/report.md),
[JPEG](../results/2026-12-06-public-agents-screens-jpeg/report.md). This is the only lever
measured that moves the class with screenshots: images are 84.3 % of what zstd writes for that
set. The logs can hold the same image more than once, and zstd's window already catches such
repeats, so these ratios cannot be applied to the logs as they are. Repacking images belongs to
the separate recompressor, not to agentar (ADR 0039).

## Recommendation

For the decision on the go/no-go (by a maintainer, with the private logs measured locally;
no numbers from private logs are published).

**Text-only logs: no-go on the public data.**

- Go, first way (2× smaller than zstd): not met. At best 1.24×, by B, which is archive tier and
  at most 1.01 `vs equally fast`. In the read tier, at best 1.13× file by file and 1.12× as one
  tar.
- Go, second way (archive scenario): not met. Search is met, fetching mostly. Size is
  1.00–1.04× of zstd file by file instead of 1.30×.
- No-go (below 1.3× and no advantage in appending or search): the size part holds on every set.
  The one advantage measured is search, 1.4–4.4× faster than zstd file by file, but not faster
  than zstd as one tar. Rule 4 of the addendum says when appending and search count: only
  together with 1.3× in size. Read that way, the search advantage does not lift the no-go.
  Whether it should is for the decision.

**Logs with screenshots: no-go.** At best 1.06×. Images and opaque base64 are 91.5 % of zstd's
output, so no text packer can pass 1.09× on this set. What would help is repacking the images
(1.60× on PNG), which is the recompressor's work.

**If the decision is a go anyway**, for example because the private logs differ, the
measurements support this combination for phase L1:

| Part | What | Why |
| --- | --- | --- |
| fast tier | prototype 1 at zstd level 9, line numbers out | `vs equally fast` 1.19, 1.08 and 1.02 as one tar; packs at 25–39 MB/s |
| default tier | prototype 1 at zstd level 19, line numbers out | read tier, 1.12, 1.05 and 1.03× as one tar |
| archive tier | prototype 1, line numbers out, store coded by a BWT (bsc) | above 1.00 `vs equally fast` in every row; as small as B on `public-agents-rest` and 68 times faster to unpack; B only as an option where unpacking time does not matter |
| transforms | line numbers of file views out | the only transform kept: 9.3 % smaller on `public-agents-rest` |
| archive | segments with a shared store, fetch and search on the archive | fetch and search meet rule 4; size needs context shared across segments, which zstd as one tar shows is worth 5–22 % |
| not taken | deltas, best-of-three LZ, C | no gain over the parts above at their cost |

## Limits

- **Times under load.** All 45 runs ran side by side (see [How it was measured](#how-it-was-measured)).
  Times, `vs equally fast` and the tier are therefore not from a machine without other load
  (rule 5). Sizes, and with them every threshold of the recommendation, do not depend on it.
- **OpenZL and clp-s** were not measured on the hold-out sets, only on the subset and on
  `public-agents-screens`.
- **`public-agents-screens`** is not a strict hold-out set (see above).
- **Public data.** `claude-code-mimo` (the subset and part of `public-agents-rest`) is converted
  from another format. Part of `kernelbench-hard` in `public-agents-holdout` was converted to the
  Claude Code format by its uploader ([testset.md](testset.md#hold-out-set)). Real logs can look
  different. That is why the private logs are measured locally for the decision.
- **One thread per tool.** No entry was measured with several threads.

## Raw values and commands

| Directory | Content |
| --- | --- |
| [`results/2026-12-07-public-agents-rest/`](../results/2026-12-07-public-agents-rest/report.md) | 15 runs merged: sizes, times, tiers, archive scenario, images and opaque base64 |
| [`results/2026-12-07-public-agents-holdout/`](../results/2026-12-07-public-agents-holdout/report.md) | the same for `public-agents-holdout` |
| [`results/2026-12-07-public-agents-screens/`](../results/2026-12-07-public-agents-screens/report.md) | the same for `public-agents-screens`, every entry with and without images |
| `results/2026-12-07-<set>-<list>/` | the 15 runs of each set before merging |
| subset, OpenZL, clp-s, images, time per step | the directories linked in the sections above |

The lists are `results/tools-<set>-<list>.json`. All runs are made in the benchmark image, from the
repository root, with Docker only ([measuring.md](measuring.md)). Each run takes between 8 and
96 minutes; together they run longer than one measurement run of 60 minutes, so the lists are
made one by one or side by side and merged:

```sh
lists="read-tar read-per-file xz-tar xz-per-file brotli-tar brotli-per-file deltas-tar \
  deltas-per-file lz-tar lz-per-file cm-tar cm-per-file zpaq-tar zpaq-per-file archive"
for set in public-agents-rest public-agents-holdout public-agents-screens; do
  scripts/bench-image.sh --fetch "$set"
  r=results/$(date -u +%F)-$set   # the merged runs, by the day of the first
  for list in $lists; do
    dir=results/$(date -u +%F)-$set   # the day this run starts on
    scripts/bench-image.sh --run "$set" --tools "results/tools-$set-$list.json" || break
    mkdir "$r-$list" && mv "$dir/report.md" "$dir/values.json" "$r-$list/" && rm -r "$dir" || break
  done
  cargo run -p bench -- report "$r" --merge $(for list in $lists; do printf '%s ' "$r-$list"; done)
done
```

`bench report results/<dir>` writes any `report.md` again from its `values.json`.
