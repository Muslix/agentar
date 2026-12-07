# bench report: public-agents-holdout, 2026-12-07

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

Merged by `bench report --merge` from these runs, in this order; each tool and mode is from the first run that has it, so its times are those of that run's machine. Runs with the same number under **machine** ran on the same machine: the same CPU, logical cores and memory, the CPU and the memory known. `vs equally fast` and **tier** compare only runs of the same machine. `values.json` does not show whether a machine had other load while a run measured.

| run                                              |       date | machine |                            CPU | logical cores | memory GiB |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             runs taken |
| :----------------------------------------------- | ---------: | ------: | -----------------------------: | ------------: | ---------: | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------: |
| 2026-12-07-public-agents-holdout-read-tar        | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                        zstd -19 --long=31 (tar), zstd -3 --long=31 (tar), zstd -9 --long=31 (tar), bsc -b1024 -e2 (tar), bench proto, zstd -19 per stream (tar), bench proto, zstd -3 per stream (tar), bench proto, zstd -9 per stream (tar), bench proto, zstd -19 per stream, line numbers out (tar), bench proto, zstd -9 per stream, line numbers out (tar), bench proto, zstd -9 per stream, store bsc (tar), bench proto, zstd -9 per stream, line numbers out, store bsc (tar) |
| 2026-12-07-public-agents-holdout-read-per-file   | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 | zstd -19 --long=31 (per-file), zstd -3 --long=31 (per-file), zstd -9 --long=31 (per-file), bsc -b1024 -e2 (per-file), bench proto, zstd -19 per stream (per-file), bench proto, zstd -3 per stream (per-file), bench proto, zstd -9 per stream (per-file), bench proto, zstd -19 per stream, line numbers out (per-file), bench proto, zstd -9 per stream, line numbers out (per-file), bench proto, zstd -9 per stream, store bsc (per-file), bench proto, zstd -9 per stream, line numbers out, store bsc (per-file) |
| 2026-12-07-public-agents-holdout-xz-tar          | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           xz -9e (tar) |
| 2026-12-07-public-agents-holdout-xz-per-file     | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      xz -9e (per-file) |
| 2026-12-07-public-agents-holdout-brotli-tar      | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   brotli -q 11 --large_window=30 (tar) |
| 2026-12-07-public-agents-holdout-brotli-per-file | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                              brotli -q 11 --large_window=30 (per-file) |
| 2026-12-07-public-agents-holdout-deltas-tar      | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                          bench proto deltas, zstd -19 per stream (tar) |
| 2026-12-07-public-agents-holdout-deltas-per-file | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                     bench proto deltas, zstd -19 per stream (per-file) |
| 2026-12-07-public-agents-holdout-lz-tar          | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                           bench proto lz, best of zstd, LZMA2, brotli per stream (tar) |
| 2026-12-07-public-agents-holdout-lz-per-file     | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                      bench proto lz, best of zstd, LZMA2, brotli per stream (per-file) |
| 2026-12-07-public-agents-holdout-cm-tar          | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                bench proto cm, context mixing per kind of stream (tar) |
| 2026-12-07-public-agents-holdout-cm-per-file     | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                           bench proto cm, context mixing per kind of stream (per-file) |
| 2026-12-07-public-agents-holdout-zpaq-tar        | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         zpaq -m5 (tar) |
| 2026-12-07-public-agents-holdout-zpaq-per-file   | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    zpaq -m5 (per-file) |
| 2026-12-07-public-agents-holdout-archive         | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                bench proto archive, zstd -19 per stream (appended), bench proto archive, zstd -9 per stream (appended) |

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
| all     |   739 | 480171822 |
| measure |   148 |  81562155 |
| train   |   591 | 398609667 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool                                                         | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |   pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -------: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                           |   all |      480171822 |    57586944 |  8.34 |     0.959 |        1.00 |            0.92 |  267.630 |    0.905 |      1.79 |      530.71 |    read |         814.9 |           462.6 |       yes |
| zstd -3 --long=31                                            |   all |      480171822 |    72490268 |  6.62 |     1.208 |        0.79 |               - |    2.579 |    0.676 |    186.21 |      710.58 |    read |         494.6 |           462.9 |       yes |
| zstd -9 --long=31                                            |   all |      480171822 |    65203648 |  7.36 |     1.086 |        0.88 |            1.11 |    8.092 |    0.741 |     59.34 |      648.13 |    read |         537.8 |           462.6 |       yes |
| bsc -b1024 -e2                                               |   all |      480171822 |    52735856 |  9.11 |     0.879 |        1.09 |            1.24 |   28.540 |   19.576 |     16.82 |       24.53 | archive |        1474.7 |          1271.6 |       yes |
| bench proto, zstd -19 per stream                             |   all |      480171822 |    56012026 |  8.57 |     0.933 |        1.03 |            0.94 |  176.422 |    4.004 |      2.72 |      119.91 |    read |        2616.8 |          1700.8 |       yes |
| bench proto, zstd -3 per stream                              |   all |      480171822 |    68528075 |  7.01 |     1.142 |        0.84 |            0.95 |   13.810 |    3.614 |     34.77 |      132.85 |    read |        2620.7 |          1712.9 |       yes |
| bench proto, zstd -9 per stream                              |   all |      480171822 |    62132265 |  7.73 |     1.035 |        0.93 |            1.05 |   18.890 |    3.709 |     25.42 |      129.46 |    read |        2599.1 |          1706.6 |       yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |      480171822 |    54637374 |  8.79 |     0.910 |        1.05 |            0.97 |  175.569 |    4.044 |      2.73 |      118.74 |    read |        2622.3 |          1706.3 |       yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |      480171822 |    60454048 |  7.94 |     1.007 |        0.95 |            1.08 |   19.083 |    3.779 |     25.16 |      127.07 |    read |        2604.6 |          1711.6 |       yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |      480171822 |    53622312 |  8.95 |     0.893 |        1.07 |            0.98 |   46.582 |   18.144 |     10.31 |       26.46 | archive |        2618.6 |          1698.4 |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |      480171822 |    52073241 |  9.22 |     0.868 |        1.11 |            1.01 |   44.000 |   16.968 |     10.91 |       28.30 | archive |        2624.0 |          1703.7 |       yes |
| xz -9e                                                       |   all |      480171822 |    54631888 |  8.79 |     0.910 |        1.05 |            0.97 |  383.523 |    3.015 |      1.25 |      159.29 |    read |         674.3 |            65.6 |       yes |
| brotli -q 11 --large_window=30                               |   all |      480171822 |    53772451 |  8.93 |     0.896 |        1.07 |            0.98 |  863.896 |    1.841 |      0.56 |      260.83 |    read |        4168.0 |           515.3 |       yes |
| bench proto deltas, zstd -19 per stream                      |   all |      480171822 |    55869612 |  8.59 |     0.931 |        1.03 |            0.94 |  187.422 |    3.225 |      2.56 |      148.88 |    read |        2609.6 |          1722.2 |       yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |   all |      480171822 |    53458152 |  8.98 |     0.891 |        1.08 |            0.99 | 1070.115 |    4.484 |      0.45 |      107.09 |    read |        3744.0 |          1762.6 |       yes |
| bench proto cm, context mixing per kind of stream            |   all |      480171822 |    46788877 | 10.26 |     0.780 |        1.23 |            0.97 | 1851.914 |  921.461 |      0.26 |        0.52 | archive |        2577.8 |          1731.7 |       yes |
| zpaq -m5                                                     |   all |      480171822 |    45249275 | 10.61 |     0.754 |        1.27 |            1.17 | 1253.572 | 1163.430 |      0.38 |        0.41 | archive |         955.4 |           885.8 |       yes |

