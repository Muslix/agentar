# bench report: public-agents-rest, 2026-12-07

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                          value |
| :------------ | -----------------------------: |
| CPU           | Intel(R) Core(TM) Ultra 9 285K |
| logical cores |                             24 |
| memory GiB    |                           44.1 |

## Tools

| tool                                              |     version | threads | files |    modes | bit-exact |
| :------------------------------------------------ | ----------: | ------: | ----: | -------: | --------: |
| zstd -19 --long=31                                |       1.6.0 |       1 |   all | per-file |       yes |
| bench proto cm, context mixing per kind of stream | bench 0.0.0 |       1 |   all | per-file |       yes |

## Test set

| files   | count |     bytes |
| :------ | ----: | --------: |
| all     |   489 | 509752106 |
| measure |    98 | 102018749 |
| train   |   391 | 407733357 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### per-file

| tool                                              | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |   pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------------------------ | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -------: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                |   all |      509752106 |    32268595 | 15.80 |     0.506 |        1.00 |               - |  256.403 |    2.928 |      1.99 |      174.11 |    read |         446.1 |           230.9 |       yes |
| bench proto cm, context mixing per kind of stream |   all |      509752106 |    27449751 | 18.57 |     0.431 |        1.18 |            1.18 | 1767.729 |  895.778 |      0.29 |        0.57 | archive |        1152.1 |           702.9 |       yes |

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
| zstd -19 --long=31 | per-file |   all |    32268595 |                   32268595 |                0.0 % |                                    32268595 |                       0.0 % |

### per-file with and without images

| tool                                              | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------------------------ | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                |   all |    32268595 |       32268595 | 15.80 |                15.80 |        1.00 |                       1.00 |                      yes |
| bench proto cm, context mixing per kind of stream |   all |    27449751 |       27449751 | 18.57 |                18.57 |        1.18 |                       1.18 |                      yes |

## Packed bytes per kind of stream

| tool                                              |     mode | files |       skeleton |          values |             store |          codes |    fallback |         tar |          index | packed bytes |
| :------------------------------------------------ | -------: | ----: | -------------: | --------------: | ----------------: | -------------: | ----------: | ----------: | -------------: | -----------: |
| bench proto cm, context mixing per kind of stream | per-file |   all | 255579 (0.9 %) | 1206461 (4.4 %) | 25550551 (93.1 %) | 151996 (0.6 %) | 978 (0.0 %) | 978 (0.0 %) | 283208 (1.0 %) |     27449751 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 | per-file |   all |    3.864 |           230.6 |    6550 |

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
