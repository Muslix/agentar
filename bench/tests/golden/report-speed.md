# bench report: invented-speed, 2026-12-04

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                  value |
| :------------ | ---------------------: |
| CPU           | Invented CPU @ 2.0 GHz |
| logical cores |                      4 |
| memory GiB    |                    7.8 |

## Tools

| tool                                                   |     version | threads | files | modes |  bit-exact |
| :----------------------------------------------------- | ----------: | ------: | ----: | ----: | ---------: |
| zstd -19 --long=31                                     |      v1.5.7 |       1 |   all |   tar |        yes |
| zstd -3 --long=31                                      |      v1.5.7 |       1 |   all |   tar |        yes |
| zstd -9 --long=31                                      |      v1.5.7 |       1 |   all |   tar |        yes |
| bsc -b1024 -e2                                         |       3.4.1 |       1 |   all |   tar |        yes |
| zli --profile serial -l 9                              |       0.1.0 |       1 |   all |   tar | json-equal |
| bench proto deltas, zstd -19 per stream                | bench 0.0.0 |       1 |   all |   tar |        yes |
| bench proto cm, context mixing per kind of stream      | bench 0.0.0 |       1 |   all |   tar |        yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream | bench 0.0.0 |       1 |   all |   tar |        yes |
| bench proto, zstd -19 per stream                       | bench 0.0.0 |       1 |   all |   tar |        yes |

## Test set

| files   | count |   bytes |
| :------ | ----: | ------: |
| all     |    10 | 1000000 |
| measure |     2 |  200000 |
| train   |     8 |  800000 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool                                                   | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |  pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB |  bit-exact |
| :----------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | ------: | -------: | --------: | ----------: | ------: | ------------: | --------------: | ---------: |
| zstd -19 --long=31                                     |   all |        1000000 |      100000 | 10.00 |     0.800 |        1.00 |            0.80 |  20.000 |    0.125 |      0.05 |        8.00 |    read |         100.0 |             8.0 |        yes |
| zstd -3 --long=31                                      |   all |        1000000 |      140000 |  7.14 |     1.120 |        0.71 |               - |   0.500 |    0.150 |      2.00 |        6.67 |    read |         100.0 |             8.0 |        yes |
| zstd -9 --long=31                                      |   all |        1000000 |      120000 |  8.33 |     0.960 |        0.83 |            1.17 |   1.000 |    0.125 |      1.00 |        8.00 |    read |         100.0 |             8.0 |        yes |
| bsc -b1024 -e2                                         |   all |        1000000 |       90000 | 11.11 |     0.720 |        1.11 |            0.89 |   2.000 |    1.500 |      0.50 |        0.67 | archive |         100.0 |             8.0 |        yes |
| zli --profile serial -l 9                              |   all |        1000000 |       80000 | 12.50 |     0.640 |        1.25 |            1.50 |   1.750 |    0.500 |      0.57 |        2.00 |    read |         100.0 |             8.0 | json-equal |
| bench proto deltas, zstd -19 per stream                |   all |        1000000 |       95000 | 10.53 |     0.760 |        1.05 |            1.26 |   1.500 |    0.300 |      0.67 |        3.33 |    read |         100.0 |             8.0 |        yes |
| bench proto cm, context mixing per kind of stream      |   all |        1000000 |       60000 | 16.67 |     0.480 |        1.67 |            1.33 | 120.000 |   30.000 |      0.01 |        0.03 | archive |         100.0 |             8.0 |        yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream |   all |        1000000 |      110000 |  9.09 |     0.880 |        0.91 |            0.73 |   3.000 |    0.500 |      0.33 |        2.00 |    read |         100.0 |             8.0 |        yes |
| bench proto, zstd -19 per stream                       |   all |        1000000 |      150000 |  6.67 |     1.200 |        0.67 |               - |   0.250 |    1.250 |      4.00 |        0.80 |    read |         100.0 |             8.0 |        yes |

## Base64 images

Not counted: this `values.json` is older than the count of images.

## Columns

- **total bytes**: the packed output plus the dictionary.
- **ratio**: (original bytes - bytes of failed files) / total bytes.
- **bits/byte**: total bytes * 8 / (original bytes - bytes of failed files), the bits spent on each byte of the files; lower is better.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **vs equally fast**: the ratio over the ratio of the smallest other third-party tool (not `bench proto`) that packed the same files in the same mode at least as fast, per byte, in the same run (merged runs: on the same machine), whatever its verdict in **bit-exact**; above 1.00 is smaller than every such tool. `-`: no such tool.
- **s**: wall-clock seconds. **MB/s**: (original bytes - bytes of failed files) / s, in 1,000,000 bytes per second. **peak MiB**: the largest resident set (GNU time).
- **tier**: `read` when the run takes at most 10 times as long to unpack as the baseline in the same mode on the same files, per byte, in the same run (merged runs: on the same machine); else `archive`. `-`: no such baseline.
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **packed bytes per kind of stream**: what a prototype reports about its packed output: the skeletons of the lines, the value streams, the store of long strings, the code streams, the fallback lines, the tar frame and the index, each with its framing, so they add up to the packed bytes (the dictionary not included); their share of it in parentheses.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
- **image share**: the bytes of base64 images (runs of 1000 or more base64 characters, under any key, that decode to the start of a PNG, JPEG, GIF or WebP file) over all bytes of the files. **images in the output**: (total bytes - total bytes without images) / total bytes of the baseline. **without images**: the same tool on the files with every image emptied (its base64 characters left out), compared with the baseline on those files.