### per-file

| tool                                                         | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |   pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -------: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                           |   all |      480171822 |    70527489 |  6.81 |     1.175 |        1.00 |            0.94 |  182.072 |    3.617 |      2.64 |      132.74 |    read |         103.8 |            14.7 |       yes |
| zstd -3 --long=31                                            |   all |      480171822 |    82532575 |  5.82 |     1.375 |        0.85 |               - |    5.402 |    3.459 |     88.89 |      138.80 |    read |          15.6 |            14.8 |       yes |
| zstd -9 --long=31                                            |   all |      480171822 |    75729717 |  6.34 |     1.262 |        0.93 |            1.09 |   13.739 |    3.491 |     34.95 |      137.54 |    read |          26.7 |            14.7 |       yes |
| bsc -b1024 -e2                                               |   all |      480171822 |    66021498 |  7.27 |     1.100 |        1.07 |            1.15 |   26.198 |   23.591 |     18.33 |       20.35 |    read |          42.8 |            40.2 |       yes |
| bench proto, zstd -19 per stream                             |   all |      480171822 |    71328977 |  6.73 |     1.188 |        0.99 |            0.93 |  146.241 |    6.170 |      3.28 |       77.82 |    read |         126.5 |            42.8 |       yes |
| bench proto, zstd -3 per stream                              |   all |      480171822 |    81679890 |  5.88 |     1.361 |        0.86 |            1.01 |   13.737 |    5.755 |     34.95 |       83.44 |    read |          68.7 |            43.4 |       yes |
| bench proto, zstd -9 per stream                              |   all |      480171822 |    75887809 |  6.33 |     1.264 |        0.93 |            1.00 |   19.360 |    5.481 |     24.80 |       87.60 |    read |          68.1 |            43.3 |       yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |      480171822 |    68646878 |  6.99 |     1.144 |        1.03 |            0.96 |  126.202 |    6.237 |      3.80 |       76.99 |    read |         126.0 |            43.4 |       yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |      480171822 |    72786335 |  6.60 |     1.213 |        0.97 |            1.04 |   20.039 |    5.773 |     23.96 |       83.17 |    read |          68.5 |            43.7 |       yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |      480171822 |    67720874 |  7.09 |     1.128 |        1.04 |            0.97 |   47.296 |   21.515 |     10.15 |       22.32 |    read |          67.2 |            42.8 |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |      480171822 |    65263812 |  7.36 |     1.087 |        1.08 |            1.01 |   45.592 |   20.760 |     10.53 |       23.13 |    read |          67.6 |            43.0 |       yes |
| xz -9e                                                       |   all |      480171822 |    67783984 |  7.08 |     1.129 |        1.04 |            0.97 |  205.627 |    5.646 |      2.34 |       85.04 |    read |         164.3 |            12.6 |       yes |
| brotli -q 11 --large_window=30                               |   all |      480171822 |    65848186 |  7.29 |     1.097 |        1.07 |            1.00 |  602.027 |    4.739 |      0.80 |      101.32 |    read |         125.8 |            14.1 |       yes |
| bench proto deltas, zstd -19 per stream                      |   all |      480171822 |    71319374 |  6.73 |     1.188 |        0.99 |            0.93 |  144.777 |    5.473 |      3.32 |       87.74 |    read |         134.2 |            43.4 |       yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |   all |      480171822 |    67568374 |  7.11 |     1.126 |        1.04 |            0.97 |  779.274 |    7.105 |      0.62 |       67.58 |    read |         232.3 |            45.4 |       yes |
| bench proto cm, context mixing per kind of stream            |   all |      480171822 |    56969458 |  8.43 |     0.949 |        1.24 |            1.01 | 1710.944 |  870.157 |      0.28 |        0.55 | archive |         177.2 |           150.2 |       yes |
| zpaq -m5                                                     |   all |      480171822 |    57269799 |  8.38 |     0.954 |        1.23 |            1.15 | 1029.613 | 1035.063 |      0.47 |        0.46 | archive |         299.1 |           298.2 |       yes |

