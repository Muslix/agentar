# bench report: public-agents-subset, 2026-12-04

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   4 |
| memory GiB    |                                31.2 |

## Tools

| tool                                             |                            version | threads |   files |         modes |  bit-exact |
| :----------------------------------------------- | ---------------------------------: | ------: | ------: | ------------: | ---------: |
| zstd -19 --long=31                               |                              1.6.0 |       1 |     all | tar, per-file |        yes |
| xz -9e                                           |                xz (XZ Utils) 5.8.1 |       1 |     all | tar, per-file |        yes |
| zstd -19 --long=31 (measure split)               |                              1.6.0 |       1 | measure | tar, per-file |        yes |
| zstd -19 --long=31 -D 110 KiB                    |                              1.6.0 |       1 | measure | tar, per-file |        yes |
| zstd -19 --long=31 -D 1 MiB                      |                              1.6.0 |       1 | measure | tar, per-file |        yes |
| zli --profile serial -l 9                        | Demo CLI for OpenZL. Version 0.3.0 |       1 |     all | tar, per-file |        yes |
| zli --profile lz (trained)                       | Demo CLI for OpenZL. Version 0.3.0 |       1 | measure | tar, per-file |        yes |
| clp-s --compression-level 19                     |                           0.14.1-1 |       1 |     all |      per-file | json-equal |
| bench proto, zstd -19 per stream                 |                        bench 0.0.0 |       1 |     all | tar, per-file |        yes |
| bench proto, zstd -19 per stream (measure split) |                        bench 0.0.0 |       1 | measure | tar, per-file |        yes |
| bench proto, zstd -19 per stream -D 110 KiB      |                        bench 0.0.0 |       1 | measure | tar, per-file |        yes |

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

| tool                                             |   files | original bytes | total bytes | ratio | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------- | ------: | -------------: | ----------: | ----: | ----------: | -----: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                               |     all |       99997961 |     4937158 | 20.25 |        1.00 | 37.837 |    0.186 |         247.8 |           100.3 |       yes |
| xz -9e                                           |     all |       99997961 |     4641216 | 21.55 |        1.06 | 60.668 |    0.286 |         674.0 |            65.8 |       yes |
| zstd -19 --long=31 (measure split)               | measure |       85563382 |     3785207 | 22.60 |        1.00 | 31.366 |    0.097 |         233.7 |            86.2 |       yes |
| zstd -19 --long=31 -D 110 KiB                    | measure |       85563382 |     4061090 | 21.07 |        0.93 | 23.805 |    0.087 |         235.2 |            86.2 |       yes |
| zstd -19 --long=31 -D 1 MiB                      | measure |       85563382 |     4144687 | 20.64 |        0.91 | 27.054 |    0.083 |         241.8 |            86.2 |       yes |
| zli --profile serial -l 9                        |     all |       99997961 |     7300196 | 13.70 |        0.68 |  1.339 |    0.274 |         212.3 |           115.6 |       yes |
| zli --profile lz (trained)                       | measure |       85563382 |     5561971 | 15.38 |        0.68 |  0.956 |    0.138 |         181.5 |           100.2 |       yes |
| bench proto, zstd -19 per stream                 |     all |       99997961 |     4510507 | 22.17 |        1.09 | 18.092 |    0.482 |         455.1 |           357.2 |       yes |
| bench proto, zstd -19 per stream (measure split) | measure |       85563382 |     3360511 | 25.46 |        1.13 | 14.420 |    0.433 |         407.9 |           305.6 |       yes |
| bench proto, zstd -19 per stream -D 110 KiB      | measure |       85563382 |     3674786 | 23.28 |        1.03 | 10.136 |    0.444 |         408.3 |           306.0 |       yes |

### per-file

| tool                                             |   files | original bytes | total bytes | ratio | vs baseline |  pack s | unpack s | pack peak MiB | unpack peak MiB |  bit-exact |
| :----------------------------------------------- | ------: | -------------: | ----------: | ----: | ----------: | ------: | -------: | ------------: | --------------: | ---------: |
| zstd -19 --long=31                               |     all |       99997961 |     6402123 | 15.62 |        1.00 |  42.174 |    2.496 |         229.9 |            82.0 |        yes |
| xz -9e                                           |     all |       99997961 |     6161048 | 16.23 |        1.04 |  61.597 |    1.611 |         656.4 |            65.7 |        yes |
| zstd -19 --long=31 (measure split)               | measure |       85563382 |     4020663 | 21.28 |        1.00 |  33.069 |    0.405 |         229.9 |            82.8 |        yes |
| zstd -19 --long=31 -D 110 KiB                    | measure |       85563382 |     4099963 | 20.87 |        0.98 |  23.656 |    0.394 |         231.5 |            83.0 |        yes |
| zstd -19 --long=31 -D 1 MiB                      | measure |       85563382 |     4196583 | 20.39 |        0.96 |  30.564 |    0.412 |         238.1 |            83.2 |        yes |
| zli --profile serial -l 9                        |     all |       99997961 |     8543657 | 11.70 |        0.75 |   3.987 |    2.585 |         176.3 |            94.7 |        yes |
| zli --profile lz (trained)                       | measure |       85563382 |     5660608 | 15.12 |        0.71 |   1.338 |    0.528 |         174.9 |            95.7 |        yes |
| clp-s --compression-level 19                     |     all |       99997961 |     8301211 | 12.05 |        0.77 | 186.558 |    5.990 |         640.0 |           205.4 | json-equal |
| bench proto, zstd -19 per stream                 |     all |       99997961 |     6912587 | 14.47 |        0.93 |  19.532 |    1.770 |         304.3 |           216.2 |        yes |
| bench proto, zstd -19 per stream (measure split) | measure |       85563382 |     3779416 | 22.64 |        1.06 |  14.810 |    0.579 |         304.0 |           216.1 |        yes |
| bench proto, zstd -19 per stream -D 110 KiB      | measure |       85563382 |     3860757 | 22.16 |        1.04 |  11.560 |    0.553 |         304.9 |           216.6 |        yes |

## Training

| tool                                        | train s | train peak MiB | dictionary bytes |
| :------------------------------------------ | ------: | -------------: | ---------------: |
| zstd -19 --long=31 -D 110 KiB               |  20.307 |           31.3 |           112640 |
| zstd -19 --long=31 -D 1 MiB                 |  25.748 |          111.0 |           262930 |
| zli --profile lz (trained)                  | 308.950 |           57.1 |                0 |
| bench proto, zstd -19 per stream -D 110 KiB |   0.904 |           53.0 |           112640 |

## Search

| tool                         |     mode | files | search s | search peak MiB | matches |
| :--------------------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31           |      tar |   all |    0.192 |           100.3 |    2826 |
| zstd -19 --long=31           | per-file |   all |    3.945 |            82.8 |    2826 |
| clp-s --compression-level 19 | per-file |   all |    5.531 |           173.1 |     783 |

## Columns

- **total bytes**: the packed output plus the dictionary.
- **ratio**: (original bytes - bytes of failed files) / total bytes.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **s**: wall-clock seconds. **peak MiB**: the largest resident set (GNU time).
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
