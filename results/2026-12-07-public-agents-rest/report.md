# bench report: public-agents-rest, 2026-12-07

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

Merged by `bench report --merge` from these runs, in this order; each tool and mode is from the first run that has it, so its times are those of that run's machine. Runs with the same number under **machine** ran on the same machine: the same CPU, logical cores and memory, the CPU and the memory known. `vs equally fast` and **tier** compare only runs of the same machine. `values.json` does not show whether a machine had other load while a run measured.

| run                                           |       date | machine |                            CPU | logical cores | memory GiB |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             runs taken |
| :-------------------------------------------- | ---------: | ------: | -----------------------------: | ------------: | ---------: | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------: |
| 2026-12-07-public-agents-rest-read-tar        | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                        zstd -19 --long=31 (tar), zstd -3 --long=31 (tar), zstd -9 --long=31 (tar), bsc -b1024 -e2 (tar), bench proto, zstd -19 per stream (tar), bench proto, zstd -3 per stream (tar), bench proto, zstd -9 per stream (tar), bench proto, zstd -19 per stream, line numbers out (tar), bench proto, zstd -9 per stream, line numbers out (tar), bench proto, zstd -9 per stream, store bsc (tar), bench proto, zstd -9 per stream, line numbers out, store bsc (tar) |
| 2026-12-07-public-agents-rest-read-per-file   | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 | zstd -19 --long=31 (per-file), zstd -3 --long=31 (per-file), zstd -9 --long=31 (per-file), bsc -b1024 -e2 (per-file), bench proto, zstd -19 per stream (per-file), bench proto, zstd -3 per stream (per-file), bench proto, zstd -9 per stream (per-file), bench proto, zstd -19 per stream, line numbers out (per-file), bench proto, zstd -9 per stream, line numbers out (per-file), bench proto, zstd -9 per stream, store bsc (per-file), bench proto, zstd -9 per stream, line numbers out, store bsc (per-file) |
| 2026-12-07-public-agents-rest-xz-tar          | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           xz -9e (tar) |
| 2026-12-07-public-agents-rest-xz-per-file     | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      xz -9e (per-file) |
| 2026-12-07-public-agents-rest-brotli-tar      | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   brotli -q 11 --large_window=30 (tar) |
| 2026-12-07-public-agents-rest-brotli-per-file | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                              brotli -q 11 --large_window=30 (per-file) |
| 2026-12-07-public-agents-rest-deltas-tar      | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                          bench proto deltas, zstd -19 per stream (tar) |
| 2026-12-07-public-agents-rest-deltas-per-file | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                     bench proto deltas, zstd -19 per stream (per-file) |
| 2026-12-07-public-agents-rest-lz-tar          | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                           bench proto lz, best of zstd, LZMA2, brotli per stream (tar) |
| 2026-12-07-public-agents-rest-lz-per-file     | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                      bench proto lz, best of zstd, LZMA2, brotli per stream (per-file) |
| 2026-12-07-public-agents-rest-cm-tar          | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                bench proto cm, context mixing per kind of stream (tar) |
| 2026-12-07-public-agents-rest-cm-per-file     | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                           bench proto cm, context mixing per kind of stream (per-file) |
| 2026-12-07-public-agents-rest-zpaq-tar        | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         zpaq -m5 (tar) |
| 2026-12-07-public-agents-rest-zpaq-per-file   | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    zpaq -m5 (per-file) |
| 2026-12-07-public-agents-rest-archive         | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                bench proto archive, zstd -19 per stream (appended), bench proto archive, zstd -9 per stream (appended) |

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
| xz -9e                                                       |                                                     xz (XZ Utils) 5.8.1 |       1 |   all | tar, per-file |       yes |
| brotli -q 11 --large_window=30                               |                                                            brotli 1.1.0 |       1 |   all | tar, per-file |       yes |
| bench proto deltas, zstd -19 per stream                      |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |
| bench proto cm, context mixing per kind of stream            |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |
| zpaq -m5                                                     |                                                           7.15+repack-1 |       1 |   all | tar, per-file |       yes |
| bench proto archive, zstd -19 per stream                     |                                                             bench 0.0.0 |       1 |   all |      appended |       yes |
| bench proto archive, zstd -9 per stream                      |                                                             bench 0.0.0 |       1 |   all |      appended |       yes |