### appended

| tool                                     |     mode | files | original bytes | total bytes | vs zstd file by file |  pack s | unpack s | search s | tier | bit-exact |
| :--------------------------------------- | -------: | ----: | -------------: | ----------: | -------------------: | ------: | -------: | -------: | ---: | --------: |
| zstd -19 --long=31                       |      tar |   all |      480171822 |    57586944 |                 1.22 | 267.630 |    0.905 |    0.747 | read |       yes |
| zstd -19 --long=31                       | per-file |   all |      480171822 |    70527489 |                 1.00 | 182.072 |    3.617 |    4.892 | read |       yes |
| bench proto archive, zstd -19 per stream | appended |   all |      480171822 |    68532807 |                 1.03 | 276.654 |    2.118 |    1.124 | read |       yes |
| bench proto archive, zstd -9 per stream  | appended |   all |      480171822 |    72787430 |                 0.97 | 160.994 |    1.634 |    1.025 | read |       yes |

| tool                                     |     file | original bytes | fetch s | fetch peak MiB | bytes read | share of the archive |
| :--------------------------------------- | -------: | -------------: | ------: | -------------: | ---------: | -------------------: |
| bench proto archive, zstd -19 per stream | smallest |           1089 |   0.011 |            9.7 |     454045 |                0.7 % |
| bench proto archive, zstd -19 per stream |   median |         409212 |   0.014 |           11.3 |     565548 |                0.8 % |
| bench proto archive, zstd -19 per stream |  largest |       11430161 |   0.099 |           60.0 |    4959489 |                7.2 % |
| bench proto archive, zstd -9 per stream  | smallest |           1089 |   0.010 |            9.6 |     458466 |                0.6 % |
| bench proto archive, zstd -9 per stream  |   median |         409212 |   0.013 |           11.2 |     575615 |                0.8 % |
| bench proto archive, zstd -9 per stream  |  largest |       11430161 |   0.089 |           60.6 |    5475598 |                7.5 % |

