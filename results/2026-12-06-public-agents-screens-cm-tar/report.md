# bench report: public-agents-screens, 2026-12-06

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                          value |
| :------------ | -----------------------------: |
| CPU           | Intel(R) Core(TM) Ultra 9 285K |
| logical cores |                             24 |
| memory GiB    |                           44.1 |

## Tools

| tool                                              |     version | threads | files | modes | bit-exact |
| :------------------------------------------------ | ----------: | ------: | ----: | ----: | --------: |
| zstd -19 --long=31                                |       1.6.0 |       1 |   all |   tar |       yes |
| bench proto cm, context mixing per kind of stream | bench 0.0.0 |       1 |   all |   tar |       yes |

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

| tool                                              | files | original bytes | total bytes | ratio | bits/byte | vs baseline |   pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :------------------------------------------------ | ----: | -------------: | ----------: | ----: | --------: | ----------: | -------: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31                                |   all |      603471354 |   244002232 |  2.47 |     3.235 |        1.00 |  162.240 |    0.640 |        1252.0 |           579.5 |       yes |
| bench proto cm, context mixing per kind of stream |   all |      603471354 |   230937077 |  2.61 |     3.061 |        1.06 | 1439.885 |  729.856 |        3502.0 |          2540.3 |       yes |

## Base64 images

| files   | images | image bytes |     bytes | image share |
| :------ | -----: | ----------: | --------: | ----------: |
| all     |   1261 |   393849910 | 603471354 |      65.3 % |
| measure |    471 |   116156815 | 144387621 |      80.4 % |

Every tool was measured again on the files with every image emptied: its base64 characters left out, so `"data":"..."` became `"data":""`.

| baseline           | mode | files | total bytes | total bytes without images | images in the output |
| :----------------- | ---: | ----: | ----------: | -------------------------: | -------------------: |
| zstd -19 --long=31 |  tar |   all |   244002232 |                   38372608 |               84.3 % |

### tar with and without images

| tool                                              | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :------------------------------------------------ | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31                                |   all |   244002232 |       38372608 |  2.47 |                 5.46 |        1.00 |                       1.00 |                      yes |
| bench proto cm, context mixing per kind of stream |   all |   230937077 |       35186858 |  2.61 |                 5.96 |        1.06 |                       1.09 |                      yes |

## Packed bytes per kind of stream

| tool                                              | mode | files |       skeleton |          values |              store |          codes |  fallback |          tar |          index | packed bytes |
| :------------------------------------------------ | ---: | ----: | -------------: | --------------: | -----------------: | -------------: | --------: | -----------: | -------------: | -----------: |
| bench proto cm, context mixing per kind of stream |  tar |   all | 250460 (0.1 %) | 1220686 (0.5 %) | 228572200 (99.0 %) | 755240 (0.3 %) | 2 (0.0 %) | 4101 (0.0 %) | 134388 (0.1 %) |    230937077 |

## Search

| tool               | mode | files | search s | search peak MiB | matches |
| :----------------- | ---: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |  tar |   all |    0.600 |           580.1 |    7364 |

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
