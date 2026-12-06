# bench report: public-agents-subset, 2026-12-06

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   6 |
| memory GiB    |                                31.2 |

## Tools

| tool                             |                                                                 version | threads | files |         modes | bit-exact |
| :------------------------------- | ----------------------------------------------------------------------: | ------: | ----: | ------------: | --------: |
| zstd -19 --long=31               |                                                                   1.6.0 |       1 |   all | tar, per-file |       yes |
| zstd -3 --long=31                |                                                                   1.6.0 |       1 |   all | tar, per-file |       yes |
| zstd -9 --long=31                |                                                                   1.6.0 |       1 |   all | tar, per-file |       yes |
| bsc -b1024 -e2                   | This is bsc, Block Sorting Compressor. Version 3.4.1, 18 November 2026. |       1 |   all | tar, per-file |       yes |
| bench proto, zstd -19 per stream |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |

## Test set

| files   | count |    bytes |
| :------ | ----: | -------: |
| all     |   499 | 99997961 |
| measure |   100 | 85563382 |
| train   |   399 | 14434579 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool                             | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31               |   all |       99997961 |     4937158 | 20.25 |     0.395 |        1.00 |            0.93 | 27.162 |    0.083 |      3.68 |     1200.23 |    read |         247.5 |            99.9 |       yes |
| zstd -3 --long=31                |   all |       99997961 |     6818134 | 14.67 |     0.545 |        0.72 |               - |  0.464 |    0.119 |    215.37 |      839.08 |    read |         107.2 |           100.3 |       yes |
| zstd -9 --long=31                |   all |       99997961 |     5936314 | 16.85 |     0.475 |        0.83 |            1.15 |  0.769 |    0.091 |    129.96 |     1095.29 |    read |         125.0 |           100.1 |       yes |
| bsc -b1024 -e2                   |   all |       99997961 |     4591942 | 21.78 |     0.367 |        1.08 |            1.29 |  2.098 |    1.389 |     47.66 |       72.01 | archive |         234.3 |           173.8 |       yes |
| bench proto, zstd -19 per stream |   all |       99997961 |     4510507 | 22.17 |     0.361 |        1.09 |            1.02 | 17.168 |    0.437 |      5.82 |      228.92 |    read |         456.3 |           330.5 |       yes |

### per-file

| tool                             | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31               |   all |       99997961 |     6402123 | 15.62 |     0.512 |        1.00 |            0.96 | 30.970 |    0.947 |      3.23 |      105.59 | read |         229.3 |            82.7 |       yes |
| zstd -3 --long=31                |   all |       99997961 |     8075134 | 12.38 |     0.646 |        0.79 |               - |  1.361 |    1.044 |     73.46 |       95.80 | read |          89.9 |            82.8 |       yes |
| zstd -9 --long=31                |   all |       99997961 |     7242238 | 13.81 |     0.579 |        0.88 |            1.12 |  1.711 |    0.909 |     58.45 |      110.02 | read |         107.7 |            82.7 |       yes |
| bsc -b1024 -e2                   |   all |       99997961 |     6169350 | 16.21 |     0.494 |        1.04 |            1.17 |  3.295 |    2.700 |     30.34 |       37.04 | read |         187.6 |           137.7 |       yes |
| bench proto, zstd -19 per stream |   all |       99997961 |     6912587 | 14.47 |     0.553 |        0.93 |            0.89 | 18.622 |    1.518 |      5.37 |       65.88 | read |         341.0 |           217.1 |       yes |

## Base64 images

| files   | images | image bytes |    bytes | image share |
| :------ | -----: | ----------: | -------: | ----------: |
| all     |      0 |           0 | 99997961 |       0.0 % |
| measure |      0 |           0 | 85563382 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: |
| zstd -19 --long=31 |      tar |   all |     4937158 |                    4937158 |                0.0 % |
| zstd -19 --long=31 | per-file |   all |     6402123 |                    6402123 |                0.0 % |

### tar with and without images

