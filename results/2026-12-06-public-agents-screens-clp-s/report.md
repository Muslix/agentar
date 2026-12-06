# bench report: public-agents-screens, 2026-12-06

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                          value |
| :------------ | -----------------------------: |
| CPU           | Intel(R) Core(TM) Ultra 9 285K |
| logical cores |                             24 |
| memory GiB    |                           44.1 |

## Tools

| tool                               |                            version | threads |   files |         modes |  bit-exact |
| :--------------------------------- | ---------------------------------: | ------: | ------: | ------------: | ---------: |
| zstd -19 --long=31                 |                              1.6.0 |       1 |     all |      per-file |        yes |
| clp-s --compression-level 19       |                           0.14.1-1 |       1 |     all |      per-file | json-equal |
| zstd -19 --long=31 (measure split) |                              1.6.0 |       1 | measure | tar, per-file |        yes |
| zli --profile lz (trained)         | Demo CLI for OpenZL. Version 0.3.0 |       1 | measure | tar, per-file |        yes |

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

| tool                               |   files | original bytes | total bytes | ratio | bits/byte | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :--------------------------------- | ------: | -------------: | ----------: | ----: | --------: | ----------: | -----: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31 (measure split) | measure |      144387621 |    65331069 |  2.21 |     3.620 |        1.00 | 39.917 |    0.168 |         408.9 |           141.9 |       yes |
| zli --profile lz (trained)         | measure |      144387621 |    67595747 |  2.14 |     3.745 |        0.97 |  2.703 |    0.432 |         387.3 |           242.1 |       yes |

### per-file

| tool                               |   files | original bytes | total bytes | ratio | bits/byte | vs baseline |  pack s | unpack s | pack peak MiB | unpack peak MiB |  bit-exact |
| :--------------------------------- | ------: | -------------: | ----------: | ----: | --------: | ----------: | ------: | -------: | ------------: | --------------: | ---------: |
| zstd -19 --long=31                 |     all |      603471354 |   255801988 |  2.36 |     3.391 |        1.00 | 119.109 |    1.183 |         262.2 |            70.9 |        yes |
| clp-s --compression-level 19       |     all |      603471354 |   284669900 |  2.12 |     3.774 |        0.90 | 202.245 |    3.893 |         618.2 |           193.0 | json-equal |
| zstd -19 --long=31 (measure split) | measure |      144387621 |    66027119 |  2.19 |     3.658 |        1.00 |  27.433 |    0.275 |         143.7 |            34.1 |        yes |
| zli --profile lz (trained)         | measure |      144387621 |    67317761 |  2.14 |     3.730 |        0.98 |   2.930 |    0.504 |         155.4 |            84.0 |        yes |

## Base64 images

| files   | images | image bytes |     bytes | image share |
| :------ | -----: | ----------: | --------: | ----------: |
| all     |   1261 |   393849910 | 603471354 |      65.3 % |
| measure |    471 |   116156815 | 144387621 |      80.4 % |

Every tool was measured again on the files with every image emptied: its base64 characters left out, so `"data":"..."` became `"data":""`.

| baseline                           |     mode |   files | total bytes | total bytes without images | images in the output |
| :--------------------------------- | -------: | ------: | ----------: | -------------------------: | -------------------: |
| zstd -19 --long=31 (measure split) |      tar | measure |    65331069 |                    6037122 |               90.8 % |
| zstd -19 --long=31                 | per-file |     all |   255801988 |                   45611482 |               82.2 % |
| zstd -19 --long=31 (measure split) | per-file | measure |    66027119 |                    6682158 |               89.9 % |

### tar with and without images

| tool                               |   files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :--------------------------------- | ------: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31 (measure split) | measure |    65331069 |        6037122 |  2.21 |                 4.68 |        1.00 |                       1.00 |                      yes |
| zli --profile lz (trained)         | measure |    67595747 |        6798667 |  2.14 |                 4.15 |        0.97 |                       0.89 |                      yes |

### per-file with and without images

| tool                               |   files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :--------------------------------- | ------: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                 |     all |   255801988 |       45611482 |  2.36 |                 4.60 |        1.00 |                       1.00 |                      yes |
| clp-s --compression-level 19       |     all |   284669900 |       52162239 |  2.12 |                 4.02 |        0.90 |                       0.87 |               json-equal |
| zstd -19 --long=31 (measure split) | measure |    66027119 |        6682158 |  2.19 |                 4.22 |        1.00 |                       1.00 |                      yes |
| zli --profile lz (trained)         | measure |    67317761 |        7115670 |  2.14 |                 3.97 |        0.98 |                       0.94 |                      yes |

## Training

| tool                       | train s | train peak MiB | dictionary bytes |
| :------------------------- | ------: | -------------: | ---------------: |
| zli --profile lz (trained) | 340.812 |          573.7 |                0 |

## Search

| tool                         |     mode | files | search s | search peak MiB | matches |
| :--------------------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31           | per-file |   all |    1.143 |            71.4 |    7364 |
| clp-s --compression-level 19 | per-file |   all |    3.733 |           195.4 |    4149 |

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
