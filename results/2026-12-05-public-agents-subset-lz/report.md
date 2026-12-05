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
| xz -9e                                                                 |                                                     xz (XZ Utils) 5.8.1 |       1 |     all | tar, per-file |        yes |
| brotli -q 11 --large_window=30                                         |                                                            brotli 1.1.0 |       1 |     all | tar, per-file |        yes |
| bsc -b1024 -e2                                                         | This is bsc, Block Sorting Compressor. Version 3.4.1, 18 November 2026. |       1 |     all | tar, per-file |        yes |
| 7z -m0=PPMd -mx=9                                                      |                                                    25.01+dfsg-1~deb13u2 |       1 |     all | tar, per-file |        yes |
| zstd -19 --long=31 (measure split)                                     |                                                                   1.6.0 |       1 | measure | tar, per-file |        yes |
| zstd -19 --long=31 -D 110 KiB                                          |                                                                   1.6.0 |       1 | measure | tar, per-file |        yes |
| zstd -19 --long=31 -D 1 MiB                                            |                                                                   1.6.0 |       1 | measure | tar, per-file |        yes |
| zli --profile serial -l 9                                              |                                      Demo CLI for OpenZL. Version 0.3.0 |       1 |     all | tar, per-file |        yes |
| zli --profile lz (trained)                                             |                                      Demo CLI for OpenZL. Version 0.3.0 |       1 | measure | tar, per-file |        yes |
| clp-s --compression-level 19                                           |                                                                0.14.1-1 |       1 |     all |      per-file | json-equal |
| bench proto, zstd -19 per stream                                       |                                                             bench 0.0.0 |       1 |     all | tar, per-file |        yes |
| bench proto, zstd -19 per stream (measure split)                       |                                                             bench 0.0.0 |       1 | measure | tar, per-file |        yes |
| bench proto, zstd -19 per stream -D 110 KiB                            |                                                             bench 0.0.0 |       1 | measure | tar, per-file |        yes |
| bench proto deltas, zstd -19 per stream                                |                                                             bench 0.0.0 |       1 |     all | tar, per-file |        yes |
| bench proto deltas, zstd -19 per stream (measure split)                |                                                             bench 0.0.0 |       1 | measure | tar, per-file |        yes |
| bench proto deltas, zstd -19 per stream -D 110 KiB                     |                                                             bench 0.0.0 |       1 | measure | tar, per-file |        yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream                 |                                                             bench 0.0.0 |       1 |     all | tar, per-file |        yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream (measure split) |                                                             bench 0.0.0 |       1 | measure | tar, per-file |        yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream -D 110 KiB      |                                                             bench 0.0.0 |       1 | measure | tar, per-file |        yes |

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
| zstd -19 --long=31                                                     |     all |       99997961 |     4937158 | 20.25 |     0.395 |        1.00 |  31.011 |    0.236 |         247.8 |           100.3 |       yes |
| xz -9e                                                                 |     all |       99997961 |     4641216 | 21.55 |     0.371 |        1.06 |  58.458 |    0.334 |         674.0 |            65.8 |       yes |
| brotli -q 11 --large_window=30                                         |     all |       99997961 |     4602540 | 21.73 |     0.368 |        1.07 | 120.518 |    0.258 |         845.6 |           131.4 |       yes |
| bsc -b1024 -e2                                                         |     all |       99997961 |     4591942 | 21.78 |     0.367 |        1.08 |   1.790 |    1.216 |         234.4 |           173.9 |       yes |
| 7z -m0=PPMd -mx=9                                                      |     all |       99997961 |     4968912 | 20.12 |     0.398 |        0.99 |   6.308 |    7.180 |         263.6 |           262.9 |       yes |
| zstd -19 --long=31 (measure split)                                     | measure |       85563382 |     3785207 | 22.60 |     0.354 |        1.00 |  26.057 |    0.069 |         233.7 |            85.7 |       yes |
| zstd -19 --long=31 -D 110 KiB                                          | measure |       85563382 |     4061090 | 21.07 |     0.380 |        0.93 |  18.274 |    0.097 |         235.1 |            86.5 |       yes |
| zstd -19 --long=31 -D 1 MiB                                            | measure |       85563382 |     4144687 | 20.64 |     0.388 |        0.91 |  21.503 |    0.072 |         241.8 |            86.7 |       yes |
| zli --profile serial -l 9                                              |     all |       99997961 |     7300196 | 13.70 |     0.584 |        0.68 |   1.148 |    0.157 |         212.7 |           115.7 |       yes |
| zli --profile lz (trained)                                             | measure |       85563382 |     5408411 | 15.82 |     0.506 |        0.70 |   0.910 |    0.152 |         184.2 |           100.1 |       yes |
| bench proto, zstd -19 per stream                                       |     all |       99997961 |     4510507 | 22.17 |     0.361 |        1.09 |  16.618 |    0.574 |         455.9 |           330.1 |       yes |
| bench proto, zstd -19 per stream (measure split)                       | measure |       85563382 |     3360511 | 25.46 |     0.314 |        1.13 |  14.267 |    0.341 |         408.1 |           306.6 |       yes |
| bench proto, zstd -19 per stream -D 110 KiB                            | measure |       85563382 |     3674786 | 23.28 |     0.344 |        1.03 |  11.238 |    0.517 |         409.1 |           306.9 |       yes |
| bench proto deltas, zstd -19 per stream                                |     all |       99997961 |     4471460 | 22.36 |     0.358 |        1.10 |  19.543 |    0.656 |         501.2 |           375.0 |       yes |
| bench proto deltas, zstd -19 per stream (measure split)                | measure |       85563382 |     3327682 | 25.71 |     0.311 |        1.14 |  15.435 |    0.408 |         438.1 |           320.6 |       yes |
| bench proto deltas, zstd -19 per stream -D 110 KiB                     | measure |       85563382 |     3641054 | 23.50 |     0.340 |        1.04 |   9.496 |    0.358 |         437.9 |           320.9 |       yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream                 |     all |       99997961 |     4230645 | 23.64 |     0.338 |        1.17 | 135.904 |    1.051 |         727.4 |           376.1 |       yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream (measure split) | measure |       85563382 |     3124680 | 27.38 |     0.292 |        1.21 | 104.205 |    0.689 |         646.7 |           324.2 |       yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream -D 110 KiB      | measure |       85563382 |     3236472 | 26.44 |     0.303 |        1.17 |  91.680 |    0.527 |         568.7 |           324.7 |       yes |

