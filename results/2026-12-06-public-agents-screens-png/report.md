# bench report: public-agents-screens-png, 2026-12-06

Made by `bench report`, which `bench run` also runs at its end, from the `values.json` next to this file. How each value is measured: `docs/measuring.md` in the agentar repository.

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   6 |
| memory GiB    |                                31.2 |

## Tools

| tool               |                                                    version | threads | files |         modes | bit-exact |
| :----------------- | ---------------------------------------------------------: | ------: | ----: | ------------: | --------: |
| zstd -19 --long=31 |                                                      1.6.0 |       1 |   all | tar, per-file |       yes |
| preflate-container | preflate-rs 0.8.0 4c1c8332eac4dd2b19fbd083907cab080cb017de |       1 |   all |      per-file |       yes |

## Test set

| files   | count |     bytes |
| :------ | ----: | --------: |
| all     |   539 | 202454531 |
| measure |   108 |  32937058 |
| train   |   431 | 169517473 |

The measure split is 20 % of the files, chosen with the seed `agentar-split-1`; the train split trains the dictionaries. Input files changed during the run: 0.

## Sizes and times

Baseline of `vs baseline`: `zstd -19 --long=31` (files: all).

### tar

| tool               | files | original bytes | total bytes | ratio | bits/byte | vs baseline | pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | -----: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31 |   all |      202454531 |   185564213 |  1.09 |     7.333 |        1.00 | 59.808 |    0.297 |         522.0 |           198.0 |       yes |

### per-file

| tool               | files | original bytes | total bytes | ratio | bits/byte | vs baseline |  pack s | unpack s | pack peak MiB | unpack peak MiB | bit-exact |
| :----------------- | ----: | -------------: | ----------: | ----: | --------: | ----------: | ------: | -------: | ------------: | --------------: | --------: |
| zstd -19 --long=31 |   all |      202454531 |   190100730 |  1.06 |     7.512 |        1.00 |  26.206 |    1.348 |          96.9 |             8.7 |       yes |
| preflate-container |   all |      202454531 |   119102297 |  1.70 |     4.706 |        1.60 | 133.186 |   19.369 |         134.0 |            82.1 |       yes |

## Base64 images

| files   | images | image bytes |     bytes | image share |
| :------ | -----: | ----------: | --------: | ----------: |
| all     |      0 |           0 | 202454531 |       0.0 % |
| measure |      0 |           0 |  32937058 |       0.0 % |

The files hold no image, so without images they are the same files and were not measured again: the numbers without images are those with them.

| baseline           |     mode | files | total bytes | total bytes without images | images in the output |
| :----------------- | -------: | ----: | ----------: | -------------------------: | -------------------: |
| zstd -19 --long=31 |      tar |   all |   185564213 |                  185564213 |                0.0 % |
| zstd -19 --long=31 | per-file |   all |   190100730 |                  190100730 |                0.0 % |

### tar with and without images

| tool               | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31 |   all |   185564213 |      185564213 |  1.09 |                 1.09 |        1.00 |                       1.00 |                      yes |

### per-file with and without images

| tool               | files | total bytes | without images | ratio | ratio without images | vs baseline | vs baseline without images | bit-exact without images |
| :----------------- | ----: | ----------: | -------------: | ----: | -------------------: | ----------: | -------------------------: | -----------------------: |
| zstd -19 --long=31 |   all |   190100730 |      190100730 |  1.06 |                 1.06 |        1.00 |                       1.00 |                      yes |
| preflate-container |   all |   119102297 |      119102297 |  1.70 |                 1.70 |        1.60 |                       1.60 |                      yes |

## Search

| tool               |     mode | files | search s | search peak MiB | matches |
| :----------------- | -------: | ----: | -------: | --------------: | ------: |
| zstd -19 --long=31 |      tar |   all |    0.255 |           198.0 |       0 |
| zstd -19 --long=31 | per-file |   all |    1.804 |             9.5 |       0 |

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
