# bench report: public-agents-subset, 2026-12-04

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   4 |
| memory GiB    |                                31.2 |

## Tools

| tool                                             |                                                                 version | threads |   files |         modes |  bit-exact |
| :----------------------------------------------- | ----------------------------------------------------------------------: | ------: | ------: | ------------: | ---------: |
| zstd -19 --long=31                               |                                                                   1.6.0 |       1 |     all | tar, per-file |        yes |
| xz -9e                                           |                                                     xz (XZ Utils) 5.8.1 |       1 |     all | tar, per-file |        yes |
| brotli -q 11 --large_window=30                   |                                                            brotli 1.1.0 |       1 |     all | tar, per-file |        yes |
| bsc -b1024 -e2                                   | This is bsc, Block Sorting Compressor. Version 3.4.1, 18 November 2026. |       1 |     all | tar, per-file |        yes |
| 7z -m0=PPMd -mx=9                                |                                                    25.01+dfsg-1~deb13u2 |       1 |     all | tar, per-file |        yes |
| zpaq -m5                                         |                                                           7.15+repack-1 |       1 |     all | tar, per-file |        yes |
| zstd -19 --long=31 (measure split)               |                                                                   1.6.0 |       1 | measure | tar, per-file |        yes |
| zstd -19 --long=31 -D 110 KiB                    |                                                                   1.6.0 |       1 | measure | tar, per-file |        yes |
| zstd -19 --long=31 -D 1 MiB                      |                                                                   1.6.0 |       1 | measure | tar, per-file |        yes |
| zli --profile serial -l 9                        |                                      Demo CLI for OpenZL. Version 0.3.0 |       1 |     all | tar, per-file |        yes |
| zli --profile lz (trained)                       |                                      Demo CLI for OpenZL. Version 0.3.0 |       1 | measure | tar, per-file |        yes |
| clp-s --compression-level 19                     |                                                                0.14.1-1 |       1 |     all |      per-file | json-equal |
| bench proto, zstd -19 per stream                 |                                                             bench 0.0.0 |       1 |     all | tar, per-file |        yes |
| bench proto, zstd -19 per stream (measure split) |                                                             bench 0.0.0 |       1 | measure | tar, per-file |        yes |
| bench proto, zstd -19 per stream -D 110 KiB      |                                                             bench 0.0.0 |       1 | measure | tar, per-file |        yes |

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

| tool                                             |   files | original bytes | total bytes | ratio | bits/byte | vs baseline |  pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------- | ------: | -------------: | ----------: | ----: | --------: | ----------: | ------: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                               |     all |       99997961 |     4937158 | 20.25 |     0.395 |        1.00 |  43.435 |    0.162 |         248.1 |           100.5 |       yes |
| xz -9e                                           |     all |       99997961 |     4641216 | 21.55 |     0.371 |        1.06 |  66.292 |    0.357 |         673.8 |            65.9 |       yes |
| brotli -q 11 --large_window=30                   |     all |       99997961 |     4602540 | 21.73 |     0.368 |        1.07 | 128.803 |    0.346 |         846.3 |           131.5 |       yes |
| bsc -b1024 -e2                                   |     all |       99997961 |     4591942 | 21.78 |     0.367 |        1.08 |   2.360 |    1.666 |         234.4 |           174.0 |       yes |
| 7z -m0=PPMd -mx=9                                |     all |       99997961 |     4968912 | 20.12 |     0.398 |        0.99 |   8.020 |    8.514 |         263.3 |           263.1 |       yes |
| zpaq -m5                                         |     all |       99997961 |     3584554 | 27.90 |     0.287 |        1.38 | 285.268 |  253.358 |         874.3 |           843.7 |       yes |
| zstd -19 --long=31 (measure split)               | measure |       85563382 |     3785207 | 22.60 |     0.354 |        1.00 |  27.454 |    0.103 |         233.4 |            86.4 |       yes |
| zstd -19 --long=31 -D 110 KiB                    | measure |       85563382 |     4061090 | 21.07 |     0.380 |        0.93 |  24.058 |    0.099 |         235.3 |            86.3 |       yes |
| zstd -19 --long=31 -D 1 MiB                      | measure |       85563382 |     4144687 | 20.64 |     0.388 |        0.91 |  26.805 |    0.079 |         241.7 |            86.4 |       yes |
| zli --profile serial -l 9                        |     all |       99997961 |     7300196 | 13.70 |     0.584 |        0.68 |   1.387 |    0.272 |         212.5 |           115.7 |       yes |
| zli --profile lz (trained)                       | measure |       85563382 |     5462458 | 15.66 |     0.511 |        0.69 |   1.210 |    0.167 |         192.6 |            99.8 |       yes |
| bench proto, zstd -19 per stream                 |     all |       99997961 |     4510507 | 22.17 |     0.361 |        1.09 |  18.690 |    0.679 |         455.1 |           329.6 |       yes |
| bench proto, zstd -19 per stream (measure split) | measure |       85563382 |     3360511 | 25.46 |     0.314 |        1.13 |  15.842 |    0.483 |         407.8 |           305.7 |       yes |
| bench proto, zstd -19 per stream -D 110 KiB      | measure |       85563382 |     3674786 | 23.28 |     0.344 |        1.03 |  12.051 |    0.377 |         407.5 |           306.1 |       yes |

