# bench report: public-agents-subset, 2026-12-05

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   4 |
| memory GiB    |                                31.2 |

## Tools

| tool                                                    |     version | threads |   files |         modes | bit-exact |
| :------------------------------------------------------ | ----------: | ------: | ------: | ------------: | --------: |
| zstd -19 --long=31                                      |       1.6.0 |       1 |     all | tar, per-file |       yes |
| zstd -19 --long=31 (measure split)                      |       1.6.0 |       1 | measure | tar, per-file |       yes |
| bench proto, zstd -19 per stream                        | bench 0.0.0 |       1 |     all | tar, per-file |       yes |
| bench proto, zstd -19 per stream (measure split)        | bench 0.0.0 |       1 | measure | tar, per-file |       yes |
| bench proto, zstd -19 per stream -D 110 KiB             | bench 0.0.0 |       1 | measure | tar, per-file |       yes |
| bench proto deltas, zstd -19 per stream                 | bench 0.0.0 |       1 |     all | tar, per-file |       yes |
| bench proto deltas, zstd -19 per stream (measure split) | bench 0.0.0 |       1 | measure | tar, per-file |       yes |
| bench proto deltas, zstd -19 per stream -D 110 KiB      | bench 0.0.0 |       1 | measure | tar, per-file |       yes |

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

| tool                                                    |   files | original bytes | total bytes | ratio | bits/byte | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------------------------------ | ------: | -------------: | ----------: | ----: | --------: | ----------: | -----: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                      |     all |       99997961 |     4937158 | 20.25 |     0.395 |        1.00 | 27.271 |    0.100 |         247.7 |            99.7 |       yes |
| zstd -19 --long=31 (measure split)                      | measure |       85563382 |     3785207 | 22.60 |     0.354 |        1.00 | 28.538 |    0.074 |         233.8 |            86.4 |       yes |
| bench proto, zstd -19 per stream                        |     all |       99997961 |     4510507 | 22.17 |     0.361 |        1.09 | 22.433 |    0.702 |         454.0 |           329.3 |       yes |
| bench proto, zstd -19 per stream (measure split)        | measure |       85563382 |     3360511 | 25.46 |     0.314 |        1.13 | 11.966 |    0.478 |         407.6 |           305.6 |       yes |
| bench proto, zstd -19 per stream -D 110 KiB             | measure |       85563382 |     3674786 | 23.28 |     0.344 |        1.03 | 10.814 |    0.432 |         408.1 |           306.4 |       yes |
| bench proto deltas, zstd -19 per stream                 |     all |       99997961 |     4471460 | 22.36 |     0.358 |        1.10 | 19.971 |    0.495 |         500.3 |           374.1 |       yes |
| bench proto deltas, zstd -19 per stream (measure split) | measure |       85563382 |     3327682 | 25.71 |     0.311 |        1.14 | 16.062 |    0.469 |         437.4 |           319.9 |       yes |
| bench proto deltas, zstd -19 per stream -D 110 KiB      | measure |       85563382 |     3641054 | 23.50 |     0.340 |        1.04 |  9.799 |    0.344 |         437.2 |           320.4 |       yes |

### per-file

| tool                                                    |   files | original bytes | total bytes | ratio | bits/byte | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------------------------------ | ------: | -------------: | ----------: | ----: | --------: | ----------: | -----: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                      |     all |       99997961 |     6402123 | 15.62 |     0.512 |        1.00 | 29.051 |    0.949 |         230.0 |            82.8 |       yes |
| zstd -19 --long=31 (measure split)                      | measure |       85563382 |     4020663 | 21.28 |     0.376 |        1.00 | 31.122 |    0.339 |         229.7 |            82.6 |       yes |
| bench proto, zstd -19 per stream                        |     all |       99997961 |     6912587 | 14.47 |     0.553 |        0.93 | 21.348 |    2.125 |         305.1 |           216.4 |       yes |
| bench proto, zstd -19 per stream (measure split)        | measure |       85563382 |     3779416 | 22.64 |     0.353 |        1.06 | 17.400 |    0.796 |         305.2 |           216.2 |       yes |
| bench proto, zstd -19 per stream -D 110 KiB             | measure |       85563382 |     3860757 | 22.16 |     0.361 |        1.04 | 15.098 |    0.780 |         305.1 |           216.7 |       yes |
| bench proto deltas, zstd -19 per stream                 |     all |       99997961 |     6885084 | 14.52 |     0.551 |        0.93 | 20.605 |    2.029 |         344.5 |           229.5 |       yes |
| bench proto deltas, zstd -19 per stream (measure split) | measure |       85563382 |     3750387 | 22.81 |     0.351 |        1.07 | 13.871 |    0.511 |         344.4 |           229.6 |       yes |
| bench proto deltas, zstd -19 per stream -D 110 KiB      | measure |       85563382 |     3827705 | 22.35 |     0.358 |        1.05 | 11.382 |    0.544 |         345.1 |           230.1 |       yes |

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

