# bench report: public-agents-openhands-swe-bench-lite, 2026-12-04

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

| files   | count |     bytes |
| :------ | ----: | --------: |
| all     |     3 | 332296057 |
| measure |     1 |  96416838 |
| train   |     2 | 235879219 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool                             | files | original bytes | total bytes | ratio | vs baseline |  pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------- | ----: | -------------: | ----------: | ----: | ----------: | ------: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31               |   all |      332296057 |    11857101 | 28.03 |        1.00 | 105.295 |    0.455 |         661.8 |           321.6 |       yes |
| bench proto, zstd -19 per stream |   all |      332296057 |    10910443 | 30.46 |        1.09 |  66.430 |    2.237 |        1394.1 |          1033.7 |       yes |

### per-file

| tool                             | files | original bytes | total bytes | ratio | vs baseline |  pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------- | ----: | -------------: | ----------: | ----: | ----------: | ------: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31               |   all |      332296057 |    15508484 | 21.43 |        1.00 | 111.995 |    0.394 |         363.0 |           151.2 |       yes |
| bench proto, zstd -19 per stream |   all |      332296057 |    14558313 | 22.83 |        1.07 |  81.536 |    1.548 |         596.6 |           412.6 |       yes |

## Base64 images

| files   | images | image bytes |     bytes | image share |
| :------ | -----: | ----------: | --------: | ----------: |
| all     |      0 |           0 | 332296057 |       0.0 % |
| measure |      0 |           0 |  96416838 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: |
| zstd -19 --long=31 |      tar |   all |    11857101 |                   11857101 |                0.0 % |
| zstd -19 --long=31 | per-file |   all |    15508484 |                   15508484 |                0.0 % |

### tar with and without images

| tool                             | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31               |   all |    11857101 |       11857101 | 28.03 |                28.03 |        1.00 |                       1.00 |                      yes |
| bench proto, zstd -19 per stream |   all |    10910443 |       10910443 | 30.46 |                30.46 |        1.09 |                       1.09 |                      yes |

### per-file with and without images

| tool                             | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31               |   all |    15508484 |       15508484 | 21.43 |                21.43 |        1.00 |                       1.00 |                      yes |
| bench proto, zstd -19 per stream |   all |    14558313 |       14558313 | 22.83 |                22.83 |        1.07 |                       1.07 |                      yes |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |      tar |   all |    0.493 |           321.4 |     900 |
| zstd -19 --long=31 | per-file |   all |    0.549 |           151.2 |     900 |

## Columns

- **total bytes**: the packed output plus the dictionary.
- **ratio**: (original bytes - bytes of failed files) / total bytes.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **s**: wall-clock seconds. **peak MiB**: the largest resident set (GNU time).
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
- **image share**: the bytes of base64 images (`"data":"..."` strings of 1000 or more base64 characters) over all bytes of the files. **images in the output**: (total bytes - total bytes without images) / total bytes of the baseline. **without images**: the same tool on the files with every image emptied to `"data":""`, compared with the baseline on those files.
