# bench report: public-agents-screens, 2026-12-06

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

Merged by `bench report --merge` from these runs, in this order; each tool and mode is from the first run that has it, so its times are those of that run's machine. Runs with the same number under **machine** ran on the same machine: the same CPU, logical cores and memory, the CPU and the memory known. `vs equally fast` and **tier** compare only runs of the same machine. `values.json` does not show whether a machine had other load while a run measured.

| run                                              |       date | machine |                                 CPU | logical cores | memory GiB |                                                                                                                                                                                                runs taken |
| :----------------------------------------------- | ---------: | ------: | ----------------------------------: | ------------: | ---------: | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------: |
| 2026-12-06-public-agents-screens-tar             | 2026-12-06 |       1 | 12th Gen Intel(R) Core(TM) i3-12100 |             4 |       31.2 |                                                                                                         zstd -19 --long=31 (tar), zli --profile serial -l 9 (tar), bench proto, zstd -19 per stream (tar) |
| 2026-12-06-public-agents-screens-per-file        | 2026-12-06 |       1 | 12th Gen Intel(R) Core(TM) i3-12100 |             4 |       31.2 |                                                                                          zstd -19 --long=31 (per-file), zli --profile serial -l 9 (per-file), bench proto, zstd -19 per stream (per-file) |
| 2026-12-06-public-agents-screens-deltas-tar      | 2026-12-06 |       1 | 12th Gen Intel(R) Core(TM) i3-12100 |             4 |       31.2 |                                                                                                                                                             bench proto deltas, zstd -19 per stream (tar) |
| 2026-12-06-public-agents-screens-deltas-per-file | 2026-12-06 |       1 | 12th Gen Intel(R) Core(TM) i3-12100 |             4 |       31.2 |                                                                                                                                                        bench proto deltas, zstd -19 per stream (per-file) |
| 2026-12-06-public-agents-screens-clp-s           | 2026-12-06 |       2 |      Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 | clp-s --compression-level 19 (per-file), zstd -19 --long=31 (measure split) (tar), zstd -19 --long=31 (measure split) (per-file), zli --profile lz (trained) (tar), zli --profile lz (trained) (per-file) |
| 2026-12-06-public-agents-screens-lz-tar          | 2026-12-06 |       2 |      Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                              bench proto lz, best of zstd, LZMA2, brotli per stream (tar) |
| 2026-12-06-public-agents-screens-lz-per-file     | 2026-12-06 |       2 |      Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                         bench proto lz, best of zstd, LZMA2, brotli per stream (per-file) |
| 2026-12-06-public-agents-screens-cm-tar          | 2026-12-06 |       2 |      Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                                   bench proto cm, context mixing per kind of stream (tar) |
| 2026-12-06-public-agents-screens-cm-per-file     | 2026-12-06 |       2 |      Intel(R) Core(TM) Ultra 9 285K |            24 |       44.1 |                                                                                                                                              bench proto cm, context mixing per kind of stream (per-file) |

## Tools

| tool                                                   |                            version | threads |   files |         modes |  bit-exact |
| :----------------------------------------------------- | ---------------------------------: | ------: | ------: | ------------: | ---------: |
| zstd -19 --long=31                                     |                              1.6.0 |       1 |     all | tar, per-file |        yes |
| zli --profile serial -l 9                              | Demo CLI for OpenZL. Version 0.3.0 |       1 |     all | tar, per-file |        yes |
| bench proto, zstd -19 per stream                       |                        bench 0.0.0 |       1 |     all | tar, per-file |        yes |
| bench proto deltas, zstd -19 per stream                |                        bench 0.0.0 |       1 |     all | tar, per-file |        yes |
| clp-s --compression-level 19                           |                           0.14.1-1 |       1 |     all |      per-file | json-equal |
| zstd -19 --long=31 (measure split)                     |                              1.6.0 |       1 | measure | tar, per-file |        yes |
| zli --profile lz (trained)                             | Demo CLI for OpenZL. Version 0.3.0 |       1 | measure | tar, per-file |        yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream |                        bench 0.0.0 |       1 |     all | tar, per-file |        yes |
| bench proto cm, context mixing per kind of stream      |                        bench 0.0.0 |       1 |     all | tar, per-file |        yes |

