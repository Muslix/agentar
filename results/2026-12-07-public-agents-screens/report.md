# bench report: public-agents-screens, 2026-12-07

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

Merged by `bench report --merge` from these runs, in this order; each tool and mode is from the first run that has it, so its times are those of that run's machine. Runs with the same number under **machine** ran on the same machine: the same CPU, logical cores and memory, the CPU and the memory known. `vs equally fast` and **tier** compare only runs of the same machine. `values.json` does not show whether a machine had other load while a run measured.

| run                                              |       date | machine |                            CPU | logical cores | memory GiB |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             runs taken |
| :----------------------------------------------- | ---------: | ------: | -----------------------------: | ------------: | ---------: | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------: |
| 2026-12-07-public-agents-screens-read-tar        | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                        zstd -19 --long=31 (tar), zstd -3 --long=31 (tar), zstd -9 --long=31 (tar), bsc -b1024 -e2 (tar), bench proto, zstd -19 per stream (tar), bench proto, zstd -3 per stream (tar), bench proto, zstd -9 per stream (tar), bench proto, zstd -19 per stream, line numbers out (tar), bench proto, zstd -9 per stream, line numbers out (tar), bench proto, zstd -9 per stream, store bsc (tar), bench proto, zstd -9 per stream, line numbers out, store bsc (tar) |
| 2026-12-07-public-agents-screens-read-per-file   | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 | zstd -19 --long=31 (per-file), zstd -3 --long=31 (per-file), zstd -9 --long=31 (per-file), bsc -b1024 -e2 (per-file), bench proto, zstd -19 per stream (per-file), bench proto, zstd -3 per stream (per-file), bench proto, zstd -9 per stream (per-file), bench proto, zstd -19 per stream, line numbers out (per-file), bench proto, zstd -9 per stream, line numbers out (per-file), bench proto, zstd -9 per stream, store bsc (per-file), bench proto, zstd -9 per stream, line numbers out, store bsc (per-file) |
| 2026-12-07-public-agents-screens-xz-tar          | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           xz -9e (tar) |
| 2026-12-07-public-agents-screens-xz-per-file     | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      xz -9e (per-file) |
| 2026-12-07-public-agents-screens-brotli-tar      | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   brotli -q 11 --large_window=30 (tar) |
| 2026-12-07-public-agents-screens-brotli-per-file | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                              brotli -q 11 --large_window=30 (per-file) |
| 2026-12-07-public-agents-screens-deltas-tar      | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                          bench proto deltas, zstd -19 per stream (tar) |
| 2026-12-07-public-agents-screens-deltas-per-file | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                     bench proto deltas, zstd -19 per stream (per-file) |
| 2026-12-07-public-agents-screens-lz-tar          | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                           bench proto lz, best of zstd, LZMA2, brotli per stream (tar) |
| 2026-12-07-public-agents-screens-lz-per-file     | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                      bench proto lz, best of zstd, LZMA2, brotli per stream (per-file) |
| 2026-12-07-public-agents-screens-cm-tar          | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                bench proto cm, context mixing per kind of stream (tar) |
| 2026-12-07-public-agents-screens-cm-per-file     | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                           bench proto cm, context mixing per kind of stream (per-file) |
| 2026-12-07-public-agents-screens-zpaq-tar        | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         zpaq -m5 (tar) |
| 2026-12-07-public-agents-screens-zpaq-per-file   | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    zpaq -m5 (per-file) |
| 2026-12-07-public-agents-screens-archive         | 2026-12-07 |       1 | Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                                                                                                                                                                                                                                                                                bench proto archive, zstd -19 per stream (appended), bench proto archive, zstd -9 per stream (appended) |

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
| all     |   137 | 603471354 |
| measure |    28 | 144387621 |
| train   |   109 | 459083733 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool                                                         | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |   pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -------: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                           |   all |      603471354 |   244002232 |  2.47 |     3.235 |        1.00 |            1.01 |  289.510 |    1.244 |      2.08 |      485.06 |    read |        1247.4 |           580.3 |       yes |
| zstd -3 --long=31                                            |   all |      603471354 |   253501665 |  2.38 |     3.361 |        0.96 |               - |    2.201 |    0.976 |    274.18 |      618.34 |    read |         646.2 |           580.2 |       yes |
| zstd -9 --long=31                                            |   all |      603471354 |   247389944 |  2.44 |     3.280 |        0.99 |            1.02 |    7.697 |    0.945 |     78.41 |      638.37 |    read |         728.1 |           579.9 |       yes |
| bsc -b1024 -e2                                               |   all |      603471354 |   256677048 |  2.35 |     3.403 |        0.95 |            0.96 |  102.363 |   80.704 |      5.90 |        7.48 | archive |        2290.1 |          2144.6 |       yes |
| bench proto, zstd -19 per stream                             |   all |      603471354 |   236719182 |  2.55 |     3.138 |        1.03 |            1.05 |  167.498 |    3.838 |      3.60 |      157.24 |    read |        3608.3 |          2516.6 |       yes |
| bench proto, zstd -3 per stream                              |   all |      603471354 |   250576559 |  2.41 |     3.322 |        0.97 |            0.99 |   11.928 |    3.852 |     50.59 |      156.67 |    read |        3623.9 |          2529.5 |       yes |
| bench proto, zstd -9 per stream                              |   all |      603471354 |   243773566 |  2.48 |     3.232 |        1.00 |            1.01 |   15.153 |    3.792 |     39.83 |      159.14 |    read |        3617.0 |          2523.0 |       yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |      603471354 |   236542063 |  2.55 |     3.136 |        1.03 |            1.05 |  173.635 |    3.823 |      3.48 |      157.87 |    read |        3315.3 |          2233.7 |       yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |      603471354 |   243554245 |  2.48 |     3.229 |        1.00 |            1.02 |   15.599 |    3.752 |     38.69 |      160.83 |    read |        3322.5 |          2240.1 |       yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |      603471354 |   239314089 |  2.52 |     3.172 |        1.02 |            1.03 |  152.385 |   80.409 |      3.96 |        7.51 | archive |        3612.6 |          2518.8 |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |      603471354 |   239132195 |  2.52 |     3.170 |        1.02 |            1.03 |  148.017 |   75.985 |      4.08 |        7.94 | archive |        3318.3 |          2236.2 |       yes |
| xz -9e                                                       |   all |      603471354 |   244135072 |  2.47 |     3.236 |        1.00 |            1.00 |  483.570 |   11.818 |      1.25 |       51.06 |    read |         674.5 |            65.9 |       yes |
| brotli -q 11 --large_window=30                               |   all |      603471354 |   239449259 |  2.52 |     3.174 |        1.02 |            1.02 | 1799.030 |    3.785 |      0.34 |      159.43 |    read |        4870.3 |          1017.2 |       yes |
| bench proto deltas, zstd -19 per stream                      |   all |      603471354 |   236673575 |  2.55 |     3.137 |        1.03 |            1.05 |  182.774 |    4.115 |      3.30 |      146.65 |    read |        3594.1 |          2522.7 |       yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |   all |      603471354 |   234842001 |  2.57 |     3.113 |        1.04 |            1.04 | 1603.405 |    6.449 |      0.38 |       93.58 |    read |        4954.0 |          2536.6 |       yes |
| bench proto cm, context mixing per kind of stream            |   all |      603471354 |   230937077 |  2.61 |     3.061 |        1.06 |            1.02 | 2438.000 | 1306.116 |      0.25 |        0.46 | archive |        3499.8 |          2539.7 |       yes |
| zpaq -m5                                                     |   all |      603471354 |   235289806 |  2.56 |     3.119 |        1.04 |            1.02 | 2010.789 | 2021.995 |      0.30 |        0.30 | archive |         951.3 |           844.4 |       yes |

