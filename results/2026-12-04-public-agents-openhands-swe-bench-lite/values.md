# bench run: public-agents-openhands-swe-bench-lite, 2026-12-04

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   4 |
| memory GiB    |                                31.2 |

## Tools

| tool                             |     version | bit-exact | threads | files | train |                                                 pack |                                 unpack |                                                                                                                                                       search |
| :------------------------------- | ----------: | --------: | ------: | ----: | ----: | ---------------------------------------------------: | -------------------------------------: | -----------------------------------------------------------------------------------------------------------------------------------------------------------: |
| zstd -19 --long=31               |       1.6.0 |       yes |       1 |   all |       | `zstd -q -19 --long=31 -T"$THREADS" "$IN" -o "$OUT"` | `zstd -q -d --long=31 "$IN" -o "$OUT"` | `rm -f "$OUT.failed"; { zstd -q -d -c --long=31 "$IN" \|\| : > "$OUT.failed"; } \| { grep -F -c error; test $? -le 1; } > "$OUT" && test ! -e "$OUT.failed"` |
| bench proto, zstd -19 per stream | bench 0.0.0 |       yes |       1 |   all |       |                      `bench proto pack "$IN" "$OUT"` |      `bench proto unpack "$IN" "$OUT"` |                                                                                                                                                              |

## Split

Seed `agentar-split-1`, 20 % measured: train files 2 (235879219 bytes), measure files 1 (96416838 bytes). Input files changed during the run: 0.

## Runs

| tool                             |     mode | files | original bytes | dictionary bytes | total bytes | ratio | train s |  pack s | unpack s | pack peak MiB | unpack peak MiB | search s | matches | identical | JSON-equal | failed |
| :------------------------------- | -------: | ----: | -------------: | ---------------: | ----------: | ----: | ------: | ------: | -------: | ------------: | --------------: | -------: | ------: | --------: | ---------: | -----: |
| zstd -19 --long=31               |      tar |   all |      332296057 |                0 |    11857101 | 28.03 |         | 105.295 |    0.455 |         661.8 |           321.6 |    0.493 |     900 |       3/3 |          0 |      0 |
| zstd -19 --long=31               | per-file |   all |      332296057 |                0 |    15508484 | 21.43 |         | 111.995 |    0.394 |         363.0 |           151.2 |    0.549 |     900 |       3/3 |          0 |      0 |
| bench proto, zstd -19 per stream |      tar |   all |      332296057 |                0 |    10910443 | 30.46 |         |  66.430 |    2.237 |        1394.1 |          1033.7 |          |         |       3/3 |          0 |      0 |
| bench proto, zstd -19 per stream | per-file |   all |      332296057 |                0 |    14558313 | 22.83 |         |  81.536 |    1.548 |         596.6 |           412.6 |          |         |       3/3 |          0 |      0 |

## Prototype

`bench proto` on every file: 0 of 900 lines stored unchanged (fallback, 0.00 %), 3 bit-exact files of 3, dedup saved bytes 75670079, base64 in 0 stored strings: 0 bytes, 0 bytes as binary.

## Base64 images

All files: images 0, image bytes 0 (0.0 % of 332296057 bytes). Measure split: images 0, image bytes 0 (0.0 % of 96416838 bytes).
