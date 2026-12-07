# bench report: public-agents-subset, 2026-12-07

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   6 |
| memory GiB    |                                31.2 |

## Tools

| tool                                                         |                                                                 version | threads | files |         modes | bit-exact |
| :----------------------------------------------------------- | ----------------------------------------------------------------------: | ------: | ----: | ------------: | --------: |
| zstd -19 --long=31                                           |                                                                   1.6.0 |       1 |   all | tar, per-file |       yes |
| zstd -3 --long=31                                            |                                                                   1.6.0 |       1 |   all | tar, per-file |       yes |
| zstd -9 --long=31                                            |                                                                   1.6.0 |       1 |   all | tar, per-file |       yes |
| bsc -b1024 -e2                                               | This is bsc, Block Sorting Compressor. Version 3.4.1, 18 November 2026. |       1 |   all | tar, per-file |       yes |
| bench proto, zstd -19 per stream                             |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |
| bench proto, zstd -3 per stream                              |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |
| bench proto, zstd -9 per stream                              |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |
| bench proto, zstd -19 per stream, line numbers out           |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |
| bench proto, zstd -9 per stream, line numbers out            |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |
| bench proto, zstd -9 per stream, store bsc                   |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |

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

| tool                                                         | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                           |   all |       99997961 |     4937158 | 20.25 |     0.395 |        1.00 |            0.93 | 26.732 |    0.081 |      3.74 |     1238.09 |    read |         247.7 |            99.4 |       yes |
| zstd -3 --long=31                                            |   all |       99997961 |     6818134 | 14.67 |     0.545 |        0.72 |               - |  0.330 |    0.080 |    302.88 |     1244.58 |    read |         107.4 |            99.6 |       yes |
| zstd -9 --long=31                                            |   all |       99997961 |     5936314 | 16.85 |     0.475 |        0.83 |            1.15 |  0.853 |    0.084 |    117.20 |     1196.69 |    read |         125.2 |            99.6 |       yes |
| bsc -b1024 -e2                                               |   all |       99997961 |     4591942 | 21.78 |     0.367 |        1.08 |            1.29 |  2.014 |    1.296 |     49.66 |       77.15 | archive |         234.3 |           174.2 |       yes |
| bench proto, zstd -19 per stream                             |   all |       99997961 |     4510507 | 22.17 |     0.361 |        1.09 |            1.02 | 15.614 |    0.450 |      6.40 |      222.24 |    read |         533.1 |           330.5 |       yes |
| bench proto, zstd -3 per stream                              |   all |       99997961 |     5897824 | 16.96 |     0.472 |        0.84 |            1.01 |  1.572 |    0.458 |     63.61 |      218.48 |    read |         534.6 |           331.7 |       yes |
| bench proto, zstd -9 per stream                              |   all |       99997961 |     5209629 | 19.19 |     0.417 |        0.95 |            1.14 |  1.953 |    0.452 |     51.21 |      221.02 |    read |         536.6 |           331.2 |       yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |       99997961 |     4131254 | 24.21 |     0.331 |        1.20 |            1.11 | 14.289 |    0.442 |      7.00 |      226.42 |    read |         536.5 |           334.0 |       yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |       99997961 |     4772336 | 20.95 |     0.382 |        1.03 |            0.96 |  2.105 |    0.473 |     47.50 |      211.59 |    read |         540.7 |           334.5 |       yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |       99997961 |     4476759 | 22.34 |     0.358 |        1.10 |            1.03 |  3.751 |    1.305 |     26.66 |       76.65 | archive |         533.2 |           330.2 |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |       99997961 |     4169071 | 23.99 |     0.334 |        1.18 |            1.10 |  3.743 |    1.318 |     26.72 |       75.89 | archive |         537.2 |           334.3 |       yes |

### per-file

