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
| bench proto, zstd -19 per stream   |         bench 0.0.0 |       1 |     all | tar, per-file |        yes |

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

| tool                               |   files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB |                                bit-exact |
| :--------------------------------- | ------: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ------: | ------------: | --------------: | ---------------------------------------: |
| zstd -19 --long=31                 |     all |        1000000 |      100000 | 10.00 |     0.800 |        1.00 |               - |  2.500 |    0.125 |      0.40 |        8.00 |    read |         100.0 |             8.0 |                                      yes |
| xz -9e                             |     all |        1000000 |       80000 | 12.50 |     0.640 |        1.25 |            1.13 | 30.000 |    1.500 |      0.03 |        0.67 | archive |          93.8 |            10.0 |                                      yes |
| zstd -19 --long=31 (measure split) | measure |         200000 |       25000 |  8.00 |     1.000 |        1.00 |               - |  0.500 |    0.031 |      0.40 |        6.40 |    read |          20.0 |             2.0 |                                      yes |
| zstd -19 --long=31 -D 110 KiB      | measure |         200000 |       20000 | 10.00 |     0.800 |        1.25 |            1.25 |  0.750 |    0.047 |      0.27 |        4.27 |    read |          30.0 |             3.0 |                                      yes |
| zli --profile serial -l 9          |     all |        1000000 |       90000 | 11.11 |     0.720 |        1.11 |            1.11 |  4.000 |    0.500 |      0.25 |        2.00 |    read |          80.0 |            16.0 |                                      yes |
| zli --profile lz (trained)         | measure |         200000 |             |       |           |             |                 |        |          |           |             |         |               |                 | failed: train: ended with exit status: 1 |
| bench proto, zstd -19 per stream   |     all |        1000000 |       90000 | 11.11 |     0.720 |        1.11 |               - |  1.250 |    0.125 |      0.80 |        8.00 |    read |         100.0 |             8.0 |                                      yes |

### per-file

| tool                               |   files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB |                                bit-exact |
| :--------------------------------- | ------: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ------: | ------------: | --------------: | ---------------------------------------: |
| zstd -19 --long=31                 |     all |        1000000 |      120000 |  8.33 |     0.960 |        1.00 |               - |  2.750 |    0.250 |      0.36 |        4.00 |    read |          50.0 |             4.0 |                                      yes |
| xz -9e                             |     all |        1000000 |       95000 | 10.53 |     0.760 |        1.26 |            0.66 | 31.500 |    1.750 |      0.03 |        0.57 |    read |          46.9 |             5.0 |                                      yes |
| zstd -19 --long=31 (measure split) | measure |         200000 |       30000 |  6.67 |     1.200 |        1.00 |               - |  0.625 |    0.062 |      0.32 |        3.20 |    read |          10.0 |             1.0 |                                      yes |
| zstd -19 --long=31 -D 110 KiB      | measure |         200000 |       21000 |  9.52 |     0.840 |        1.43 |            1.43 |  0.875 |    0.078 |      0.23 |        2.56 |    read |          15.0 |             1.5 |                                      yes |
| zli --profile serial -l 9          |     all |        1000000 |      110000 |  9.09 |     0.880 |        1.09 |            1.09 |  4.500 |    0.625 |      0.22 |        1.60 |    read |          40.0 |             8.0 |                               json-equal |
| zli --profile lz (trained)         | measure |         200000 |             |       |           |             |                 |        |          |           |             |         |               |                 | failed: train: ended with exit status: 1 |
| clp-s --compression-level 19       |     all |        1000000 |       60000 | 15.83 |     0.505 |        1.90 |            1.74 |  6.000 |    3.000 |      0.16 |        0.32 | archive |         200.0 |           150.0 |                            no (1 failed) |
| bench proto, zstd -19 per stream   |     all |        1000000 |      107000 |  9.35 |     0.856 |        1.12 |               - |  1.500 |    0.250 |      0.67 |        4.00 |    read |          50.0 |             4.0 |                                      yes |

## Base64 images

| files   | images | image bytes |   bytes | image share |
| :------ | -----: | ----------: | ------: | ----------: |
| all     |     40 |      300000 | 1000000 |      30.0 % |
| measure |     10 |       80000 |  200000 |      40.0 % |

Every tool was measured again on the files with every image emptied: its base64 characters left out, so `"data":"..."` became `"data":""`.

| files   | opaque base64 strings | opaque base64 bytes |   bytes | opaque base64 share |
| :------ | --------------------: | ------------------: | ------: | ------------------: |
| all     |                    25 |               50000 | 1000000 |               5.0 % |
| measure |                     5 |               10000 |  200000 |               5.0 % |

The baseline was measured again on the files with every image and every opaque base64 string emptied, so `"signature":"..."` became `"signature":""`.

| baseline                           |     mode |   files | total bytes | total bytes without images | images in the output | total bytes without images or opaque base64 | opaque base64 in the output |
| :--------------------------------- | -------: | ------: | ----------: | -------------------------: | -------------------: | ------------------------------------------: | --------------------------: |
| zstd -19 --long=31                 |      tar |     all |      100000 |                      52000 |               48.0 % |                                       47000 |                       5.0 % |
| zstd -19 --long=31 (measure split) |      tar | measure |       25000 |                      13000 |               48.0 % |                                       12000 |                       4.0 % |
| zstd -19 --long=31                 | per-file |     all |      120000 |                      64000 |               46.7 % |                                       58000 |                       5.0 % |
| zstd -19 --long=31 (measure split) | per-file | measure |       30000 |                      16000 |               46.7 % |                                       14800 |                       4.0 % |