## Base64 images

| files   | images | image bytes |     bytes | image share |
| :------ | -----: | ----------: | --------: | ----------: |
| all     |      7 |     2332184 | 480171822 |       0.5 % |
| measure |      0 |           0 |  81562155 |       0.0 % |

Every tool was measured again on the files with every image emptied: its base64 characters left out, so `"data":"..."` became `"data":""`.

| files   | opaque base64 strings | opaque base64 bytes |     bytes | opaque base64 share |
| :------ | --------------------: | ------------------: | --------: | ------------------: |
| all     |                  1246 |             3785830 | 480171822 |               0.8 % |
| measure |                    63 |              101140 |  81562155 |               0.1 % |

The baseline was measured again on the files with every image and every opaque base64 string emptied, so `"signature":"..."` became `"signature":""`.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output | total bytes without images or opaque base64 | opaque base64 in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: | ------------------------------------------: | --------------------------: |
| zstd -19 --long=31 |      tar |   all |    57586944 |                   56005445 |                2.7 % |                                    53116800 |                       5.0 % |
| zstd -19 --long=31 | per-file |   all |    70527489 |                   68941754 |                2.2 % |                                    66048107 |                       4.1 % |

### tar with and without images

| tool                                                         | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                           |   all |    57586944 |       56005445 |  8.34 |                 8.53 |        1.00 |                       1.00 |                      yes |
| zstd -3 --long=31                                            |   all |    72490268 |       70862654 |  6.62 |                 6.74 |        0.79 |                       0.79 |                      yes |
| zstd -9 --long=31                                            |   all |    65203648 |       63614548 |  7.36 |                 7.51 |        0.88 |                       0.88 |                      yes |
| bsc -b1024 -e2                                               |   all |    52735856 |       51067722 |  9.11 |                 9.36 |        1.09 |                       1.10 |                      yes |
| bench proto, zstd -19 per stream                             |   all |    56012026 |       54552944 |  8.57 |                 8.76 |        1.03 |                       1.03 |                      yes |
| bench proto, zstd -3 per stream                              |   all |    68528075 |       66922536 |  7.01 |                 7.14 |        0.84 |                       0.84 |                      yes |
| bench proto, zstd -9 per stream                              |   all |    62132265 |       60570448 |  7.73 |                 7.89 |        0.93 |                       0.92 |                      yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |    54637374 |       53178378 |  8.79 |                 8.99 |        1.05 |                       1.05 |                      yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |    60454048 |       58893001 |  7.94 |                 8.11 |        0.95 |                       0.95 |                      yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |    53622312 |       52120624 |  8.95 |                 9.17 |        1.07 |                       1.07 |                      yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |    52073241 |       50571753 |  9.22 |                 9.45 |        1.11 |                       1.11 |                      yes |
| xz -9e                                                       |   all |    54631888 |       53082124 |  8.79 |                 9.00 |        1.05 |                       1.06 |                      yes |
| brotli -q 11 --large_window=30                               |   all |    53772451 |       52215356 |  8.93 |                 9.15 |        1.07 |                       1.07 |                      yes |
| bench proto deltas, zstd -19 per stream                      |   all |    55869612 |       54410660 |  8.59 |                 8.78 |        1.03 |                       1.03 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |   all |    53458152 |       51998656 |  8.98 |                 9.19 |        1.08 |                       1.08 |                      yes |
| bench proto cm, context mixing per kind of stream            |   all |    46788877 |       45345846 | 10.26 |                10.54 |        1.23 |                       1.24 |                      yes |
| zpaq -m5                                                     |   all |    45249275 |       43736131 | 10.61 |                10.93 |        1.27 |                       1.28 |                      yes |

