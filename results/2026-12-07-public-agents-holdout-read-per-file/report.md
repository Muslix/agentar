# bench report: public-agents-holdout, 2026-12-07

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
| all     |   739 | 480171822 |
| measure |   148 |  81562155 |
| train   |   591 | 398609667 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### per-file

| tool                                                         | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |  pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | ------: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                           |   all |      480171822 |    70527489 |  6.81 |     1.175 |        1.00 |            0.94 | 182.072 |    3.617 |      2.64 |      132.74 | read |         103.8 |            14.7 |       yes |
| zstd -3 --long=31                                            |   all |      480171822 |    82532575 |  5.82 |     1.375 |        0.85 |               - |   5.402 |    3.459 |     88.89 |      138.80 | read |          15.6 |            14.8 |       yes |
| zstd -9 --long=31                                            |   all |      480171822 |    75729717 |  6.34 |     1.262 |        0.93 |            1.09 |  13.739 |    3.491 |     34.95 |      137.54 | read |          26.7 |            14.7 |       yes |
| bsc -b1024 -e2                                               |   all |      480171822 |    66021498 |  7.27 |     1.100 |        1.07 |            1.15 |  26.198 |   23.591 |     18.33 |       20.35 | read |          42.8 |            40.2 |       yes |
| bench proto, zstd -19 per stream                             |   all |      480171822 |    71328977 |  6.73 |     1.188 |        0.99 |            0.93 | 146.241 |    6.170 |      3.28 |       77.82 | read |         126.5 |            42.8 |       yes |
| bench proto, zstd -3 per stream                              |   all |      480171822 |    81679890 |  5.88 |     1.361 |        0.86 |            1.01 |  13.737 |    5.755 |     34.95 |       83.44 | read |          68.7 |            43.4 |       yes |
| bench proto, zstd -9 per stream                              |   all |      480171822 |    75887809 |  6.33 |     1.264 |        0.93 |            1.00 |  19.360 |    5.481 |     24.80 |       87.60 | read |          68.1 |            43.3 |       yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |      480171822 |    68646878 |  6.99 |     1.144 |        1.03 |            0.96 | 126.202 |    6.237 |      3.80 |       76.99 | read |         126.0 |            43.4 |       yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |      480171822 |    72786335 |  6.60 |     1.213 |        0.97 |            1.04 |  20.039 |    5.773 |     23.96 |       83.17 | read |          68.5 |            43.7 |       yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |      480171822 |    67720874 |  7.09 |     1.128 |        1.04 |            0.97 |  47.296 |   21.515 |     10.15 |       22.32 | read |          67.2 |            42.8 |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |      480171822 |    65263812 |  7.36 |     1.087 |        1.08 |            1.01 |  45.592 |   20.760 |     10.53 |       23.13 | read |          67.6 |            43.0 |       yes |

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
| zstd -19 --long=31 | per-file |   all |    70527489 |                   68941754 |                2.2 % |                                    66048107 |                       4.1 % |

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

## Packed bytes per kind of stream

| tool                                                         |     mode | files |       skeleton |           values |             store |            codes |  fallback |          tar |          index |  line_numbers | packed bytes |
| :----------------------------------------------------------- | -------: | ----: | -------------: | ---------------: | ----------------: | ---------------: | --------: | -----------: | -------------: | ------------: | -----------: |
| bench proto, zstd -19 per stream                             | per-file |   all | 627994 (0.9 %) |  6590728 (9.2 %) | 54900541 (77.0 %) | 8767212 (12.3 %) | 0 (0.0 %) | 2217 (0.0 %) | 440285 (0.6 %) |     0 (0.0 %) |     71328977 |
| bench proto, zstd -3 per stream                              | per-file |   all | 732275 (0.9 %) |  7310841 (9.0 %) | 64407015 (78.9 %) | 8770263 (10.7 %) | 0 (0.0 %) | 2217 (0.0 %) | 457279 (0.6 %) |     0 (0.0 %) |     81679890 |
| bench proto, zstd -9 per stream                              | per-file |   all | 677453 (0.9 %) |  6989544 (9.2 %) | 59003998 (77.8 %) | 8769531 (11.6 %) | 0 (0.0 %) | 2217 (0.0 %) | 445066 (0.6 %) |     0 (0.0 %) |     75887809 |
| bench proto, zstd -19 per stream, line numbers out           | per-file |   all | 627994 (0.9 %) |  6590728 (9.6 %) | 52166697 (76.0 %) | 8767212 (12.8 %) | 0 (0.0 %) | 2217 (0.0 %) | 440285 (0.6 %) | 51745 (0.1 %) |     68646878 |
| bench proto, zstd -9 per stream, line numbers out            | per-file |   all | 677453 (0.9 %) |  6989544 (9.6 %) | 55845598 (76.7 %) | 8769531 (12.0 %) | 0 (0.0 %) | 2217 (0.0 %) | 445066 (0.6 %) | 56926 (0.1 %) |     72786335 |
| bench proto, zstd -9 per stream, store bsc                   | per-file |   all | 677453 (1.0 %) | 6989544 (10.3 %) | 50838541 (75.1 %) | 8769531 (12.9 %) | 0 (0.0 %) | 2217 (0.0 %) | 443588 (0.7 %) |     0 (0.0 %) |     67720874 |
| bench proto, zstd -9 per stream, line numbers out, store bsc | per-file |   all | 677453 (1.0 %) | 6989544 (10.7 %) | 48320119 (74.0 %) | 8769531 (13.4 %) | 0 (0.0 %) | 2217 (0.0 %) | 448022 (0.7 %) | 56926 (0.1 %) |     65263812 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 | per-file |   all |    4.892 |            15.6 |   58687 |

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