## Test set

| files   | count |     bytes |
| :------ | ----: | --------: |
| all     |   489 | 509752106 |
| measure |    98 | 102018749 |
| train   |   391 | 407733357 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool                                                         | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |   pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -------: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                           |   all |      509752106 |    28929623 | 17.62 |     0.454 |        1.00 |            0.93 |  223.511 |    0.680 |      2.28 |      749.46 |    read |         834.4 |           490.8 |       yes |
| zstd -3 --long=31                                            |   all |      509752106 |    45774185 | 11.14 |     0.718 |        0.63 |               - |    2.276 |    0.848 |    223.99 |      600.86 |    read |         522.3 |           491.0 |       yes |
| zstd -9 --long=31                                            |   all |      509752106 |    38084387 | 13.38 |     0.598 |        0.76 |            1.20 |    7.030 |    0.717 |     72.51 |      711.21 |    read |         563.7 |           491.1 |       yes |
| bsc -b1024 -e2                                               |   all |      509752106 |    26765682 | 19.04 |     0.420 |        1.08 |            1.42 |   19.014 |   11.142 |     26.81 |       45.75 | archive |        1419.0 |          1167.4 |       yes |
| bench proto, zstd -19 per stream                             |   all |      509752106 |    28396908 | 17.95 |     0.446 |        1.02 |            0.94 |  183.689 |    2.892 |      2.78 |      176.24 |    read |        2648.5 |          1693.8 |       yes |
| bench proto, zstd -3 per stream                              |   all |      509752106 |    42728428 | 11.93 |     0.671 |        0.68 |            0.89 |   10.962 |    2.964 |     46.50 |      171.97 |    read |        2663.1 |          1707.5 |       yes |
| bench proto, zstd -9 per stream                              |   all |      509752106 |    35270010 | 14.45 |     0.554 |        0.82 |            1.08 |   15.181 |    2.827 |     33.58 |      180.30 |    read |        2656.0 |          1700.3 |       yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |      509752106 |    25769797 | 19.78 |     0.404 |        1.12 |            1.04 |  187.834 |    3.370 |      2.71 |      151.28 |    read |        2674.9 |          1717.7 |       yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |      509752106 |    31995947 | 15.93 |     0.502 |        0.90 |            1.19 |   16.809 |    3.244 |     30.33 |      157.15 |    read |        2681.5 |          1723.4 |       yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |      509752106 |    26933493 | 18.93 |     0.423 |        1.07 |            0.99 |   39.101 |   13.974 |     13.04 |       36.48 | archive |        2651.5 |          1692.0 |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |      509752106 |    24596157 | 20.72 |     0.386 |        1.18 |            1.09 |   37.441 |   13.289 |     13.61 |       38.36 | archive |        2673.8 |          1716.4 |       yes |
| xz -9e                                                       |   all |      509752106 |    28502188 | 17.88 |     0.447 |        1.01 |            0.94 |  372.152 |    1.826 |      1.37 |      279.11 |    read |         674.6 |            65.7 |       yes |
| brotli -q 11 --large_window=30                               |   all |      509752106 |    26277937 | 19.40 |     0.412 |        1.10 |            1.02 |  664.487 |    1.288 |      0.77 |      395.67 |    read |        4216.1 |           515.3 |       yes |
| bench proto deltas, zstd -19 per stream                      |   all |      509752106 |    28142193 | 18.11 |     0.442 |        1.03 |            0.95 |  206.845 |    3.041 |      2.46 |      167.63 |    read |        2706.3 |          1725.8 |       yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |   all |      509752106 |    25955091 | 19.64 |     0.407 |        1.11 |            1.01 | 1143.552 |    4.320 |      0.45 |      118.01 |    read |        4423.4 |          1690.8 |       yes |
| bench proto cm, context mixing per kind of stream            |   all |      509752106 |    24588022 | 20.73 |     0.386 |        1.18 |            0.91 | 1776.330 |  909.649 |      0.29 |        0.56 | archive |        2597.3 |          1703.2 |       yes |
| zpaq -m5                                                     |   all |      509752106 |    22376896 | 22.78 |     0.351 |        1.29 |            1.17 | 1154.836 | 1102.000 |      0.44 |        0.46 | archive |         974.8 |           908.8 |       yes |

