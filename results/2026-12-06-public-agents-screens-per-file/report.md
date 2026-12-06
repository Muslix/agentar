# bench report: public-agents-screens, 2026-12-06

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   4 |
| memory GiB    |                                31.2 |

## Tools

| tool                             |                            version | threads | files |    modes | bit-exact |
| :------------------------------- | ---------------------------------: | ------: | ----: | -------: | --------: |
| zstd -19 --long=31               |                              1.6.0 |       1 |   all | per-file |       yes |
| zli --profile serial -l 9        | Demo CLI for OpenZL. Version 0.3.0 |       1 |   all | per-file |       yes |
| bench proto, zstd -19 per stream |                        bench 0.0.0 |       1 |   all | per-file |       yes |

## Test set

| files   | count |     bytes |
| :------ | ----: | --------: |
| all     |   137 | 603471354 |
| measure |    28 | 144387621 |
| train   |   109 | 459083733 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### per-file

| tool                             | files | original bytes | total bytes | ratio | bits/byte | vs baseline |  pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | ------: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31               |   all |      603471354 |   255801988 |  2.36 |     3.391 |        1.00 | 128.501 |    1.170 |         262.1 |            71.0 |       yes |
| zli --profile serial -l 9        |   all |      603471354 |   267337886 |  2.26 |     3.544 |        0.96 |   7.743 |    2.109 |         188.2 |           156.0 |       yes |
| bench proto, zstd -19 per stream |   all |      603471354 |   249527622 |  2.42 |     3.308 |        1.03 |  76.761 |    3.041 |         416.2 |           310.0 |       yes |

## Base64 images

| files   | images | image bytes |     bytes | image share |
| :------ | -----: | ----------: | --------: | ----------: |
| all     |   1261 |   393849910 | 603471354 |      65.3 % |
| measure |    471 |   116156815 | 144387621 |      80.4 % |

Every tool was measured again on the files with every image emptied: its base64 characters left out, so `"data":"..."` became `"data":""`.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: |
| zstd -19 --long=31 | per-file |   all |   255801988 |                   45611482 |               82.2 % |

### per-file with and without images

| tool                             | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31               |   all |   255801988 |       45611482 |  2.36 |                 4.60 |        1.00 |                       1.00 |                      yes |
| zli --profile serial -l 9        |   all |   267337886 |       48777295 |  2.26 |                 4.30 |        0.96 |                       0.94 |                      yes |
| bench proto, zstd -19 per stream |   all |   249527622 |       45884038 |  2.42 |                 4.57 |        1.03 |                       0.99 |                      yes |

## Packed bytes per kind of stream

| tool                             |     mode | files |       skeleton |          values |              store |           codes |  fallback |         tar |          index | packed bytes |
| :------------------------------- | -------: | ----: | -------------: | --------------: | -----------------: | --------------: | --------: | ----------: | -------------: | -----------: |
| bench proto, zstd -19 per stream | per-file |   all | 402976 (0.2 %) | 3146067 (1.3 %) | 244402169 (97.9 %) | 1205595 (0.5 %) | 0 (0.0 %) | 411 (0.0 %) | 370404 (0.1 %) |    249527622 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 | per-file |   all |    1.414 |            71.5 |    7364 |

## Columns

- **total bytes**: the packed output plus the dictionary.
- **ratio**: (original bytes - bytes of failed files) / total bytes.
- **bits/byte**: total bytes * 8 / (original bytes - bytes of failed files), the bits spent on each byte of the files; lower is better.
- **vs baseline**: the ratio over the ratio of the baseline in the same mode on the same files; 2.00 is half the size of the baseline.
- **s**: wall-clock seconds. **peak MiB**: the largest resident set (GNU time).
- **bit-exact**: per run, `yes` when every file came back byte-identical, `json-equal` when every other file came back with the same JSON records, else `no`. `(N failed)`: N files failed to pack or unpack and are left out of the sizes and times. `failed: ...`: the step that failed; the run has no numbers.
- **packed bytes per kind of stream**: what a prototype reports about its packed output: the skeletons of the lines, the value streams, the store of long strings, the code streams, the fallback lines, the tar frame and the index, each with its framing, so they add up to the packed bytes (the dictionary not included); their share of it in parentheses.
- **matches**: counted by the search of each tool, which counts different things; compare search times within a mode, and counts only between runs of the same tool.
- **image share**: the bytes of base64 images (runs of 1000 or more base64 characters, under any key, that decode to the start of a PNG, JPEG, GIF or WebP file) over all bytes of the files. **images in the output**: (total bytes - total bytes without images) / total bytes of the baseline. **without images**: the same tool on the files with every image emptied (its base64 characters left out), compared with the baseline on those files.