### per-file with and without images

| tool                                                         | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                           |   all |    70527489 |       68941754 |  6.81 |                 6.93 |        1.00 |                       1.00 |                      yes |
| zstd -3 --long=31                                            |   all |    82532575 |       80889555 |  5.82 |                 5.91 |        0.85 |                       0.85 |                      yes |
| zstd -9 --long=31                                            |   all |    75729717 |       74136407 |  6.34 |                 6.45 |        0.93 |                       0.93 |                      yes |
| bsc -b1024 -e2                                               |   all |    66021498 |       64432896 |  7.27 |                 7.42 |        1.07 |                       1.07 |                      yes |
| bench proto, zstd -19 per stream                             |   all |    71328977 |       69861048 |  6.73 |                 6.84 |        0.99 |                       0.99 |                      yes |
| bench proto, zstd -3 per stream                              |   all |    81679890 |       80069145 |  5.88 |                 5.97 |        0.86 |                       0.86 |                      yes |
| bench proto, zstd -9 per stream                              |   all |    75887809 |       74314947 |  6.33 |                 6.43 |        0.93 |                       0.93 |                      yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |    68646878 |       67178949 |  6.99 |                 7.11 |        1.03 |                       1.03 |                      yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |    72786335 |       71213473 |  6.60 |                 6.71 |        0.97 |                       0.97 |                      yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |    67720874 |       66307158 |  7.09 |                 7.21 |        1.04 |                       1.04 |                      yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |    65263812 |       63850096 |  7.36 |                 7.48 |        1.08 |                       1.08 |                      yes |
| xz -9e                                                       |   all |    67783984 |       66227336 |  7.08 |                 7.22 |        1.04 |                       1.04 |                      yes |
| brotli -q 11 --large_window=30                               |   all |    65848186 |       64283954 |  7.29 |                 7.43 |        1.07 |                       1.07 |                      yes |
| bench proto deltas, zstd -19 per stream                      |   all |    71319374 |       69851470 |  6.73 |                 6.84 |        0.99 |                       0.99 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |   all |    67568374 |       66102369 |  7.11 |                 7.23 |        1.04 |                       1.04 |                      yes |
| bench proto cm, context mixing per kind of stream            |   all |    56969458 |       55545401 |  8.43 |                 8.60 |        1.24 |                       1.24 |                      yes |
| zpaq -m5                                                     |   all |    57269799 |       55769801 |  8.38 |                 8.57 |        1.23 |                       1.24 |                      yes |

