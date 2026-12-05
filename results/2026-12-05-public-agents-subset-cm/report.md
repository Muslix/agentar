# bench report: public-agents-subset, 2026-12-05

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   4 |
| memory GiB    |                                31.2 |

## Tools

| tool                                                                   |                                                                 version | threads |   files |         modes |  bit-exact |
| :--------------------------------------------------------------------- | ----------------------------------------------------------------------: | ------: | ------: | ------------: | ---------: |
| zstd -19 --long=31                                                     |                                                                   1.6.0 |       1 |     all | tar, per-file |        yes |
| bsc -b1024 -e2                                                         | This is bsc, Block Sorting Compressor. Version 3.4.1, 18 November 2026. |       1 |     all | tar, per-file |        yes |
| 7z -m0=PPMd -mx=9                                                      |                                                    25.01+dfsg-1~deb13u2 |       1 |     all | tar, per-file |        yes |
| zstd -19 --long=31 (measure split)                                     |                                                                   1.6.0 |       1 | measure | tar, per-file |        yes |
| zli --profile serial -l 9                                              |                                      Demo CLI for OpenZL. Version 0.3.0 |       1 |     all | tar, per-file |        yes |
| clp-s --compression-level 19                                           |                                                                0.14.1-1 |       1 |     all |      per-file | json-equal |
| bench proto lz, best of zstd, LZMA2, brotli per stream                 |                                                             bench 0.0.0 |       1 |     all | tar, per-file |        yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream (measure split) |                                                             bench 0.0.0 |       1 | measure | tar, per-file |        yes |
| bench proto cm, context mixing per kind of stream                      |                                                             bench 0.0.0 |       1 |     all | tar, per-file |        yes |
| bench proto cm, context mixing per kind of stream (measure split)      |                                                             bench 0.0.0 |       1 | measure | tar, per-file |        yes |
| bench proto cm, tables of up to 2^18 slots                             |                                                             bench 0.0.0 |       1 |     all |           tar |        yes |
| bench proto cm, orders and match model only                            |                                                             bench 0.0.0 |       1 |     all |           tar |        yes |

## Test set

| files   | count |    bytes |
| :------ | ----: | -------: |
| all     |   499 | 99997961 |
| measure |   100 | 85563382 |
| train   |   399 | 14434579 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all), `zstd -19 --long=31 (measure split)` (files: measure).

### tar

| tool                                                                   |   files | original bytes | total bytes | ratio | bits/byte | vs baseline |  pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :--------------------------------------------------------------------- | ------: | -------------: | ----------: | ----: | --------: | ----------: | ------: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                                     |     all |       99997961 |     4937158 | 20.25 |     0.395 |        1.00 |  41.724 |    0.142 |         247.6 |           100.1 |       yes |
| bsc -b1024 -e2                                                         |     all |       99997961 |     4591942 | 21.78 |     0.367 |        1.08 |   3.309 |    2.326 |         234.5 |           174.1 |       yes |
| 7z -m0=PPMd -mx=9                                                      |     all |       99997961 |     4968912 | 20.12 |     0.398 |        0.99 |  11.277 |    9.391 |         263.6 |           263.2 |       yes |
| zstd -19 --long=31 (measure split)                                     | measure |       85563382 |     3785207 | 22.60 |     0.354 |        1.00 |  33.354 |    0.137 |         233.5 |            86.2 |       yes |
| zli --profile serial -l 9                                              |     all |       99997961 |     7300196 | 13.70 |     0.584 |        0.68 |   1.915 |    0.232 |         212.8 |           115.9 |       yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream                 |     all |       99997961 |     4230645 | 23.64 |     0.338 |        1.17 | 135.976 |    0.790 |         715.0 |           375.8 |       yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream (measure split) | measure |       85563382 |     3124680 | 27.38 |     0.292 |        1.21 | 111.668 |    0.680 |         646.6 |           324.6 |       yes |
| bench proto cm, context mixing per kind of stream                      |     all |       99997961 |     3709472 | 26.96 |     0.297 |        1.33 | 215.790 |   91.165 |         523.4 |           447.9 |       yes |
| bench proto cm, context mixing per kind of stream (measure split)      | measure |       85563382 |     2844582 | 30.08 |     0.266 |        1.33 | 197.698 |   96.128 |         453.3 |           338.0 |       yes |
| bench proto cm, tables of up to 2^18 slots                             |     all |       99997961 |     4228879 | 23.65 |     0.338 |        1.17 | 153.263 |   82.607 |         527.4 |           362.6 |       yes |
| bench proto cm, orders and match model only                            |     all |       99997961 |     3856339 | 25.93 |     0.309 |        1.28 | 151.835 |   73.951 |         485.9 |           402.4 |       yes |

