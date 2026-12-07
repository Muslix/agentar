# bench report: public-agents-rest, 2026-12-07

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                          value |
| :------------ | -----------------------------: |
| CPU           | Intel(R) Core(TM) Ultra 9 285K |
| logical cores |                             24 |
| memory GiB    |                           44.1 |

## Tools

| tool                                                         |                                                                 version | threads | files | modes | bit-exact |
| :----------------------------------------------------------- | ----------------------------------------------------------------------: | ------: | ----: | ----: | --------: |
| zstd -19 --long=31                                           |                                                                   1.6.0 |       1 |   all |   tar |       yes |
| zstd -3 --long=31                                            |                                                                   1.6.0 |       1 |   all |   tar |       yes |
| zstd -9 --long=31                                            |                                                                   1.6.0 |       1 |   all |   tar |       yes |
| bsc -b1024 -e2                                               | This is bsc, Block Sorting Compressor. Version 3.4.1, 18 November 2026. |       1 |   all |   tar |       yes |
| bench proto, zstd -19 per stream                             |                                                             bench 0.0.0 |       1 |   all |   tar |       yes |
| bench proto, zstd -3 per stream                              |                                                             bench 0.0.0 |       1 |   all |   tar |       yes |
| bench proto, zstd -9 per stream                              |                                                             bench 0.0.0 |       1 |   all |   tar |       yes |
| bench proto, zstd -19 per stream, line numbers out           |                                                             bench 0.0.0 |       1 |   all |   tar |       yes |
| bench proto, zstd -9 per stream, line numbers out            |                                                             bench 0.0.0 |       1 |   all |   tar |       yes |
| bench proto, zstd -9 per stream, store bsc                   |                                                             bench 0.0.0 |       1 |   all |   tar |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |                                                             bench 0.0.0 |       1 |   all |   tar |       yes |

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

| tool                                                         | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |  pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | ------: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                           |   all |      509752106 |    28929623 | 17.62 |     0.454 |        1.00 |            0.93 | 223.511 |    0.680 |      2.28 |      749.46 |    read |         834.4 |           490.8 |       yes |
| zstd -3 --long=31                                            |   all |      509752106 |    45774185 | 11.14 |     0.718 |        0.63 |               - |   2.276 |    0.848 |    223.99 |      600.86 |    read |         522.3 |           491.0 |       yes |
| zstd -9 --long=31                                            |   all |      509752106 |    38084387 | 13.38 |     0.598 |        0.76 |            1.20 |   7.030 |    0.717 |     72.51 |      711.21 |    read |         563.7 |           491.1 |       yes |
| bsc -b1024 -e2                                               |   all |      509752106 |    26765682 | 19.04 |     0.420 |        1.08 |            1.42 |  19.014 |   11.142 |     26.81 |       45.75 | archive |        1419.0 |          1167.4 |       yes |
| bench proto, zstd -19 per stream                             |   all |      509752106 |    28396908 | 17.95 |     0.446 |        1.02 |            0.94 | 183.689 |    2.892 |      2.78 |      176.24 |    read |        2648.5 |          1693.8 |       yes |
| bench proto, zstd -3 per stream                              |   all |      509752106 |    42728428 | 11.93 |     0.671 |        0.68 |            0.89 |  10.962 |    2.964 |     46.50 |      171.97 |    read |        2663.1 |          1707.5 |       yes |
| bench proto, zstd -9 per stream                              |   all |      509752106 |    35270010 | 14.45 |     0.554 |        0.82 |            1.08 |  15.181 |    2.827 |     33.58 |      180.30 |    read |        2656.0 |          1700.3 |       yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |      509752106 |    25769797 | 19.78 |     0.404 |        1.12 |            1.04 | 187.834 |    3.370 |      2.71 |      151.28 |    read |        2674.9 |          1717.7 |       yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |      509752106 |    31995947 | 15.93 |     0.502 |        0.90 |            1.19 |  16.809 |    3.244 |     30.33 |      157.15 |    read |        2681.5 |          1723.4 |       yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |      509752106 |    26933493 | 18.93 |     0.423 |        1.07 |            0.99 |  39.101 |   13.974 |     13.04 |       36.48 | archive |        2651.5 |          1692.0 |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |      509752106 |    24596157 | 20.72 |     0.386 |        1.18 |            1.09 |  37.441 |   13.289 |     13.61 |       38.36 | archive |        2673.8 |          1716.4 |       yes |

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

| baseline           | mode | files | total bytes | total bytes without images | images in the output | total bytes without images or opaque base64 | opaque base64 in the output |
| :----------------- | ---: | ----: | ----------: | -------------------------: | -------------------: | ------------------------------------------: | --------------------------: |
| zstd -19 --long=31 |  tar |   all |    28929623 |                   28929623 |                0.0 % |                                    28929623 |                       0.0 % |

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

## Packed bytes per kind of stream

| tool                                                         | mode | files |      skeleton |          values |             store |          codes |  fallback |          tar |        index |  line_numbers | packed bytes |
| :----------------------------------------------------------- | ---: | ----: | ------------: | --------------: | ----------------: | -------------: | --------: | -----------: | -----------: | ------------: | -----------: |
| bench proto, zstd -19 per stream                             |  tar |   all | 25012 (0.1 %) | 1570062 (5.5 %) | 26527629 (93.4 %) | 263516 (0.9 %) | 0 (0.0 %) | 8289 (0.0 %) | 2400 (0.0 %) |     0 (0.0 %) |     28396908 |
| bench proto, zstd -3 per stream                              |  tar |   all | 33790 (0.1 %) | 2067745 (4.8 %) | 40350977 (94.4 %) | 263837 (0.6 %) | 0 (0.0 %) | 9486 (0.0 %) | 2593 (0.0 %) |     0 (0.0 %) |     42728428 |
| bench proto, zstd -9 per stream                              |  tar |   all | 29001 (0.1 %) | 1872333 (5.3 %) | 33093948 (93.8 %) | 263713 (0.7 %) | 0 (0.0 %) | 8552 (0.0 %) | 2463 (0.0 %) |     0 (0.0 %) |     35270010 |
| bench proto, zstd -19 per stream, line numbers out           |  tar |   all | 25012 (0.1 %) | 1570062 (6.1 %) | 23845347 (92.5 %) | 263516 (1.0 %) | 0 (0.0 %) | 8289 (0.0 %) | 2400 (0.0 %) | 55171 (0.2 %) |     25769797 |
| bench proto, zstd -9 per stream, line numbers out            |  tar |   all | 29001 (0.1 %) | 1872333 (5.9 %) | 29760531 (93.0 %) | 263713 (0.8 %) | 0 (0.0 %) | 8552 (0.0 %) | 2463 (0.0 %) | 59354 (0.2 %) |     31995947 |
| bench proto, zstd -9 per stream, store bsc                   |  tar |   all | 29001 (0.1 %) | 1872333 (7.0 %) | 24757433 (91.9 %) | 263713 (1.0 %) | 0 (0.0 %) | 8552 (0.0 %) | 2461 (0.0 %) |     0 (0.0 %) |     26933493 |
| bench proto, zstd -9 per stream, line numbers out, store bsc |  tar |   all | 29001 (0.1 %) | 1872333 (7.6 %) | 22360737 (90.9 %) | 263713 (1.1 %) | 0 (0.0 %) | 8552 (0.0 %) | 2467 (0.0 %) | 59354 (0.2 %) |     24596157 |

## Search

| tool               | mode | files | search s | search peak MiB | matches |
| :----------------- | ---: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |  tar |   all |    0.964 |           490.9 |    6550 |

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