### per-file

| tool                                                         | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |   pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -------: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                           |   all |      603471354 |   255801988 |  2.36 |     3.391 |        1.00 |            1.01 |  207.840 |    1.674 |      2.90 |      360.58 |    read |         261.9 |            71.5 |       yes |
| zstd -3 --long=31                                            |   all |      603471354 |   264988109 |  2.28 |     3.513 |        0.97 |               - |    2.752 |    1.429 |    219.27 |      422.23 |    read |          81.3 |            71.5 |       yes |
| zstd -9 --long=31                                            |   all |      603471354 |   258188851 |  2.34 |     3.423 |        0.99 |            1.03 |    8.607 |    1.459 |     70.12 |      413.75 |    read |         107.5 |            71.1 |       yes |
| bsc -b1024 -e2                                               |   all |      603471354 |   263259364 |  2.29 |     3.490 |        0.97 |            0.98 |   82.502 |   79.334 |      7.31 |        7.61 | archive |         333.8 |           333.8 |       yes |
| bench proto, zstd -19 per stream                             |   all |      603471354 |   249527622 |  2.42 |     3.308 |        1.03 |            1.03 |  119.748 |    4.049 |      5.04 |      149.04 |    read |         480.7 |           310.7 |       yes |
| bench proto, zstd -3 per stream                              |   all |      603471354 |   263286782 |  2.29 |     3.490 |        0.97 |            0.98 |   11.506 |    3.875 |     52.45 |      155.74 |    read |         466.3 |           310.8 |       yes |
| bench proto, zstd -9 per stream                              |   all |      603471354 |   256737629 |  2.35 |     3.403 |        1.00 |            1.01 |   15.087 |    3.903 |     40.00 |      154.62 |    read |         481.0 |           310.9 |       yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |      603471354 |   249358236 |  2.42 |     3.306 |        1.03 |            1.04 |  121.517 |    3.995 |      4.97 |      151.05 |    read |         419.1 |           260.1 |       yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |      603471354 |   256546046 |  2.35 |     3.401 |        1.00 |            1.01 |   15.286 |    3.721 |     39.48 |      162.17 |    read |         419.5 |           260.1 |       yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |      603471354 |   247075996 |  2.44 |     3.275 |        1.04 |            1.04 |  142.021 |   75.218 |      4.25 |        8.02 | archive |         466.1 |           310.4 |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |      603471354 |   246909115 |  2.44 |     3.273 |        1.04 |            1.05 |  142.728 |   73.288 |      4.23 |        8.23 | archive |         405.0 |           260.1 |       yes |
| xz -9e                                                       |   all |      603471354 |   255182832 |  2.36 |     3.383 |        1.00 |            1.00 |  296.574 |   11.622 |      2.03 |       51.93 |    read |         645.4 |            66.0 |       yes |
| brotli -q 11 --large_window=30                               |   all |      603471354 |   251312693 |  2.40 |     3.332 |        1.02 |            1.02 | 1079.822 |    4.067 |      0.56 |      148.39 |    read |         640.0 |           127.1 |       yes |
| bench proto deltas, zstd -19 per stream                      |   all |      603471354 |   249500536 |  2.42 |     3.308 |        1.03 |            1.03 |  126.853 |    4.030 |      4.76 |      149.75 |    read |         480.6 |           310.9 |       yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |   all |      603471354 |   247157363 |  2.44 |     3.276 |        1.03 |            1.03 |  958.924 |    7.430 |      0.63 |       81.22 |    read |        1025.7 |           347.8 |       yes |
| bench proto cm, context mixing per kind of stream            |   all |      603471354 |   241077081 |  2.50 |     3.196 |        1.06 |            1.02 | 2553.077 | 1291.863 |      0.24 |        0.47 | archive |         439.9 |           340.4 |       yes |
| zpaq -m5                                                     |   all |      603471354 |   245383388 |  2.46 |     3.253 |        1.04 |            1.02 | 1764.002 | 1793.044 |      0.34 |        0.34 | archive |         879.0 |           830.6 |       yes |

