# bench report: public-agents-screens, 2026-12-07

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
| all     |   137 | 603471354 |
| measure |    28 | 144387621 |
| train   |   109 | 459083733 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool               | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |  pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | ------: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31 |   all |      603471354 |   244002232 |  2.47 |     3.235 |        1.00 |               - | 314.486 |    1.330 |      1.92 |      453.64 | read |        1256.8 |           580.5 |       yes |

### per-file

| tool               | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |  pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | ------: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31 |   all |      603471354 |   255801988 |  2.36 |     3.391 |        1.00 |               - | 226.008 |    1.733 |      2.67 |      348.31 | read |         260.0 |            71.4 |       yes |

### appended

| tool                                     |     mode | files | original bytes | total bytes | vs zstd file by file |  pack s | unpack s | search s | tier | bit-exact |
| :--------------------------------------- | -------: | ----: | -------------: | ----------: | -------------------: | ------: | -------: | -------: | ---: | --------: |
| zstd -19 --long=31                       |      tar |   all |      603471354 |   244002232 |                 1.05 | 314.486 |    1.330 |    1.171 | read |       yes |
| zstd -19 --long=31                       | per-file |   all |      603471354 |   255801988 |                 1.00 | 226.008 |    1.733 |    2.298 | read |       yes |
| bench proto archive, zstd -19 per stream | appended |   all |      603471354 |   245348862 |                 1.04 | 234.868 |    2.472 |    1.538 | read |       yes |
| bench proto archive, zstd -9 per stream  | appended |   all |      603471354 |   252039191 |                 1.01 | 120.609 |    2.189 |    1.388 | read |       yes |

| tool                                     |     file | original bytes | fetch s | fetch peak MiB | bytes read | share of the archive |
| :--------------------------------------- | -------: | -------------: | ------: | -------------: | ---------: | -------------------: |
| bench proto archive, zstd -19 per stream | smallest |           1612 |   0.011 |            6.9 |     277926 |                0.1 % |
| bench proto archive, zstd -19 per stream |   median |        1499466 |   0.082 |           39.9 |    7081981 |                2.9 % |
| bench proto archive, zstd -19 per stream |  largest |       70241459 |   0.416 |          340.1 |   59938938 |               24.4 % |
| bench proto archive, zstd -9 per stream  | smallest |           1612 |   0.007 |            6.7 |     288301 |                0.1 % |
| bench proto archive, zstd -9 per stream  |   median |        1499466 |   0.067 |           40.1 |    7638619 |                3.0 % |
| bench proto archive, zstd -9 per stream  |  largest |       70241459 |   0.414 |          340.5 |   60121982 |               23.9 % |

## Base64 images

| files   | images | image bytes |     bytes | image share |
| :------ | -----: | ----------: | --------: | ----------: |
| all     |   1261 |   393849910 | 603471354 |      65.3 % |
| measure |    471 |   116156815 | 144387621 |      80.4 % |

Every tool was measured again on the files with every image emptied: its base64 characters left out, so `"data":"..."` became `"data":""`.

| files   | opaque base64 strings | opaque base64 bytes |     bytes | opaque base64 share |
| :------ | --------------------: | ------------------: | --------: | ------------------: |
| all     |                  7103 |            24051804 | 603471354 |               4.0 % |
| measure |                  1015 |             4115040 | 144387621 |               2.8 % |

The baseline was measured again on the files with every image and every opaque base64 string emptied, so `"signature":"..."` became `"signature":""`.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output | total bytes without images or opaque base64 | opaque base64 in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: | ------------------------------------------: | --------------------------: |
| zstd -19 --long=31 |      tar |   all |   244002232 |                   38372608 |               84.3 % |                                    20796583 |                       7.2 % |
| zstd -19 --long=31 | per-file |   all |   255801988 |                   45611482 |               82.2 % |                                    27971156 |                       6.9 % |

### tar with and without images

| tool               | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31 |   all |   244002232 |       38372608 |  2.47 |                 5.46 |        1.00 |                       1.00 |                      yes |

### per-file with and without images

| tool               | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31 |   all |   255801988 |       45611482 |  2.36 |                 4.60 |        1.00 |                       1.00 |                      yes |

## Search

| tool                                     |     mode | files | search s | search peak MiB | matches |
| :--------------------------------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31                       |      tar |   all |    1.171 |           580.3 |    7364 |
| zstd -19 --long=31                       | per-file |   all |    2.298 |            71.5 |    7364 |
| bench proto archive, zstd -19 per stream | appended |   all |    1.538 |           234.9 |    4149 |
| bench proto archive, zstd -9 per stream  | appended |   all |    1.388 |           237.2 |    4149 |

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
