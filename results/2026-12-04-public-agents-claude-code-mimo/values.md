# bench run: public-agents-claude-code-mimo, 2026-12-04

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

Seed `agentar-split-1`, 20 % measured: train files 787 (31295155 bytes), measure files 197 (8767821 bytes). Input files changed during the run: 0.

## Runs

| tool                             |     mode | files | original bytes | dictionary bytes | total bytes | ratio | train s | pack s | unpack s | pack peak MiB | unpack peak MiB | search s | matches | identical | JSON-equal | failed |
| :------------------------------- | -------: | ----: | -------------: | ---------------: | ----------: | ----: | ------: | -----: | -------: | ------------: | --------------: | -------: | ------: | --------: | ---------: | -----: |
| zstd -19 --long=31               |      tar |   all |       40062976 |                0 |     2925587 | 13.69 |         | 13.430 |    0.063 |         158.0 |            43.3 |    0.052 |    5667 |   984/984 |          0 |      0 |
| zstd -19 --long=31               | per-file |   all |       40062976 |                0 |     6318308 |  6.34 |         | 16.081 |    2.837 |          19.9 |             2.7 |    4.379 |    5667 |   984/984 |          0 |      0 |
| bench proto, zstd -19 per stream |      tar |   all |       40062976 |                0 |     2914871 | 13.74 |         |  9.186 |    0.328 |         203.3 |           155.1 |          |         |   984/984 |          0 |      0 |
| bench proto, zstd -19 per stream | per-file |   all |       40062976 |                0 |     8169214 |  4.90 |         | 12.481 |    2.755 |           9.8 |             5.4 |          |         |   984/984 |          0 |      0 |

## Prototype

`bench proto` on every file: 0 of 14658 lines stored unchanged (fallback, 0.00 %), 984 bit-exact files of 984, dedup saved bytes 14618337, base64 in 0 stored strings: 0 bytes, 0 bytes as binary.

## Base64 images

All files: images 0, image bytes 0 (0.0 % of 40062976 bytes). Measure split: images 0, image bytes 0 (0.0 % of 8767821 bytes).
