# bench run: public-agents-subset-sample, 2026-12-04

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   4 |
| memory GiB    |                                31.2 |

## Tools

| tool                           |                                                                 version | bit-exact | threads | files | train |                                                                                                             pack |                                                                                                                                                                              unpack |                                                                                                                                                       search |
| :----------------------------- | ----------------------------------------------------------------------: | --------: | ------: | ----: | ----: | ---------------------------------------------------------------------------------------------------------------: | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------: | -----------------------------------------------------------------------------------------------------------------------------------------------------------: |
| zstd -19 --long=31             |                                                                   1.6.0 |       yes |       1 |   all |       |                                                             `zstd -q -19 --long=31 -T"$THREADS" "$IN" -o "$OUT"` |                                                                                                                                              `zstd -q -d --long=31 "$IN" -o "$OUT"` | `rm -f "$OUT.failed"; { zstd -q -d -c --long=31 "$IN" \|\| : > "$OUT.failed"; } \| { grep -F -c error; test $? -le 1; } > "$OUT" && test ! -e "$OUT.failed"` |
| xz -9e                         |                                                     xz (XZ Utils) 5.8.1 |       yes |       1 |   all |       |                                                                          `xz -9e -T"$THREADS" -c "$IN" > "$OUT"` |                                                                                                                                                           `xz -d -c "$IN" > "$OUT"` |                                                                                                                                                              |
| brotli -q 11 --large_window=30 |                                                            brotli 1.1.0 |       yes |       1 |   all |       |                                                               `brotli -c -q 11 --large_window=30 "$IN" > "$OUT"` |                                                                                                                                                       `brotli -d -c "$IN" > "$OUT"` |                                                                                                                                                              |
| bsc -b1024 -e2                 | This is bsc, Block Sorting Compressor. Version 3.4.1, 18 November 2026. |       yes |       1 |   all |       |                                                                                  `bsc e "$IN" "$OUT" -b1024 -e2` |                                                                                                                                                                `bsc d "$IN" "$OUT"` |                                                                                                                                                              |
| 7z -m0=PPMd -mx=9              |                                                    25.01+dfsg-1~deb13u2 |       yes |       1 |   all |       | `rm -f "$OUT.7z" && 7z a -t7z -m0=PPMd -mx=9 -mmt="$THREADS" -bso0 -bsp0 "$OUT.7z" "$IN" && mv "$OUT.7z" "$OUT"` |                                                                                                                                                     `7z e -so -bsp0 "$IN" > "$OUT"` |                                                                                                                                                              |
| zpaq -m5                       |                                                           7.15+repack-1 |       yes |       1 |   all |       |                        `rm -f "$OUT.zpaq" && zpaq a "$OUT.zpaq" "$IN" -m5 -t"$THREADS" && mv "$OUT.zpaq" "$OUT"` | `rm -rf "$OUT.d" "$OUT.zpaq" && ln "$IN" "$OUT.zpaq" && zpaq x "$OUT.zpaq" -to "$OUT.d" -t"$THREADS" && find "$OUT.d" -type f -exec mv {} "$OUT" \; && rm -rf "$OUT.d" "$OUT.zpaq"` |                                                                                                                                                              |
| paq8px -8                      |                                             paq8px data compressor v217 |       yes |       1 |   all |       |                                                                                         `paq8px -8 "$IN" "$OUT"` |                                                                                                                                                            `paq8px -d "$IN" "$OUT"` |                                                                                                                                                              |

## Split

Seed `agentar-split-1`, 20 % measured: train files 79 (2740544 bytes), measure files 20 (784625 bytes). Input files changed during the run: 0.

## Runs

| tool                           |     mode | files | original bytes | dictionary bytes | total bytes | ratio | train s |  pack s | unpack s | pack peak MiB | unpack peak MiB | search s | matches | identical | JSON-equal | failed |
| :----------------------------- | -------: | ----: | -------------: | ---------------: | ----------: | ----: | ------: | ------: | -------: | ------------: | --------------: | -------: | ------: | --------: | ---------: | -----: |
| zstd -19 --long=31             |      tar |   all |        3525169 |                0 |      357184 |  9.87 |         |   1.239 |    0.015 |          56.7 |             5.9 |    0.023 |     502 |     99/99 |          0 |      0 |
| zstd -19 --long=31             | per-file |   all |        3525169 |                0 |      586148 |  6.01 |         |   1.839 |    0.403 |          11.1 |             2.6 |    0.650 |     502 |     99/99 |          0 |      0 |
| xz -9e                         |      tar |   all |        3525169 |                0 |      342556 | 10.29 |         |   1.622 |    0.036 |          90.4 |             5.0 |          |         |     99/99 |          0 |      0 |
| xz -9e                         | per-file |   all |        3525169 |                0 |      582292 |  6.05 |         |   2.496 |    0.455 |          39.8 |             2.1 |          |         |     99/99 |          0 |      0 |
| brotli -q 11 --large_window=30 |      tar |   all |        3525169 |                0 |      334456 | 10.54 |         |   6.265 |    0.011 |          52.3 |             6.1 |          |         |     99/99 |          0 |      0 |
| brotli -q 11 --large_window=30 | per-file |   all |        3525169 |                0 |      526632 |  6.69 |         |   5.445 |    0.323 |          13.9 |             2.4 |          |         |     99/99 |          0 |      0 |
| bsc -b1024 -e2                 |      tar |   all |        3525169 |                0 |      329546 | 10.70 |         |   0.125 |    0.096 |          12.4 |            11.3 |          |         |     99/99 |          0 |      0 |
| bsc -b1024 -e2                 | per-file |   all |        3525169 |                0 |      597614 |  5.90 |         |   0.443 |    0.441 |           3.9 |             3.7 |          |         |     99/99 |          0 |      0 |
| 7z -m0=PPMd -mx=9              |      tar |   all |        3525169 |                0 |      340437 | 10.35 |         |   0.512 |    0.468 |          70.8 |            70.5 |          |         |     99/99 |          0 |      0 |
| 7z -m0=PPMd -mx=9              | per-file |   all |        3525169 |                0 |      842356 |  4.18 |         |   1.229 |    1.070 |          13.8 |            14.2 |          |         |     99/99 |          0 |      0 |
| zpaq -m5                       |      tar |   all |        3525169 |                0 |      267256 | 13.19 |         |   9.228 |    9.227 |         130.1 |           130.6 |          |         |     99/99 |          0 |      0 |
| zpaq -m5                       | per-file |   all |        3525169 |                0 |      598226 |  5.89 |         |  15.972 |   16.228 |          90.3 |            90.3 |          |         |     99/99 |          0 |      0 |
| paq8px -8                      |      tar |   all |        3525169 |                0 |      182913 | 19.27 |         | 600.988 |  539.442 |        2293.6 |          2436.5 |          |         |     99/99 |          0 |      0 |

## Prototype

`bench proto` on every file: 0 of 1379 lines stored unchanged (fallback, 0.00 %), 99 bit-exact files of 99, dedup saved bytes 1009597, base64 in 0 stored strings: 0 bytes, 0 bytes as binary.

## Base64 images

All files: images 0, image bytes 0 (0.0 % of 3525169 bytes). Measure split: images 0, image bytes 0 (0.0 % of 784625 bytes).
