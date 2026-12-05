# bench report: public-agents-subset, 2026-12-04

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   4 |
| memory GiB    |                                31.2 |

## Tools

| tool                                             |     version | threads |   files |         modes | bit-exact |
| :----------------------------------------------- | ----------: | ------: | ------: | ------------: | --------: |
| zstd -19 --long=31                               |       1.6.0 |       1 |     all | tar, per-file |       yes |
| zstd -19 --long=31 (measure split)               |       1.6.0 |       1 | measure | tar, per-file |       yes |
| bench proto, zstd -19 per stream                 | bench 0.0.0 |       1 |     all | tar, per-file |       yes |
| bench proto, zstd -19 per stream (measure split) | bench 0.0.0 |       1 | measure | tar, per-file |       yes |
| bench proto, zstd -19 per stream -D 110 KiB      | bench 0.0.0 |       1 | measure | tar, per-file |       yes |

## Test set

| files   | count |    bytes |
| :------ | ----: | -------: |
| all     |   499 | 99997961 |
| measure |   100 | 85563382 |
| train   |   399 | 14434579 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all), `zstd -19 --long=31 (measure split)` (files: measure).

### tar

| tool                                             |   files | original bytes | total bytes | ratio | bits/byte | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------- | ------: | -------------: | ----------: | ----: | --------: | ----------: | -----: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                               |     all |       99997961 |     4937158 | 20.25 |     0.395 |        1.00 | 34.312 |    0.091 |         247.8 |           100.0 |       yes |
| zstd -19 --long=31 (measure split)               | measure |       85563382 |     3785207 | 22.60 |     0.354 |        1.00 | 24.663 |    0.085 |         233.5 |            86.3 |       yes |
| bench proto, zstd -19 per stream                 |     all |       99997961 |     4510507 | 22.17 |     0.361 |        1.09 | 16.672 |    0.518 |         455.1 |           329.1 |       yes |
| bench proto, zstd -19 per stream (measure split) | measure |       85563382 |     3360511 | 25.46 |     0.314 |        1.13 | 14.596 |    0.410 |         407.3 |           305.8 |       yes |
| bench proto, zstd -19 per stream -D 110 KiB      | measure |       85563382 |     3674786 | 23.28 |     0.344 |        1.03 |  9.955 |    0.431 |         408.5 |           306.2 |       yes |

### per-file

| tool                                             |   files | original bytes | total bytes | ratio | bits/byte | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------- | ------: | -------------: | ----------: | ----: | --------: | ----------: | -----: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                               |     all |       99997961 |     6402123 | 15.62 |     0.512 |        1.00 | 29.891 |    1.090 |         229.8 |            82.2 |       yes |
| zstd -19 --long=31 (measure split)               | measure |       85563382 |     4020663 | 21.28 |     0.376 |        1.00 | 24.469 |    0.280 |         230.0 |            82.7 |       yes |
| bench proto, zstd -19 per stream                 |     all |       99997961 |     6912587 | 14.47 |     0.553 |        0.93 | 18.556 |    1.368 |         305.0 |           216.2 |       yes |
| bench proto, zstd -19 per stream (measure split) | measure |       85563382 |     3779416 | 22.64 |     0.353 |        1.06 | 15.062 |    0.556 |         304.8 |           216.2 |       yes |
| bench proto, zstd -19 per stream -D 110 KiB      | measure |       85563382 |     3860757 | 22.16 |     0.361 |        1.04 | 11.806 |    0.608 |         305.8 |           216.6 |       yes |

## Base64 images

| files   | images | image bytes |    bytes | image share |
| :------ | -----: | ----------: | -------: | ----------: |
| all     |      0 |           0 | 99997961 |       0.0 % |
| measure |      0 |           0 | 85563382 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| baseline                           |     mode |   files | total bytes | total bytes without images | images in the output |
| :--------------------------------- | -------: | ------: | ----------: | -------------------------: | -------------------: |
| zstd -19 --long=31                 |      tar |     all |     4937158 |                    4937158 |                0.0 % |
| zstd -19 --long=31 (measure split) |      tar | measure |     3785207 |                    3785207 |                0.0 % |
| zstd -19 --long=31                 | per-file |     all |     6402123 |                    6402123 |                0.0 % |
| zstd -19 --long=31 (measure split) | per-file | measure |     4020663 |                    4020663 |                0.0 % |