| tool                             | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31               |   all |     4937158 |        4937158 | 20.25 |                20.25 |        1.00 |                       1.00 |                      yes |
| zstd -3 --long=31                |   all |     6818134 |        6818134 | 14.67 |                14.67 |        0.72 |                       0.72 |                      yes |
| zstd -9 --long=31                |   all |     5936314 |        5936314 | 16.85 |                16.85 |        0.83 |                       0.83 |                      yes |
| bsc -b1024 -e2                   |   all |     4591942 |        4591942 | 21.78 |                21.78 |        1.08 |                       1.08 |                      yes |
| bench proto, zstd -19 per stream |   all |     4510507 |        4510507 | 22.17 |                22.17 |        1.09 |                       1.09 |                      yes |

### per-file with and without images

| tool                             | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31               |   all |     6402123 |        6402123 | 15.62 |                15.62 |        1.00 |                       1.00 |                      yes |
| zstd -3 --long=31                |   all |     8075134 |        8075134 | 12.38 |                12.38 |        0.79 |                       0.79 |                      yes |
| zstd -9 --long=31                |   all |     7242238 |        7242238 | 13.81 |                13.81 |        0.88 |                       0.88 |                      yes |
| bsc -b1024 -e2                   |   all |     6169350 |        6169350 | 16.21 |                16.21 |        1.04 |                       1.04 |                      yes |
| bench proto, zstd -19 per stream |   all |     6912587 |        6912587 | 14.47 |                14.47 |        0.93 |                       0.93 |                      yes |

## Packed bytes per kind of stream

| tool                             |     mode | files |       skeleton |           values |            store |          codes |  fallback |          tar |          index | packed bytes |
| :------------------------------- | -------: | ----: | -------------: | ---------------: | ---------------: | -------------: | --------: | -----------: | -------------: | -----------: |
| bench proto, zstd -19 per stream |      tar |   all |  12369 (0.3 %) |  455802 (10.1 %) | 3657528 (81.1 %) | 374079 (8.3 %) | 0 (0.0 %) | 8451 (0.2 %) |   2278 (0.1 %) |      4510507 |
| bench proto, zstd -19 per stream | per-file |   all | 271505 (3.9 %) | 1163652 (16.8 %) | 4783829 (69.2 %) | 407852 (5.9 %) | 0 (0.0 %) | 1497 (0.0 %) | 284252 (4.1 %) |      6912587 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |      tar |   all |    0.103 |           100.5 |    2826 |
| zstd -19 --long=31 | per-file |   all |    1.310 |            82.8 |    2826 |

## Columns

- **total bytes**: the packed output plus the dictionary.
- **ratio**: (original bytes - bytes of failed files) / total bytes.
- **bits/byte**: total bytes * 8 / (original bytes - bytes of failed files), the bits spent on each byte of the files; lower is better.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **vs equally fast**: the ratio over the ratio of the smallest other third-party tool (not `bench proto`) that packed the same files in the same mode at least as fast, per byte, in the same run, and gave every file back byte-identical; above 1.00 is smaller than every such tool. `-`: no such tool.
- **s**: wall-clock seconds. **MB/s**: (original bytes - bytes of failed files) / s, in 1,000,000 bytes per second. **peak MiB**: the largest resident set (GNU time).
- **tier**: `read` when the run takes at most 10 times as long to unpack as the baseline in the same mode on the same files, per byte, in the same run; else `archive`. `-`: no such baseline.
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **packed bytes per kind of stream**: what a prototype reports about its packed output: the skeletons of the lines, the value streams, the store of long strings, the code streams, the fallback lines, the tar frame and the index, each with its framing, so they add up to the packed bytes (the dictionary not included); their share of it in parentheses.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
- **image share**: the bytes of base64 images (runs of 1000 or more base64 characters, under any key, that decode to the start of a PNG, JPEG, GIF or WebP file) over all bytes of the files. **images in the output**: (total bytes - total bytes without images) / total bytes of the baseline. **without images**: the same tool on the files with every image emptied (its base64 characters left out), compared with the baseline on those files.
