# bench report: public-agents-rest, 2026-12-07

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                          value |
| :------------ | -----------------------------: |
| CPU           | Intel(R) Core(TM) Ultra 9 285K |
| logical cores |                             24 |
| memory GiB    |                           44.1 |

## Tools

| tool                                                         |                                                                 version | threads | files |    modes | bit-exact |
| :----------------------------------------------------------- | ----------------------------------------------------------------------: | ------: | ----: | -------: | --------: |
| zstd -19 --long=31                                           |                                                                   1.6.0 |       1 |   all | per-file |       yes |
| zstd -3 --long=31                                            |                                                                   1.6.0 |       1 |   all | per-file |       yes |
| zstd -9 --long=31                                            |                                                                   1.6.0 |       1 |   all | per-file |       yes |
| bsc -b1024 -e2                                               | This is bsc, Block Sorting Compressor. Version 3.4.1, 18 November 2026. |       1 |   all | per-file |       yes |
| bench proto, zstd -19 per stream                             |                                                             bench 0.0.0 |       1 |   all | per-file |       yes |
| bench proto, zstd -3 per stream                              |                                                             bench 0.0.0 |       1 |   all | per-file |       yes |
| bench proto, zstd -9 per stream                              |                                                             bench 0.0.0 |       1 |   all | per-file |       yes |
| bench proto, zstd -19 per stream, line numbers out           |                                                             bench 0.0.0 |       1 |   all | per-file |       yes |
| bench proto, zstd -9 per stream, line numbers out            |                                                             bench 0.0.0 |       1 |   all | per-file |       yes |
| bench proto, zstd -9 per stream, store bsc                   |                                                             bench 0.0.0 |       1 |   all | per-file |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |                                                             bench 0.0.0 |       1 |   all | per-file |       yes |

## Test set

| files   | count |     bytes |
| :------ | ----: | --------: |
| all     |   489 | 509752106 |
| measure |    98 | 102018749 |
| train   |   391 | 407733357 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### per-file

| tool                                                         | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |  pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | ------: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                           |   all |      509752106 |    32268595 | 15.80 |     0.506 |        1.00 |            0.92 | 221.061 |    2.222 |      2.31 |      229.37 | read |         446.1 |           230.8 |       yes |
| zstd -3 --long=31                                            |   all |      509752106 |    49035849 | 10.40 |     0.770 |        0.66 |               - |   3.507 |    2.023 |    145.34 |      251.95 | read |         245.6 |           230.7 |       yes |
| zstd -9 --long=31                                            |   all |      509752106 |    41214208 | 12.37 |     0.647 |        0.78 |            1.19 |   8.121 |    2.182 |     62.77 |      233.65 | read |         271.8 |           230.5 |       yes |
| bsc -b1024 -e2                                               |   all |      509752106 |    29616614 | 17.21 |     0.465 |        1.09 |            1.39 |  19.524 |   13.527 |     26.11 |       37.68 | read |         744.9 |           649.4 |       yes |
| bench proto, zstd -19 per stream                             |   all |      509752106 |    32703776 | 15.59 |     0.513 |        0.99 |            0.91 | 196.103 |    4.130 |      2.60 |      123.43 | read |        1151.5 |           693.9 |       yes |
| bench proto, zstd -3 per stream                              |   all |      509752106 |    47001322 | 10.85 |     0.738 |        0.69 |            0.88 |  12.727 |    4.415 |     40.05 |      115.46 | read |        1165.9 |           702.9 |       yes |
| bench proto, zstd -9 per stream                              |   all |      509752106 |    39377652 | 12.95 |     0.618 |        0.82 |            1.05 |  16.765 |    4.343 |     30.41 |      117.38 | read |        1156.1 |           698.0 |       yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |      509752106 |    30060033 | 16.96 |     0.472 |        1.07 |            0.99 | 193.593 |    4.837 |      2.63 |      105.39 | read |        1168.0 |           710.8 |       yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |      509752106 |    36107536 | 14.12 |     0.567 |        0.89 |            1.14 |  18.853 |    4.913 |     27.04 |      103.76 | read |        1171.8 |           714.4 |       yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |      509752106 |    30724786 | 16.59 |     0.482 |        1.05 |            0.96 |  39.914 |   16.104 |     12.77 |       31.65 | read |        1154.8 |           692.0 |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |      509752106 |    28474019 | 17.90 |     0.447 |        1.13 |            1.04 |  37.867 |   14.761 |     13.46 |       34.53 | read |        1171.2 |           708.7 |       yes |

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
| zstd -19 --long=31 | per-file |   all |    32268595 |                   32268595 |                0.0 % |                                    32268595 |                       0.0 % |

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

## Packed bytes per kind of stream

| tool                                                         |     mode | files |       skeleton |          values |             store |          codes |  fallback |          tar |          index |  line_numbers | packed bytes |
| :----------------------------------------------------------- | -------: | ----: | -------------: | --------------: | ----------------: | -------------: | --------: | -----------: | -------------: | ------------: | -----------: |
| bench proto, zstd -19 per stream                             | per-file |   all | 277620 (0.8 %) | 2281439 (7.0 %) | 29569682 (90.4 %) | 296045 (0.9 %) | 0 (0.0 %) | 1467 (0.0 %) | 277523 (0.8 %) |     0 (0.0 %) |     32703776 |
| bench proto, zstd -3 per stream                              | per-file |   all | 304073 (0.6 %) | 2748222 (5.8 %) | 43365512 (92.3 %) | 295045 (0.6 %) | 0 (0.0 %) | 1467 (0.0 %) | 287003 (0.6 %) |     0 (0.0 %) |     47001322 |
| bench proto, zstd -9 per stream                              | per-file |   all | 285636 (0.7 %) | 2552919 (6.5 %) | 35965256 (91.3 %) | 295045 (0.7 %) | 0 (0.0 %) | 1467 (0.0 %) | 277329 (0.7 %) |     0 (0.0 %) |     39377652 |
| bench proto, zstd -19 per stream, line numbers out           | per-file |   all | 277620 (0.9 %) | 2281439 (7.6 %) | 26863680 (89.4 %) | 296045 (1.0 %) | 0 (0.0 %) | 1467 (0.0 %) | 277523 (0.9 %) | 62259 (0.2 %) |     30060033 |
| bench proto, zstd -9 per stream, line numbers out            | per-file |   all | 285636 (0.8 %) | 2552919 (7.1 %) | 32627598 (90.4 %) | 295045 (0.8 %) | 0 (0.0 %) | 1467 (0.0 %) | 277329 (0.8 %) | 67542 (0.2 %) |     36107536 |
| bench proto, zstd -9 per stream, store bsc                   | per-file |   all | 285636 (0.9 %) | 2552919 (8.3 %) | 27313368 (88.9 %) | 295045 (1.0 %) | 0 (0.0 %) | 1467 (0.0 %) | 276351 (0.9 %) |     0 (0.0 %) |     30724786 |
| bench proto, zstd -9 per stream, line numbers out, store bsc | per-file |   all | 285636 (1.0 %) | 2552919 (9.0 %) | 24992125 (87.8 %) | 295045 (1.0 %) | 0 (0.0 %) | 1467 (0.0 %) | 279285 (1.0 %) | 67542 (0.2 %) |     28474019 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 | per-file |   all |    2.951 |           230.7 |    6550 |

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