### per-file

| tool                                                                   |   files | original bytes | total bytes | ratio | bits/byte | vs baseline |  pack s | unpack s | pack peak MiB | unpack peak MiB |  bit-exact |
| :--------------------------------------------------------------------- | ------: | -------------: | ----------: | ----: | --------: | ----------: | ------: | -------: | ------------: | --------------: | ---------: |
| zstd -19 --long=31                                                     |     all |       99997961 |     6402123 | 15.62 |     0.512 |        1.00 |  26.416 |    0.908 |         229.7 |            81.8 |        yes |
| xz -9e                                                                 |     all |       99997961 |     6161048 | 16.23 |     0.493 |        1.04 |  59.466 |    1.400 |         656.3 |            65.8 |        yes |
| brotli -q 11 --large_window=30                                         |     all |       99997961 |     5860402 | 17.06 |     0.469 |        1.09 | 108.093 |    2.025 |         686.4 |           131.3 |        yes |
| bsc -b1024 -e2                                                         |     all |       99997961 |     6169350 | 16.21 |     0.494 |        1.04 |   3.270 |    2.733 |         187.5 |           137.8 |        yes |
| 7z -m0=PPMd -mx=9                                                      |     all |       99997961 |     7757406 | 12.89 |     0.621 |        0.83 |  13.101 |   11.739 |         263.5 |           263.2 |        yes |
| zstd -19 --long=31 (measure split)                                     | measure |       85563382 |     4020663 | 21.28 |     0.376 |        1.00 |  27.196 |    0.235 |         229.9 |            82.8 |        yes |
| zstd -19 --long=31 -D 110 KiB                                          | measure |       85563382 |     4099963 | 20.87 |     0.383 |        0.98 |  23.909 |    0.530 |         231.5 |            83.1 |        yes |
| zstd -19 --long=31 -D 1 MiB                                            | measure |       85563382 |     4196583 | 20.39 |     0.392 |        0.96 |  25.298 |    0.349 |         238.1 |            83.1 |        yes |
| zli --profile serial -l 9                                              |     all |       99997961 |     8543657 | 11.70 |     0.684 |        0.75 |   2.837 |    1.739 |         176.1 |            94.9 |        yes |
| zli --profile lz (trained)                                             | measure |       85563382 |     5502660 | 15.55 |     0.514 |        0.73 |   1.379 |    0.466 |         178.5 |            95.4 |        yes |
| clp-s --compression-level 19                                           |     all |       99997961 |     8301241 | 12.05 |     0.664 |        0.77 | 184.929 |    5.708 |         640.1 |           205.5 | json-equal |
| bench proto, zstd -19 per stream                                       |     all |       99997961 |     6912587 | 14.47 |     0.553 |        0.93 |  17.984 |    1.408 |         341.3 |           217.1 |        yes |
| bench proto, zstd -19 per stream (measure split)                       | measure |       85563382 |     3779416 | 22.64 |     0.353 |        1.06 |  13.566 |    0.533 |         341.1 |           216.9 |        yes |
| bench proto, zstd -19 per stream -D 110 KiB                            | measure |       85563382 |     3860757 | 22.16 |     0.361 |        1.04 |  11.294 |    0.686 |         305.9 |           217.5 |        yes |
| bench proto deltas, zstd -19 per stream                                |     all |       99997961 |     6885084 | 14.52 |     0.551 |        0.93 |  20.529 |    1.516 |         345.2 |           230.3 |        yes |
| bench proto deltas, zstd -19 per stream (measure split)                | measure |       85563382 |     3750387 | 22.81 |     0.351 |        1.07 |  16.056 |    0.559 |         345.2 |           230.3 |        yes |
| bench proto deltas, zstd -19 per stream -D 110 KiB                     | measure |       85563382 |     3827705 | 22.35 |     0.358 |        1.05 |  11.407 |    0.519 |         345.5 |           230.8 |        yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream                 |     all |       99997961 |     6309104 | 15.85 |     0.505 |        1.01 | 142.691 |    1.840 |         623.4 |           234.0 |        yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream (measure split) | measure |       85563382 |     3481904 | 24.57 |     0.326 |        1.15 | 101.713 |    0.932 |         624.0 |           234.3 |        yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream -D 110 KiB      | measure |       85563382 |     3435000 | 24.91 |     0.321 |        1.17 |  99.615 |    0.656 |         545.9 |           234.2 |        yes |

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
| xz -9e                                                                 |     all |     4641216 |        4641216 | 21.55 |                21.55 |        1.06 |                       1.06 |                      yes |
| brotli -q 11 --large_window=30                                         |     all |     4602540 |        4602540 | 21.73 |                21.73 |        1.07 |                       1.07 |                      yes |
| bsc -b1024 -e2                                                         |     all |     4591942 |        4591942 | 21.78 |                21.78 |        1.08 |                       1.08 |                      yes |
| 7z -m0=PPMd -mx=9                                                      |     all |     4968912 |        4968912 | 20.12 |                20.12 |        0.99 |                       0.99 |                      yes |
| zstd -19 --long=31 (measure split)                                     | measure |     3785207 |        3785207 | 22.60 |                22.60 |        1.00 |                       1.00 |                      yes |
| zstd -19 --long=31 -D 110 KiB                                          | measure |     4061090 |        4061090 | 21.07 |                21.07 |        0.93 |                       0.93 |                      yes |
| zstd -19 --long=31 -D 1 MiB                                            | measure |     4144687 |        4144687 | 20.64 |                20.64 |        0.91 |                       0.91 |                      yes |
| zli --profile serial -l 9                                              |     all |     7300196 |        7300196 | 13.70 |                13.70 |        0.68 |                       0.68 |                      yes |
| zli --profile lz (trained)                                             | measure |     5408411 |        5408411 | 15.82 |                15.82 |        0.70 |                       0.70 |                      yes |
| bench proto, zstd -19 per stream                                       |     all |     4510507 |        4510507 | 22.17 |                22.17 |        1.09 |                       1.09 |                      yes |
| bench proto, zstd -19 per stream (measure split)                       | measure |     3360511 |        3360511 | 25.46 |                25.46 |        1.13 |                       1.13 |                      yes |
| bench proto, zstd -19 per stream -D 110 KiB                            | measure |     3674786 |        3674786 | 23.28 |                23.28 |        1.03 |                       1.03 |                      yes |
| bench proto deltas, zstd -19 per stream                                |     all |     4471460 |        4471460 | 22.36 |                22.36 |        1.10 |                       1.10 |                      yes |
| bench proto deltas, zstd -19 per stream (measure split)                | measure |     3327682 |        3327682 | 25.71 |                25.71 |        1.14 |                       1.14 |                      yes |
| bench proto deltas, zstd -19 per stream -D 110 KiB                     | measure |     3641054 |        3641054 | 23.50 |                23.50 |        1.04 |                       1.04 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream                 |     all |     4230645 |        4230645 | 23.64 |                23.64 |        1.17 |                       1.17 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream (measure split) | measure |     3124680 |        3124680 | 27.38 |                27.38 |        1.21 |                       1.21 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream -D 110 KiB      | measure |     3236472 |        3236472 | 26.44 |                26.44 |        1.17 |                       1.17 |                      yes |