| tool                                                         | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                           |   all |       99997961 |     6402123 | 15.62 |     0.512 |        1.00 |            0.96 | 27.262 |    0.957 |      3.67 |      104.53 | read |         229.7 |            81.9 |       yes |
| zstd -3 --long=31                                            |   all |       99997961 |     8075134 | 12.38 |     0.646 |        0.79 |               - |  1.209 |    0.978 |     82.70 |      102.22 | read |          89.6 |            82.3 |       yes |
| zstd -9 --long=31                                            |   all |       99997961 |     7242238 | 13.81 |     0.579 |        0.88 |            1.12 |  1.786 |    0.985 |     55.98 |      101.49 | read |         107.6 |            81.9 |       yes |
| bsc -b1024 -e2                                               |   all |       99997961 |     6169350 | 16.21 |     0.494 |        1.04 |            1.17 |  3.375 |    2.687 |     29.63 |       37.21 | read |         187.6 |           137.7 |       yes |
| bench proto, zstd -19 per stream                             |   all |       99997961 |     6912587 | 14.47 |     0.553 |        0.93 |            0.89 | 16.683 |    1.332 |      5.99 |       75.08 | read |         373.7 |           217.2 |       yes |
| bench proto, zstd -3 per stream                              |   all |       99997961 |     8165254 | 12.25 |     0.653 |        0.78 |            0.89 |  2.704 |    1.336 |     36.98 |       74.83 | read |         372.3 |           218.1 |       yes |
| bench proto, zstd -9 per stream                              |   all |       99997961 |     7501410 | 13.33 |     0.600 |        0.85 |            0.97 |  3.204 |    1.398 |     31.21 |       71.55 | read |         385.4 |           217.9 |       yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |       99997961 |     6516718 | 15.34 |     0.521 |        0.98 |            0.95 | 15.751 |    1.368 |      6.35 |       73.08 | read |         376.7 |           220.2 |       yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |       99997961 |     7061298 | 14.16 |     0.565 |        0.91 |            1.03 |  3.287 |    1.380 |     30.42 |       72.49 | read |         389.6 |           220.8 |       yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |       99997961 |     6859968 | 14.58 |     0.549 |        0.93 |            0.90 |  7.235 |    3.303 |     13.82 |       30.28 | read |         371.8 |           217.4 |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |       99997961 |     6579715 | 15.20 |     0.526 |        0.97 |            0.94 |  7.161 |    3.263 |     13.96 |       30.64 | read |         376.7 |           220.4 |       yes |

## Base64 images

| files   | images | image bytes |    bytes | image share |
| :------ | -----: | ----------: | -------: | ----------: |
| all     |      0 |           0 | 99997961 |       0.0 % |
| measure |      0 |           0 | 85563382 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| files   | opaque base64 strings | opaque base64 bytes |    bytes | opaque base64 share |
| :------ | --------------------: | ------------------: | -------: | ------------------: |
| all     |                     0 |                   0 | 99997961 |               0.0 % |
| measure |                     0 |                   0 | 85563382 |               0.0 % |

The files hold no opaque base64, so without images or opaque base64 they are the files without images: opaque base64 is none of the output.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output | total bytes without images or opaque base64 | opaque base64 in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: | ------------------------------------------: | --------------------------: |
| zstd -19 --long=31 |      tar |   all |     4937158 |                    4937158 |                0.0 % |                                     4937158 |                       0.0 % |
| zstd -19 --long=31 | per-file |   all |     6402123 |                    6402123 |                0.0 % |                                     6402123 |                       0.0 % |

### tar with and without images