### appended

| tool                                     |     mode | files | original bytes | total bytes | vs zstd file by file |  pack s | unpack s | search s | tier | bit-exact |
| :--------------------------------------- | -------: | ----: | -------------: | ----------: | -------------------: | ------: | -------: | -------: | ---: | --------: |
| zstd -19 --long=31                       |      tar |   all |      603471354 |   244002232 |                 1.05 | 289.510 |    1.244 |    1.105 | read |       yes |
| zstd -19 --long=31                       | per-file |   all |      603471354 |   255801988 |                 1.00 | 207.840 |    1.674 |    2.193 | read |       yes |
| bench proto archive, zstd -19 per stream | appended |   all |      603471354 |   245348862 |                 1.04 | 234.868 |    2.472 |    1.538 | read |       yes |
| bench proto archive, zstd -9 per stream  | appended |   all |      603471354 |   252039191 |                 1.01 | 120.609 |    2.189 |    1.388 | read |       yes |

| tool                                     |     file | original bytes | fetch s | fetch peak MiB | bytes read | share of the archive |
| :--------------------------------------- | -------: | -------------: | ------: | -------------: | ---------: | -------------------: |
| bench proto archive, zstd -19 per stream | smallest |           1612 |   0.011 |            6.9 |     277926 |                0.1 % |
| bench proto archive, zstd -19 per stream |   median |        1499466 |   0.082 |           39.9 |    7081981 |                2.9 % |
| bench proto archive, zstd -19 per stream |  largest |       70241459 |   0.416 |          340.1 |   59938938 |               24.4 % |
| bench proto archive, zstd -9 per stream  | smallest |           1612 |   0.007 |            6.7 |     288301 |                0.1 % |
| bench proto archive, zstd -9 per stream  |   median |        1499466 |   0.067 |           40.1 |    7638619 |                3.0 % |
| bench proto archive, zstd -9 per stream  |  largest |       70241459 |   0.414 |          340.5 |   60121982 |               23.9 % |