### per-file

| tool                                                                   |   files | original bytes | total bytes | ratio | bits/byte | vs baseline |  pack s | unpack s | pack peak MiB | unpack peak MiB |  bit-exact |
| :--------------------------------------------------------------------- | ------: | -------------: | ----------: | ----: | --------: | ----------: | ------: | -------: | ------------: | --------------: | ---------: |
| zstd -19 --long=31                                                     |     all |       99997961 |     6402123 | 15.62 |     0.512 |        1.00 |  56.914 |    3.221 |         230.2 |            82.9 |        yes |
| bsc -b1024 -e2                                                         |     all |       99997961 |     6169350 | 16.21 |     0.494 |        1.04 |   7.437 |    6.199 |         187.6 |           137.8 |        yes |
| 7z -m0=PPMd -mx=9                                                      |     all |       99997961 |     7757406 | 12.89 |     0.621 |        0.83 |  16.468 |   14.792 |         263.5 |           263.3 |        yes |
| zstd -19 --long=31 (measure split)                                     | measure |       85563382 |     4020663 | 21.28 |     0.376 |        1.00 |  38.455 |    0.827 |         229.9 |            82.7 |        yes |
| zli --profile serial -l 9                                              |     all |       99997961 |     8543657 | 11.70 |     0.684 |        0.75 |   7.045 |    5.110 |         176.2 |            94.7 |        yes |
| clp-s --compression-level 19                                           |     all |       99997961 |     8301207 | 12.05 |     0.664 |        0.77 | 236.138 |   10.659 |         639.8 |           205.4 | json-equal |
| bench proto lz, best of zstd, LZMA2, brotli per stream                 |     all |       99997961 |     6309104 | 15.85 |     0.505 |        1.01 | 161.942 |    2.138 |         624.7 |           234.1 |        yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream (measure split) | measure |       85563382 |     3481904 | 24.57 |     0.326 |        1.15 | 124.732 |    1.000 |         624.8 |           233.9 |        yes |
| bench proto cm, context mixing per kind of stream                      |     all |       99997961 |     5416241 | 18.46 |     0.433 |        1.18 | 274.179 |  144.799 |         405.8 |           251.7 |        yes |
| bench proto cm, context mixing per kind of stream (measure split)      | measure |       85563382 |     3141130 | 27.24 |     0.294 |        1.28 | 176.593 |   82.001 |         407.0 |           251.7 |        yes |

## Base64 images

| files   | images | image bytes |    bytes | image share |
| :------ | -----: | ----------: | -------: | ----------: |
| all     |      0 |           0 | 99997961 |       0.0 % |
| measure |      0 |           0 | 85563382 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| baseline                           |     mode |   files | total bytes | total bytes without images | images in the output |
| :--------------------------------- | -------: | ------: | ----------: | -------------------------: | -------------------: |
| zstd -19 --long=31                 |      tar |     all |     4937158 |                    4937158 |                0.0 % |
| zstd -19 --long=31 (measure split) |      tar | measure |     3785207 |                    3785207 |                0.0 % |
| zstd -19 --long=31                 | per-file |     all |     6402123 |                    6402123 |                0.0 % |
| zstd -19 --long=31 (measure split) | per-file | measure |     4020663 |                    4020663 |                0.0 % |

### tar with and without images

