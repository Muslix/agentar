# bench report: public-agents-screens-jpeg, 2026-12-06

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   6 |
| memory GiB    |                                31.2 |

## Tools

| tool                   |                                                    version | threads | files |         modes | bit-exact |
| :--------------------- | ---------------------------------------------------------: | ------: | ----: | ------------: | --------: |
| zstd -19 --long=31     |                                                      1.6.0 |       1 |   all | tar, per-file |       yes |
| lepton_jpeg_util       |                    compiled library Lepton version 0.5.9-0 |       1 |   all |      per-file |        no |
| cjxl --lossless_jpeg=1 |                              cjxl v0.11.2 [AVX2,SSE4,SSE2] |       1 |   all |      per-file |       yes |
| preflate-container     | preflate-rs 0.8.0 4c1c8332eac4dd2b19fbd083907cab080cb017de |       1 |   all |      per-file |       yes |

## Test set

| files   | count |    bytes |
| :------ | ----: | -------: |
| all     |   167 | 17093801 |
| measure |    34 |  3089529 |
| train   |   133 | 14004272 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool               | files | original bytes | total bytes | ratio | bits/byte | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | -----: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31 |   all |       17093801 |    15382059 |  1.11 |     7.199 |        1.00 |  3.704 |    0.036 |         129.9 |            20.6 |       yes |

### per-file

| tool                   | files | original bytes | total bytes | ratio | bits/byte | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB |     bit-exact |
| :--------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | -----: | -------: | ------------: | --------------: | ------------: |
| zstd -19 --long=31     |   all |       17093801 |    15780414 |  1.08 |     7.385 |        1.00 |  2.210 |    0.329 |          11.6 |             3.3 |           yes |
| lepton_jpeg_util       |   all |       17093801 |    11581854 |  1.45 |     5.503 |        1.34 |  5.981 |    3.232 |          17.4 |            16.4 | no (1 failed) |
| cjxl --lossless_jpeg=1 |   all |       17093801 |    13159924 |  1.30 |     6.159 |        1.20 |  5.939 |    3.126 |          85.6 |            21.4 |           yes |
| preflate-container     |   all |       17093801 |    11890737 |  1.44 |     5.565 |        1.33 |  4.290 |    2.219 |          21.6 |            17.6 |           yes |

## Base64 images

| files   | images | image bytes |    bytes | image share |
| :------ | -----: | ----------: | -------: | ----------: |
| all     |      0 |           0 | 17093801 |       0.0 % |
| measure |      0 |           0 |  3089529 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: |
| zstd -19 --long=31 |      tar |   all |    15382059 |                   15382059 |                0.0 % |
| zstd -19 --long=31 | per-file |   all |    15780414 |                   15780414 |                0.0 % |

### tar with and without images

| tool               | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31 |   all |    15382059 |       15382059 |  1.11 |                 1.11 |        1.00 |                       1.00 |                      yes |

### per-file with and without images

| tool                   | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :--------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31     |   all |    15780414 |       15780414 |  1.08 |                 1.08 |        1.00 |                       1.00 |                      yes |
| lepton_jpeg_util       |   all |    11581854 |       11581854 |  1.45 |                 1.45 |        1.34 |                       1.34 |            no (1 failed) |
| cjxl --lossless_jpeg=1 |   all |    13159924 |       13159924 |  1.30 |                 1.30 |        1.20 |                       1.20 |                      yes |
| preflate-container     |   all |    11890737 |       11890737 |  1.44 |                 1.44 |        1.33 |                       1.33 |                      yes |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |      tar |   all |    0.027 |            20.3 |       0 |
| zstd -19 --long=31 | per-file |   all |    0.445 |             3.2 |       0 |

## Columns

- **total bytes**: the packed output plus the dictionary.
- **ratio**: (original bytes - bytes of failed files) / total bytes.
- **bits/byte**: total bytes * 8 / (original bytes - bytes of failed files), the bits spent on each byte of the files; lower is better.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **s**: wall-clock seconds. **peak MiB**: the largest resident set (GNU time).
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **packed bytes per kind of stream**: what a prototype reports about its packed output: the skeletons of the lines, the value streams, the store of long strings, the code streams, the fallback lines, the tar frame and the index, each with its framing, so they add up to the packed bytes (the dictionary not included); their share of it in parentheses.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
- **image share**: the bytes of base64 images (runs of 1000 or more base64 characters, under any key, that decode to the start of a PNG, JPEG, GIF or WebP file) over all bytes of the files. **images in the output**: (total bytes - total bytes without images) / total bytes of the baseline. **without images**: the same tool on the files with every image emptied (its base64 characters left out), compared with the baseline on those files.