| tool                                                    |   files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------------------------------ | ------: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                      |     all |     4937158 |        4937158 | 20.25 |                20.25 |        1.00 |                       1.00 |                      yes |
| zstd -19 --long=31 (measure split)                      | measure |     3785207 |        3785207 | 22.60 |                22.60 |        1.00 |                       1.00 |                      yes |
| bench proto, zstd -19 per stream                        |     all |     4510507 |        4510507 | 22.17 |                22.17 |        1.09 |                       1.09 |                      yes |
| bench proto, zstd -19 per stream (measure split)        | measure |     3360511 |        3360511 | 25.46 |                25.46 |        1.13 |                       1.13 |                      yes |
| bench proto, zstd -19 per stream -D 110 KiB             | measure |     3674786 |        3674786 | 23.28 |                23.28 |        1.03 |                       1.03 |                      yes |
| bench proto deltas, zstd -19 per stream                 |     all |     4471460 |        4471460 | 22.36 |                22.36 |        1.10 |                       1.10 |                      yes |
| bench proto deltas, zstd -19 per stream (measure split) | measure |     3327682 |        3327682 | 25.71 |                25.71 |        1.14 |                       1.14 |                      yes |
| bench proto deltas, zstd -19 per stream -D 110 KiB      | measure |     3641054 |        3641054 | 23.50 |                23.50 |        1.04 |                       1.04 |                      yes |

### per-file with and without images

| tool                                                    |   files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------------------------------ | ------: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                      |     all |     6402123 |        6402123 | 15.62 |                15.62 |        1.00 |                       1.00 |                      yes |
| zstd -19 --long=31 (measure split)                      | measure |     4020663 |        4020663 | 21.28 |                21.28 |        1.00 |                       1.00 |                      yes |
| bench proto, zstd -19 per stream                        |     all |     6912587 |        6912587 | 14.47 |                14.47 |        0.93 |                       0.93 |                      yes |
| bench proto, zstd -19 per stream (measure split)        | measure |     3779416 |        3779416 | 22.64 |                22.64 |        1.06 |                       1.06 |                      yes |
| bench proto, zstd -19 per stream -D 110 KiB             | measure |     3860757 |        3860757 | 22.16 |                22.16 |        1.04 |                       1.04 |                      yes |
| bench proto deltas, zstd -19 per stream                 |     all |     6885084 |        6885084 | 14.52 |                14.52 |        0.93 |                       0.93 |                      yes |
| bench proto deltas, zstd -19 per stream (measure split) | measure |     3750387 |        3750387 | 22.81 |                22.81 |        1.07 |                       1.07 |                      yes |
| bench proto deltas, zstd -19 per stream -D 110 KiB      | measure |     3827705 |        3827705 | 22.35 |                22.35 |        1.05 |                       1.05 |                      yes |

## Packed bytes per kind of stream