| tool                                                         | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                           |   all |     4937158 |        4937158 | 20.25 |                20.25 |        1.00 |                       1.00 |                      yes |
| zstd -3 --long=31                                            |   all |     6818134 |        6818134 | 14.67 |                14.67 |        0.72 |                       0.72 |                      yes |
| zstd -9 --long=31                                            |   all |     5936314 |        5936314 | 16.85 |                16.85 |        0.83 |                       0.83 |                      yes |
| bsc -b1024 -e2                                               |   all |     4591942 |        4591942 | 21.78 |                21.78 |        1.08 |                       1.08 |                      yes |
| bench proto, zstd -19 per stream                             |   all |     4510507 |        4510507 | 22.17 |                22.17 |        1.09 |                       1.09 |                      yes |
| bench proto, zstd -3 per stream                              |   all |     5897824 |        5897824 | 16.96 |                16.96 |        0.84 |                       0.84 |                      yes |
| bench proto, zstd -9 per stream                              |   all |     5209629 |        5209629 | 19.19 |                19.19 |        0.95 |                       0.95 |                      yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |     4131254 |        4131254 | 24.21 |                24.21 |        1.20 |                       1.20 |                      yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |     4772336 |        4772336 | 20.95 |                20.95 |        1.03 |                       1.03 |                      yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |     4476759 |        4476759 | 22.34 |                22.34 |        1.10 |                       1.10 |                      yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |     4169071 |        4169071 | 23.99 |                23.99 |        1.18 |                       1.18 |                      yes |

### per-file with and without images

| tool                                                         | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                           |   all |     6402123 |        6402123 | 15.62 |                15.62 |        1.00 |                       1.00 |                      yes |
| zstd -3 --long=31                                            |   all |     8075134 |        8075134 | 12.38 |                12.38 |        0.79 |                       0.79 |                      yes |
| zstd -9 --long=31                                            |   all |     7242238 |        7242238 | 13.81 |                13.81 |        0.88 |                       0.88 |                      yes |
| bsc -b1024 -e2                                               |   all |     6169350 |        6169350 | 16.21 |                16.21 |        1.04 |                       1.04 |                      yes |
| bench proto, zstd -19 per stream                             |   all |     6912587 |        6912587 | 14.47 |                14.47 |        0.93 |                       0.93 |                      yes |
| bench proto, zstd -3 per stream                              |   all |     8165254 |        8165254 | 12.25 |                12.25 |        0.78 |                       0.78 |                      yes |
| bench proto, zstd -9 per stream                              |   all |     7501410 |        7501410 | 13.33 |                13.33 |        0.85 |                       0.85 |                      yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |     6516718 |        6516718 | 15.34 |                15.34 |        0.98 |                       0.98 |                      yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |     7061298 |        7061298 | 14.16 |                14.16 |        0.91 |                       0.91 |                      yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |     6859968 |        6859968 | 14.58 |                14.58 |        0.93 |                       0.93 |                      yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |     6579715 |        6579715 | 15.20 |                15.20 |        0.97 |                       0.97 |                      yes |

## Packed bytes per kind of stream