### per-file with and without images

| tool                                                                   |   files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :--------------------------------------------------------------------- | ------: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                                     |     all |     6402123 |        6402123 | 15.62 |                15.62 |        1.00 |                       1.00 |                      yes |
| xz -9e                                                                 |     all |     6161048 |        6161048 | 16.23 |                16.23 |        1.04 |                       1.04 |                      yes |
| brotli -q 11 --large_window=30                                         |     all |     5860402 |        5860402 | 17.06 |                17.06 |        1.09 |                       1.09 |                      yes |
| bsc -b1024 -e2                                                         |     all |     6169350 |        6169350 | 16.21 |                16.21 |        1.04 |                       1.04 |                      yes |
| 7z -m0=PPMd -mx=9                                                      |     all |     7757406 |        7757406 | 12.89 |                12.89 |        0.83 |                       0.83 |                      yes |
| zstd -19 --long=31 (measure split)                                     | measure |     4020663 |        4020663 | 21.28 |                21.28 |        1.00 |                       1.00 |                      yes |
| zstd -19 --long=31 -D 110 KiB                                          | measure |     4099963 |        4099963 | 20.87 |                20.87 |        0.98 |                       0.98 |                      yes |
| zstd -19 --long=31 -D 1 MiB                                            | measure |     4196583 |        4196583 | 20.39 |                20.39 |        0.96 |                       0.96 |                      yes |
| zli --profile serial -l 9                                              |     all |     8543657 |        8543657 | 11.70 |                11.70 |        0.75 |                       0.75 |                      yes |
| zli --profile lz (trained)                                             | measure |     5502660 |        5502660 | 15.55 |                15.55 |        0.73 |                       0.73 |                      yes |
| clp-s --compression-level 19                                           |     all |     8301241 |        8301241 | 12.05 |                12.05 |        0.77 |                       0.77 |               json-equal |
| bench proto, zstd -19 per stream                                       |     all |     6912587 |        6912587 | 14.47 |                14.47 |        0.93 |                       0.93 |                      yes |
| bench proto, zstd -19 per stream (measure split)                       | measure |     3779416 |        3779416 | 22.64 |                22.64 |        1.06 |                       1.06 |                      yes |
| bench proto, zstd -19 per stream -D 110 KiB                            | measure |     3860757 |        3860757 | 22.16 |                22.16 |        1.04 |                       1.04 |                      yes |
| bench proto deltas, zstd -19 per stream                                |     all |     6885084 |        6885084 | 14.52 |                14.52 |        0.93 |                       0.93 |                      yes |
| bench proto deltas, zstd -19 per stream (measure split)                | measure |     3750387 |        3750387 | 22.81 |                22.81 |        1.07 |                       1.07 |                      yes |
| bench proto deltas, zstd -19 per stream -D 110 KiB                     | measure |     3827705 |        3827705 | 22.35 |                22.35 |        1.05 |                       1.05 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream                 |     all |     6309104 |        6309104 | 15.85 |                15.85 |        1.01 |                       1.01 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream (measure split) | measure |     3481904 |        3481904 | 24.57 |                24.57 |        1.15 |                       1.15 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream -D 110 KiB      | measure |     3435000 |        3435000 | 24.91 |                24.91 |        1.17 |                       1.17 |                      yes |