| tool                                                                   |   files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :--------------------------------------------------------------------- | ------: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                                     |     all |     4937158 |        4937158 | 20.25 |                20.25 |        1.00 |                       1.00 |                      yes |
| bsc -b1024 -e2                                                         |     all |     4591942 |        4591942 | 21.78 |                21.78 |        1.08 |                       1.08 |                      yes |
| 7z -m0=PPMd -mx=9                                                      |     all |     4968912 |        4968912 | 20.12 |                20.12 |        0.99 |                       0.99 |                      yes |
| zstd -19 --long=31 (measure split)                                     | measure |     3785207 |        3785207 | 22.60 |                22.60 |        1.00 |                       1.00 |                      yes |
| zli --profile serial -l 9                                              |     all |     7300196 |        7300196 | 13.70 |                13.70 |        0.68 |                       0.68 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream                 |     all |     4230645 |        4230645 | 23.64 |                23.64 |        1.17 |                       1.17 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream (measure split) | measure |     3124680 |        3124680 | 27.38 |                27.38 |        1.21 |                       1.21 |                      yes |
| bench proto cm, context mixing per kind of stream                      |     all |     3709472 |        3709472 | 26.96 |                26.96 |        1.33 |                       1.33 |                      yes |
| bench proto cm, context mixing per kind of stream (measure split)      | measure |     2844582 |        2844582 | 30.08 |                30.08 |        1.33 |                       1.33 |                      yes |
| bench proto cm, tables of up to 2^18 slots                             |     all |     4228879 |        4228879 | 23.65 |                23.65 |        1.17 |                       1.17 |                      yes |
| bench proto cm, orders and match model only                            |     all |     3856339 |        3856339 | 25.93 |                25.93 |        1.28 |                       1.28 |                      yes |

### per-file with and without images

| tool                                                                   |   files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :--------------------------------------------------------------------- | ------: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                                     |     all |     6402123 |        6402123 | 15.62 |                15.62 |        1.00 |                       1.00 |                      yes |
| bsc -b1024 -e2                                                         |     all |     6169350 |        6169350 | 16.21 |                16.21 |        1.04 |                       1.04 |                      yes |
| 7z -m0=PPMd -mx=9                                                      |     all |     7757406 |        7757406 | 12.89 |                12.89 |        0.83 |                       0.83 |                      yes |
| zstd -19 --long=31 (measure split)                                     | measure |     4020663 |        4020663 | 21.28 |                21.28 |        1.00 |                       1.00 |                      yes |
| zli --profile serial -l 9                                              |     all |     8543657 |        8543657 | 11.70 |                11.70 |        0.75 |                       0.75 |                      yes |
| clp-s --compression-level 19                                           |     all |     8301207 |        8301207 | 12.05 |                12.05 |        0.77 |                       0.77 |               json-equal |
| bench proto lz, best of zstd, LZMA2, brotli per stream                 |     all |     6309104 |        6309104 | 15.85 |                15.85 |        1.01 |                       1.01 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream (measure split) | measure |     3481904 |        3481904 | 24.57 |                24.57 |        1.15 |                       1.15 |                      yes |
| bench proto cm, context mixing per kind of stream                      |     all |     5416241 |        5416241 | 18.46 |                18.46 |        1.18 |                       1.18 |                      yes |
| bench proto cm, context mixing per kind of stream (measure split)      | measure |     3141130 |        3141130 | 27.24 |                27.24 |        1.28 |                       1.28 |                      yes |

## Packed bytes per kind of stream