| tool                                                    |     mode |   files |       skeleton |           values |            store |          codes |  fallback |          tar |          index | packed bytes |
| :------------------------------------------------------ | -------: | ------: | -------------: | ---------------: | ---------------: | -------------: | --------: | -----------: | -------------: | -----------: |
| bench proto, zstd -19 per stream                        |      tar |     all |  12369 (0.3 %) |  455802 (10.1 %) | 3657528 (81.1 %) | 374079 (8.3 %) | 0 (0.0 %) | 8451 (0.2 %) |   2278 (0.1 %) |      4510507 |
| bench proto, zstd -19 per stream                        | per-file |     all | 271505 (3.9 %) | 1163652 (16.8 %) | 4783829 (69.2 %) | 407852 (5.9 %) | 0 (0.0 %) | 1497 (0.0 %) | 284252 (4.1 %) |      6912587 |
| bench proto, zstd -19 per stream (measure split)        |      tar | measure |   8273 (0.2 %) |   319558 (9.5 %) | 2844021 (84.6 %) | 184731 (5.5 %) | 0 (0.0 %) | 2025 (0.1 %) |   1903 (0.1 %) |      3360511 |
| bench proto, zstd -19 per stream (measure split)        | per-file | measure |  59045 (1.6 %) |  454789 (12.0 %) | 3016528 (79.8 %) | 191298 (5.1 %) | 0 (0.0 %) |  300 (0.0 %) |  57456 (1.5 %) |      3779416 |
| bench proto, zstd -19 per stream -D 110 KiB             |      tar | measure |   7693 (0.2 %) |   321926 (9.0 %) | 3044149 (85.5 %) | 184747 (5.2 %) | 0 (0.0 %) | 1992 (0.1 %) |   1639 (0.0 %) |      3562146 |
| bench proto, zstd -19 per stream -D 110 KiB             | per-file | measure |  12329 (0.3 %) |  422973 (11.3 %) | 3081979 (82.2 %) | 191212 (5.1 %) | 0 (0.0 %) |  300 (0.0 %) |  39324 (1.0 %) |      3748117 |
| bench proto deltas, zstd -19 per stream                 |      tar |     all |  12369 (0.3 %) |  455802 (10.2 %) | 3618481 (80.9 %) | 374079 (8.4 %) | 0 (0.0 %) | 8451 (0.2 %) |   2278 (0.1 %) |      4471460 |
| bench proto deltas, zstd -19 per stream                 | per-file |     all | 271505 (3.9 %) | 1163652 (16.9 %) | 4756326 (69.1 %) | 407852 (5.9 %) | 0 (0.0 %) | 1497 (0.0 %) | 284252 (4.1 %) |      6885084 |
| bench proto deltas, zstd -19 per stream (measure split) |      tar | measure |   8273 (0.2 %) |   319558 (9.6 %) | 2811192 (84.5 %) | 184731 (5.6 %) | 0 (0.0 %) | 2025 (0.1 %) |   1903 (0.1 %) |      3327682 |
| bench proto deltas, zstd -19 per stream (measure split) | per-file | measure |  59045 (1.6 %) |  454789 (12.1 %) | 2987499 (79.7 %) | 191298 (5.1 %) | 0 (0.0 %) |  300 (0.0 %) |  57456 (1.5 %) |      3750387 |
| bench proto deltas, zstd -19 per stream -D 110 KiB      |      tar | measure |   7696 (0.2 %) |   322080 (9.1 %) | 3010255 (85.3 %) | 184768 (5.2 %) | 0 (0.0 %) | 1970 (0.1 %) |   1645 (0.0 %) |      3528414 |
| bench proto deltas, zstd -19 per stream -D 110 KiB      | per-file | measure |  12348 (0.3 %) |  424075 (11.4 %) | 3047725 (82.0 %) | 191231 (5.1 %) | 0 (0.0 %) |  300 (0.0 %) |  39386 (1.1 %) |      3715065 |

## Training

| tool                                               | train s | train peak MiB | dictionary bytes |
| :------------------------------------------------- | ------: | -------------: | ---------------: |
| bench proto, zstd -19 per stream -D 110 KiB        |   0.913 |           53.6 |           112640 |
| bench proto deltas, zstd -19 per stream -D 110 KiB |   1.074 |           53.2 |           112640 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |      tar |   all |    0.109 |           100.4 |    2826 |
| zstd -19 --long=31 | per-file |   all |    1.374 |            82.7 |    2826 |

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
