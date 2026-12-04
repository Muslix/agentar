# bench report: public-agents-claude-code-mimo, 2026-12-04

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   4 |
| memory GiB    |                                31.2 |

## Tools

| tool                             |     version | threads | files |         modes | bit-exact |
| :------------------------------- | ----------: | ------: | ----: | ------------: | --------: |
| zstd -19 --long=31               |       1.6.0 |       1 |   all | tar, per-file |       yes |
| bench proto, zstd -19 per stream | bench 0.0.0 |       1 |   all | tar, per-file |       yes |

## Test set

| files   | count |    bytes |
| :------ | ----: | -------: |
| all     |   984 | 40062976 |
| measure |   197 |  8767821 |
| train   |   787 | 31295155 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool                             | files | original bytes | total bytes | ratio | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------- | ----: | -------------: | ----------: | ----: | ----------: | -----: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31               |   all |       40062976 |     2925587 | 13.69 |        1.00 | 13.430 |    0.063 |         158.0 |            43.3 |       yes |
| bench proto, zstd -19 per stream |   all |       40062976 |     2914871 | 13.74 |        1.00 |  9.186 |    0.328 |         203.3 |           155.1 |       yes |

### per-file

| tool                             | files | original bytes | total bytes | ratio | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------- | ----: | -------------: | ----------: | ----: | ----------: | -----: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31               |   all |       40062976 |     6318308 |  6.34 |        1.00 | 16.081 |    2.837 |          19.9 |             2.7 |       yes |
| bench proto, zstd -19 per stream |   all |       40062976 |     8169214 |  4.90 |        0.77 | 12.481 |    2.755 |           9.8 |             5.4 |       yes |

## Base64 images

| files   | images | image bytes |    bytes | image share |
| :------ | -----: | ----------: | -------: | ----------: |
| all     |      0 |           0 | 40062976 |       0.0 % |
| measure |      0 |           0 |  8767821 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: |
| zstd -19 --long=31 |      tar |   all |     2925587 |                    2925587 |                0.0 % |
| zstd -19 --long=31 | per-file |   all |     6318308 |                    6318308 |                0.0 % |

### tar with and without images

| tool                             | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31               |   all |     2925587 |        2925587 | 13.69 |                13.69 |        1.00 |                       1.00 |                      yes |
| bench proto, zstd -19 per stream |   all |     2914871 |        2914871 | 13.74 |                13.74 |        1.00 |                       1.00 |                      yes |

### per-file with and without images

| tool                             | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31               |   all |     6318308 |        6318308 |  6.34 |                 6.34 |        1.00 |                       1.00 |                      yes |
| bench proto, zstd -19 per stream |   all |     8169214 |        8169214 |  4.90 |                 4.90 |        0.77 |                       0.77 |                      yes |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |      tar |   all |    0.052 |            43.4 |    5667 |
| zstd -19 --long=31 | per-file |   all |    4.379 |             2.8 |    5667 |

## Columns

- **total bytes**: the packed output plus the dictionary.
- **ratio**: (original bytes - bytes of failed files) / total bytes.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **s**: wall-clock seconds. **peak MiB**: the largest resident set (GNU time).
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
- **image share**: the bytes of base64 images (`"data":"..."` strings of 1000 or more base64 characters) over all bytes of the files. **images in the output**: (total bytes - total bytes without images) / total bytes of the baseline. **without images**: the same tool on the files with every image emptied to `"data":""`, compared with the baseline on those files.
