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
| bench proto, zstd -3 per stream  |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |
| bench proto, zstd -9 per stream  |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |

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
| zstd -19 --long=31               |   all |       99997961 |     4937158 | 20.25 |     0.395 |        1.00 |            0.93 | 23.716 |    0.076 |      4.22 |     1317.49 |    read |         247.9 |            99.4 |       yes |
| zstd -3 --long=31                |   all |       99997961 |     6818134 | 14.67 |     0.545 |        0.72 |               - |  0.297 |    0.073 |    337.17 |     1361.26 |    read |         107.4 |            99.7 |       yes |
| zstd -9 --long=31                |   all |       99997961 |     5936314 | 16.85 |     0.475 |        0.83 |            1.15 |  0.703 |    0.072 |    142.22 |     1388.96 |    read |         125.3 |            99.4 |       yes |
| bsc -b1024 -e2                   |   all |       99997961 |     4591942 | 21.78 |     0.367 |        1.08 |            1.29 |  1.729 |    1.206 |     57.84 |       82.95 | archive |         234.4 |           173.8 |       yes |
| bench proto, zstd -19 per stream |   all |       99997961 |     4510507 | 22.17 |     0.361 |        1.09 |            1.02 | 13.856 |    0.402 |      7.22 |      248.81 |    read |         456.0 |           330.2 |       yes |
| bench proto, zstd -3 per stream  |   all |       99997961 |     5897824 | 16.96 |     0.472 |        0.84 |            1.01 |  1.550 |    0.436 |     64.50 |      229.23 |    read |         457.4 |           331.6 |       yes |
| bench proto, zstd -9 per stream  |   all |       99997961 |     5209629 | 19.19 |     0.417 |        0.95 |            0.88 |  1.824 |    0.393 |     54.83 |      254.20 |    read |         457.0 |           330.9 |       yes |

### per-file

| tool                             | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31               |   all |       99997961 |     6402123 | 15.62 |     0.512 |        1.00 |            0.96 | 24.454 |    0.797 |      4.09 |      125.44 | read |         229.8 |            82.2 |       yes |
| zstd -3 --long=31                |   all |       99997961 |     8075134 | 12.38 |     0.646 |        0.79 |               - |  1.560 |    1.288 |     64.08 |       77.65 | read |          89.9 |            82.1 |       yes |
| zstd -9 --long=31                |   all |       99997961 |     7242238 | 13.81 |     0.579 |        0.88 |            1.12 |  1.942 |    1.159 |     51.48 |       86.30 | read |         107.7 |            82.1 |       yes |
| bsc -b1024 -e2                   |   all |       99997961 |     6169350 | 16.21 |     0.494 |        1.04 |            1.17 |  2.987 |    2.422 |     33.48 |       41.29 | read |         187.7 |           137.8 |       yes |
| bench proto, zstd -19 per stream |   all |       99997961 |     6912587 | 14.47 |     0.553 |        0.93 |            0.89 | 15.062 |    1.184 |      6.64 |       84.48 | read |         341.6 |           217.2 |       yes |
| bench proto, zstd -3 per stream  |   all |       99997961 |     8165254 | 12.25 |     0.653 |        0.78 |            0.89 |  2.703 |    1.325 |     37.00 |       75.49 | read |         311.5 |           218.0 |       yes |
| bench proto, zstd -9 per stream  |   all |       99997961 |     7501410 | 13.33 |     0.600 |        0.85 |            0.82 |  3.038 |    1.267 |     32.91 |       78.94 | read |         321.7 |           217.6 |       yes |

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
| bench proto, zstd -3 per stream  |   all |     5897824 |        5897824 | 16.96 |                16.96 |        0.84 |                       0.84 |                      yes |
| bench proto, zstd -9 per stream  |   all |     5209629 |        5209629 | 19.19 |                19.19 |        0.95 |                       0.95 |                      yes |

### per-file with and without images

