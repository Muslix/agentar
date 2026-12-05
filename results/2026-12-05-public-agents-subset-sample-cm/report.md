# bench report: public-agents-subset-sample, 2026-12-05

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   4 |
| memory GiB    |                                31.2 |

## Tools

| tool                                              |     version | threads | files |         modes | bit-exact |
| :------------------------------------------------ | ----------: | ------: | ----: | ------------: | --------: |
| zstd -19 --long=31                                |       1.6.0 |       1 |   all | tar, per-file |       yes |
| bench proto cm, context mixing per kind of stream | bench 0.0.0 |       1 |   all | tar, per-file |       yes |
| bench proto cm, tables of up to 2^18 slots        | bench 0.0.0 |       1 |   all |           tar |       yes |
| bench proto cm, orders and match model only       | bench 0.0.0 |       1 |   all |           tar |       yes |

## Test set

| files   | count |   bytes |
| :------ | ----: | ------: |
| all     |    99 | 3525169 |
| measure |    20 |  784625 |
| train   |    79 | 2740544 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool                                              | files | original bytes | total bytes | ratio | bits/byte | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------------------------ | ----: | -------------: | ----------: | ----: | --------: | ----------: | -----: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                |   all |        3525169 |      357184 |  9.87 |     0.811 |        1.00 |  1.385 |    0.012 |          56.9 |             6.0 |       yes |
| bench proto cm, context mixing per kind of stream |   all |        3525169 |      266496 | 13.23 |     0.605 |        1.34 | 10.729 |    4.817 |         125.4 |           119.9 |       yes |
| bench proto cm, tables of up to 2^18 slots        |   all |        3525169 |      285449 | 12.35 |     0.648 |        1.25 | 13.856 |    5.808 |          36.5 |            28.3 |       yes |
| bench proto cm, orders and match model only       |   all |        3525169 |      274880 | 12.82 |     0.624 |        1.30 |  9.671 |    4.937 |          93.4 |            88.2 |       yes |

### per-file

| tool                                              | files | original bytes | total bytes | ratio | bits/byte | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------------------------ | ----: | -------------: | ----------: | ----: | --------: | ----------: | -----: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                |   all |        3525169 |      586148 |  6.01 |     1.330 |        1.00 |  2.376 |    0.474 |          11.0 |             2.6 |       yes |
| bench proto cm, context mixing per kind of stream |   all |        3525169 |      562037 |  6.27 |     1.275 |        1.04 | 16.132 |    9.735 |          27.1 |            26.5 |       yes |

## Base64 images

| files   | images | image bytes |   bytes | image share |
| :------ | -----: | ----------: | ------: | ----------: |
| all     |      0 |           0 | 3525169 |       0.0 % |
| measure |      0 |           0 |  784625 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: |
| zstd -19 --long=31 |      tar |   all |      357184 |                     357184 |                0.0 % |
| zstd -19 --long=31 | per-file |   all |      586148 |                     586148 |                0.0 % |

### tar with and without images

| tool                                              | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------------------------ | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                |   all |      357184 |         357184 |  9.87 |                 9.87 |        1.00 |                       1.00 |                      yes |
| bench proto cm, context mixing per kind of stream |   all |      266496 |         266496 | 13.23 |                13.23 |        1.34 |                       1.34 |                      yes |
| bench proto cm, tables of up to 2^18 slots        |   all |      285449 |         285449 | 12.35 |                12.35 |        1.25 |                       1.25 |                      yes |
| bench proto cm, orders and match model only       |   all |      274880 |         274880 | 12.82 |                12.82 |        1.30 |                       1.30 |                      yes |

### per-file with and without images

| tool                                              | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------------------------ | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                |   all |      586148 |         586148 |  6.01 |                 6.01 |        1.00 |                       1.00 |                      yes |
| bench proto cm, context mixing per kind of stream |   all |      562037 |         562037 |  6.27 |                 6.27 |        1.04 |                       1.04 |                      yes |

## Packed bytes per kind of stream

| tool                                              |     mode | files |      skeleton |         values |           store |         codes |    fallback |          tar |          index | packed bytes |
| :------------------------------------------------ | -------: | ----: | ------------: | -------------: | --------------: | ------------: | ----------: | -----------: | -------------: | -----------: |
| bench proto cm, context mixing per kind of stream |      tar |   all |  1815 (0.7 %) |  19904 (7.5 %) | 216904 (81.4 %) | 25263 (9.5 %) |   2 (0.0 %) | 1684 (0.6 %) |    924 (0.3 %) |       266496 |
| bench proto cm, context mixing per kind of stream | per-file |   all | 45993 (8.2 %) | 58350 (10.4 %) | 372580 (66.3 %) | 27409 (4.9 %) | 198 (0.0 %) |  198 (0.0 %) | 57309 (10.2 %) |       562037 |
| bench proto cm, tables of up to 2^18 slots        |      tar |   all |  1812 (0.6 %) |  20327 (7.1 %) | 234966 (82.3 %) | 25729 (9.0 %) |   2 (0.0 %) | 1683 (0.6 %) |    930 (0.3 %) |       285449 |
| bench proto cm, orders and match model only       |      tar |   all |  1953 (0.7 %) |  22197 (8.1 %) | 222949 (81.1 %) | 25164 (9.2 %) |   2 (0.0 %) | 1684 (0.6 %) |    931 (0.3 %) |       274880 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |      tar |   all |    0.021 |             5.9 |     502 |
| zstd -19 --long=31 | per-file |   all |    0.740 |             2.6 |     502 |

## Columns

- **total bytes**: the packed output plus the dictionary.
- **ratio**: (original bytes - bytes of failed files) / total bytes.
- **bits/byte**: total bytes * 8 / (original bytes - bytes of failed files), the bits spent on each byte of the files; lower is better.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **s**: wall-clock seconds. **peak MiB**: the largest resident set (GNU time).
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **packed bytes per kind of stream**: what a prototype reports about its packed output: the skeletons of the lines, the value streams, the store of long strings, the code streams, the fallback lines, the tar frame and the index, each with its framing, so they add up to the packed bytes (the dictionary not included); their share of it in parentheses.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
- **image share**: the bytes of base64 images (`"data":"..."` strings of 1000 or more base64 characters) over all bytes of the files. **images in the output**: (total bytes - total bytes without images) / total bytes of the baseline. **without images**: the same tool on the files with every image emptied to `"data":""`, compared with the baseline on those files.