### per-file

| tool                                             |   files | original bytes | total bytes | ratio | bits/byte | vs baseline |  pack s | unpack s | pack peak MiB | unpack peak MiB |  bit-exact |
| :----------------------------------------------- | ------: | -------------: | ----------: | ----: | --------: | ----------: | ------: | -------: | ------------: | --------------: | ---------: |
| zstd -19 --long=31                               |     all |       99997961 |     6402123 | 15.62 |     0.512 |        1.00 |  46.465 |    2.481 |         230.2 |            82.7 |        yes |
| xz -9e                                           |     all |       99997961 |     6161048 | 16.23 |     0.493 |        1.04 |  64.599 |    2.120 |         656.4 |            65.7 |        yes |
| brotli -q 11 --large_window=30                   |     all |       99997961 |     5860402 | 17.06 |     0.469 |        1.09 | 119.598 |    2.119 |         686.3 |           131.3 |        yes |
| bsc -b1024 -e2                                   |     all |       99997961 |     6169350 | 16.21 |     0.494 |        1.04 |   4.917 |    4.025 |         187.6 |           137.9 |        yes |
| 7z -m0=PPMd -mx=9                                |     all |       99997961 |     7757406 | 12.89 |     0.621 |        0.83 |  13.307 |   12.918 |         263.5 |           263.2 |        yes |
| zpaq -m5                                         |     all |       99997961 |     5486667 | 18.23 |     0.439 |        1.17 | 264.873 |  279.579 |         844.4 |           830.9 |        yes |
| zstd -19 --long=31 (measure split)               | measure |       85563382 |     4020663 | 21.28 |     0.376 |        1.00 |  30.640 |    0.395 |         230.2 |            82.8 |        yes |
| zstd -19 --long=31 -D 110 KiB                    | measure |       85563382 |     4099963 | 20.87 |     0.383 |        0.98 |  24.716 |    0.472 |         231.6 |            82.9 |        yes |
| zstd -19 --long=31 -D 1 MiB                      | measure |       85563382 |     4196583 | 20.39 |     0.392 |        0.96 |  30.798 |    0.361 |         238.3 |            83.3 |        yes |
| zli --profile serial -l 9                        |     all |       99997961 |     8543657 | 11.70 |     0.684 |        0.75 |   4.002 |    2.647 |         176.3 |            95.0 |        yes |
| zli --profile lz (trained)                       | measure |       85563382 |     5584380 | 15.32 |     0.522 |        0.72 |   1.674 |    0.585 |         185.9 |            96.0 |        yes |
| clp-s --compression-level 19                     |     all |       99997961 |     8301265 | 12.05 |     0.664 |        0.77 | 199.334 |    6.720 |         640.0 |           205.5 | json-equal |
| bench proto, zstd -19 per stream                 |     all |       99997961 |     6912587 | 14.47 |     0.553 |        0.93 |  21.628 |    1.707 |         304.7 |           216.2 |        yes |
| bench proto, zstd -19 per stream (measure split) | measure |       85563382 |     3779416 | 22.64 |     0.353 |        1.06 |  15.663 |    0.649 |         304.7 |           216.3 |        yes |
| bench proto, zstd -19 per stream -D 110 KiB      | measure |       85563382 |     3860757 | 22.16 |     0.361 |        1.04 |  13.531 |    0.765 |         305.8 |           216.7 |        yes |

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

| tool                                             |   files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------------------------- | ------: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                               |     all |     4937158 |        4937158 | 20.25 |                20.25 |        1.00 |                       1.00 |                      yes |
| xz -9e                                           |     all |     4641216 |        4641216 | 21.55 |                21.55 |        1.06 |                       1.06 |                      yes |
| brotli -q 11 --large_window=30                   |     all |     4602540 |        4602540 | 21.73 |                21.73 |        1.07 |                       1.07 |                      yes |
| bsc -b1024 -e2                                   |     all |     4591942 |        4591942 | 21.78 |                21.78 |        1.08 |                       1.08 |                      yes |
| 7z -m0=PPMd -mx=9                                |     all |     4968912 |        4968912 | 20.12 |                20.12 |        0.99 |                       0.99 |                      yes |
| zpaq -m5                                         |     all |     3584554 |        3584554 | 27.90 |                27.90 |        1.38 |                       1.38 |                      yes |
| zstd -19 --long=31 (measure split)               | measure |     3785207 |        3785207 | 22.60 |                22.60 |        1.00 |                       1.00 |                      yes |
| zstd -19 --long=31 -D 110 KiB                    | measure |     4061090 |        4061090 | 21.07 |                21.07 |        0.93 |                       0.93 |                      yes |
| zstd -19 --long=31 -D 1 MiB                      | measure |     4144687 |        4144687 | 20.64 |                20.64 |        0.91 |                       0.91 |                      yes |
| zli --profile serial -l 9                        |     all |     7300196 |        7300196 | 13.70 |                13.70 |        0.68 |                       0.68 |                      yes |
| zli --profile lz (trained)                       | measure |     5462458 |        5462458 | 15.66 |                15.66 |        0.69 |                       0.69 |                      yes |
| bench proto, zstd -19 per stream                 |     all |     4510507 |        4510507 | 22.17 |                22.17 |        1.09 |                       1.09 |                      yes |
| bench proto, zstd -19 per stream (measure split) | measure |     3360511 |        3360511 | 25.46 |                25.46 |        1.13 |                       1.13 |                      yes |
| bench proto, zstd -19 per stream -D 110 KiB      | measure |     3674786 |        3674786 | 23.28 |                23.28 |        1.03 |                       1.03 |                      yes |

