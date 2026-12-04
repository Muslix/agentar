# bench report: invented, 2026-12-04

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                  value |
| :------------ | ---------------------: |
| CPU           | Invented CPU @ 2.0 GHz |
| logical cores |                      4 |
| memory GiB    |                    7.8 |

## Tools

| tool                               |             version | threads |   files |         modes |  bit-exact |
| :--------------------------------- | ------------------: | ------: | ------: | ------------: | ---------: |
| zstd -19 --long=31                 |              v1.5.7 |       1 |     all | tar, per-file |        yes |
| xz -9e                             | xz (XZ Utils) 5.8.1 |       1 |     all | tar, per-file |        yes |
| zstd -19 --long=31 (measure split) |              v1.5.7 |       1 | measure | tar, per-file |        yes |
| zstd -19 --long=31 -D 110 KiB      |              v1.5.7 |       1 | measure | tar, per-file |        yes |
| zli --profile serial -l 9          |      zli invented-1 |       1 |     all | tar, per-file | json-equal |
| zli --profile lz (trained)         |      zli invented-1 |       1 | measure | tar, per-file |            |
| clp-s --compression-level 19       |             0.4.0-1 |       1 |     all |      per-file |         no |

## Test set

| files   | count |   bytes |
| :------ | ----: | ------: |
| all     |    10 | 1000000 |
| measure |     2 |  200000 |
| train   |     8 |  800000 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all), `zstd -19 --long=31 (measure split)` (files: measure).

### tar

| tool                               |   files | original bytes | total bytes | ratio | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB |                                bit-exact |
| :--------------------------------- | ------: | -------------: | ----------: | ----: | ----------: | -----: | -------: | ------------: | --------------: | ---------------------------------------: |
| zstd -19 --long=31                 |     all |        1000000 |      100000 | 10.00 |        1.00 |  2.500 |    0.125 |         100.0 |             8.0 |                                      yes |
| xz -9e                             |     all |        1000000 |       80000 | 12.50 |        1.25 | 30.000 |    1.500 |          93.8 |            10.0 |                                      yes |
| zstd -19 --long=31 (measure split) | measure |         200000 |       25000 |  8.00 |        1.00 |  0.500 |    0.031 |          20.0 |             2.0 |                                      yes |
| zstd -19 --long=31 -D 110 KiB      | measure |         200000 |       20000 | 10.00 |        1.25 |  0.750 |    0.047 |          30.0 |             3.0 |                                      yes |
| zli --profile serial -l 9          |     all |        1000000 |       90000 | 11.11 |        1.11 |  4.000 |    0.500 |          80.0 |            16.0 |                                      yes |
| zli --profile lz (trained)         | measure |         200000 |             |       |             |        |          |               |                 | failed: train: ended with exit status: 1 |

### per-file

| tool                               |   files | original bytes | total bytes | ratio | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB |                                bit-exact |
| :--------------------------------- | ------: | -------------: | ----------: | ----: | ----------: | -----: | -------: | ------------: | --------------: | ---------------------------------------: |
| zstd -19 --long=31                 |     all |        1000000 |      120000 |  8.33 |        1.00 |  2.750 |    0.250 |          50.0 |             4.0 |                                      yes |
| xz -9e                             |     all |        1000000 |       95000 | 10.53 |        1.26 | 31.500 |    1.750 |          46.9 |             5.0 |                                      yes |
| zstd -19 --long=31 (measure split) | measure |         200000 |       30000 |  6.67 |        1.00 |  0.625 |    0.062 |          10.0 |             1.0 |                                      yes |
| zstd -19 --long=31 -D 110 KiB      | measure |         200000 |       21000 |  9.52 |        1.43 |  0.875 |    0.078 |          15.0 |             1.5 |                                      yes |
| zli --profile serial -l 9          |     all |        1000000 |      110000 |  9.09 |        1.09 |  4.500 |    0.625 |          40.0 |             8.0 |                               json-equal |
| zli --profile lz (trained)         | measure |         200000 |             |       |             |        |          |               |                 | failed: train: ended with exit status: 1 |
| clp-s --compression-level 19       |     all |        1000000 |       60000 | 15.83 |        1.90 |  6.000 |    3.000 |         200.0 |           150.0 |                            no (1 failed) |

## Training

| tool                          | train s | train peak MiB | dictionary bytes |
| :---------------------------- | ------: | -------------: | ---------------: |
| zstd -19 --long=31 -D 110 KiB |  12.500 |           64.0 |             5000 |

## Search

| tool                         |     mode | files | search s | search peak MiB | matches |
| :--------------------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31           |      tar |   all |    0.250 |             4.0 |      42 |
| zstd -19 --long=31           | per-file |   all |    0.375 |             2.0 |      42 |
| clp-s --compression-level 19 | per-file |   all |    0.125 |            64.0 |      17 |

## Columns

- **total bytes**: the packed output plus the dictionary.
- **ratio**: (original bytes - bytes of failed files) / total bytes.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **s**: wall-clock seconds. **peak MiB**: the largest resident set (GNU time).
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