### per-file

| tool                                                         | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |   pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -------: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                           |   all |      509752106 |    32268595 | 15.80 |     0.506 |        1.00 |            0.92 |  221.061 |    2.222 |      2.31 |      229.37 |    read |         446.1 |           230.8 |       yes |
| zstd -3 --long=31                                            |   all |      509752106 |    49035849 | 10.40 |     0.770 |        0.66 |               - |    3.507 |    2.023 |    145.34 |      251.95 |    read |         245.6 |           230.7 |       yes |
| zstd -9 --long=31                                            |   all |      509752106 |    41214208 | 12.37 |     0.647 |        0.78 |            1.19 |    8.121 |    2.182 |     62.77 |      233.65 |    read |         271.8 |           230.5 |       yes |
| bsc -b1024 -e2                                               |   all |      509752106 |    29616614 | 17.21 |     0.465 |        1.09 |            1.39 |   19.524 |   13.527 |     26.11 |       37.68 |    read |         744.9 |           649.4 |       yes |
| bench proto, zstd -19 per stream                             |   all |      509752106 |    32703776 | 15.59 |     0.513 |        0.99 |            0.91 |  196.103 |    4.130 |      2.60 |      123.43 |    read |        1151.5 |           693.9 |       yes |
| bench proto, zstd -3 per stream                              |   all |      509752106 |    47001322 | 10.85 |     0.738 |        0.69 |            0.88 |   12.727 |    4.415 |     40.05 |      115.46 |    read |        1165.9 |           702.9 |       yes |
| bench proto, zstd -9 per stream                              |   all |      509752106 |    39377652 | 12.95 |     0.618 |        0.82 |            1.05 |   16.765 |    4.343 |     30.41 |      117.38 |    read |        1156.1 |           698.0 |       yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |      509752106 |    30060033 | 16.96 |     0.472 |        1.07 |            0.99 |  193.593 |    4.837 |      2.63 |      105.39 |    read |        1168.0 |           710.8 |       yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |      509752106 |    36107536 | 14.12 |     0.567 |        0.89 |            1.14 |   18.853 |    4.913 |     27.04 |      103.76 |    read |        1171.8 |           714.4 |       yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |      509752106 |    30724786 | 16.59 |     0.482 |        1.05 |            0.96 |   39.914 |   16.104 |     12.77 |       31.65 |    read |        1154.8 |           692.0 |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |      509752106 |    28474019 | 17.90 |     0.447 |        1.13 |            1.04 |   37.867 |   14.761 |     13.46 |       34.53 |    read |        1171.2 |           708.7 |       yes |
| xz -9e                                                       |   all |      509752106 |    30300456 | 16.82 |     0.476 |        1.06 |            0.98 |  362.837 |    3.596 |      1.40 |      141.74 |    read |         674.2 |            66.0 |       yes |
| brotli -q 11 --large_window=30                               |   all |      509752106 |    29593874 | 17.22 |     0.464 |        1.09 |            1.00 |  643.011 |    2.892 |      0.79 |      176.29 |    read |        2059.7 |           259.3 |       yes |
| bench proto deltas, zstd -19 per stream                      |   all |      509752106 |    32448939 | 15.71 |     0.509 |        0.99 |            0.91 |  220.398 |    4.110 |      2.31 |      124.02 |    read |        1187.3 |           714.9 |       yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |   all |      509752106 |    30072897 | 16.95 |     0.472 |        1.07 |            0.82 | 1155.710 |    5.567 |      0.44 |       91.57 |    read |        2607.9 |           727.4 |       yes |
| bench proto cm, context mixing per kind of stream            |   all |      509752106 |    27449751 | 18.57 |     0.431 |        1.18 |            0.90 | 1767.729 |  895.778 |      0.29 |        0.57 | archive |        1152.1 |           702.9 |       yes |
| zpaq -m5                                                     |   all |      509752106 |    24710905 | 20.63 |     0.388 |        1.31 |            1.20 | 1150.268 | 1160.202 |      0.44 |        0.44 | archive |         944.3 |           878.1 |       yes |