### tar with and without images

| tool                               |   files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images |                 bit-exact without images |
| :--------------------------------- | ------: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | ---------------------------------------: |
| zstd -19 --long=31                 |     all |      100000 |          52000 | 10.00 |                13.46 |        1.00 |                       1.00 |                                      yes |
| xz -9e                             |     all |       80000 |          40000 | 12.50 |                17.50 |        1.25 |                       1.30 |                                      yes |
| zstd -19 --long=31 (measure split) | measure |       25000 |          13000 |  8.00 |                 9.23 |        1.00 |                       1.00 |                                      yes |
| zstd -19 --long=31 -D 110 KiB      | measure |       20000 |           9000 | 10.00 |                13.33 |        1.25 |                       1.44 |                                      yes |
| zli --profile serial -l 9          |     all |       90000 |          45000 | 11.11 |                15.56 |        1.11 |                       1.16 |                                      yes |
| zli --profile lz (trained)         | measure |             |                |       |                      |             |                            | failed: train: ended with exit status: 1 |
| bench proto, zstd -19 per stream   |     all |       90000 |          70000 | 11.11 |                10.00 |        1.11 |                       0.74 |                                      yes |

### per-file with and without images

| tool                               |   files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images |                 bit-exact without images |
| :--------------------------------- | ------: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | ---------------------------------------: |
| zstd -19 --long=31                 |     all |      120000 |          64000 |  8.33 |                10.94 |        1.00 |                       1.00 |                                      yes |
| xz -9e                             |     all |       95000 |                | 10.53 |                      |        1.26 |                            |  failed: pack: ended with exit status: 1 |
| zstd -19 --long=31 (measure split) | measure |       30000 |          16000 |  6.67 |                 7.50 |        1.00 |                       1.00 |                                      yes |
| zstd -19 --long=31 -D 110 KiB      | measure |       21000 |          11000 |  9.52 |                10.91 |        1.43 |                       1.45 |                                      yes |
| zli --profile serial -l 9          |     all |      110000 |          56000 |  9.09 |                12.50 |        1.09 |                       1.14 |                               json-equal |
| zli --profile lz (trained)         | measure |             |                |       |                      |             |                            | failed: train: ended with exit status: 1 |
| clp-s --compression-level 19       |     all |       60000 |          30000 | 15.83 |                22.17 |        1.90 |                       2.03 |                            no (1 failed) |
| bench proto, zstd -19 per stream   |     all |      107000 |          85000 |  9.35 |                 8.24 |        1.12 |                       0.75 |                                      yes |

## Packed bytes per kind of stream

| tool                             |     mode | files |     skeleton |         values |          store |        codes |     fallback |         tar |       index | packed bytes |
| :------------------------------- | -------: | ----: | -----------: | -------------: | -------------: | -----------: | -----------: | ----------: | ----------: | -----------: |
| bench proto, zstd -19 per stream |      tar |   all | 4000 (4.4 %) | 21000 (23.3 %) | 60000 (66.7 %) | 3000 (3.3 %) | 1500 (1.7 %) | 400 (0.4 %) | 100 (0.1 %) |        90000 |
| bench proto, zstd -19 per stream | per-file |   all | 6000 (5.6 %) | 25000 (23.4 %) | 70000 (65.4 %) | 3500 (3.3 %) | 1500 (1.4 %) |  30 (0.0 %) | 970 (0.9 %) |       107000 |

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
- **bits/byte**: total bytes * 8 / (original bytes - bytes of failed files), the bits spent on each byte of the files; lower is better.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **vs equally fast**: the ratio over the ratio of the smallest other third-party tool (not `bench proto`) that packed the same files in the same mode at least as fast, per byte, in the same run (merged runs: on the same machine), whatever its verdict in **bit-exact**; above 1.00 is smaller than every such tool. `-`: no such tool.
- **s**: wall-clock seconds. **MB/s**: (original bytes - bytes of failed files) / s, in 1,000,000 bytes per second. **peak MiB**: the largest resident set (GNU time).
- **tier**: `read` when the run takes at most 10 times as long to unpack as the baseline in the same mode on the same files, per byte, in the same run (merged runs: on the same machine); else `archive`. `-`: no such baseline.
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **packed bytes per kind of stream**: what a prototype reports about its packed output: the skeletons of the lines, the value streams, the store of long strings, the code streams, the fallback lines, the tar frame and the index, each with its framing, so they add up to the packed bytes (the dictionary not included); their share of it in parentheses.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
- **image share**: the bytes of base64 images (runs of 1000 or more base64 characters, under any key, that decode to the start of a PNG, JPEG, GIF or WebP file) over all bytes of the files. **images in the output**: (total bytes - total bytes without images) / total bytes of the baseline. **without images**: the same tool on the files with every image emptied (its base64 characters left out), compared with the baseline on those files.
- **opaque base64**: JSON string values of at least 64 base64 characters that are not images (signatures of thinking blocks, for example), as the class base64 of `bench analyze` takes them. **opaque base64 in the output**: (total bytes without images - total bytes without images or opaque base64) / total bytes of the baseline, measured on the baseline only.