| tool                                                         |     mode | files |       skeleton |           values |            store |          codes |  fallback |          tar |          index |  line_numbers | packed bytes |
| :----------------------------------------------------------- | -------: | ----: | -------------: | ---------------: | ---------------: | -------------: | --------: | -----------: | -------------: | ------------: | -----------: |
| bench proto, zstd -19 per stream                             |      tar |   all |  12369 (0.3 %) |  455802 (10.1 %) | 3657528 (81.1 %) | 374079 (8.3 %) | 0 (0.0 %) | 8451 (0.2 %) |   2278 (0.1 %) |     0 (0.0 %) |      4510507 |
| bench proto, zstd -19 per stream                             | per-file |   all | 271505 (3.9 %) | 1163652 (16.8 %) | 4783829 (69.2 %) | 407852 (5.9 %) | 0 (0.0 %) | 1497 (0.0 %) | 284252 (4.1 %) |     0 (0.0 %) |      6912587 |
| bench proto, zstd -3 per stream                              |      tar |   all |  16572 (0.3 %) |  625544 (10.6 %) | 4869152 (82.6 %) | 374515 (6.4 %) | 0 (0.0 %) | 9591 (0.2 %) |   2450 (0.0 %) |     0 (0.0 %) |      5897824 |
| bench proto, zstd -3 per stream                              | per-file |   all | 293903 (3.6 %) | 1306769 (16.0 %) | 5861962 (71.8 %) | 406846 (5.0 %) | 0 (0.0 %) | 1497 (0.0 %) | 294277 (3.6 %) |     0 (0.0 %) |      8165254 |
| bench proto, zstd -9 per stream                              |      tar |   all |  14153 (0.3 %) |  562111 (10.8 %) | 4248106 (81.5 %) | 374334 (7.2 %) | 0 (0.0 %) | 8597 (0.2 %) |   2328 (0.0 %) |     0 (0.0 %) |      5209629 |
| bench proto, zstd -9 per stream                              | per-file |   all | 276657 (3.7 %) | 1242498 (16.6 %) | 5289939 (70.5 %) | 406796 (5.4 %) | 0 (0.0 %) | 1497 (0.0 %) | 284023 (3.8 %) |     0 (0.0 %) |      7501410 |
| bench proto, zstd -19 per stream, line numbers out           |      tar |   all |  12369 (0.3 %) |  455802 (11.0 %) | 3271319 (79.2 %) | 374079 (9.1 %) | 0 (0.0 %) | 8451 (0.2 %) |   2278 (0.1 %) |  6956 (0.2 %) |      4131254 |
| bench proto, zstd -19 per stream, line numbers out           | per-file |   all | 271505 (4.2 %) | 1163652 (17.9 %) | 4373374 (67.1 %) | 407852 (6.3 %) | 0 (0.0 %) | 1497 (0.0 %) | 284252 (4.4 %) | 14586 (0.2 %) |      6516718 |
| bench proto, zstd -9 per stream, line numbers out            |      tar |   all |  14153 (0.3 %) |  562111 (11.8 %) | 3803555 (79.7 %) | 374334 (7.8 %) | 0 (0.0 %) | 8597 (0.2 %) |   2328 (0.0 %) |  7258 (0.2 %) |      4772336 |
| bench proto, zstd -9 per stream, line numbers out            | per-file |   all | 276657 (3.9 %) | 1242498 (17.6 %) | 4834625 (68.5 %) | 406796 (5.8 %) | 0 (0.0 %) | 1497 (0.0 %) | 284023 (4.0 %) | 15202 (0.2 %) |      7061298 |
| bench proto, zstd -9 per stream, store bsc                   |      tar |   all |  14153 (0.3 %) |  562111 (12.6 %) | 3515238 (78.5 %) | 374334 (8.4 %) | 0 (0.0 %) | 8597 (0.2 %) |   2326 (0.1 %) |     0 (0.0 %) |      4476759 |
| bench proto, zstd -9 per stream, store bsc                   | per-file |   all | 276657 (4.0 %) | 1242498 (18.1 %) | 4649495 (67.8 %) | 406796 (5.9 %) | 0 (0.0 %) | 1497 (0.0 %) | 283025 (4.1 %) |     0 (0.0 %) |      6859968 |
| bench proto, zstd -9 per stream, line numbers out, store bsc |      tar |   all |  14153 (0.3 %) |  562111 (13.5 %) | 3200286 (76.8 %) | 374334 (9.0 %) | 0 (0.0 %) | 8597 (0.2 %) |   2332 (0.1 %) |  7258 (0.2 %) |      4169071 |
| bench proto, zstd -9 per stream, line numbers out, store bsc | per-file |   all | 276657 (4.2 %) | 1242498 (18.9 %) | 4351046 (66.1 %) | 406796 (6.2 %) | 0 (0.0 %) | 1497 (0.0 %) | 286019 (4.3 %) | 15202 (0.2 %) |      6579715 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |      tar |   all |    0.095 |           100.3 |    2826 |
| zstd -19 --long=31 | per-file |   all |    1.300 |            82.5 |    2826 |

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
- **opaque base64**: JSON string values of at least 64 base64 characters that are not images (signatures of thinking blocks, for example), as the class base64 of `bench analyze` takes them. **opaque base64 in the output**: (total bytes without images - total bytes without images or opaque base64) / total bytes of the baseline, measured on the baseline only.
- **line_numbers**: what a prototype that takes the line numbers of file views out of its long strings (`--transforms line-numbers`, ADR 0041) keeps to put them back, part of the packed bytes per kind of stream.
