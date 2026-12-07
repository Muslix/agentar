# bench report: public-agents-holdout, 2026-12-07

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
| all     |   739 | 480171822 |
| measure |   148 |  81562155 |
| train   |   591 | 398609667 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool                                                         | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |  pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | ------: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                           |   all |      480171822 |    57586944 |  8.34 |     0.959 |        1.00 |            0.92 | 267.630 |    0.905 |      1.79 |      530.71 |    read |         814.9 |           462.6 |       yes |
| zstd -3 --long=31                                            |   all |      480171822 |    72490268 |  6.62 |     1.208 |        0.79 |               - |   2.579 |    0.676 |    186.21 |      710.58 |    read |         494.6 |           462.9 |       yes |
| zstd -9 --long=31                                            |   all |      480171822 |    65203648 |  7.36 |     1.086 |        0.88 |            1.11 |   8.092 |    0.741 |     59.34 |      648.13 |    read |         537.8 |           462.6 |       yes |
| bsc -b1024 -e2                                               |   all |      480171822 |    52735856 |  9.11 |     0.879 |        1.09 |            1.24 |  28.540 |   19.576 |     16.82 |       24.53 | archive |        1474.7 |          1271.6 |       yes |
| bench proto, zstd -19 per stream                             |   all |      480171822 |    56012026 |  8.57 |     0.933 |        1.03 |            0.94 | 176.422 |    4.004 |      2.72 |      119.91 |    read |        2616.8 |          1700.8 |       yes |
| bench proto, zstd -3 per stream                              |   all |      480171822 |    68528075 |  7.01 |     1.142 |        0.84 |            0.95 |  13.810 |    3.614 |     34.77 |      132.85 |    read |        2620.7 |          1712.9 |       yes |
| bench proto, zstd -9 per stream                              |   all |      480171822 |    62132265 |  7.73 |     1.035 |        0.93 |            1.05 |  18.890 |    3.709 |     25.42 |      129.46 |    read |        2599.1 |          1706.6 |       yes |
| bench proto, zstd -19 per stream, line numbers out           |   all |      480171822 |    54637374 |  8.79 |     0.910 |        1.05 |            0.97 | 175.569 |    4.044 |      2.73 |      118.74 |    read |        2622.3 |          1706.3 |       yes |
| bench proto, zstd -9 per stream, line numbers out            |   all |      480171822 |    60454048 |  7.94 |     1.007 |        0.95 |            1.08 |  19.083 |    3.779 |     25.16 |      127.07 |    read |        2604.6 |          1711.6 |       yes |
| bench proto, zstd -9 per stream, store bsc                   |   all |      480171822 |    53622312 |  8.95 |     0.893 |        1.07 |            0.98 |  46.582 |   18.144 |     10.31 |       26.46 | archive |        2618.6 |          1698.4 |       yes |
| bench proto, zstd -9 per stream, line numbers out, store bsc |   all |      480171822 |    52073241 |  9.22 |     0.868 |        1.11 |            1.01 |  44.000 |   16.968 |     10.91 |       28.30 | archive |        2624.0 |          1703.7 |       yes |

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

| baseline           | mode | files | total bytes | total bytes without images | images in the output | total bytes without images or opaque base64 | opaque base64 in the output |
| :----------------- | ---: | ----: | ----------: | -------------------------: | -------------------: | ------------------------------------------: | --------------------------: |
| zstd -19 --long=31 |  tar |   all |    57586944 |                   56005445 |                2.7 % |                                    53116800 |                       5.0 % |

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

## Packed bytes per kind of stream

| tool                                                         | mode | files |       skeleton |           values |             store |            codes |  fallback |           tar |         index |  line_numbers | packed bytes |
| :----------------------------------------------------------- | ---: | ----: | -------------: | ---------------: | ----------------: | ---------------: | --------: | ------------: | ------------: | ------------: | -----------: |
| bench proto, zstd -19 per stream                             |  tar |   all | 184945 (0.3 %) |  4515379 (8.1 %) | 42571105 (76.0 %) | 8715397 (15.6 %) | 0 (0.0 %) | 15673 (0.0 %) |  9527 (0.0 %) |     0 (0.0 %) |     56012026 |
| bench proto, zstd -3 per stream                              |  tar |   all | 296377 (0.4 %) |  5684737 (8.3 %) | 53790617 (78.5 %) | 8728339 (12.7 %) | 0 (0.0 %) | 17149 (0.0 %) | 10856 (0.0 %) |     0 (0.0 %) |     68528075 |
| bench proto, zstd -9 per stream                              |  tar |   all | 244707 (0.4 %) |  5198165 (8.4 %) | 47935783 (77.2 %) | 8727477 (14.0 %) | 0 (0.0 %) | 16357 (0.0 %) |  9776 (0.0 %) |     0 (0.0 %) |     62132265 |
| bench proto, zstd -19 per stream, line numbers out           |  tar |   all | 184945 (0.3 %) |  4515379 (8.3 %) | 41174612 (75.4 %) | 8715397 (16.0 %) | 0 (0.0 %) | 15673 (0.0 %) |  9527 (0.0 %) | 21841 (0.0 %) |     54637374 |
| bench proto, zstd -9 per stream, line numbers out            |  tar |   all | 244707 (0.4 %) |  5198165 (8.6 %) | 46233329 (76.5 %) | 8727477 (14.4 %) | 0 (0.0 %) | 16357 (0.0 %) |  9776 (0.0 %) | 24237 (0.0 %) |     60454048 |
| bench proto, zstd -9 per stream, store bsc                   |  tar |   all | 244707 (0.5 %) |  5198165 (9.7 %) | 39425832 (73.5 %) | 8727477 (16.3 %) | 0 (0.0 %) | 16357 (0.0 %) |  9774 (0.0 %) |     0 (0.0 %) |     53622312 |
| bench proto, zstd -9 per stream, line numbers out, store bsc |  tar |   all | 244707 (0.5 %) | 5198165 (10.0 %) | 37852518 (72.7 %) | 8727477 (16.8 %) | 0 (0.0 %) | 16357 (0.0 %) |  9780 (0.0 %) | 24237 (0.0 %) |     52073241 |

## Search

| tool               | mode | files | search s | search peak MiB | matches |
| :----------------- | ---: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |  tar |   all |    0.747 |           463.0 |   58687 |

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