### appended

| tool                                     |     mode | files | original bytes | total bytes | vs zstd file by file |  pack s | unpack s | search s | tier | bit-exact |
| :--------------------------------------- | -------: | ----: | -------------: | ----------: | -------------------: | ------: | -------: | -------: | ---: | --------: |
| zstd -19 --long=31                       |      tar |   all |      509752106 |    28929623 |                 1.12 | 223.511 |    0.680 |    0.964 | read |       yes |
| zstd -19 --long=31                       | per-file |   all |      509752106 |    32268595 |                 1.00 | 221.061 |    2.222 |    2.951 | read |       yes |
| bench proto archive, zstd -19 per stream | appended |   all |      509752106 |    32153671 |                 1.00 | 194.507 |    2.174 |    1.078 | read |       yes |
| bench proto archive, zstd -9 per stream  | appended |   all |      509752106 |    38757483 |                 0.83 |  24.076 |    2.072 |    1.177 | read |       yes |

| tool                                     |     file | original bytes | fetch s | fetch peak MiB | bytes read | share of the archive |
| :--------------------------------------- | -------: | -------------: | ------: | -------------: | ---------: | -------------------: |
| bench proto archive, zstd -19 per stream | smallest |           2439 |   0.006 |            5.8 |     217692 |                0.7 % |
| bench proto archive, zstd -19 per stream |   median |          23724 |   0.009 |            5.9 |     269805 |                0.8 % |
| bench proto archive, zstd -19 per stream |  largest |      237391034 |   1.113 |          679.2 |   17213402 |               53.5 % |
| bench proto archive, zstd -9 per stream  | smallest |           2439 |   0.007 |            5.8 |     219244 |                0.6 % |
| bench proto archive, zstd -9 per stream  |   median |          23724 |   0.010 |            5.8 |     272146 |                0.7 % |
| bench proto archive, zstd -9 per stream  |  largest |      237391034 |   1.085 |          683.4 |   21568959 |               55.7 % |

## Base64 images

| files   | images | image bytes |     bytes | image share |
| :------ | -----: | ----------: | --------: | ----------: |
| all     |      0 |           0 | 509752106 |       0.0 % |
| measure |      0 |           0 | 102018749 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| files   | opaque base64 strings | opaque base64 bytes |     bytes | opaque base64 share |
| :------ | --------------------: | ------------------: | --------: | ------------------: |
| all     |                     0 |                   0 | 509752106 |               0.0 % |
| measure |                     0 |                   0 | 102018749 |               0.0 % |

The files hold no opaque base64, so without images or opaque base64 they are the files without images: opaque base64 is none of the output.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output | total bytes without images or opaque base64 | opaque base64 in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: | ------------------------------------------: | --------------------------: |
| zstd -19 --long=31 |      tar |   all |    28929623 |                   28929623 |                0.0 % |                                    28929623 |                       0.0 % |
| zstd -19 --long=31 | per-file |   all |    32268595 |                   32268595 |                0.0 % |                                    32268595 |                       0.0 % |

### tar with and without images

