# bench report: public-agents-subset-claude-code-mimo, 2026-12-07

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   6 |
| memory GiB    |                                31.2 |

## Tools

| tool                                               |                                                                 version | threads | files |         modes | bit-exact |
| :------------------------------------------------- | ----------------------------------------------------------------------: | ------: | ----: | ------------: | --------: |
| zstd -19 --long=31                                 |                                                                   1.6.0 |       1 |   all | tar, per-file |       yes |
| zstd -3 --long=31                                  |                                                                   1.6.0 |       1 |   all | tar, per-file |       yes |
| zstd -9 --long=31                                  |                                                                   1.6.0 |       1 |   all | tar, per-file |       yes |
| bsc -b1024 -e2                                     | This is bsc, Block Sorting Compressor. Version 3.4.1, 18 November 2026. |       1 |   all | tar, per-file |       yes |
| bench proto, zstd -19 per stream                   |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |
| bench proto, zstd -3 per stream                    |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |
| bench proto, zstd -9 per stream                    |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |
| bench proto, zstd -19 per stream, line numbers out |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |
| bench proto, zstd -9 per stream, line numbers out  |                                                             bench 0.0.0 |       1 |   all | tar, per-file |       yes |

## Test set

| files   | count |    bytes |
| :------ | ----: | -------: |
| all     |   498 | 17959748 |
| measure |   100 |  3564242 |
| train   |   398 | 14395506 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool                                               | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                 |   all |       17959748 |     1510319 | 11.89 |     0.673 |        1.00 |            0.92 |  4.357 |    0.018 |      4.12 |     1020.09 |    read |         118.2 |            21.2 |       yes |
| zstd -3 --long=31                                  |   all |       17959748 |     2042165 |  8.79 |     0.910 |        0.74 |               - |  0.081 |    0.018 |    221.91 |      983.97 |    read |          22.8 |            21.3 |       yes |
| zstd -9 --long=31                                  |   all |       17959748 |     1787991 | 10.04 |     0.796 |        0.84 |            1.14 |  0.216 |    0.020 |     83.00 |      889.80 |    read |          35.0 |            21.4 |       yes |
| bsc -b1024 -e2                                     |   all |       17959748 |     1383114 | 12.99 |     0.616 |        1.09 |            1.29 |  0.434 |    0.365 |     41.41 |       49.27 | archive |          54.2 |            46.6 |       yes |
| bench proto, zstd -19 per stream                   |   all |       17959748 |     1513747 | 11.86 |     0.674 |        1.00 |            0.91 |  3.225 |    0.091 |      5.57 |      196.86 |    read |         144.6 |            74.8 |       yes |
| bench proto, zstd -3 per stream                    |   all |       17959748 |     1905006 |  9.43 |     0.849 |        0.79 |            0.94 |  0.322 |    0.109 |     55.71 |      164.83 |    read |         117.5 |            75.1 |       yes |
| bench proto, zstd -9 per stream                    |   all |       17959748 |     1701125 | 10.56 |     0.758 |        0.89 |            0.81 |  0.465 |    0.090 |     38.66 |      199.45 |    read |         117.1 |            75.0 |       yes |
| bench proto, zstd -19 per stream, line numbers out |   all |       17959748 |     1374884 | 13.06 |     0.612 |        1.10 |            1.01 |  3.215 |    0.114 |      5.59 |      157.15 |    read |         144.2 |            75.4 |       yes |
| bench proto, zstd -9 per stream, line numbers out  |   all |       17959748 |     1538722 | 11.67 |     0.685 |        0.98 |            0.90 |  0.488 |    0.097 |     36.77 |      185.74 |    read |         118.0 |            75.8 |       yes |

### per-file

