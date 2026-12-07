# bench report: public-agents-subset-openhands-swe-bench-lite, 2026-12-07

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
| all     |     1 | 82038213 |
| measure |     1 | 82038213 |
| train   |     0 |        0 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool                                               | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                 |   all |       82038213 |     3433755 | 23.89 |     0.335 |        1.00 |            0.91 | 22.728 |    0.091 |      3.61 |      902.22 | read |         229.9 |            82.9 |       yes |
| zstd -3 --long=31                                  |   all |       82038213 |     4781072 | 17.16 |     0.466 |        0.72 |               - |  0.235 |    0.059 |    349.07 |     1389.54 | read |          89.9 |            82.3 |       yes |
| zstd -9 --long=31                                  |   all |       82038213 |     4151725 | 19.76 |     0.405 |        0.83 |            1.15 |  0.521 |    0.412 |    157.35 |      198.99 | read |         107.7 |            82.1 |       yes |
| bsc -b1024 -e2                                     |   all |       82038213 |     3140524 | 26.12 |     0.306 |        1.09 |            1.32 |  1.284 |    0.832 |     63.90 |       98.62 | read |         187.6 |           137.9 |       yes |
| bench proto, zstd -19 per stream                   |   all |       82038213 |     3009138 | 27.26 |     0.293 |        1.14 |            1.04 | 12.052 |    0.342 |      6.81 |      239.71 | read |         451.0 |           295.3 |       yes |
| bench proto, zstd -3 per stream                    |   all |       82038213 |     3991624 | 20.55 |     0.389 |        0.86 |            1.04 |  1.217 |    0.378 |     67.39 |      216.77 | read |         450.4 |           296.2 |       yes |
| bench proto, zstd -9 per stream                    |   all |       82038213 |     3515681 | 23.33 |     0.343 |        0.98 |            0.89 |  1.512 |    0.336 |     54.25 |      244.07 | read |         463.4 |           295.7 |       yes |
| bench proto, zstd -19 per stream, line numbers out |   all |       82038213 |     2769789 | 29.62 |     0.270 |        1.24 |            1.13 | 11.171 |    0.331 |      7.34 |      248.05 | read |         453.8 |           298.3 |       yes |
| bench proto, zstd -9 per stream, line numbers out  |   all |       82038213 |     3242912 | 25.30 |     0.316 |        1.06 |            0.97 |  1.633 |    0.371 |     50.24 |      221.00 | read |         467.7 |           298.7 |       yes |

### per-file

| tool                                               | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                 |   all |       82038213 |     3434515 | 23.89 |     0.335 |        1.00 |            0.91 | 22.502 |    0.059 |      3.65 |     1396.02 |    read |         229.9 |            82.1 |       yes |
| zstd -3 --long=31                                  |   all |       82038213 |     4781036 | 17.16 |     0.466 |        0.72 |               - |  0.238 |    0.058 |    344.41 |     1407.39 |    read |          90.0 |            82.1 |       yes |
| zstd -9 --long=31                                  |   all |       82038213 |     4151298 | 19.76 |     0.405 |        0.83 |            1.15 |  0.609 |    0.056 |    134.75 |     1454.13 |    read |         107.8 |            82.1 |       yes |
| bsc -b1024 -e2                                     |   all |       82038213 |     3140640 | 26.12 |     0.306 |        1.09 |            1.32 |  1.321 |    0.854 |     62.13 |       96.02 | archive |         187.6 |           137.9 |       yes |
| bench proto, zstd -19 per stream                   |   all |       82038213 |     3008997 | 27.26 |     0.293 |        1.14 |            1.04 | 11.489 |    0.289 |      7.14 |      283.64 |    read |         372.5 |           217.0 |       yes |
| bench proto, zstd -3 per stream                    |   all |       82038213 |     3991478 | 20.55 |     0.389 |        0.86 |            1.04 |  1.219 |    0.305 |     67.28 |      269.20 |    read |         372.1 |           217.8 |       yes |
| bench proto, zstd -9 per stream                    |   all |       82038213 |     3515540 | 23.34 |     0.343 |        0.98 |            0.89 |  1.495 |    0.301 |     54.87 |      272.86 |    read |         385.1 |           217.6 |       yes |
| bench proto, zstd -19 per stream, line numbers out |   all |       82038213 |     2769648 | 29.62 |     0.270 |        1.24 |            1.13 | 11.031 |    0.326 |      7.44 |      251.95 |    read |         376.0 |           220.0 |       yes |
| bench proto, zstd -9 per stream, line numbers out  |   all |       82038213 |     3242771 | 25.30 |     0.316 |        1.06 |            0.97 |  1.599 |    0.336 |     51.30 |      244.23 |    read |         389.6 |           220.4 |       yes |