| tool                             | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31               |   all |     6402123 |        6402123 | 15.62 |                15.62 |        1.00 |                       1.00 |                      yes |
| zstd -3 --long=31                |   all |     8075134 |        8075134 | 12.38 |                12.38 |        0.79 |                       0.79 |                      yes |
| zstd -9 --long=31                |   all |     7242238 |        7242238 | 13.81 |                13.81 |        0.88 |                       0.88 |                      yes |
| bsc -b1024 -e2                   |   all |     6169350 |        6169350 | 16.21 |                16.21 |        1.04 |                       1.04 |                      yes |
| bench proto, zstd -19 per stream |   all |     6912587 |        6912587 | 14.47 |                14.47 |        0.93 |                       0.93 |                      yes |
| bench proto, zstd -3 per stream  |   all |     8165254 |        8165254 | 12.25 |                12.25 |        0.78 |                       0.78 |                      yes |
| bench proto, zstd -9 per stream  |   all |     7501410 |        7501410 | 13.33 |                13.33 |        0.85 |                       0.85 |                      yes |

## Packed bytes per kind of stream

| tool                             |     mode | files |       skeleton |           values |            store |          codes |  fallback |          tar |          index | packed bytes |
| :------------------------------- | -------: | ----: | -------------: | ---------------: | ---------------: | -------------: | --------: | -----------: | -------------: | -----------: |
| bench proto, zstd -19 per stream |      tar |   all |  12369 (0.3 %) |  455802 (10.1 %) | 3657528 (81.1 %) | 374079 (8.3 %) | 0 (0.0 %) | 8451 (0.2 %) |   2278 (0.1 %) |      4510507 |
| bench proto, zstd -19 per stream | per-file |   all | 271505 (3.9 %) | 1163652 (16.8 %) | 4783829 (69.2 %) | 407852 (5.9 %) | 0 (0.0 %) | 1497 (0.0 %) | 284252 (4.1 %) |      6912587 |
| bench proto, zstd -3 per stream  |      tar |   all |  16572 (0.3 %) |  625544 (10.6 %) | 4869152 (82.6 %) | 374515 (6.4 %) | 0 (0.0 %) | 9591 (0.2 %) |   2450 (0.0 %) |      5897824 |
| bench proto, zstd -3 per stream  | per-file |   all | 293903 (3.6 %) | 1306769 (16.0 %) | 5861962 (71.8 %) | 406846 (5.0 %) | 0 (0.0 %) | 1497 (0.0 %) | 294277 (3.6 %) |      8165254 |
| bench proto, zstd -9 per stream  |      tar |   all |  14153 (0.3 %) |  562111 (10.8 %) | 4248106 (81.5 %) | 374334 (7.2 %) | 0 (0.0 %) | 8597 (0.2 %) |   2328 (0.0 %) |      5209629 |
| bench proto, zstd -9 per stream  | per-file |   all | 276657 (3.7 %) | 1242498 (16.6 %) | 5289939 (70.5 %) | 406796 (5.4 %) | 0 (0.0 %) | 1497 (0.0 %) | 284023 (3.8 %) |      7501410 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |      tar |   all |    0.079 |           100.3 |    2826 |
| zstd -19 --long=31 | per-file |   all |    1.094 |            82.8 |    2826 |

## Columns

- **total bytes**: the packed output plus the dictionary.
- **ratio**: (original bytes - bytes of failed files) / total bytes.
- **bits/byte**: total bytes * 8 / (original bytes - bytes of failed files), the bits spent on each byte of the files; lower is better.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **vs equally fast**: the ratio over the ratio of the smallest other third-party tool (not `bench proto`) that packed the same files in the same mode at least as fast, per byte, in the same run, whatever its verdict in **bit-exact**; above 1.00 is smaller than every such tool. `-`: no such tool.
- **s**: wall-clock seconds. **MB/s**: (original bytes - bytes of failed files) / s, in 1,000,000 bytes per second. **peak MiB**: the largest resident set (GNU time).
- **tier**: `read` when the run takes at most 10 times as long to unpack as the baseline in the same mode on the same files, per byte, in the same run; else `archive`. `-`: no such baseline.
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **packed bytes per kind of stream**: what a prototype reports about its packed output: the skeletons of the lines, the value streams, the store of long strings, the code streams, the fallback lines, the tar frame and the index, each with its framing, so they add up to the packed bytes (the dictionary not included); their share of it in parentheses.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
- **image share**: the bytes of base64 images (runs of 1000 or more base64 characters, under any key, that decode to the start of a PNG, JPEG, GIF or WebP file) over all bytes of the files. **images in the output**: (total bytes - total bytes without images) / total bytes of the baseline. **without images**: the same tool on the files with every image emptied (its base64 characters left out), compared with the baseline on those files.