## Test set

| files   | count |     bytes |
| :------ | ----: | --------: |
| all     |   137 | 603471354 |
| measure |    28 | 144387621 |
| train   |   109 | 459083733 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all), `zstd -19 --long=31 (measure split)` (files: measure).

### tar

| tool                                                   |   files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |   pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------------- | ------: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -------: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                     |     all |      603471354 |   244002232 |  2.47 |     3.235 |        1.00 |            1.09 |  180.350 |    0.777 |      3.35 |      776.97 | read |        1252.2 |           579.7 |       yes |
| zli --profile serial -l 9                              |     all |      603471354 |   266196885 |  2.27 |     3.529 |        0.92 |               - |    6.908 |    2.077 |     87.36 |      290.51 | read |        1203.4 |           870.0 |       yes |
| bench proto, zstd -19 per stream                       |     all |      603471354 |   236719182 |  2.55 |     3.138 |        1.03 |            1.12 |   98.949 |    3.059 |      6.10 |      197.25 | read |        3123.5 |          2515.5 |       yes |
| bench proto deltas, zstd -19 per stream                |     all |      603471354 |   236673575 |  2.55 |     3.137 |        1.03 |            1.12 |  103.811 |    2.950 |      5.81 |      204.56 | read |        3165.6 |          2522.4 |       yes |
| zstd -19 --long=31 (measure split)                     | measure |      144387621 |    65331069 |  2.21 |     3.620 |        1.00 |            1.03 |   39.917 |    0.168 |      3.62 |      859.95 | read |         408.9 |           141.9 |       yes |
| zli --profile lz (trained)                             | measure |      144387621 |    67595747 |  2.14 |     3.745 |        0.97 |               - |    2.703 |    0.432 |     53.43 |      334.27 | read |         387.3 |           242.1 |       yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream |     all |      603471354 |   234842001 |  2.57 |     3.113 |        1.04 |               - |  970.264 |    4.042 |      0.62 |      149.30 |    - |        4954.0 |          2535.4 |       yes |
| bench proto cm, context mixing per kind of stream      |     all |      603471354 |   230937077 |  2.61 |     3.061 |        1.06 |               - | 1439.885 |  729.856 |      0.42 |        0.83 |    - |        3502.0 |          2540.3 |       yes |

### per-file

| tool                                                   |   files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |   pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB |  bit-exact |
| :----------------------------------------------------- | ------: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -------: | -------: | --------: | ----------: | ---: | ------------: | --------------: | ---------: |
| zstd -19 --long=31                                     |     all |      603471354 |   255801988 |  2.36 |     3.391 |        1.00 |            1.05 |  128.501 |    1.170 |      4.70 |      516.00 | read |         262.1 |            71.0 |        yes |
| zli --profile serial -l 9                              |     all |      603471354 |   267337886 |  2.26 |     3.544 |        0.96 |               - |    7.743 |    2.109 |     77.94 |      286.09 | read |         188.2 |           156.0 |        yes |
| bench proto, zstd -19 per stream                       |     all |      603471354 |   249527622 |  2.42 |     3.308 |        1.03 |            1.07 |   76.761 |    3.041 |      7.86 |      198.46 | read |         416.2 |           310.0 |        yes |
| bench proto deltas, zstd -19 per stream                |     all |      603471354 |   249500536 |  2.42 |     3.308 |        1.03 |            1.07 |   81.266 |    3.002 |      7.43 |      201.04 | read |         417.2 |           310.1 |        yes |
| clp-s --compression-level 19                           |     all |      603471354 |   284669900 |  2.12 |     3.774 |        0.90 |               - |  202.245 |    3.893 |      2.98 |      155.00 |    - |         618.2 |           193.0 | json-equal |
| zstd -19 --long=31 (measure split)                     | measure |      144387621 |    66027119 |  2.19 |     3.658 |        1.00 |            1.02 |   27.433 |    0.275 |      5.26 |      524.49 | read |         143.7 |            34.1 |        yes |
| zli --profile lz (trained)                             | measure |      144387621 |    67317761 |  2.14 |     3.730 |        0.98 |               - |    2.930 |    0.504 |     49.28 |      286.42 | read |         155.4 |            84.0 |        yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream |     all |      603471354 |   247157363 |  2.44 |     3.276 |        1.03 |            1.15 |  584.116 |    5.424 |      1.03 |      111.25 |    - |        1025.9 |           347.7 |        yes |
| bench proto cm, context mixing per kind of stream      |     all |      603471354 |   241077081 |  2.50 |     3.196 |        1.06 |            1.18 | 1547.698 |  779.793 |      0.39 |        0.77 |    - |         440.4 |           339.3 |        yes |