## Packed bytes per kind of stream

| tool                                                                   |     mode |   files |       skeleton |           values |            store |          codes |  fallback |          tar |          index | packed bytes |
| :--------------------------------------------------------------------- | -------: | ------: | -------------: | ---------------: | ---------------: | -------------: | --------: | -----------: | -------------: | -----------: |
| bench proto, zstd -19 per stream                                       |      tar |     all |  12369 (0.3 %) |  455802 (10.1 %) | 3657528 (81.1 %) | 374079 (8.3 %) | 0 (0.0 %) | 8451 (0.2 %) |   2278 (0.1 %) |      4510507 |
| bench proto, zstd -19 per stream                                       | per-file |     all | 271505 (3.9 %) | 1163652 (16.8 %) | 4783829 (69.2 %) | 407852 (5.9 %) | 0 (0.0 %) | 1497 (0.0 %) | 284252 (4.1 %) |      6912587 |
| bench proto, zstd -19 per stream (measure split)                       |      tar | measure |   8273 (0.2 %) |   319558 (9.5 %) | 2844021 (84.6 %) | 184731 (5.5 %) | 0 (0.0 %) | 2025 (0.1 %) |   1903 (0.1 %) |      3360511 |
| bench proto, zstd -19 per stream (measure split)                       | per-file | measure |  59045 (1.6 %) |  454789 (12.0 %) | 3016528 (79.8 %) | 191298 (5.1 %) | 0 (0.0 %) |  300 (0.0 %) |  57456 (1.5 %) |      3779416 |
| bench proto, zstd -19 per stream -D 110 KiB                            |      tar | measure |   7693 (0.2 %) |   321926 (9.0 %) | 3044149 (85.5 %) | 184747 (5.2 %) | 0 (0.0 %) | 1992 (0.1 %) |   1639 (0.0 %) |      3562146 |
| bench proto, zstd -19 per stream -D 110 KiB                            | per-file | measure |  12329 (0.3 %) |  422973 (11.3 %) | 3081979 (82.2 %) | 191212 (5.1 %) | 0 (0.0 %) |  300 (0.0 %) |  39324 (1.0 %) |      3748117 |
| bench proto deltas, zstd -19 per stream                                |      tar |     all |  12369 (0.3 %) |  455802 (10.2 %) | 3618481 (80.9 %) | 374079 (8.4 %) | 0 (0.0 %) | 8451 (0.2 %) |   2278 (0.1 %) |      4471460 |
| bench proto deltas, zstd -19 per stream                                | per-file |     all | 271505 (3.9 %) | 1163652 (16.9 %) | 4756326 (69.1 %) | 407852 (5.9 %) | 0 (0.0 %) | 1497 (0.0 %) | 284252 (4.1 %) |      6885084 |
| bench proto deltas, zstd -19 per stream (measure split)                |      tar | measure |   8273 (0.2 %) |   319558 (9.6 %) | 2811192 (84.5 %) | 184731 (5.6 %) | 0 (0.0 %) | 2025 (0.1 %) |   1903 (0.1 %) |      3327682 |
| bench proto deltas, zstd -19 per stream (measure split)                | per-file | measure |  59045 (1.6 %) |  454789 (12.1 %) | 2987499 (79.7 %) | 191298 (5.1 %) | 0 (0.0 %) |  300 (0.0 %) |  57456 (1.5 %) |      3750387 |
| bench proto deltas, zstd -19 per stream -D 110 KiB                     |      tar | measure |   7696 (0.2 %) |   322080 (9.1 %) | 3010255 (85.3 %) | 184768 (5.2 %) | 0 (0.0 %) | 1970 (0.1 %) |   1645 (0.0 %) |      3528414 |
| bench proto deltas, zstd -19 per stream -D 110 KiB                     | per-file | measure |  12348 (0.3 %) |  424075 (11.4 %) | 3047725 (82.0 %) | 191231 (5.1 %) | 0 (0.0 %) |  300 (0.0 %) |  39386 (1.1 %) |      3715065 |
| bench proto lz, best of zstd, LZMA2, brotli per stream                 |      tar |     all |  12369 (0.3 %) |  428902 (10.1 %) | 3405886 (80.5 %) | 373834 (8.8 %) | 0 (0.0 %) | 7618 (0.2 %) |   2036 (0.0 %) |      4230645 |
| bench proto lz, best of zstd, LZMA2, brotli per stream                 | per-file |     all | 238958 (3.8 %) | 1060430 (16.8 %) | 4352859 (69.0 %) | 406712 (6.4 %) | 0 (0.0 %) | 1497 (0.0 %) | 248648 (3.9 %) |      6309104 |
| bench proto lz, best of zstd, LZMA2, brotli per stream (measure split) |      tar | measure |   8273 (0.3 %) |   296958 (9.5 %) | 2631210 (84.2 %) | 184642 (5.9 %) | 0 (0.0 %) | 1903 (0.1 %) |   1694 (0.1 %) |      3124680 |
| bench proto lz, best of zstd, LZMA2, brotli per stream (measure split) | per-file | measure |  52564 (1.5 %) |  417159 (12.0 %) | 2770611 (79.6 %) | 191017 (5.5 %) | 0 (0.0 %) |  300 (0.0 %) |  50253 (1.4 %) |      3481904 |
| bench proto lz, best of zstd, LZMA2, brotli per stream -D 110 KiB      |      tar | measure |   7699 (0.2 %) |   296691 (9.5 %) | 2631210 (84.2 %) | 184691 (5.9 %) | 0 (0.0 %) | 1903 (0.1 %) |   1638 (0.1 %) |      3123832 |
| bench proto lz, best of zstd, LZMA2, brotli per stream -D 110 KiB      | per-file | measure |  12448 (0.4 %) |  394024 (11.9 %) | 2685514 (80.8 %) | 191058 (5.8 %) | 0 (0.0 %) |  300 (0.0 %) |  39016 (1.2 %) |      3322360 |

## Training

| tool                                                              | train s | train peak MiB | dictionary bytes |
| :---------------------------------------------------------------- | ------: | -------------: | ---------------: |
| zstd -19 --long=31 -D 110 KiB                                     |  14.900 |           31.0 |           112640 |
| zstd -19 --long=31 -D 1 MiB                                       |  21.219 |          111.3 |           262930 |
| zli --profile lz (trained)                                        | 311.027 |           57.5 |                0 |
| bench proto, zstd -19 per stream -D 110 KiB                       |   0.729 |           54.4 |           112640 |
| bench proto deltas, zstd -19 per stream -D 110 KiB                |   1.288 |           53.9 |           112640 |
| bench proto lz, best of zstd, LZMA2, brotli per stream -D 110 KiB |   1.693 |           53.9 |           112640 |

## Search

| tool                         |     mode | files | search s | search peak MiB | matches |
| :--------------------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31           |      tar |   all |    0.167 |           100.2 |    2826 |
| zstd -19 --long=31           | per-file |   all |    1.266 |            82.8 |    2826 |
| clp-s --compression-level 19 | per-file |   all |    4.978 |           173.1 |     783 |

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