### per-file with and without images

| tool                                             |   files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------------------------- | ------: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                               |     all |     6402123 |        6402123 | 15.62 |                15.62 |        1.00 |                       1.00 |                      yes |
| xz -9e                                           |     all |     6161048 |        6161048 | 16.23 |                16.23 |        1.04 |                       1.04 |                      yes |
| brotli -q 11 --large_window=30                   |     all |     5860402 |        5860402 | 17.06 |                17.06 |        1.09 |                       1.09 |                      yes |
| bsc -b1024 -e2                                   |     all |     6169350 |        6169350 | 16.21 |                16.21 |        1.04 |                       1.04 |                      yes |
| 7z -m0=PPMd -mx=9                                |     all |     7757406 |        7757406 | 12.89 |                12.89 |        0.83 |                       0.83 |                      yes |
| zpaq -m5                                         |     all |     5486667 |        5486667 | 18.23 |                18.23 |        1.17 |                       1.17 |                      yes |
| zstd -19 --long=31 (measure split)               | measure |     4020663 |        4020663 | 21.28 |                21.28 |        1.00 |                       1.00 |                      yes |
| zstd -19 --long=31 -D 110 KiB                    | measure |     4099963 |        4099963 | 20.87 |                20.87 |        0.98 |                       0.98 |                      yes |
| zstd -19 --long=31 -D 1 MiB                      | measure |     4196583 |        4196583 | 20.39 |                20.39 |        0.96 |                       0.96 |                      yes |
| zli --profile serial -l 9                        |     all |     8543657 |        8543657 | 11.70 |                11.70 |        0.75 |                       0.75 |                      yes |
| zli --profile lz (trained)                       | measure |     5584380 |        5584380 | 15.32 |                15.32 |        0.72 |                       0.72 |                      yes |
| clp-s --compression-level 19                     |     all |     8301265 |        8301265 | 12.05 |                12.05 |        0.77 |                       0.77 |               json-equal |
| bench proto, zstd -19 per stream                 |     all |     6912587 |        6912587 | 14.47 |                14.47 |        0.93 |                       0.93 |                      yes |
| bench proto, zstd -19 per stream (measure split) | measure |     3779416 |        3779416 | 22.64 |                22.64 |        1.06 |                       1.06 |                      yes |
| bench proto, zstd -19 per stream -D 110 KiB      | measure |     3860757 |        3860757 | 22.16 |                22.16 |        1.04 |                       1.04 |                      yes |

## Training

| tool                                        | train s | train peak MiB | dictionary bytes |
| :------------------------------------------ | ------: | -------------: | ---------------: |
| zstd -19 --long=31 -D 110 KiB               |  19.568 |           31.3 |           112640 |
| zstd -19 --long=31 -D 1 MiB                 |  27.165 |          111.4 |           262930 |
| zli --profile lz (trained)                  | 309.843 |           57.7 |                0 |
| bench proto, zstd -19 per stream -D 110 KiB |   0.921 |           53.4 |           112640 |

## Search

| tool                         |     mode | files | search s | search peak MiB | matches |
| :--------------------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31           |      tar |   all |    0.199 |           100.6 |    2826 |
| zstd -19 --long=31           | per-file |   all |    3.818 |            82.8 |    2826 |
| clp-s --compression-level 19 | per-file |   all |    5.870 |           173.1 |     783 |

## Columns

- **total bytes**: the packed output plus the dictionary.
- **ratio**: (original bytes - bytes of failed files) / total bytes.
- **bits/byte**: total bytes * 8 / (original bytes - bytes of failed files), the bits spent on each byte of the files; lower is better.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **s**: wall-clock seconds. **peak MiB**: the largest resident set (GNU time).
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
- **image share**: the bytes of base64 images (`"data":"..."` strings of 1000 or more base64 characters) over all bytes of the files. **images in the output**: (total bytes - total bytes without images) / total bytes of the baseline. **without images**: the same tool on the files with every image emptied to `"data":""`, compared with the baseline on those files.