## Base64 images

| files   | images | image bytes |    bytes | image share |
| :------ | -----: | ----------: | -------: | ----------: |
| all     |      0 |           0 | 82038213 |       0.0 % |
| measure |      0 |           0 | 82038213 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| files   | opaque base64 strings | opaque base64 bytes |    bytes | opaque base64 share |
| :------ | --------------------: | ------------------: | -------: | ------------------: |
| all     |                     0 |                   0 | 82038213 |               0.0 % |
| measure |                     0 |                   0 | 82038213 |               0.0 % |

The files hold no opaque base64, so without images or opaque base64 they are the files without images: opaque base64 is none of the output.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output | total bytes without images or opaque base64 | opaque base64 in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: | ------------------------------------------: | --------------------------: |
| zstd -19 --long=31 |      tar |   all |     3433755 |                    3433755 |                0.0 % |                                     3433755 |                       0.0 % |
| zstd -19 --long=31 | per-file |   all |     3434515 |                    3434515 |                0.0 % |                                     3434515 |                       0.0 % |

### tar with and without images

| tool                                               | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                 |   all |     3433755 |        3433755 | 23.89 |                23.89 |        1.00 |                       1.00 |                      yes |
| zstd -3 --long=31                                  |   all |     4781072 |        4781072 | 17.16 |                17.16 |        0.72 |                       0.72 |                      yes |
| zstd -9 --long=31                                  |   all |     4151725 |        4151725 | 19.76 |                19.76 |        0.83 |                       0.83 |                      yes |
| bsc -b1024 -e2                                     |   all |     3140524 |        3140524 | 26.12 |                26.12 |        1.09 |                       1.09 |                      yes |
| bench proto, zstd -19 per stream                   |   all |     3009138 |        3009138 | 27.26 |                27.26 |        1.14 |                       1.14 |                      yes |
| bench proto, zstd -3 per stream                    |   all |     3991624 |        3991624 | 20.55 |                20.55 |        0.86 |                       0.86 |                      yes |
| bench proto, zstd -9 per stream                    |   all |     3515681 |        3515681 | 23.33 |                23.33 |        0.98 |                       0.98 |                      yes |
| bench proto, zstd -19 per stream, line numbers out |   all |     2769789 |        2769789 | 29.62 |                29.62 |        1.24 |                       1.24 |                      yes |
| bench proto, zstd -9 per stream, line numbers out  |   all |     3242912 |        3242912 | 25.30 |                25.30 |        1.06 |                       1.06 |                      yes |

### per-file with and without images

| tool                                               | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                 |   all |     3434515 |        3434515 | 23.89 |                23.89 |        1.00 |                       1.00 |                      yes |
| zstd -3 --long=31                                  |   all |     4781036 |        4781036 | 17.16 |                17.16 |        0.72 |                       0.72 |                      yes |
| zstd -9 --long=31                                  |   all |     4151298 |        4151298 | 19.76 |                19.76 |        0.83 |                       0.83 |                      yes |
| bsc -b1024 -e2                                     |   all |     3140640 |        3140640 | 26.12 |                26.12 |        1.09 |                       1.09 |                      yes |
| bench proto, zstd -19 per stream                   |   all |     3008997 |        3008997 | 27.26 |                27.26 |        1.14 |                       1.14 |                      yes |
| bench proto, zstd -3 per stream                    |   all |     3991478 |        3991478 | 20.55 |                20.55 |        0.86 |                       0.86 |                      yes |
| bench proto, zstd -9 per stream                    |   all |     3515540 |        3515540 | 23.34 |                23.34 |        0.98 |                       0.98 |                      yes |
| bench proto, zstd -19 per stream, line numbers out |   all |     2769648 |        2769648 | 29.62 |                29.62 |        1.24 |                       1.24 |                      yes |
| bench proto, zstd -9 per stream, line numbers out  |   all |     3242771 |        3242771 | 25.30 |                25.30 |        1.06 |                       1.06 |                      yes |