## Base64 images

| files   | images | image bytes |     bytes | image share |
| :------ | -----: | ----------: | --------: | ----------: |
| all     |   1261 |   393849910 | 603471354 |      65.3 % |
| measure |    471 |   116156815 | 144387621 |      80.4 % |

Every tool was measured again on the files with every image emptied: its base64 characters left out, so `"data":"..."` became `"data":""`.

| files   | opaque base64 strings | opaque base64 bytes |     bytes | opaque base64 share |
| :------ | --------------------: | ------------------: | --------: | ------------------: |
| all     |                  7103 |            24051804 | 603471354 |               4.0 % |
| measure |                  1015 |             4115040 | 144387621 |               2.8 % |

The baseline was measured again on the files with every image and every opaque base64 string emptied, so `"signature":"..."` became `"signature":""`.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output | total bytes without images or opaque base64 | opaque base64 in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: | ------------------------------------------: | --------------------------: |
| zstd -19 --long=31 |      tar |   all |   244002232 |                   38372608 |               84.3 % |                                    20796583 |                       7.2 % |
| zstd -19 --long=31 | per-file |   all |   255801988 |                   45611482 |               82.2 % |                                    27971156 |                       6.9 % |

### tar with and without images

| tool                                                         | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                           |   all |   244002232 |       38372608 |  2.47 |                 5.46 |        1.00 |                       1.00 |                      yes |
| zstd -3 --long=31                                            |   all |   253501665 |       43477326 |  2.38 |                 4.82 |        0.96 |                       0.88 |                      yes |
| zstd -9 --long=31                                            |   all |   247389944 |       40782421 |  2.44 |                 5.14 |        0.99 |                       0.94 |                      yes |
| bsc -b1024 -e2                                               |   all |   256677048 |       37568530 |  2.35 |                 5.58 |        0.95 |                       1.02 |                      yes |
| bench proto, zstd -19 per stream                             |   all |   236719182 |       37694359 |  2.55 |                 5.56 |        1.03 |                       1.02 |                      yes |
| bench proto, zstd -3 per stream                              |   all |   250576559 |       41857417 |  2.41 |                 5.01 |        0.97 |                       0.92 |                      yes |
| bench proto, zstd -9 per stream                              |   all |   243773566 |       39672262 |  2.48 |                 5.28 |        1.00 |                       0.97 |                      yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |   236542063 |       37526284 |  2.55 |                 5.59 |        1.03 |                       1.02 |                      yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |   243554245 |       39449382 |  2.48 |                 5.31 |        1.00 |                       0.97 |                      yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |   239314089 |       37801831 |  2.52 |                 5.55 |        1.02 |                       1.02 |                      yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |   239132195 |       37620029 |  2.52 |                 5.57 |        1.02 |                       1.02 |                      yes |
| xz -9e                                                       |   all |   244135072 |       37295972 |  2.47 |                 5.62 |        1.00 |                       1.03 |                      yes |
| brotli -q 11 --large_window=30                               |   all |   239449259 |       36480109 |  2.52 |                 5.75 |        1.02 |                       1.05 |                      yes |
| bench proto deltas, zstd -19 per stream                      |   all |   236673575 |       37646894 |  2.55 |                 5.57 |        1.03 |                       1.02 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |   all |   234842001 |       36535916 |  2.57 |                 5.74 |        1.04 |                       1.05 |                      yes |
| bench proto cm, context mixing per kind of stream            |   all |   230937077 |       35186858 |  2.61 |                 5.96 |        1.06 |                       1.09 |                      yes |
| zpaq -m5                                                     |   all |   235289806 |       34816261 |  2.56 |                 6.02 |        1.04 |                       1.10 |                      yes |

