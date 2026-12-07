# bench report: invented-appended, 2026-12-07

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                  value |
| :------------ | ---------------------: |
| CPU           | Invented CPU @ 2.0 GHz |
| logical cores |                      4 |
| memory GiB    |                    7.8 |

## Tools

| tool                                     |     version | threads |   files |         modes | bit-exact |
| :--------------------------------------- | ----------: | ------: | ------: | ------------: | --------: |
| zstd -19 --long=31                       |      v1.5.7 |       1 |     all | tar, per-file |       yes |
| zstd -19 --long=31 (measure split)       |      v1.5.7 |       1 | measure | tar, per-file |       yes |
| bench proto archive, zstd -19 per stream | bench 0.0.0 |       1 |     all |      appended |       yes |
| bench proto archive, zstd -9 per stream  | bench 0.0.0 |       1 |     all |      appended |       yes |
| bench proto archive, cm per stream       | bench 0.0.0 |       1 |     all |      appended |       yes |
| bench proto archive, zstd -3 per stream  | bench 0.0.0 |       1 |     all |      appended |        no |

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

| tool                               |   files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :--------------------------------- | ------: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31                 |     all |        1000000 |      100000 | 10.00 |     0.800 |        1.00 |               - |  2.000 |    0.050 |      0.50 |       20.00 | read |         100.0 |            50.0 |       yes |
| zstd -19 --long=31 (measure split) | measure |         200000 |       22000 |  9.09 |     0.880 |        1.00 |               - |  0.500 |    0.013 |      0.40 |       16.00 | read |         100.0 |            50.0 |       yes |

### per-file

| tool                               |   files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :--------------------------------- | ------: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31                 |     all |        1000000 |      130000 |  7.69 |     1.040 |        1.00 |               - |  2.250 |    0.400 |      0.44 |        2.50 | read |         100.0 |            50.0 |       yes |
| zstd -19 --long=31 (measure split) | measure |         200000 |       27000 |  7.41 |     1.080 |        1.00 |               - |  0.500 |    0.062 |      0.40 |        3.20 | read |         100.0 |            50.0 |       yes |

### appended

| tool                                     |     mode | files | original bytes | total bytes | vs zstd file by file | pack s | unpack s | search s |    tier |                                                      bit-exact |
| :--------------------------------------- | -------: | ----: | -------------: | ----------: | -------------------: | -----: | -------: | -------: | ------: | -------------------------------------------------------------: |
| zstd -19 --long=31                       |      tar |   all |        1000000 |      100000 |                 1.30 |  2.000 |    0.050 |    0.040 |    read |                                                            yes |
| zstd -19 --long=31                       | per-file |   all |        1000000 |      130000 |                 1.00 |  2.250 |    0.400 |    0.500 |    read |                                                            yes |
| bench proto archive, zstd -19 per stream | appended |   all |        1000000 |       97500 |                 1.33 |  3.000 |    0.300 |    0.250 |    read |                                                            yes |
| bench proto archive, zstd -9 per stream  | appended |   all |        1000000 |      137000 |                 0.95 |  1.000 |    0.312 |    0.250 |    read |                                                            yes |
| bench proto archive, cm per stream       | appended |   all |        1000000 |       80000 |                 1.63 | 40.000 |    4.500 |    3.000 | archive |                                                            yes |
| bench proto archive, zstd -3 per stream  | appended |   all |        1000000 |             |                      |        |          |          |         | failed: fetch: the median file did not come back byte for byte |

| tool                                     |     file | original bytes | fetch s | fetch peak MiB | bytes read | share of the archive |
| :--------------------------------------- | -------: | -------------: | ------: | -------------: | ---------: | -------------------: |
| bench proto archive, zstd -19 per stream | smallest |           2000 |   0.008 |            5.0 |       3000 |                3.1 % |
| bench proto archive, zstd -19 per stream |   median |          50000 |   0.016 |            6.0 |      21000 |               21.5 % |
| bench proto archive, zstd -19 per stream |  largest |         400000 |   0.250 |           40.0 |      60000 |               61.5 % |
| bench proto archive, zstd -9 per stream  | smallest |           2000 |   0.008 |            5.0 |       3100 |                2.3 % |
| bench proto archive, zstd -9 per stream  |   median |          50000 |   0.016 |            6.0 |      22000 |               16.1 % |
| bench proto archive, zstd -9 per stream  |  largest |         400000 |   0.250 |           40.0 |      64000 |               46.7 % |
| bench proto archive, cm per stream       | smallest |           2000 |   0.125 |           20.0 |       2500 |                3.1 % |
| bench proto archive, cm per stream       |   median |          50000 |   0.500 |           20.0 |      18000 |               22.5 % |
| bench proto archive, cm per stream       |  largest |         400000 |   1.750 |           80.0 |      50000 |               62.5 % |

## Base64 images

Not counted: this `values.json` is older than the count of images.

## Search

| tool                                     |     mode |   files | search s | search peak MiB | matches |
| :--------------------------------------- | -------: | ------: | -------: | --------------: | ------: |
| zstd -19 --long=31                       |      tar |     all |    0.040 |             4.0 |     120 |
| zstd -19 --long=31                       | per-file |     all |    0.500 |             4.0 |     120 |
| zstd -19 --long=31 (measure split)       |      tar | measure |    0.010 |             4.0 |      30 |
| zstd -19 --long=31 (measure split)       | per-file | measure |    0.062 |             4.0 |      30 |
| bench proto archive, zstd -19 per stream | appended |     all |    0.250 |             4.0 |      40 |
| bench proto archive, zstd -9 per stream  | appended |     all |    0.250 |             4.0 |      40 |
| bench proto archive, cm per stream       | appended |     all |    3.000 |             4.0 |      40 |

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
- **appended**: the archive scenario (ADR 0001, addendum of 2026-12-06): every file appended on its own to an archive, in path order. **vs zstd file by file**: the ratio over the ratio of the baseline in mode per-file on the same files; with no failed files, the total bytes of the baseline file by file over those of the run, so 1.30 is 1.3 times smaller. The baseline as one tar and file by file is shown for comparison. In mode appended, **pack s** is the time of all appends added up, **unpack s** the whole archive unpacked at once, **search s** one search of the archive, and **tier** compares its unpack with the baseline file by file. **fetch s**, **fetch peak MiB** and **bytes read**: one file fetched from the archive, the smallest, the median and the largest by size; **share of the archive**: bytes read / total bytes.