## Base64 images

| files   | images | image bytes |     bytes | image share |
| :------ | -----: | ----------: | --------: | ----------: |
| all     |   1261 |   393849910 | 603471354 |      65.3 % |
| measure |    471 |   116156815 | 144387621 |      80.4 % |

Every tool was measured again on the files with every image emptied: its base64 characters left out, so `"data":"..."` became `"data":""`.

| baseline                           |     mode |   files | total bytes | total bytes without images | images in the output |
| :--------------------------------- | -------: | ------: | ----------: | -------------------------: | -------------------: |
| zstd -19 --long=31                 |      tar |     all |   244002232 |                   38372608 |               84.3 % |
| zstd -19 --long=31 (measure split) |      tar | measure |    65331069 |                    6037122 |               90.8 % |
| zstd -19 --long=31                 | per-file |     all |   255801988 |                   45611482 |               82.2 % |
| zstd -19 --long=31 (measure split) | per-file | measure |    66027119 |                    6682158 |               89.9 % |

### tar with and without images

| tool                                                   |   files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------------------------------- | ------: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                     |     all |   244002232 |       38372608 |  2.47 |                 5.46 |        1.00 |                       1.00 |                      yes |
| zli --profile serial -l 9                              |     all |   266196885 |       45698233 |  2.27 |                 4.59 |        0.92 |                       0.84 |                      yes |
| bench proto, zstd -19 per stream                       |     all |   236719182 |       37694359 |  2.55 |                 5.56 |        1.03 |                       1.02 |                      yes |
| bench proto deltas, zstd -19 per stream                |     all |   236673575 |       37646894 |  2.55 |                 5.57 |        1.03 |                       1.02 |                      yes |
| zstd -19 --long=31 (measure split)                     | measure |    65331069 |        6037122 |  2.21 |                 4.68 |        1.00 |                       1.00 |                      yes |
| zli --profile lz (trained)                             | measure |    67595747 |        6798667 |  2.14 |                 4.15 |        0.97 |                       0.89 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream |     all |   234842001 |       36535916 |  2.57 |                 5.74 |        1.04 |                       1.05 |                      yes |
| bench proto cm, context mixing per kind of stream      |     all |   230937077 |       35186858 |  2.61 |                 5.96 |        1.06 |                       1.09 |                      yes |

### per-file with and without images

| tool                                                   |   files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------------------------------- | ------: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                     |     all |   255801988 |       45611482 |  2.36 |                 4.60 |        1.00 |                       1.00 |                      yes |
| zli --profile serial -l 9                              |     all |   267337886 |       48777295 |  2.26 |                 4.30 |        0.96 |                       0.94 |                      yes |
| bench proto, zstd -19 per stream                       |     all |   249527622 |       45884038 |  2.42 |                 4.57 |        1.03 |                       0.99 |                      yes |
| bench proto deltas, zstd -19 per stream                |     all |   249500536 |       45857767 |  2.42 |                 4.57 |        1.03 |                       0.99 |                      yes |
| clp-s --compression-level 19                           |     all |   284669900 |       52162239 |  2.12 |                 4.02 |        0.90 |                       0.87 |               json-equal |
| zstd -19 --long=31 (measure split)                     | measure |    66027119 |        6682158 |  2.19 |                 4.22 |        1.00 |                       1.00 |                      yes |
| zli --profile lz (trained)                             | measure |    67317761 |        7115670 |  2.14 |                 3.97 |        0.98 |                       0.94 |                      yes |
| bench proto lz, best of zstd, LZMA2, brotli per stream |     all |   247157363 |       44188904 |  2.44 |                 4.74 |        1.03 |                       1.03 |                      yes |
| bench proto cm, context mixing per kind of stream      |     all |   241077081 |       40966034 |  2.50 |                 5.12 |        1.06 |                       1.11 |                      yes |

