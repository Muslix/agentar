# bench report: public-agents-holdout, 2026-12-07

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
| all     |   739 | 480171822 |
| measure |   148 |  81562155 |
| train   |   591 | 398609667 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### per-file

| tool                                              | files | original bytes | total bytes | ratio | bits/byte | vs baseline | vs equally fast |   pack s | unpack s | pack MB/s | unpack MB/s |    tier | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------------------------ | ----: | -------------: | ----------: | ----: | --------: | ----------: | --------------: | -------: | -------: | --------: | ----------: | ------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                |   all |      480171822 |    70527489 |  6.81 |     1.175 |        1.00 |               - |  216.938 |    4.142 |      2.21 |      115.93 |    read |         104.0 |            15.1 |       yes |
| bench proto cm, context mixing per kind of stream |   all |      480171822 |    56969458 |  8.43 |     0.949 |        1.24 |            1.24 | 1710.944 |  870.157 |      0.28 |        0.55 | archive |         177.2 |           150.2 |       yes |

## Base64 images

| files   | images | image bytes |     bytes | image share |
| :------ | -----: | ----------: | --------: | ----------: |
| all     |      7 |     2332184 | 480171822 |       0.5 % |
| measure |      0 |           0 |  81562155 |       0.0 % |

Every tool was measured again on the files with every image emptied: its base64 characters left out, so `"data":"..."` became `"data":""`.

| files   | opaque base64 strings | opaque base64 bytes |     bytes | opaque base64 share |
| :------ | --------------------: | ------------------: | --------: | ------------------: |
| all     |                  1246 |             3785830 | 480171822 |               0.8 % |
| measure |                    63 |              101140 |  81562155 |               0.1 % |

The baseline was measured again on the files with every image and every opaque base64 string emptied, so `"signature":"..."` became `"signature":""`.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output | total bytes without images or opaque base64 | opaque base64 in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: | ------------------------------------------: | --------------------------: |
| zstd -19 --long=31 | per-file |   all |    70527489 |                   68941754 |                2.2 % |                                    66048107 |                       4.1 % |

### per-file with and without images

| tool                                              | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------------------------ | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                |   all |    70527489 |       68941754 |  6.81 |                 6.93 |        1.00 |                       1.00 |                      yes |
| bench proto cm, context mixing per kind of stream |   all |    56969458 |       55545401 |  8.43 |                 8.60 |        1.24 |                       1.24 |                      yes |

## Packed bytes per kind of stream

| tool                                              |     mode | files |       skeleton |          values |             store |           codes |     fallback |          tar |          index | packed bytes |
| :------------------------------------------------ | -------: | ----: | -------------: | --------------: | ----------------: | --------------: | -----------: | -----------: | -------------: | -----------: |
| bench proto cm, context mixing per kind of stream | per-file |   all | 540568 (0.9 %) | 3878089 (6.8 %) | 46540163 (81.7 %) | 5540131 (9.7 %) | 1478 (0.0 %) | 1478 (0.0 %) | 467551 (0.8 %) |     56969458 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 | per-file |   all |    5.946 |            15.5 |   58687 |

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
