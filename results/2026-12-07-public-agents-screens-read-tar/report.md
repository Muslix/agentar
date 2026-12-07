# bench report: public-agents-screens, 2026-12-07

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
| all     |   137 | 603471354 |
| measure |    28 | 144387621 |
| train   |   109 | 459083733 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool                                                         | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |  pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | ------: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                           |   all |      603471354 |   244002232 |  2.47 |     3.235 |        1.00 |            1.01 | 289.510 |    1.244 |      2.08 |      485.06 |    read |        1247.4 |           580.3 |       yes |
| zstd -3 --long=31                                            |   all |      603471354 |   253501665 |  2.38 |     3.361 |        0.96 |               - |   2.201 |    0.976 |    274.18 |      618.34 |    read |         646.2 |           580.2 |       yes |
| zstd -9 --long=31                                            |   all |      603471354 |   247389944 |  2.44 |     3.280 |        0.99 |            1.02 |   7.697 |    0.945 |     78.41 |      638.37 |    read |         728.1 |           579.9 |       yes |
| bsc -b1024 -e2                                               |   all |      603471354 |   256677048 |  2.35 |     3.403 |        0.95 |            0.96 | 102.363 |   80.704 |      5.90 |        7.48 | archive |        2290.1 |          2144.6 |       yes |
| bench proto, zstd -19 per stream                             |   all |      603471354 |   236719182 |  2.55 |     3.138 |        1.03 |            1.05 | 167.498 |    3.838 |      3.60 |      157.24 |    read |        3608.3 |          2516.6 |       yes |
| bench proto, zstd -3 per stream                              |   all |      603471354 |   250576559 |  2.41 |     3.322 |        0.97 |            0.99 |  11.928 |    3.852 |     50.59 |      156.67 |    read |        3623.9 |          2529.5 |       yes |
| bench proto, zstd -9 per stream                              |   all |      603471354 |   243773566 |  2.48 |     3.232 |        1.00 |            1.01 |  15.153 |    3.792 |     39.83 |      159.14 |    read |        3617.0 |          2523.0 |       yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |      603471354 |   236542063 |  2.55 |     3.136 |        1.03 |            1.05 | 173.635 |    3.823 |      3.48 |      157.87 |    read |        3315.3 |          2233.7 |       yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |      603471354 |   243554245 |  2.48 |     3.229 |        1.00 |            1.02 |  15.599 |    3.752 |     38.69 |      160.83 |    read |        3322.5 |          2240.1 |       yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |      603471354 |   239314089 |  2.52 |     3.172 |        1.02 |            1.03 | 152.385 |   80.409 |      3.96 |        7.51 | archive |        3612.6 |          2518.8 |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |      603471354 |   239132195 |  2.52 |     3.170 |        1.02 |            1.03 | 148.017 |   75.985 |      4.08 |        7.94 | archive |        3318.3 |          2236.2 |       yes |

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

| baseline           | mode | files | total bytes | total bytes without images | images in the output | total bytes without images or opaque base64 | opaque base64 in the output |
| :----------------- | ---: | ----: | ----------: | -------------------------: | -------------------: | ------------------------------------------: | --------------------------: |
| zstd -19 --long=31 |  tar |   all |   244002232 |                   38372608 |               84.3 % |                                    20796583 |                       7.2 % |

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

## Packed bytes per kind of stream

| tool                                                         | mode | files |       skeleton |          values |              store |           codes |  fallback |          tar |          index | line_numbers | packed bytes |
| :----------------------------------------------------------- | ---: | ----: | -------------: | --------------: | -----------------: | --------------: | --------: | -----------: | -------------: | -----------: | -----------: |
| bench proto, zstd -19 per stream                             |  tar |   all | 225618 (0.1 %) | 2265493 (1.0 %) | 232897102 (98.4 %) | 1191462 (0.5 %) | 0 (0.0 %) | 4554 (0.0 %) | 134953 (0.1 %) |    0 (0.0 %) |    236719182 |
| bench proto, zstd -3 per stream                              |  tar |   all | 268260 (0.1 %) | 2697073 (1.1 %) | 246262145 (98.3 %) | 1193443 (0.5 %) | 0 (0.0 %) | 4820 (0.0 %) | 150818 (0.1 %) |    0 (0.0 %) |    250576559 |
| bench proto, zstd -9 per stream                              |  tar |   all | 245559 (0.1 %) | 2492642 (1.0 %) | 239696147 (98.3 %) | 1193033 (0.5 %) | 0 (0.0 %) | 4943 (0.0 %) | 141242 (0.1 %) |    0 (0.0 %) |    243773566 |
| bench proto, zstd -19 per stream, line numbers out           |  tar |   all | 225618 (0.1 %) | 2265493 (1.0 %) | 232718192 (98.4 %) | 1191462 (0.5 %) | 0 (0.0 %) | 4554 (0.0 %) | 134953 (0.1 %) | 1791 (0.0 %) |    236542063 |
| bench proto, zstd -9 per stream, line numbers out            |  tar |   all | 245559 (0.1 %) | 2492642 (1.0 %) | 239474938 (98.3 %) | 1193033 (0.5 %) | 0 (0.0 %) | 4943 (0.0 %) | 141242 (0.1 %) | 1888 (0.0 %) |    243554245 |
| bench proto, zstd -9 per stream, store bsc                   |  tar |   all | 245559 (0.1 %) | 2492642 (1.0 %) | 235236672 (98.3 %) | 1193033 (0.5 %) | 0 (0.0 %) | 4943 (0.0 %) | 141240 (0.1 %) |    0 (0.0 %) |    239314089 |
| bench proto, zstd -9 per stream, line numbers out, store bsc |  tar |   all | 245559 (0.1 %) | 2492642 (1.0 %) | 235052884 (98.3 %) | 1193033 (0.5 %) | 0 (0.0 %) | 4943 (0.0 %) | 141246 (0.1 %) | 1888 (0.0 %) |    239132195 |

## Search

| tool               | mode | files | search s | search peak MiB | matches |
| :----------------- | ---: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |  tar |   all |    1.105 |           580.3 |    7364 |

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
