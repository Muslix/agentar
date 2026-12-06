# bench report: public-agents-subset, 2026-12-06

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   6 |
| memory GiB    |                                31.2 |

## Tools

| tool                                           |     version | threads | files | modes | bit-exact |
| :--------------------------------------------- | ----------: | ------: | ----: | ----: | --------: |
| zstd -19 --long=31                             |       1.6.0 |       1 |   all |   tar |       yes |
| bench proto, zstd -3 per stream, timed, run 1  | bench 0.0.0 |       1 |   all |   tar |       yes |
| bench proto, zstd -3 per stream, timed, run 2  | bench 0.0.0 |       1 |   all |   tar |       yes |
| bench proto, zstd -19 per stream, timed, run 1 | bench 0.0.0 |       1 |   all |   tar |       yes |
| bench proto, zstd -19 per stream, timed, run 2 | bench 0.0.0 |       1 |   all |   tar |       yes |

## Test set

| files   | count |    bytes |
| :------ | ----: | -------: |
| all     |   499 | 99997961 |
| measure |   100 | 85563382 |
| train   |   399 | 14434579 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool                                           | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :--------------------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31                             |   all |       99997961 |     4937158 | 20.25 |     0.395 |        1.00 |            0.91 | 23.871 |    0.075 |      4.19 |     1325.50 | read |         247.8 |            99.5 |       yes |
| bench proto, zstd -3 per stream, timed, run 1  |   all |       99997961 |     5897824 | 16.96 |     0.472 |        0.84 |            1.00 |  1.553 |    0.473 |     64.38 |      211.34 | read |         534.4 |           359.7 |       yes |
| bench proto, zstd -3 per stream, timed, run 2  |   all |       99997961 |     5897824 | 16.96 |     0.472 |        0.84 |               - |  1.537 |    0.456 |     65.07 |      219.23 | read |         534.4 |           359.8 |       yes |
| bench proto, zstd -19 per stream, timed, run 1 |   all |       99997961 |     4510507 | 22.17 |     0.361 |        1.09 |            1.31 | 13.964 |    0.453 |      7.16 |      220.60 | read |         532.8 |           358.5 |       yes |
| bench proto, zstd -19 per stream, timed, run 2 |   all |       99997961 |     4510507 | 22.17 |     0.361 |        1.09 |            1.00 | 14.367 |    0.460 |      6.96 |      217.23 | read |         532.8 |           358.5 |       yes |

## Base64 images

| files   | images | image bytes |    bytes | image share |
| :------ | -----: | ----------: | -------: | ----------: |
| all     |      0 |           0 | 99997961 |       0.0 % |
| measure |      0 |           0 | 85563382 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| baseline           | mode | files | total bytes | total bytes without images | images in the output |
| :----------------- | ---: | ----: | ----------: | -------------------------: | -------------------: |
| zstd -19 --long=31 |  tar |   all |     4937158 |                    4937158 |                0.0 % |

### tar with and without images

| tool                                           | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :--------------------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                             |   all |     4937158 |        4937158 | 20.25 |                20.25 |        1.00 |                       1.00 |                      yes |
| bench proto, zstd -3 per stream, timed, run 1  |   all |     5897824 |        5897824 | 16.96 |                16.96 |        0.84 |                       0.84 |                      yes |
| bench proto, zstd -3 per stream, timed, run 2  |   all |     5897824 |        5897824 | 16.96 |                16.96 |        0.84 |                       0.84 |                      yes |
| bench proto, zstd -19 per stream, timed, run 1 |   all |     4510507 |        4510507 | 22.17 |                22.17 |        1.09 |                       1.09 |                      yes |
| bench proto, zstd -19 per stream, timed, run 2 |   all |     4510507 |        4510507 | 22.17 |                22.17 |        1.09 |                       1.09 |                      yes |

## Columns

- **total bytes**: the packed output plus the dictionary.
- **ratio**: (original bytes - bytes of failed files) / total bytes.
- **bits/byte**: total bytes * 8 / (original bytes - bytes of failed files), the bits spent on each byte of the files; lower is better.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **vs equally fast**: the ratio over the ratio of the smallest other third-party tool (not `bench proto`) that packed the same files in the same mode at least as fast, per byte, in the same run, whatever its verdict in **bit-exact**; above 1.00 is smaller than every such tool. `-`: no such tool.
- **s**: wall-clock seconds. **MB/s**: (original bytes - bytes of failed files) / s, in 1,000,000 bytes per second. **peak MiB**: the largest resident set (GNU time).
- **tier**: `read` when the run takes at most 10 times as long to unpack as the baseline in the same mode on the same files, per byte, in the same run; else `archive`. `-`: no such baseline.
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **packed bytes per kind of stream**: what a prototype reports about its packed output: the skeletons of the lines, the value streams, the store of long strings, the code streams, the fallback lines, the tar frame and the index, each with its framing, so they add up to the packed bytes (the dictionary not included); their share of it in parentheses.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
- **image share**: the bytes of base64 images (runs of 1000 or more base64 characters, under any key, that decode to the start of a PNG, JPEG, GIF or WebP file) over all bytes of the files. **images in the output**: (total bytes - total bytes without images) / total bytes of the baseline. **without images**: the same tool on the files with every image emptied (its base64 characters left out), compared with the baseline on those files.