| tool                                                         | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                           |   all |    28929623 |       28929623 | 17.62 |                17.62 |        1.00 |                       1.00 |                      yes |
| zstd -3 --long=31                                            |   all |    45774185 |       45774185 | 11.14 |                11.14 |        0.63 |                       0.63 |                      yes |
| zstd -9 --long=31                                            |   all |    38084387 |       38084387 | 13.38 |                13.38 |        0.76 |                       0.76 |                      yes |
| bsc -b1024 -e2                                               |   all |    26765682 |       26765682 | 19.04 |                19.04 |        1.08 |                       1.08 |                      yes |
| bench proto, zstd -19 per stream                             |   all |    28396908 |       28396908 | 17.95 |                17.95 |        1.02 |                       1.02 |                      yes |
| bench proto, zstd -3 per stream                              |   all |    42728428 |       42728428 | 11.93 |                11.93 |        0.68 |                       0.68 |                      yes |
| bench proto, zstd -9 per stream                              |   all |    35270010 |       35270010 | 14.45 |                14.45 |        0.82 |                       0.82 |                      yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |    25769797 |       25769797 | 19.78 |                19.78 |        1.12 |                       1.12 |                      yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |    31995947 |       31995947 | 15.93 |                15.93 |        0.90 |                       0.90 |                      yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |    26933493 |       26933493 | 18.93 |                18.93 |        1.07 |                       1.07 |                      yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |    24596157 |       24596157 | 20.72 |                20.72 |        1.18 |                       1.18 |                      yes |
| xz -9e                                                       |   all |    28502188 |       28502188 | 17.88 |                17.88 |        1.01 |                       1.01 |                      yes |
| brotli -q 11 --large_window=30                               |   all |    26277937 |       26277937 | 19.40 |                19.40 |        1.10 |                       1.10 |                      yes |
| bench proto deltas, zstd -19 per stream                      |   all |    28142193 |       28142193 | 18.11 |                18.11 |        1.03 |                       1.03 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |   all |    25955091 |       25955091 | 19.64 |                19.64 |        1.11 |                       1.11 |                      yes |
| bench proto cm, context mixing per kind of stream            |   all |    24588022 |       24588022 | 20.73 |                20.73 |        1.18 |                       1.18 |                      yes |
| zpaq -m5                                                     |   all |    22376896 |       22376896 | 22.78 |                22.78 |        1.29 |                       1.29 |                      yes |

### per-file with and without images

| tool                                                         | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                           |   all |    32268595 |       32268595 | 15.80 |                15.80 |        1.00 |                       1.00 |                      yes |
| zstd -3 --long=31                                            |   all |    49035849 |       49035849 | 10.40 |                10.40 |        0.66 |                       0.66 |                      yes |
| zstd -9 --long=31                                            |   all |    41214208 |       41214208 | 12.37 |                12.37 |        0.78 |                       0.78 |                      yes |
| bsc -b1024 -e2                                               |   all |    29616614 |       29616614 | 17.21 |                17.21 |        1.09 |                       1.09 |                      yes |
| bench proto, zstd -19 per stream                             |   all |    32703776 |       32703776 | 15.59 |                15.59 |        0.99 |                       0.99 |                      yes |
| bench proto, zstd -3 per stream                              |   all |    47001322 |       47001322 | 10.85 |                10.85 |        0.69 |                       0.69 |                      yes |
| bench proto, zstd -9 per stream                              |   all |    39377652 |       39377652 | 12.95 |                12.95 |        0.82 |                       0.82 |                      yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |    30060033 |       30060033 | 16.96 |                16.96 |        1.07 |                       1.07 |                      yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |    36107536 |       36107536 | 14.12 |                14.12 |        0.89 |                       0.89 |                      yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |    30724786 |       30724786 | 16.59 |                16.59 |        1.05 |                       1.05 |                      yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |    28474019 |       28474019 | 17.90 |                17.90 |        1.13 |                       1.13 |                      yes |
| xz -9e                                                       |   all |    30300456 |       30300456 | 16.82 |                16.82 |        1.06 |                       1.06 |                      yes |
| brotli -q 11 --large_window=30                               |   all |    29593874 |       29593874 | 17.22 |                17.22 |        1.09 |                       1.09 |                      yes |
| bench proto deltas, zstd -19 per stream                      |   all |    32448939 |       32448939 | 15.71 |                15.71 |        0.99 |                       0.99 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |   all |    30072897 |       30072897 | 16.95 |                16.95 |        1.07 |                       1.07 |                      yes |
| bench proto cm, context mixing per kind of stream            |   all |    27449751 |       27449751 | 18.57 |                18.57 |        1.18 |                       1.18 |                      yes |
| zpaq -m5                                                     |   all |    24710905 |       24710905 | 20.63 |                20.63 |        1.31 |                       1.31 |                      yes |

## Packed bytes per kind of stream