## Packed bytes per kind of stream

| tool                                                         |     mode | files |       skeleton |           values |             store |            codes |     fallback |           tar |          index |  line_numbers | packed bytes |
| :----------------------------------------------------------- | -------: | ----: | -------------: | ---------------: | ----------------: | ---------------: | -----------: | ------------: | -------------: | ------------: | -----------: |
| bench proto, zstd -19 per stream                             |      tar |   all | 184945 (0.3 %) |  4515379 (8.1 %) | 42571105 (76.0 %) | 8715397 (15.6 %) |    0 (0.0 %) | 15673 (0.0 %) |   9527 (0.0 %) |     0 (0.0 %) |     56012026 |
| bench proto, zstd -19 per stream                             | per-file |   all | 627994 (0.9 %) |  6590728 (9.2 %) | 54900541 (77.0 %) | 8767212 (12.3 %) |    0 (0.0 %) |  2217 (0.0 %) | 440285 (0.6 %) |     0 (0.0 %) |     71328977 |
| bench proto, zstd -3 per stream                              |      tar |   all | 296377 (0.4 %) |  5684737 (8.3 %) | 53790617 (78.5 %) | 8728339 (12.7 %) |    0 (0.0 %) | 17149 (0.0 %) |  10856 (0.0 %) |     0 (0.0 %) |     68528075 |
| bench proto, zstd -3 per stream                              | per-file |   all | 732275 (0.9 %) |  7310841 (9.0 %) | 64407015 (78.9 %) | 8770263 (10.7 %) |    0 (0.0 %) |  2217 (0.0 %) | 457279 (0.6 %) |     0 (0.0 %) |     81679890 |
| bench proto, zstd -9 per stream                              |      tar |   all | 244707 (0.4 %) |  5198165 (8.4 %) | 47935783 (77.2 %) | 8727477 (14.0 %) |    0 (0.0 %) | 16357 (0.0 %) |   9776 (0.0 %) |     0 (0.0 %) |     62132265 |
| bench proto, zstd -9 per stream                              | per-file |   all | 677453 (0.9 %) |  6989544 (9.2 %) | 59003998 (77.8 %) | 8769531 (11.6 %) |    0 (0.0 %) |  2217 (0.0 %) | 445066 (0.6 %) |     0 (0.0 %) |     75887809 |
| bench proto, zstd -19 per stream, line numbers out           |      tar |   all | 184945 (0.3 %) |  4515379 (8.3 %) | 41174612 (75.4 %) | 8715397 (16.0 %) |    0 (0.0 %) | 15673 (0.0 %) |   9527 (0.0 %) | 21841 (0.0 %) |     54637374 |
| bench proto, zstd -19 per stream, line numbers out           | per-file |   all | 627994 (0.9 %) |  6590728 (9.6 %) | 52166697 (76.0 %) | 8767212 (12.8 %) |    0 (0.0 %) |  2217 (0.0 %) | 440285 (0.6 %) | 51745 (0.1 %) |     68646878 |
| bench proto, zstd -9 per stream, line numbers out            |      tar |   all | 244707 (0.4 %) |  5198165 (8.6 %) | 46233329 (76.5 %) | 8727477 (14.4 %) |    0 (0.0 %) | 16357 (0.0 %) |   9776 (0.0 %) | 24237 (0.0 %) |     60454048 |
| bench proto, zstd -9 per stream, line numbers out            | per-file |   all | 677453 (0.9 %) |  6989544 (9.6 %) | 55845598 (76.7 %) | 8769531 (12.0 %) |    0 (0.0 %) |  2217 (0.0 %) | 445066 (0.6 %) | 56926 (0.1 %) |     72786335 |
| bench proto, zstd -9 per stream, store bsc                   |      tar |   all | 244707 (0.5 %) |  5198165 (9.7 %) | 39425832 (73.5 %) | 8727477 (16.3 %) |    0 (0.0 %) | 16357 (0.0 %) |   9774 (0.0 %) |     0 (0.0 %) |     53622312 |
| bench proto, zstd -9 per stream, store bsc                   | per-file |   all | 677453 (1.0 %) | 6989544 (10.3 %) | 50838541 (75.1 %) | 8769531 (12.9 %) |    0 (0.0 %) |  2217 (0.0 %) | 443588 (0.7 %) |     0 (0.0 %) |     67720874 |
| bench proto, zstd -9 per stream, line numbers out, store bsc |      tar |   all | 244707 (0.5 %) | 5198165 (10.0 %) | 37852518 (72.7 %) | 8727477 (16.8 %) |    0 (0.0 %) | 16357 (0.0 %) |   9780 (0.0 %) | 24237 (0.0 %) |     52073241 |
| bench proto, zstd -9 per stream, line numbers out, store bsc | per-file |   all | 677453 (1.0 %) | 6989544 (10.7 %) | 48320119 (74.0 %) | 8769531 (13.4 %) |    0 (0.0 %) |  2217 (0.0 %) | 448022 (0.7 %) | 56926 (0.1 %) |     65263812 |
| bench proto deltas, zstd -19 per stream                      |      tar |   all | 184945 (0.3 %) |  4515379 (8.1 %) | 42428691 (75.9 %) | 8715397 (15.6 %) |    0 (0.0 %) | 15673 (0.0 %) |   9527 (0.0 %) |     0 (0.0 %) |     55869612 |
| bench proto deltas, zstd -19 per stream                      | per-file |   all | 627994 (0.9 %) |  6590728 (9.2 %) | 54890938 (77.0 %) | 8767212 (12.3 %) |    0 (0.0 %) |  2217 (0.0 %) | 440285 (0.6 %) |     0 (0.0 %) |     71319374 |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |      tar |   all | 184945 (0.3 %) |  4265905 (8.0 %) | 40292973 (75.4 %) | 8691462 (16.3 %) |    0 (0.0 %) | 14336 (0.0 %) |   8531 (0.0 %) |     0 (0.0 %) |     53458152 |
| bench proto lz, best of zstd, LZMA2, brotli per stream       | per-file |   all | 606225 (0.9 %) |  6069005 (9.0 %) | 51753132 (76.6 %) | 8758631 (13.0 %) |    0 (0.0 %) |  2217 (0.0 %) | 379164 (0.6 %) |     0 (0.0 %) |     67568374 |
| bench proto cm, context mixing per kind of stream            |      tar |   all | 289472 (0.6 %) |  3045601 (6.5 %) | 37795294 (80.8 %) | 5637182 (12.0 %) |    2 (0.0 %) | 12525 (0.0 %) |   8801 (0.0 %) |     0 (0.0 %) |     46788877 |
| bench proto cm, context mixing per kind of stream            | per-file |   all | 540568 (0.9 %) |  3878089 (6.8 %) | 46540163 (81.7 %) |  5540131 (9.7 %) | 1478 (0.0 %) |  1478 (0.0 %) | 467551 (0.8 %) |     0 (0.0 %) |     56969458 |

## Search

| tool                                     |     mode | files | search s | search peak MiB | matches |
| :--------------------------------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31                       |      tar |   all |    0.747 |           463.0 |   58687 |
| zstd -19 --long=31                       | per-file |   all |    4.892 |            15.6 |   58687 |
| bench proto archive, zstd -19 per stream | appended |   all |    1.124 |            23.6 |   16149 |
| bench proto archive, zstd -9 per stream  | appended |   all |    1.025 |            24.1 |   16149 |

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
