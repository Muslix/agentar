# bench report: public-agents-subset-sample, 2026-12-04

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   4 |
| memory GiB    |                                31.2 |

## Tools

| tool                           |                                                                 version | threads | files |         modes | bit-exact |
| :----------------------------- | ----------------------------------------------------------------------: | ------: | ----: | ------------: | --------: |
| zstd -19 --long=31             |                                                                   1.6.0 |       1 |   all | tar, per-file |       yes |
| xz -9e                         |                                                     xz (XZ Utils) 5.8.1 |       1 |   all | tar, per-file |       yes |
| brotli -q 11 --large_window=30 |                                                            brotli 1.1.0 |       1 |   all | tar, per-file |       yes |
| bsc -b1024 -e2                 | This is bsc, Block Sorting Compressor. Version 3.4.1, 18 November 2026. |       1 |   all | tar, per-file |       yes |
| 7z -m0=PPMd -mx=9              |                                                    25.01+dfsg-1~deb13u2 |       1 |   all | tar, per-file |       yes |
| zpaq -m5                       |                                                           7.15+repack-1 |       1 |   all | tar, per-file |       yes |
| paq8px -8                      |                                             paq8px data compressor v217 |       1 |   all |           tar |       yes |

## Test set

| files   | count |   bytes |
| :------ | ----: | ------: |
| all     |    99 | 3525169 |
| measure |    20 |  784625 |
| train   |    79 | 2740544 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool                           | files | original bytes | total bytes | ratio | bits/byte | vs baseline |  pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | ------: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31             |   all |        3525169 |      357184 |  9.87 |     0.811 |        1.00 |   1.239 |    0.015 |          56.7 |             5.9 |       yes |
| xz -9e                         |   all |        3525169 |      342556 | 10.29 |     0.777 |        1.04 |   1.622 |    0.036 |          90.4 |             5.0 |       yes |
| brotli -q 11 --large_window=30 |   all |        3525169 |      334456 | 10.54 |     0.759 |        1.07 |   6.265 |    0.011 |          52.3 |             6.1 |       yes |
| bsc -b1024 -e2                 |   all |        3525169 |      329546 | 10.70 |     0.748 |        1.08 |   0.125 |    0.096 |          12.4 |            11.3 |       yes |
| 7z -m0=PPMd -mx=9              |   all |        3525169 |      340437 | 10.35 |     0.773 |        1.05 |   0.512 |    0.468 |          70.8 |            70.5 |       yes |
| zpaq -m5                       |   all |        3525169 |      267256 | 13.19 |     0.607 |        1.34 |   9.228 |    9.227 |         130.1 |           130.6 |       yes |
| paq8px -8                      |   all |        3525169 |      182913 | 19.27 |     0.415 |        1.95 | 600.988 |  539.442 |        2293.6 |          2436.5 |       yes |

### per-file

| tool                           | files | original bytes | total bytes | ratio | bits/byte | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | -----: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31             |   all |        3525169 |      586148 |  6.01 |     1.330 |        1.00 |  1.839 |    0.403 |          11.1 |             2.6 |       yes |
| xz -9e                         |   all |        3525169 |      582292 |  6.05 |     1.321 |        1.01 |  2.496 |    0.455 |          39.8 |             2.1 |       yes |
| brotli -q 11 --large_window=30 |   all |        3525169 |      526632 |  6.69 |     1.195 |        1.11 |  5.445 |    0.323 |          13.9 |             2.4 |       yes |
| bsc -b1024 -e2                 |   all |        3525169 |      597614 |  5.90 |     1.356 |        0.98 |  0.443 |    0.441 |           3.9 |             3.7 |       yes |
| 7z -m0=PPMd -mx=9              |   all |        3525169 |      842356 |  4.18 |     1.912 |        0.70 |  1.229 |    1.070 |          13.8 |            14.2 |       yes |
| zpaq -m5                       |   all |        3525169 |      598226 |  5.89 |     1.358 |        0.98 | 15.972 |   16.228 |          90.3 |            90.3 |       yes |

## Base64 images

| files   | images | image bytes |   bytes | image share |
| :------ | -----: | ----------: | ------: | ----------: |
| all     |      0 |           0 | 3525169 |       0.0 % |
| measure |      0 |           0 |  784625 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: |
| zstd -19 --long=31 |      tar |   all |      357184 |                     357184 |                0.0 % |
| zstd -19 --long=31 | per-file |   all |      586148 |                     586148 |                0.0 % |

### tar with and without images

| tool                           | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31             |   all |      357184 |         357184 |  9.87 |                 9.87 |        1.00 |                       1.00 |                      yes |
| xz -9e                         |   all |      342556 |         342556 | 10.29 |                10.29 |        1.04 |                       1.04 |                      yes |
| brotli -q 11 --large_window=30 |   all |      334456 |         334456 | 10.54 |                10.54 |        1.07 |                       1.07 |                      yes |
| bsc -b1024 -e2                 |   all |      329546 |         329546 | 10.70 |                10.70 |        1.08 |                       1.08 |                      yes |
| 7z -m0=PPMd -mx=9              |   all |      340437 |         340437 | 10.35 |                10.35 |        1.05 |                       1.05 |                      yes |
| zpaq -m5                       |   all |      267256 |         267256 | 13.19 |                13.19 |        1.34 |                       1.34 |                      yes |
| paq8px -8                      |   all |      182913 |         182913 | 19.27 |                19.27 |        1.95 |                       1.95 |                      yes |

### per-file with and without images

| tool                           | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31             |   all |      586148 |         586148 |  6.01 |                 6.01 |        1.00 |                       1.00 |                      yes |
| xz -9e                         |   all |      582292 |         582292 |  6.05 |                 6.05 |        1.01 |                       1.01 |                      yes |
| brotli -q 11 --large_window=30 |   all |      526632 |         526632 |  6.69 |                 6.69 |        1.11 |                       1.11 |                      yes |
| bsc -b1024 -e2                 |   all |      597614 |         597614 |  5.90 |                 5.90 |        0.98 |                       0.98 |                      yes |
| 7z -m0=PPMd -mx=9              |   all |      842356 |         842356 |  4.18 |                 4.18 |        0.70 |                       0.70 |                      yes |
| zpaq -m5                       |   all |      598226 |         598226 |  5.89 |                 5.89 |        0.98 |                       0.98 |                      yes |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |      tar |   all |    0.023 |             5.8 |     502 |
| zstd -19 --long=31 | per-file |   all |    0.650 |             2.5 |     502 |

## Columns

- **total bytes**: the packed output plus the dictionary.
- **ratio**: (original bytes - bytes of failed files) / total bytes.
- **bits/byte**: total bytes * 8 / (original bytes - bytes of failed files), the bits spent on each byte of the files; lower is better.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **s**: wall-clock seconds. **peak MiB**: the largest resident set (GNU time).
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
- **image share**: the bytes of base64 images (`"data":"..."` strings of 1000 or more base64 characters) over all bytes of the files. **images in the output**: (total bytes - total bytes without images) / total bytes of the baseline. **without images**: the same tool on the files with every image emptied to `"data":""`, compared with the baseline on those files.