### tar with and without images

| tool                                             |   files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------------------------- | ------: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                               |     all |     4937158 |        4937158 | 20.25 |                20.25 |        1.00 |                       1.00 |                      yes |
| zstd -19 --long=31 (measure split)               | measure |     3785207 |        3785207 | 22.60 |                22.60 |        1.00 |                       1.00 |                      yes |
| bench proto, zstd -19 per stream                 |     all |     4510507 |        4510507 | 22.17 |                22.17 |        1.09 |                       1.09 |                      yes |
| bench proto, zstd -19 per stream (measure split) | measure |     3360511 |        3360511 | 25.46 |                25.46 |        1.13 |                       1.13 |                      yes |
| bench proto, zstd -19 per stream -D 110 KiB      | measure |     3674786 |        3674786 | 23.28 |                23.28 |        1.03 |                       1.03 |                      yes |

### per-file with and without images

| tool                                             |   files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------------------------------------- | ------: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                               |     all |     6402123 |        6402123 | 15.62 |                15.62 |        1.00 |                       1.00 |                      yes |
| zstd -19 --long=31 (measure split)               | measure |     4020663 |        4020663 | 21.28 |                21.28 |        1.00 |                       1.00 |                      yes |
| bench proto, zstd -19 per stream                 |     all |     6912587 |        6912587 | 14.47 |                14.47 |        0.93 |                       0.93 |                      yes |
| bench proto, zstd -19 per stream (measure split) | measure |     3779416 |        3779416 | 22.64 |                22.64 |        1.06 |                       1.06 |                      yes |
| bench proto, zstd -19 per stream -D 110 KiB      | measure |     3860757 |        3860757 | 22.16 |                22.16 |        1.04 |                       1.04 |                      yes |

## Packed bytes per kind of stream

| tool                                             |     mode |   files |       skeleton |           values |            store |          codes |  fallback |          tar |          index | packed bytes |
| :----------------------------------------------- | -------: | ------: | -------------: | ---------------: | ---------------: | -------------: | --------: | -----------: | -------------: | -----------: |
| bench proto, zstd -19 per stream                 |      tar |     all |  12369 (0.3 %) |  455802 (10.1 %) | 3657528 (81.1 %) | 374079 (8.3 %) | 0 (0.0 %) | 8451 (0.2 %) |   2278 (0.1 %) |      4510507 |
| bench proto, zstd -19 per stream                 | per-file |     all | 271505 (3.9 %) | 1163652 (16.8 %) | 4783829 (69.2 %) | 407852 (5.9 %) | 0 (0.0 %) | 1497 (0.0 %) | 284252 (4.1 %) |      6912587 |
| bench proto, zstd -19 per stream (measure split) |      tar | measure |   8273 (0.2 %) |   319558 (9.5 %) | 2844021 (84.6 %) | 184731 (5.5 %) | 0 (0.0 %) | 2025 (0.1 %) |   1903 (0.1 %) |      3360511 |
| bench proto, zstd -19 per stream (measure split) | per-file | measure |  59045 (1.6 %) |  454789 (12.0 %) | 3016528 (79.8 %) | 191298 (5.1 %) | 0 (0.0 %) |  300 (0.0 %) |  57456 (1.5 %) |      3779416 |
| bench proto, zstd -19 per stream -D 110 KiB      |      tar | measure |   7693 (0.2 %) |   321926 (9.0 %) | 3044149 (85.5 %) | 184747 (5.2 %) | 0 (0.0 %) | 1992 (0.1 %) |   1639 (0.0 %) |      3562146 |
| bench proto, zstd -19 per stream -D 110 KiB      | per-file | measure |  12329 (0.3 %) |  422973 (11.3 %) | 3081979 (82.2 %) | 191212 (5.1 %) | 0 (0.0 %) |  300 (0.0 %) |  39324 (1.0 %) |      3748117 |

## Training

| tool                                        | train s | train peak MiB | dictionary bytes |
| :------------------------------------------ | ------: | -------------: | ---------------: |
| bench proto, zstd -19 per stream -D 110 KiB |   0.826 |           53.7 |           112640 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |      tar |   all |    0.131 |           100.0 |    2826 |
| zstd -19 --long=31 | per-file |   all |    1.580 |            82.9 |    2826 |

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