| tool                                               | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                 |   all |       17959748 |     2967608 |  6.05 |     1.322 |        1.00 |            1.02 |  5.047 |    0.822 |      3.56 |       21.86 | read |          20.1 |             2.9 |       yes |
| zstd -3 --long=31                                  |   all |       17959748 |     3294098 |  5.45 |     1.467 |        0.90 |               - |  0.756 |    0.716 |     23.77 |       25.07 | read |           3.8 |             2.8 |       yes |
| zstd -9 --long=31                                  |   all |       17959748 |     3090940 |  5.81 |     1.377 |        0.96 |            1.07 |  1.730 |    1.049 |     10.38 |       17.13 | read |          13.3 |             2.8 |       yes |
| bsc -b1024 -e2                                     |   all |       17959748 |     3028710 |  5.93 |     1.349 |        0.98 |            1.02 |  1.924 |    1.778 |      9.34 |       10.10 | read |           4.2 |             3.9 |       yes |
| bench proto, zstd -19 per stream                   |   all |       17959748 |     3903590 |  4.60 |     1.739 |        0.76 |            0.78 |  4.417 |    0.947 |      4.07 |       18.96 | read |          10.9 |             6.2 |       yes |
| bench proto, zstd -3 per stream                    |   all |       17959748 |     4173776 |  4.30 |     1.859 |        0.71 |            0.79 |  1.579 |    1.101 |     11.37 |       16.32 | read |           7.2 |             5.9 |       yes |
| bench proto, zstd -9 per stream                    |   all |       17959748 |     3985870 |  4.51 |     1.775 |        0.74 |            0.78 |  1.791 |    1.095 |     10.03 |       16.39 | read |           8.4 |             6.1 |       yes |
| bench proto, zstd -19 per stream, line numbers out |   all |       17959748 |     3747070 |  4.79 |     1.669 |        0.79 |            0.81 |  4.773 |    1.072 |      3.76 |       16.75 | read |          10.8 |             6.0 |       yes |
| bench proto, zstd -9 per stream, line numbers out  |   all |       17959748 |     3818527 |  4.70 |     1.701 |        0.78 |            0.81 |  1.755 |    1.051 |     10.23 |       17.09 | read |           8.6 |             6.0 |       yes |

## Base64 images

| files   | images | image bytes |    bytes | image share |
| :------ | -----: | ----------: | -------: | ----------: |
| all     |      0 |           0 | 17959748 |       0.0 % |
| measure |      0 |           0 |  3564242 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| files   | opaque base64 strings | opaque base64 bytes |    bytes | opaque base64 share |
| :------ | --------------------: | ------------------: | -------: | ------------------: |
| all     |                     0 |                   0 | 17959748 |               0.0 % |
| measure |                     0 |                   0 |  3564242 |               0.0 % |

The files hold no opaque base64, so without images or opaque base64 they are the files without images: opaque base64 is none of the output.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output | total bytes without images or opaque base64 | opaque base64 in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: | ------------------------------------------: | --------------------------: |
| zstd -19 --long=31 |      tar |   all |     1510319 |                    1510319 |                0.0 % |                                     1510319 |                       0.0 % |
| zstd -19 --long=31 | per-file |   all |     2967608 |                    2967608 |                0.0 % |                                     2967608 |                       0.0 % |

### tar with and without images

| tool                                               | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                 |   all |     1510319 |        1510319 | 11.89 |                11.89 |        1.00 |                       1.00 |                      yes |
| zstd -3 --long=31                                  |   all |     2042165 |        2042165 |  8.79 |                 8.79 |        0.74 |                       0.74 |                      yes |
| zstd -9 --long=31                                  |   all |     1787991 |        1787991 | 10.04 |                10.04 |        0.84 |                       0.84 |                      yes |
| bsc -b1024 -e2                                     |   all |     1383114 |        1383114 | 12.99 |                12.99 |        1.09 |                       1.09 |                      yes |
| bench proto, zstd -19 per stream                   |   all |     1513747 |        1513747 | 11.86 |                11.86 |        1.00 |                       1.00 |                      yes |
| bench proto, zstd -3 per stream                    |   all |     1905006 |        1905006 |  9.43 |                 9.43 |        0.79 |                       0.79 |                      yes |
| bench proto, zstd -9 per stream                    |   all |     1701125 |        1701125 | 10.56 |                10.56 |        0.89 |                       0.89 |                      yes |
| bench proto, zstd -19 per stream, line numbers out |   all |     1374884 |        1374884 | 13.06 |                13.06 |        1.10 |                       1.10 |                      yes |
| bench proto, zstd -9 per stream, line numbers out  |   all |     1538722 |        1538722 | 11.67 |                11.67 |        0.98 |                       0.98 |                      yes |

### per-file with and without images