| tool                                                                   |     mode |   files |       skeleton |           values |            store |          codes |    fallback |          tar |          index | packed bytes |
| :--------------------------------------------------------------------- | -------: | ------: | -------------: | ---------------: | ---------------: | -------------: | ----------: | -----------: | -------------: | -----------: |
| bench proto lz, best of zstd, LZMA2, brotli per stream                 |      tar |     all |  12369 (0.3 %) |  428902 (10.1 %) | 3405886 (80.5 %) | 373834 (8.8 %) |   0 (0.0 %) | 7618 (0.2 %) |   2036 (0.0 %) |      4230645 |
| bench proto lz, best of zstd, LZMA2, brotli per stream                 | per-file |     all | 238958 (3.8 %) | 1060430 (16.8 %) | 4352859 (69.0 %) | 406712 (6.4 %) |   0 (0.0 %) | 1497 (0.0 %) | 248648 (3.9 %) |      6309104 |
| bench proto lz, best of zstd, LZMA2, brotli per stream (measure split) |      tar | measure |   8273 (0.3 %) |   296958 (9.5 %) | 2631210 (84.2 %) | 184642 (5.9 %) |   0 (0.0 %) | 1903 (0.1 %) |   1694 (0.1 %) |      3124680 |
| bench proto lz, best of zstd, LZMA2, brotli per stream (measure split) | per-file | measure |  52564 (1.5 %) |  417159 (12.0 %) | 2770611 (79.6 %) | 191017 (5.5 %) |   0 (0.0 %) |  300 (0.0 %) |  50253 (1.4 %) |      3481904 |
| bench proto cm, context mixing per kind of stream                      |      tar |     all |  22737 (0.6 %) |   317567 (8.6 %) | 3058334 (82.4 %) | 301504 (8.1 %) |   2 (0.0 %) | 6920 (0.2 %) |   2408 (0.1 %) |      3709472 |
| bench proto cm, context mixing per kind of stream                      | per-file |     all | 246210 (4.5 %) |   519835 (9.6 %) | 4041063 (74.6 %) | 317515 (5.9 %) | 998 (0.0 %) |  998 (0.0 %) | 289622 (5.3 %) |      5416241 |
| bench proto cm, context mixing per kind of stream (measure split)      |      tar | measure |  16601 (0.6 %) |   240650 (8.5 %) | 2381513 (83.7 %) | 201950 (7.1 %) |   2 (0.0 %) | 1773 (0.1 %) |   2093 (0.1 %) |      2844582 |
| bench proto cm, context mixing per kind of stream (measure split)      | per-file | measure |  60530 (1.9 %) |   278036 (8.9 %) | 2539820 (80.9 %) | 203745 (6.5 %) | 200 (0.0 %) |  200 (0.0 %) |  58599 (1.9 %) |      3141130 |
| bench proto cm, tables of up to 2^18 slots                             |      tar |     all |  22515 (0.5 %) |   328614 (7.8 %) | 3543936 (83.8 %) | 324451 (7.7 %) |   2 (0.0 %) | 6947 (0.2 %) |   2414 (0.1 %) |      4228879 |
| bench proto cm, orders and match model only                            |      tar |     all |  22425 (0.6 %) |  391194 (10.1 %) | 3130717 (81.2 %) | 302666 (7.8 %) |   2 (0.0 %) | 6920 (0.2 %) |   2415 (0.1 %) |      3856339 |

## Search

| tool                         |     mode | files | search s | search peak MiB | matches |
| :--------------------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31           |      tar |   all |    0.139 |           100.2 |    2826 |
| zstd -19 --long=31           | per-file |   all |    4.915 |            82.7 |    2826 |
| clp-s --compression-level 19 | per-file |   all |    9.176 |           173.0 |     783 |

## Columns

- **total bytes**: the packed output plus the dictionary.
- **ratio**: (original bytes - bytes of failed files) / total bytes.
- **bits/byte**: total bytes * 8 / (original bytes - bytes of failed files), the bits spent on each byte of the files; lower is better.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **s**: wall-clock seconds. **peak MiB**: the largest resident set (GNU time).
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **packed bytes per kind of stream**: what a prototype reports about its packed output: the skeletons of the lines, the value streams, the store of long strings, the code streams, the fallback lines, the tar frame and the index, each with its framing, so they add up to the packed bytes (the dictionary not included); their share of it in parentheses.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
- **image share**: the bytes of base64 images (`"data":"..."` strings of 1000 or more base64 characters) over all bytes of the files. **images in the output**: (total bytes - total bytes without images) / total bytes of the baseline. **without images**: the same tool on the files with every image emptied to `"data":""`, compared with the baseline on those files.
