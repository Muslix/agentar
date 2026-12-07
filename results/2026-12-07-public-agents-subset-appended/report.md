# bench report: public-agents-subset, 2026-12-07

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   6 |
| memory GiB    |                                31.2 |

## Tools

| tool                                     |     version | threads | files |         modes | bit-exact |
| :--------------------------------------- | ----------: | ------: | ----: | ------------: | --------: |
| zstd -19 --long=31                       |       1.6.0 |       1 |   all | tar, per-file |       yes |
| bench proto archive, zstd -19 per stream | bench 0.0.0 |       1 |   all |      appended |       yes |
| bench proto archive, zstd -9 per stream  | bench 0.0.0 |       1 |   all |      appended |       yes |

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

| tool               | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31 |   all |       99997961 |     4937158 | 20.25 |     0.395 |        1.00 |               - | 23.773 |    0.085 |      4.21 |     1170.89 | read |         247.5 |            99.4 |       yes |

### per-file

| tool               | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast | pack s | unpack s | pack MB/s | unpack MB/s | tier | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -----: | -------: | --------: | ----------: | ---: | ------------: | --------------: | --------: |
| zstd -19 --long=31 |   all |       99997961 |     6402123 | 15.62 |     0.512 |        1.00 |               - | 24.313 |    0.797 |      4.11 |      125.42 | read |         229.8 |            81.9 |       yes |

### appended

| tool                                     |     mode | files | original bytes | total bytes | vs zstd file by file | pack s | unpack s | search s | tier | bit-exact |
| :--------------------------------------- | -------: | ----: | -------------: | ----------: | -------------------: | -----: | -------: | -------: | ---: | --------: |
| zstd -19 --long=31                       |      tar |   all |       99997961 |     4937158 |                 1.30 | 23.773 |    0.085 |    0.077 | read |       yes |
| zstd -19 --long=31                       | per-file |   all |       99997961 |     6402123 |                 1.00 | 24.313 |    0.797 |    1.087 | read |       yes |
| bench proto archive, zstd -19 per stream | appended |   all |       99997961 |     6771293 |                 0.95 | 23.213 |    0.395 |    0.249 | read |       yes |
| bench proto archive, zstd -9 per stream  | appended |   all |       99997961 |     7353940 |                 0.87 | 11.411 |    0.388 |    0.246 | read |       yes |

| tool                                     |     file | original bytes | fetch s | fetch peak MiB | bytes read | share of the archive |
| :--------------------------------------- | -------: | -------------: | ------: | -------------: | ---------: | -------------------: |
| bench proto archive, zstd -19 per stream | smallest |           2355 |   0.007 |            5.6 |     212927 |                3.1 % |
| bench proto archive, zstd -19 per stream |   median |          22806 |   0.008 |            5.8 |     300737 |                4.4 % |
| bench proto archive, zstd -19 per stream |  largest |       82038213 |   0.272 |          185.6 |    3340000 |               49.3 % |
| bench proto archive, zstd -9 per stream  | smallest |           2355 |   0.007 |            5.5 |     214392 |                2.9 % |
| bench proto archive, zstd -9 per stream  |   median |          22806 |   0.008 |            5.7 |     302827 |                4.1 % |
| bench proto archive, zstd -9 per stream  |  largest |       82038213 |   0.308 |          185.8 |    3849191 |               52.3 % |

## Base64 images

| files   | images | image bytes |    bytes | image share |
| :------ | -----: | ----------: | -------: | ----------: |
| all     |      0 |           0 | 99997961 |       0.0 % |
| measure |      0 |           0 | 85563382 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| files   | opaque base64 strings | opaque base64 bytes |    bytes | opaque base64 share |
| :------ | --------------------: | ------------------: | -------: | ------------------: |
| all     |                     0 |                   0 | 99997961 |               0.0 % |
| measure |                     0 |                   0 | 85563382 |               0.0 % |

The files hold no opaque base64, so without images or opaque base64 they are the files without images: opaque base64 is none of the output.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output | total bytes without images or opaque base64 | opaque base64 in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: | ------------------------------------------: | --------------------------: |
| zstd -19 --long=31 |      tar |   all |     4937158 |                    4937158 |                0.0 % |                                     4937158 |                       0.0 % |
| zstd -19 --long=31 | per-file |   all |     6402123 |                    6402123 |                0.0 % |                                     6402123 |                       0.0 % |

### tar with and without images

| tool               | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31 |   all |     4937158 |        4937158 | 20.25 |                20.25 |        1.00 |                       1.00 |                      yes |

### per-file with and without images

| tool               | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31 |   all |     6402123 |        6402123 | 15.62 |                15.62 |        1.00 |                       1.00 |                      yes |

## Search

| tool                                     |     mode | files | search s | search peak MiB | matches |
| :--------------------------------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31                       |      tar |   all |    0.077 |           100.4 |    2826 |
| zstd -19 --long=31                       | per-file |   all |    1.087 |            82.8 |    2826 |
| bench proto archive, zstd -19 per stream | appended |   all |    0.249 |           104.8 |     783 |
| bench proto archive, zstd -9 per stream  | appended |   all |    0.246 |           105.4 |     783 |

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