| tool                                                         |     mode | files |       skeleton |          values |             store |          codes |    fallback |          tar |          index |  line_numbers | packed bytes |
| :----------------------------------------------------------- | -------: | ----: | -------------: | --------------: | ----------------: | -------------: | ----------: | -----------: | -------------: | ------------: | -----------: |
| bench proto, zstd -19 per stream                             |      tar |   all |  25012 (0.1 %) | 1570062 (5.5 %) | 26527629 (93.4 %) | 263516 (0.9 %) |   0 (0.0 %) | 8289 (0.0 %) |   2400 (0.0 %) |     0 (0.0 %) |     28396908 |
| bench proto, zstd -19 per stream                             | per-file |   all | 277620 (0.8 %) | 2281439 (7.0 %) | 29569682 (90.4 %) | 296045 (0.9 %) |   0 (0.0 %) | 1467 (0.0 %) | 277523 (0.8 %) |     0 (0.0 %) |     32703776 |
| bench proto, zstd -3 per stream                              |      tar |   all |  33790 (0.1 %) | 2067745 (4.8 %) | 40350977 (94.4 %) | 263837 (0.6 %) |   0 (0.0 %) | 9486 (0.0 %) |   2593 (0.0 %) |     0 (0.0 %) |     42728428 |
| bench proto, zstd -3 per stream                              | per-file |   all | 304073 (0.6 %) | 2748222 (5.8 %) | 43365512 (92.3 %) | 295045 (0.6 %) |   0 (0.0 %) | 1467 (0.0 %) | 287003 (0.6 %) |     0 (0.0 %) |     47001322 |
| bench proto, zstd -9 per stream                              |      tar |   all |  29001 (0.1 %) | 1872333 (5.3 %) | 33093948 (93.8 %) | 263713 (0.7 %) |   0 (0.0 %) | 8552 (0.0 %) |   2463 (0.0 %) |     0 (0.0 %) |     35270010 |
| bench proto, zstd -9 per stream                              | per-file |   all | 285636 (0.7 %) | 2552919 (6.5 %) | 35965256 (91.3 %) | 295045 (0.7 %) |   0 (0.0 %) | 1467 (0.0 %) | 277329 (0.7 %) |     0 (0.0 %) |     39377652 |
| bench proto, zstd -19 per stream, line numbers out           |      tar |   all |  25012 (0.1 %) | 1570062 (6.1 %) | 23845347 (92.5 %) | 263516 (1.0 %) |   0 (0.0 %) | 8289 (0.0 %) |   2400 (0.0 %) | 55171 (0.2 %) |     25769797 |
| bench proto, zstd -19 per stream, line numbers out           | per-file |   all | 277620 (0.9 %) | 2281439 (7.6 %) | 26863680 (89.4 %) | 296045 (1.0 %) |   0 (0.0 %) | 1467 (0.0 %) | 277523 (0.9 %) | 62259 (0.2 %) |     30060033 |
| bench proto, zstd -9 per stream, line numbers out            |      tar |   all |  29001 (0.1 %) | 1872333 (5.9 %) | 29760531 (93.0 %) | 263713 (0.8 %) |   0 (0.0 %) | 8552 (0.0 %) |   2463 (0.0 %) | 59354 (0.2 %) |     31995947 |
| bench proto, zstd -9 per stream, line numbers out            | per-file |   all | 285636 (0.8 %) | 2552919 (7.1 %) | 32627598 (90.4 %) | 295045 (0.8 %) |   0 (0.0 %) | 1467 (0.0 %) | 277329 (0.8 %) | 67542 (0.2 %) |     36107536 |
| bench proto, zstd -9 per stream, store bsc                   |      tar |   all |  29001 (0.1 %) | 1872333 (7.0 %) | 24757433 (91.9 %) | 263713 (1.0 %) |   0 (0.0 %) | 8552 (0.0 %) |   2461 (0.0 %) |     0 (0.0 %) |     26933493 |
| bench proto, zstd -9 per stream, store bsc                   | per-file |   all | 285636 (0.9 %) | 2552919 (8.3 %) | 27313368 (88.9 %) | 295045 (1.0 %) |   0 (0.0 %) | 1467 (0.0 %) | 276351 (0.9 %) |     0 (0.0 %) |     30724786 |
| bench proto, zstd -9 per stream, line numbers out, store bsc |      tar |   all |  29001 (0.1 %) | 1872333 (7.6 %) | 22360737 (90.9 %) | 263713 (1.1 %) |   0 (0.0 %) | 8552 (0.0 %) |   2467 (0.0 %) | 59354 (0.2 %) |     24596157 |
| bench proto, zstd -9 per stream, line numbers out, store bsc | per-file |   all | 285636 (1.0 %) | 2552919 (9.0 %) | 24992125 (87.8 %) | 295045 (1.0 %) |   0 (0.0 %) | 1467 (0.0 %) | 279285 (1.0 %) | 67542 (0.2 %) |     28474019 |
| bench proto deltas, zstd -19 per stream                      |      tar |   all |  25012 (0.1 %) | 1570062 (5.6 %) | 26272914 (93.4 %) | 263516 (0.9 %) |   0 (0.0 %) | 8289 (0.0 %) |   2400 (0.0 %) |     0 (0.0 %) |     28142193 |
| bench proto deltas, zstd -19 per stream                      | per-file |   all | 277620 (0.9 %) | 2281439 (7.0 %) | 29314845 (90.3 %) | 296045 (0.9 %) |   0 (0.0 %) | 1467 (0.0 %) | 277523 (0.9 %) |     0 (0.0 %) |     32448939 |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |      tar |   all |  25012 (0.1 %) | 1591422 (6.1 %) | 24065777 (92.7 %) | 263175 (1.0 %) |   0 (0.0 %) | 7560 (0.0 %) |   2145 (0.0 %) |     0 (0.0 %) |     25955091 |
| bench proto lz, best of zstd, LZMA2, brotli per stream       | per-file |   all | 245642 (0.8 %) | 2218663 (7.4 %) | 27069597 (90.0 %) | 294945 (1.0 %) |   0 (0.0 %) | 1467 (0.0 %) | 242583 (0.8 %) |     0 (0.0 %) |     30072897 |
| bench proto cm, context mixing per kind of stream            |      tar |   all |  42687 (0.2 %) | 1006575 (4.1 %) | 23390413 (95.1 %) | 138910 (0.6 %) |   2 (0.0 %) | 6874 (0.0 %) |   2561 (0.0 %) |     0 (0.0 %) |     24588022 |
| bench proto cm, context mixing per kind of stream            | per-file |   all | 255579 (0.9 %) | 1206461 (4.4 %) | 25550551 (93.1 %) | 151996 (0.6 %) | 978 (0.0 %) |  978 (0.0 %) | 283208 (1.0 %) |     0 (0.0 %) |     27449751 |

