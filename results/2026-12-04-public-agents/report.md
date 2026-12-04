# bench report: public-agents, 2026-12-04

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

| files   | count |     bytes |
| :------ | ----: | --------: |
| all     |   988 | 609750067 |
| measure |   198 | 187169885 |
| train   |   790 | 422580182 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all), `zstd -19 --long=31 (measure split)` (files: measure).

### tar

| tool                                             |   files | original bytes | total bytes | ratio | vs baseline |  pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------- | ------: | -------------: | ----------: | ----: | ----------: | ------: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                               |     all |      609750067 |    31601055 | 19.30 |        1.00 | 222.248 |    0.655 |        1185.7 |           586.8 |       yes |
| zstd -19 --long=31 (measure split)               | measure |      187169885 |     8894208 | 21.04 |        1.00 |  65.912 |    0.216 |         395.3 |           183.0 |       yes |
| bench proto, zstd -19 per stream                 |     all |      609750067 |    30652763 | 19.89 |        1.03 | 175.291 |    4.249 |        2535.7 |          1874.4 |       yes |
| bench proto, zstd -19 per stream (measure split) | measure |      187169885 |     8342851 | 22.43 |        1.07 |  51.537 |    1.730 |         808.6 |           607.4 |       yes |
| bench proto, zstd -19 per stream -D 110 KiB      | measure |      187169885 |     9036331 | 20.71 |        0.98 |  32.444 |    1.030 |         809.4 |           608.2 |       yes |

### per-file

| tool                                             |   files | original bytes | total bytes | ratio | vs baseline |  pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------------------------------------- | ------: | -------------: | ----------: | ----: | ----------: | ------: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                               |     all |      609750067 |    38670718 | 15.77 |        1.00 | 251.937 |    3.232 |         446.1 |           230.1 |       yes |
| zstd -19 --long=31 (measure split)               | measure |      187169885 |    10670645 | 17.54 |        1.00 |  63.604 |    0.735 |         245.7 |            96.6 |       yes |
| bench proto, zstd -19 per stream                 |     all |      609750067 |    39618557 | 15.39 |        0.98 | 190.191 |    4.923 |         934.2 |           692.0 |       yes |
| bench proto, zstd -19 per stream (measure split) | measure |      187169885 |    10499577 | 17.83 |        1.02 |  54.257 |    1.785 |         419.0 |           288.3 |       yes |
| bench proto, zstd -19 per stream -D 110 KiB      | measure |      187169885 |    10966802 | 17.07 |        0.97 |  35.686 |    1.379 |         386.6 |           288.9 |       yes |

## Training

| tool                                        | train s | train peak MiB | dictionary bytes |
| :------------------------------------------ | ------: | -------------: | ---------------: |
| bench proto, zstd -19 per stream -D 110 KiB |  22.789 |         1272.1 |           112640 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |      tar |   all |    0.809 |           586.7 |    9376 |
| zstd -19 --long=31 | per-file |   all |    4.686 |           230.3 |    9376 |

## Columns

- **total bytes**: the packed output plus the dictionary.
- **ratio**: (original bytes - bytes of failed files) / total bytes.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **s**: wall-clock seconds. **peak MiB**: the largest resident set (GNU time).
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