| tool                                               | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                 |   all |     2967608 |        2967608 |  6.05 |                 6.05 |        1.00 |                       1.00 |                      yes |
| zstd -3 --long=31                                  |   all |     3294098 |        3294098 |  5.45 |                 5.45 |        0.90 |                       0.90 |                      yes |
| zstd -9 --long=31                                  |   all |     3090940 |        3090940 |  5.81 |                 5.81 |        0.96 |                       0.96 |                      yes |
| bsc -b1024 -e2                                     |   all |     3028710 |        3028710 |  5.93 |                 5.93 |        0.98 |                       0.98 |                      yes |
| bench proto, zstd -19 per stream                   |   all |     3903590 |        3903590 |  4.60 |                 4.60 |        0.76 |                       0.76 |                      yes |
| bench proto, zstd -3 per stream                    |   all |     4173776 |        4173776 |  4.30 |                 4.30 |        0.71 |                       0.71 |                      yes |
| bench proto, zstd -9 per stream                    |   all |     3985870 |        3985870 |  4.51 |                 4.51 |        0.74 |                       0.74 |                      yes |
| bench proto, zstd -19 per stream, line numbers out |   all |     3747070 |        3747070 |  4.79 |                 4.79 |        0.79 |                       0.79 |                      yes |
| bench proto, zstd -9 per stream, line numbers out  |   all |     3818527 |        3818527 |  4.70 |                 4.70 |        0.78 |                       0.78 |                      yes |

## Packed bytes per kind of stream

| tool                                               |     mode | files |       skeleton |          values |            store |           codes |  fallback |          tar |          index | line_numbers | packed bytes |
| :------------------------------------------------- | -------: | ----: | -------------: | --------------: | ---------------: | --------------: | --------: | -----------: | -------------: | -----------: | -----------: |
| bench proto, zstd -19 per stream                   |      tar |   all |   6134 (0.4 %) | 174090 (11.5 %) | 1088841 (71.9 %) | 235109 (15.5 %) | 0 (0.0 %) | 8325 (0.5 %) |   1248 (0.1 %) |    0 (0.0 %) |      1513747 |
| bench proto, zstd -19 per stream                   | per-file |   all | 265125 (6.8 %) | 880737 (22.6 %) | 2204244 (56.5 %) |  268882 (6.9 %) | 0 (0.0 %) | 1494 (0.0 %) | 283108 (7.3 %) |    0 (0.0 %) |      3903590 |
| bench proto, zstd -3 per stream                    |      tar |   all |   8622 (0.5 %) | 200809 (10.5 %) | 1449280 (76.1 %) | 235470 (12.4 %) | 0 (0.0 %) | 9484 (0.5 %) |   1341 (0.1 %) |    0 (0.0 %) |      1905006 |
| bench proto, zstd -3 per stream                    | per-file |   all | 285842 (6.8 %) | 883883 (21.2 %) | 2441690 (58.5 %) |  267801 (6.4 %) | 0 (0.0 %) | 1494 (0.0 %) | 293066 (7.0 %) |    0 (0.0 %) |      4173776 |
| bench proto, zstd -9 per stream                    |      tar |   all |   7135 (0.4 %) | 201616 (11.9 %) | 1247264 (73.3 %) | 235339 (13.8 %) | 0 (0.0 %) | 8480 (0.5 %) |   1291 (0.1 %) |    0 (0.0 %) |      1701125 |
| bench proto, zstd -9 per stream                    | per-file |   all | 269565 (6.8 %) | 881204 (22.1 %) | 2282933 (57.3 %) |  267801 (6.7 %) | 0 (0.0 %) | 1494 (0.0 %) | 282873 (7.1 %) |    0 (0.0 %) |      3985870 |
| bench proto, zstd -19 per stream, line numbers out |      tar |   all |   6134 (0.4 %) | 174090 (12.7 %) |  948758 (69.0 %) | 235109 (17.1 %) | 0 (0.0 %) | 8325 (0.6 %) |   1248 (0.1 %) | 1220 (0.1 %) |      1374884 |
| bench proto, zstd -19 per stream, line numbers out | per-file |   all | 265125 (7.1 %) | 880737 (23.5 %) | 2038550 (54.4 %) |  268882 (7.2 %) | 0 (0.0 %) | 1494 (0.0 %) | 283108 (7.6 %) | 9174 (0.2 %) |      3747070 |
| bench proto, zstd -9 per stream, line numbers out  |      tar |   all |   7135 (0.5 %) | 201616 (13.1 %) | 1083583 (70.4 %) | 235339 (15.3 %) | 0 (0.0 %) | 8480 (0.6 %) |   1291 (0.1 %) | 1278 (0.1 %) |      1538722 |
| bench proto, zstd -9 per stream, line numbers out  | per-file |   all | 269565 (7.1 %) | 881204 (23.1 %) | 2106390 (55.2 %) |  267801 (7.0 %) | 0 (0.0 %) | 1494 (0.0 %) | 282873 (7.4 %) | 9200 (0.2 %) |      3818527 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |      tar |   all |    0.022 |            21.1 |    2526 |
| zstd -19 --long=31 | per-file |   all |    1.091 |             2.9 |    2526 |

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
