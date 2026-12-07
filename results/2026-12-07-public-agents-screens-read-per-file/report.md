# bench report: public-agents-screens, 2026-12-07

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
| all     |   137 | 603471354 |
| measure |    28 | 144387621 |
| train   |   109 | 459083733 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### per-file

| tool                                                         | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |  pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | ------: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                           |   all |      603471354 |   255801988 |  2.36 |     3.391 |        1.00 |            1.01 | 207.840 |    1.674 |      2.90 |      360.58 |    read |         261.9 |            71.5 |       yes |
| zstd -3 --long=31                                            |   all |      603471354 |   264988109 |  2.28 |     3.513 |        0.97 |               - |   2.752 |    1.429 |    219.27 |      422.23 |    read |          81.3 |            71.5 |       yes |
| zstd -9 --long=31                                            |   all |      603471354 |   258188851 |  2.34 |     3.423 |        0.99 |            1.03 |   8.607 |    1.459 |     70.12 |      413.75 |    read |         107.5 |            71.1 |       yes |
| bsc -b1024 -e2                                               |   all |      603471354 |   263259364 |  2.29 |     3.490 |        0.97 |            0.98 |  82.502 |   79.334 |      7.31 |        7.61 | archive |         333.8 |           333.8 |       yes |
| bench proto, zstd -19 per stream                             |   all |      603471354 |   249527622 |  2.42 |     3.308 |        1.03 |            1.03 | 119.748 |    4.049 |      5.04 |      149.04 |    read |         480.7 |           310.7 |       yes |
| bench proto, zstd -3 per stream                              |   all |      603471354 |   263286782 |  2.29 |     3.490 |        0.97 |            0.98 |  11.506 |    3.875 |     52.45 |      155.74 |    read |         466.3 |           310.8 |       yes |
| bench proto, zstd -9 per stream                              |   all |      603471354 |   256737629 |  2.35 |     3.403 |        1.00 |            1.01 |  15.087 |    3.903 |     40.00 |      154.62 |    read |         481.0 |           310.9 |       yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |      603471354 |   249358236 |  2.42 |     3.306 |        1.03 |            1.04 | 121.517 |    3.995 |      4.97 |      151.05 |    read |         419.1 |           260.1 |       yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |      603471354 |   256546046 |  2.35 |     3.401 |        1.00 |            1.01 |  15.286 |    3.721 |     39.48 |      162.17 |    read |         419.5 |           260.1 |       yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |      603471354 |   247075996 |  2.44 |     3.275 |        1.04 |            1.04 | 142.021 |   75.218 |      4.25 |        8.02 | archive |         466.1 |           310.4 |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |      603471354 |   246909115 |  2.44 |     3.273 |        1.04 |            1.05 | 142.728 |   73.288 |      4.23 |        8.23 | archive |         405.0 |           260.1 |       yes |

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
| zstd -19 --long=31 | per-file |   all |   255801988 |                   45611482 |               82.2 % |                                    27971156 |                       6.9 % |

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

## Packed bytes per kind of stream

| tool                                                         |     mode | files |       skeleton |          values |              store |           codes |  fallback |         tar |          index | line_numbers | packed bytes |
| :----------------------------------------------------------- | -------: | ----: | -------------: | --------------: | -----------------: | --------------: | --------: | ----------: | -------------: | -----------: | -----------: |
| bench proto, zstd -19 per stream                             | per-file |   all | 402976 (0.2 %) | 3146067 (1.3 %) | 244402169 (97.9 %) | 1205595 (0.5 %) | 0 (0.0 %) | 411 (0.0 %) | 370404 (0.1 %) |    0 (0.0 %) |    249527622 |
| bench proto, zstd -3 per stream                              | per-file |   all | 458026 (0.2 %) | 3419953 (1.3 %) | 257795718 (97.9 %) | 1206444 (0.5 %) | 0 (0.0 %) | 411 (0.0 %) | 406230 (0.2 %) |    0 (0.0 %) |    263286782 |
| bench proto, zstd -9 per stream                              | per-file |   all | 429795 (0.2 %) | 3277579 (1.3 %) | 251440471 (97.9 %) | 1205944 (0.5 %) | 0 (0.0 %) | 411 (0.0 %) | 383429 (0.1 %) |    0 (0.0 %) |    256737629 |
| bench proto, zstd -19 per stream, line numbers out           | per-file |   all | 402976 (0.2 %) | 3146067 (1.3 %) | 244227805 (97.9 %) | 1205595 (0.5 %) | 0 (0.0 %) | 411 (0.0 %) | 370404 (0.1 %) | 4978 (0.0 %) |    249358236 |
| bench proto, zstd -9 per stream, line numbers out            | per-file |   all | 429795 (0.2 %) | 3277579 (1.3 %) | 251243699 (97.9 %) | 1205944 (0.5 %) | 0 (0.0 %) | 411 (0.0 %) | 383429 (0.1 %) | 5189 (0.0 %) |    256546046 |
| bench proto, zstd -9 per stream, store bsc                   | per-file |   all | 429795 (0.2 %) | 3277579 (1.3 %) | 241779112 (97.9 %) | 1205944 (0.5 %) | 0 (0.0 %) | 411 (0.0 %) | 383155 (0.2 %) |    0 (0.0 %) |    247075996 |
| bench proto, zstd -9 per stream, line numbers out, store bsc | per-file |   all | 429795 (0.2 %) | 3277579 (1.3 %) | 241606220 (97.9 %) | 1205944 (0.5 %) | 0 (0.0 %) | 411 (0.0 %) | 383977 (0.2 %) | 5189 (0.0 %) |    246909115 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 | per-file |   all |    2.193 |            71.6 |    7364 |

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