## Packed bytes per kind of stream

| tool                                               |     mode | files |     skeleton |          values |            store |          codes |  fallback |         tar |        index | line_numbers | packed bytes |
| :------------------------------------------------- | -------: | ----: | -----------: | --------------: | ---------------: | -------------: | --------: | ----------: | -----------: | -----------: | -----------: |
| bench proto, zstd -19 per stream                   |      tar |   all | 6380 (0.2 %) |  282915 (9.4 %) | 2579585 (85.7 %) | 138970 (4.6 %) | 0 (0.0 %) | 144 (0.0 %) | 1144 (0.0 %) |    0 (0.0 %) |      3009138 |
| bench proto, zstd -19 per stream                   | per-file |   all | 6380 (0.2 %) |  282915 (9.4 %) | 2579585 (85.7 %) | 138970 (4.6 %) | 0 (0.0 %) |   3 (0.0 %) | 1144 (0.0 %) |    0 (0.0 %) |      3008997 |
| bench proto, zstd -3 per stream                    |      tar |   all | 8061 (0.2 %) | 422886 (10.6 %) | 3420272 (85.7 %) | 139045 (3.5 %) | 0 (0.0 %) | 149 (0.0 %) | 1211 (0.0 %) |    0 (0.0 %) |      3991624 |
| bench proto, zstd -3 per stream                    | per-file |   all | 8061 (0.2 %) | 422886 (10.6 %) | 3420272 (85.7 %) | 139045 (3.5 %) | 0 (0.0 %) |   3 (0.0 %) | 1211 (0.0 %) |    0 (0.0 %) |      3991478 |
| bench proto, zstd -9 per stream                    |      tar |   all | 7092 (0.2 %) | 361294 (10.3 %) | 3007006 (85.5 %) | 138995 (4.0 %) | 0 (0.0 %) | 144 (0.0 %) | 1150 (0.0 %) |    0 (0.0 %) |      3515681 |
| bench proto, zstd -9 per stream                    | per-file |   all | 7092 (0.2 %) | 361294 (10.3 %) | 3007006 (85.5 %) | 138995 (4.0 %) | 0 (0.0 %) |   3 (0.0 %) | 1150 (0.0 %) |    0 (0.0 %) |      3515540 |
| bench proto, zstd -19 per stream, line numbers out |      tar |   all | 6380 (0.2 %) | 282915 (10.2 %) | 2334824 (84.3 %) | 138970 (5.0 %) | 0 (0.0 %) | 144 (0.0 %) | 1144 (0.0 %) | 5412 (0.2 %) |      2769789 |
| bench proto, zstd -19 per stream, line numbers out | per-file |   all | 6380 (0.2 %) | 282915 (10.2 %) | 2334824 (84.3 %) | 138970 (5.0 %) | 0 (0.0 %) |   3 (0.0 %) | 1144 (0.0 %) | 5412 (0.2 %) |      2769648 |
| bench proto, zstd -9 per stream, line numbers out  |      tar |   all | 7092 (0.2 %) | 361294 (11.1 %) | 2728235 (84.1 %) | 138995 (4.3 %) | 0 (0.0 %) | 144 (0.0 %) | 1150 (0.0 %) | 6002 (0.2 %) |      3242912 |
| bench proto, zstd -9 per stream, line numbers out  | per-file |   all | 7092 (0.2 %) | 361294 (11.1 %) | 2728235 (84.1 %) | 138995 (4.3 %) | 0 (0.0 %) |   3 (0.0 %) | 1150 (0.0 %) | 6002 (0.2 %) |      3242771 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |      tar |   all |    0.104 |            82.8 |     300 |
| zstd -19 --long=31 | per-file |   all |    0.068 |            82.9 |     300 |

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