### per-file with and without images

| tool                                                         | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                           |   all |   255801988 |       45611482 |  2.36 |                 4.60 |        1.00 |                       1.00 |                      yes |
| zstd -3 --long=31                                            |   all |   264988109 |       49992810 |  2.28 |                 4.19 |        0.97 |                       0.91 |                      yes |
| zstd -9 --long=31                                            |   all |   258188851 |       47235160 |  2.34 |                 4.44 |        0.99 |                       0.97 |                      yes |
| bsc -b1024 -e2                                               |   all |   263259364 |       45359124 |  2.29 |                 4.62 |        0.97 |                       1.01 |                      yes |
| bench proto, zstd -19 per stream                             |   all |   249527622 |       45884038 |  2.42 |                 4.57 |        1.03 |                       0.99 |                      yes |
| bench proto, zstd -3 per stream                              |   all |   263286782 |       49689616 |  2.29 |                 4.22 |        0.97 |                       0.92 |                      yes |
| bench proto, zstd -9 per stream                              |   all |   256737629 |       47602650 |  2.35 |                 4.40 |        1.00 |                       0.96 |                      yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |   249358236 |       45714723 |  2.42 |                 4.59 |        1.03 |                       1.00 |                      yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |   256546046 |       47410430 |  2.35 |                 4.42 |        1.00 |                       0.96 |                      yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |   247075996 |       45516108 |  2.44 |                 4.61 |        1.04 |                       1.00 |                      yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |   246909115 |       45349123 |  2.44 |                 4.62 |        1.04 |                       1.01 |                      yes |
| xz -9e                                                       |   all |   255182832 |       44462764 |  2.36 |                 4.71 |        1.00 |                       1.03 |                      yes |
| brotli -q 11 --large_window=30                               |   all |   251312693 |       43203383 |  2.40 |                 4.85 |        1.02 |                       1.06 |                      yes |
| bench proto deltas, zstd -19 per stream                      |   all |   249500536 |       45857767 |  2.42 |                 4.57 |        1.03 |                       0.99 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |   all |   247157363 |       44188904 |  2.44 |                 4.74 |        1.03 |                       1.03 |                      yes |
| bench proto cm, context mixing per kind of stream            |   all |   241077081 |       40966034 |  2.50 |                 5.12 |        1.06 |                       1.11 |                      yes |
| zpaq -m5                                                     |   all |   245383388 |       40585231 |  2.46 |                 5.16 |        1.04 |                       1.12 |                      yes |