## Packed bytes per kind of stream

| tool                                                   |     mode | files |       skeleton |          values |              store |           codes |    fallback |          tar |          index | packed bytes |
| :----------------------------------------------------- | -------: | ----: | -------------: | --------------: | -----------------: | --------------: | ----------: | -----------: | -------------: | -----------: |
| bench proto, zstd -19 per stream                       |      tar |   all | 225618 (0.1 %) | 2265493 (1.0 %) | 232897102 (98.4 %) | 1191462 (0.5 %) |   0 (0.0 %) | 4554 (0.0 %) | 134953 (0.1 %) |    236719182 |
| bench proto, zstd -19 per stream                       | per-file |   all | 402976 (0.2 %) | 3146067 (1.3 %) | 244402169 (97.9 %) | 1205595 (0.5 %) |   0 (0.0 %) |  411 (0.0 %) | 370404 (0.1 %) |    249527622 |
| bench proto deltas, zstd -19 per stream                |      tar |   all | 225618 (0.1 %) | 2265493 (1.0 %) | 232851495 (98.4 %) | 1191462 (0.5 %) |   0 (0.0 %) | 4554 (0.0 %) | 134953 (0.1 %) |    236673575 |
| bench proto deltas, zstd -19 per stream                | per-file |   all | 402976 (0.2 %) | 3146067 (1.3 %) | 244375083 (97.9 %) | 1205595 (0.5 %) |   0 (0.0 %) |  411 (0.0 %) | 370404 (0.1 %) |    249500536 |
| bench proto lz, best of zstd, LZMA2, brotli per stream |      tar |   all | 222562 (0.1 %) | 2109313 (0.9 %) | 231190487 (98.4 %) | 1184540 (0.5 %) |   0 (0.0 %) | 4353 (0.0 %) | 130746 (0.1 %) |    234842001 |
| bench proto lz, best of zstd, LZMA2, brotli per stream | per-file |   all | 388451 (0.2 %) | 2896547 (1.2 %) | 242334317 (98.0 %) | 1201540 (0.5 %) |   0 (0.0 %) |  411 (0.0 %) | 336097 (0.1 %) |    247157363 |
| bench proto cm, context mixing per kind of stream      |      tar |   all | 250460 (0.1 %) | 1220686 (0.5 %) | 228572200 (99.0 %) |  755240 (0.3 %) |   2 (0.0 %) | 4101 (0.0 %) | 134388 (0.1 %) |    230937077 |
| bench proto cm, context mixing per kind of stream      | per-file |   all | 381621 (0.2 %) | 1491957 (0.6 %) | 238078753 (98.8 %) |  757382 (0.3 %) | 274 (0.0 %) |  274 (0.0 %) | 366820 (0.2 %) |    241077081 |

## Training

| tool                       | train s | train peak MiB | dictionary bytes |
| :------------------------- | ------: | -------------: | ---------------: |
| zli --profile lz (trained) | 340.812 |          573.7 |                0 |

## Search

| tool                         |     mode | files | search s | search peak MiB | matches |
| :--------------------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31           |      tar |   all |    0.866 |           580.4 |    7364 |
| zstd -19 --long=31           | per-file |   all |    1.414 |            71.5 |    7364 |
| clp-s --compression-level 19 | per-file |   all |    3.733 |           195.4 |    4149 |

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
