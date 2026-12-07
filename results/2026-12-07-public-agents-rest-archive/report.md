# bench report: public-agents-rest, 2026-12-07

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                          value |
| :------------ | -----------------------------: |
| CPU           | Intel(R) Core(TM) Ultra 9 285K |
| logical cores |                             24 |
| memory GiB    |                           44.1 |

## Tools

| tool                                     |     version | threads | files |         modes | bit-exact |
| :--------------------------------------- | ----------: | ------: | ----: | ------------: | --------: |
| zstd -19 --long=31                       |       1.6.0 |       1 |   all | tar, per-file |       yes |
| bench proto archive, zstd -19 per stream | bench 0.0.0 |       1 |   all |      appended |       yes |
| bench proto archive, zstd -9 per stream  | bench 0.0.0 |       1 |   all |      appended |       yes |

## Test set

| files   | count |     bytes |
| :------ | ----: | --------: |
| all     |   489 | 509752106 |
| measure |    98 | 102018749 |
| train   |   391 | 407733357 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool               | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |  pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | ------: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31 |   all |      509752106 |    28929623 | 17.62 |     0.454 |        1.00 |               - | 239.496 |    0.743 |      2.13 |      686.00 | read |         834.1 |           490.9 |       yes |

### per-file

| tool               | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |  pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | ------: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31 |   all |      509752106 |    32268595 | 15.80 |     0.506 |        1.00 |               - | 237.109 |    2.288 |      2.15 |      222.84 | read |         446.3 |           230.6 |       yes |

### appended

| tool                                     |     mode | files | original bytes | total bytes | vs zstd file by file |  pack s | unpack s | search s | tier | bit-exact |
| :--------------------------------------- | -------: | ----: | -------------: | ----------: | -------------------: | ------: | -------: | -------: | ---: | --------: |
| zstd -19 --long=31                       |      tar |   all |      509752106 |    28929623 |                 1.12 | 239.496 |    0.743 |    0.800 | read |       yes |
| zstd -19 --long=31                       | per-file |   all |      509752106 |    32268595 |                 1.00 | 237.109 |    2.288 |    3.075 | read |       yes |
| bench proto archive, zstd -19 per stream | appended |   all |      509752106 |    32153671 |                 1.00 | 194.507 |    2.174 |    1.078 | read |       yes |
| bench proto archive, zstd -9 per stream  | appended |   all |      509752106 |    38757483 |                 0.83 |  24.076 |    2.072 |    1.177 | read |       yes |

| tool                                     |     file | original bytes | fetch s | fetch peak MiB | bytes read | share of the archive |
| :--------------------------------------- | -------: | -------------: | ------: | -------------: | ---------: | -------------------: |
| bench proto archive, zstd -19 per stream | smallest |           2439 |   0.006 |            5.8 |     217692 |                0.7 % |
| bench proto archive, zstd -19 per stream |   median |          23724 |   0.009 |            5.9 |     269805 |                0.8 % |
| bench proto archive, zstd -19 per stream |  largest |      237391034 |   1.113 |          679.2 |   17213402 |               53.5 % |
| bench proto archive, zstd -9 per stream  | smallest |           2439 |   0.007 |            5.8 |     219244 |                0.6 % |
| bench proto archive, zstd -9 per stream  |   median |          23724 |   0.010 |            5.8 |     272146 |                0.7 % |
| bench proto archive, zstd -9 per stream  |  largest |      237391034 |   1.085 |          683.4 |   21568959 |               55.7 % |

## Base64 images

| files   | images | image bytes |     bytes | image share |
| :------ | -----: | ----------: | --------: | ----------: |
| all     |      0 |           0 | 509752106 |       0.0 % |
| measure |      0 |           0 | 102018749 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| files   | opaque base64 strings | opaque base64 bytes |     bytes | opaque base64 share |
| :------ | --------------------: | ------------------: | --------: | ------------------: |
| all     |                     0 |                   0 | 509752106 |               0.0 % |
| measure |                     0 |                   0 | 102018749 |               0.0 % |

The files hold no opaque base64, so without images or opaque base64 they are the files without images: opaque base64 is none of the output.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output | total bytes without images or opaque base64 | opaque base64 in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: | ------------------------------------------: | --------------------------: |
| zstd -19 --long=31 |      tar |   all |    28929623 |                   28929623 |                0.0 % |                                    28929623 |                       0.0 % |
| zstd -19 --long=31 | per-file |   all |    32268595 |                   32268595 |                0.0 % |                                    32268595 |                       0.0 % |

### tar with and without images

| tool               | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31 |   all |    28929623 |       28929623 | 17.62 |                17.62 |        1.00 |                       1.00 |                      yes |

### per-file with and without images

| tool               | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31 |   all |    32268595 |       32268595 | 15.80 |                15.80 |        1.00 |                       1.00 |                      yes |

## Search

| tool                                     |     mode | files | search s | search peak MiB | matches |
| :--------------------------------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31                       |      tar |   all |    0.800 |           490.9 |    6550 |
| zstd -19 --long=31                       | per-file |   all |    3.075 |           231.1 |    6550 |
| bench proto archive, zstd -19 per stream | appended |   all |    1.078 |           441.4 |    4063 |
| bench proto archive, zstd -9 per stream  | appended |   all |    1.177 |           445.2 |    4063 |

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
- **opaque base64**: JSON string values of at least 64 base64 characters that are not images (signatures of thinking blocks, for example), as the class base64 of `bench analyze` takes them. **opaque base64 in the output**: (total bytes without images - total bytes without images or opaque base64) / total bytes of the baseline, measured on the baseline only.
- **appended**: the archive scenario (ADR 0001, addendum of 2026-12-06): every file appended on its own to an archive, in path order. **vs zstd file by file**: the ratio over the ratio of the baseline in mode per-file on the same files; with no failed files, the total bytes of the baseline file by file over those of the run, so 1.30 is 1.3 times smaller. The baseline as one tar and file by file is shown for comparison. In mode appended, **pack s** is the time of all appends added up, **unpack s** the whole archive unpacked at once, **search s** one search of the archive, and **tier** compares its unpack with the baseline file by file. **fetch s**, **fetch peak MiB** and **bytes read**: one file fetched from the archive, the smallest, the median and the largest by size; **share of the archive**: bytes read / total bytes.
