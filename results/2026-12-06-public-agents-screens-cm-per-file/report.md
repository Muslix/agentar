# bench report: public-agents-screens, 2026-12-06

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
| all     |   137 | 603471354 |
| measure |    28 | 144387621 |
| train   |   109 | 459083733 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### per-file

| tool                                              | files | original bytes | total bytes | ratio | bits/byte | vs baseline |   pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------------------------ | ----: | -------------: | ----------: | ----: | --------: | ----------: | -------: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                |   all |      603471354 |   255801988 |  2.36 |     3.391 |        1.00 |  124.271 |    1.173 |         262.3 |            70.7 |       yes |
| bench proto cm, context mixing per kind of stream |   all |      603471354 |   241077081 |  2.50 |     3.196 |        1.06 | 1547.698 |  779.793 |         440.4 |           339.3 |       yes |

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

| tool                                              | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------------------------ | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                |   all |   255801988 |       45611482 |  2.36 |                 4.60 |        1.00 |                       1.00 |                      yes |
| bench proto cm, context mixing per kind of stream |   all |   241077081 |       40966034 |  2.50 |                 5.12 |        1.06 |                       1.11 |                      yes |

## Packed bytes per kind of stream

| tool                                              |     mode | files |       skeleton |          values |              store |          codes |    fallback |         tar |          index | packed bytes |
| :------------------------------------------------ | -------: | ----: | -------------: | --------------: | -----------------: | -------------: | ----------: | ----------: | -------------: | -----------: |
| bench proto cm, context mixing per kind of stream | per-file |   all | 381621 (0.2 %) | 1491957 (0.6 %) | 238078753 (98.8 %) | 757382 (0.3 %) | 274 (0.0 %) | 274 (0.0 %) | 366820 (0.2 %) |    241077081 |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 | per-file |   all |    1.111 |            71.6 |    7364 |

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