## Packed bytes per kind of stream

| tool                                                         |     mode | files |       skeleton |          values |              store |           codes |    fallback |          tar |          index | line_numbers | packed bytes |
| :----------------------------------------------------------- | -------: | ----: | -------------: | --------------: | -----------------: | --------------: | ----------: | -----------: | -------------: | -----------: | -----------: |
| bench proto, zstd -19 per stream                             |      tar |   all | 225618 (0.1 %) | 2265493 (1.0 %) | 232897102 (98.4 %) | 1191462 (0.5 %) |   0 (0.0 %) | 4554 (0.0 %) | 134953 (0.1 %) |    0 (0.0 %) |    236719182 |
| bench proto, zstd -19 per stream                             | per-file |   all | 402976 (0.2 %) | 3146067 (1.3 %) | 244402169 (97.9 %) | 1205595 (0.5 %) |   0 (0.0 %) |  411 (0.0 %) | 370404 (0.1 %) |    0 (0.0 %) |    249527622 |
| bench proto, zstd -3 per stream                              |      tar |   all | 268260 (0.1 %) | 2697073 (1.1 %) | 246262145 (98.3 %) | 1193443 (0.5 %) |   0 (0.0 %) | 4820 (0.0 %) | 150818 (0.1 %) |    0 (0.0 %) |    250576559 |
| bench proto, zstd -3 per stream                              | per-file |   all | 458026 (0.2 %) | 3419953 (1.3 %) | 257795718 (97.9 %) | 1206444 (0.5 %) |   0 (0.0 %) |  411 (0.0 %) | 406230 (0.2 %) |    0 (0.0 %) |    263286782 |
| bench proto, zstd -9 per stream                              |      tar |   all | 245559 (0.1 %) | 2492642 (1.0 %) | 239696147 (98.3 %) | 1193033 (0.5 %) |   0 (0.0 %) | 4943 (0.0 %) | 141242 (0.1 %) |    0 (0.0 %) |    243773566 |
| bench proto, zstd -9 per stream                              | per-file |   all | 429795 (0.2 %) | 3277579 (1.3 %) | 251440471 (97.9 %) | 1205944 (0.5 %) |   0 (0.0 %) |  411 (0.0 %) | 383429 (0.1 %) |    0 (0.0 %) |    256737629 |
| bench proto, zstd -19 per stream, line numbers out           |      tar |   all | 225618 (0.1 %) | 2265493 (1.0 %) | 232718192 (98.4 %) | 1191462 (0.5 %) |   0 (0.0 %) | 4554 (0.0 %) | 134953 (0.1 %) | 1791 (0.0 %) |    236542063 |
| bench proto, zstd -19 per stream, line numbers out           | per-file |   all | 402976 (0.2 %) | 3146067 (1.3 %) | 244227805 (97.9 %) | 1205595 (0.5 %) |   0 (0.0 %) |  411 (0.0 %) | 370404 (0.1 %) | 4978 (0.0 %) |    249358236 |
| bench proto, zstd -9 per stream, line numbers out            |      tar |   all | 245559 (0.1 %) | 2492642 (1.0 %) | 239474938 (98.3 %) | 1193033 (0.5 %) |   0 (0.0 %) | 4943 (0.0 %) | 141242 (0.1 %) | 1888 (0.0 %) |    243554245 |
| bench proto, zstd -9 per stream, line numbers out            | per-file |   all | 429795 (0.2 %) | 3277579 (1.3 %) | 251243699 (97.9 %) | 1205944 (0.5 %) |   0 (0.0 %) |  411 (0.0 %) | 383429 (0.1 %) | 5189 (0.0 %) |    256546046 |
| bench proto, zstd -9 per stream, store bsc                   |      tar |   all | 245559 (0.1 %) | 2492642 (1.0 %) | 235236672 (98.3 %) | 1193033 (0.5 %) |   0 (0.0 %) | 4943 (0.0 %) | 141240 (0.1 %) |    0 (0.0 %) |    239314089 |
| bench proto, zstd -9 per stream, store bsc                   | per-file |   all | 429795 (0.2 %) | 3277579 (1.3 %) | 241779112 (97.9 %) | 1205944 (0.5 %) |   0 (0.0 %) |  411 (0.0 %) | 383155 (0.2 %) |    0 (0.0 %) |    247075996 |
| bench proto, zstd -9 per stream, line numbers out, store bsc |      tar |   all | 245559 (0.1 %) | 2492642 (1.0 %) | 235052884 (98.3 %) | 1193033 (0.5 %) |   0 (0.0 %) | 4943 (0.0 %) | 141246 (0.1 %) | 1888 (0.0 %) |    239132195 |
| bench proto, zstd -9 per stream, line numbers out, store bsc | per-file |   all | 429795 (0.2 %) | 3277579 (1.3 %) | 241606220 (97.9 %) | 1205944 (0.5 %) |   0 (0.0 %) |  411 (0.0 %) | 383977 (0.2 %) | 5189 (0.0 %) |    246909115 |
| bench proto deltas, zstd -19 per stream                      |      tar |   all | 225618 (0.1 %) | 2265493 (1.0 %) | 232851495 (98.4 %) | 1191462 (0.5 %) |   0 (0.0 %) | 4554 (0.0 %) | 134953 (0.1 %) |    0 (0.0 %) |    236673575 |
| bench proto deltas, zstd -19 per stream                      | per-file |   all | 402976 (0.2 %) | 3146067 (1.3 %) | 244375083 (97.9 %) | 1205595 (0.5 %) |   0 (0.0 %) |  411 (0.0 %) | 370404 (0.1 %) |    0 (0.0 %) |    249500536 |
| bench proto lz, best of zstd, LZMA2, brotli per stream       |      tar |   all | 222562 (0.1 %) | 2109313 (0.9 %) | 231190487 (98.4 %) | 1184540 (0.5 %) |   0 (0.0 %) | 4353 (0.0 %) | 130746 (0.1 %) |    0 (0.0 %) |    234842001 |
| bench proto lz, best of zstd, LZMA2, brotli per stream       | per-file |   all | 388451 (0.2 %) | 2896547 (1.2 %) | 242334317 (98.0 %) | 1201540 (0.5 %) |   0 (0.0 %) |  411 (0.0 %) | 336097 (0.1 %) |    0 (0.0 %) |    247157363 |
| bench proto cm, context mixing per kind of stream            |      tar |   all | 250460 (0.1 %) | 1220686 (0.5 %) | 228572200 (99.0 %) |  755240 (0.3 %) |   2 (0.0 %) | 4101 (0.0 %) | 134388 (0.1 %) |    0 (0.0 %) |    230937077 |
| bench proto cm, context mixing per kind of stream            | per-file |   all | 381621 (0.2 %) | 1491957 (0.6 %) | 238078753 (98.8 %) |  757382 (0.3 %) | 274 (0.0 %) |  274 (0.0 %) | 366820 (0.2 %) |    0 (0.0 %) |    241077081 |

## Search

| tool                                     |     mode | files | search s | search peak MiB | matches |
| :--------------------------------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31                       |      tar |   all |    1.105 |           580.3 |    7364 |
| zstd -19 --long=31                       | per-file |   all |    2.193 |            71.6 |    7364 |
| bench proto archive, zstd -19 per stream | appended |   all |    1.538 |           234.9 |    4149 |
| bench proto archive, zstd -9 per stream  | appended |   all |    1.388 |           237.2 |    4149 |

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