## Search

| tool                                     |     mode | files | search s | search peak MiB | matches |
| :--------------------------------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31                       |      tar |   all |    0.964 |           490.9 |    6550 |
| zstd -19 --long=31                       | per-file |   all |    2.951 |           230.7 |    6550 |
| bench proto archive, zstd -19 per stream | appended |   all |    1.078 |           441.4 |    4063 |
| bench proto archive, zstd -9 per stream  | appended |   all |    1.177 |           445.2 |    4063 |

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
- **opaque base64**: JSON string values of at least 64 base64 characters that are not images (signatures of thinking blocks, for example), as the class base64 of `bench analyze` takes them. **opaque base64 in the output**: (total bytes without images - total bytes without images or opaque base64) / total bytes of the baseline, measured on the baseline only.
- **line_numbers**: what a prototype that takes the line numbers of file views out of its long strings (`--transforms line-numbers`, ADR 0041) keeps to put them back, part of the packed bytes per kind of stream.
- **appended**: the archive scenario (ADR 0001, addendum of 2026-12-06): every file appended on its own to an archive, in path order. **vs zstd file by file**: the ratio over the ratio of the baseline in mode per-file on the same files; with no failed files, the total bytes of the baseline file by file over those of the run, so 1.30 is 1.3 times smaller. The baseline as one tar and file by file is shown for comparison. In mode appended, **pack s** is the time of all appends added up, **unpack s** the whole archive unpacked at once, **search s** one search of the archive, and **tier** compares its unpack with the baseline file by file. **fetch s**, **fetch peak MiB** and **bytes read**: one file fetched from the archive, the smallest, the median and the largest by size; **share of the archive**: bytes read / total bytes.
