# bench run: public-agents-deepswe-kimi-k2, 2026-12-04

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

Seed `agentar-split-1`, 20 % measured: train files 0 (0 bytes), measure files 1 (237391034 bytes). Input files changed during the run: 0.

## Runs

| tool                             |     mode | files | original bytes | dictionary bytes | total bytes | ratio | train s |  pack s | unpack s | pack peak MiB | unpack peak MiB | search s | matches | identical | JSON-equal | failed |
| :------------------------------- | -------: | ----: | -------------: | ---------------: | ----------: | ----: | ------: | ------: | -------: | ------------: | --------------: | -------: | ------: | --------: | ---------: | -----: |
| zstd -19 --long=31               |      tar |   all |      237391034 |                0 |    16847764 | 14.09 |         | 142.236 |    0.299 |         445.8 |           231.1 |    0.354 |    2809 |       1/1 |          0 |      0 |
| zstd -19 --long=31               | per-file |   all |      237391034 |                0 |    16843926 | 14.09 |         | 110.258 |    0.283 |         446.0 |           230.7 |    0.329 |    2809 |       1/1 |          0 |      0 |
| bench proto, zstd -19 per stream |      tar |   all |      237391034 |                0 |    16891149 | 14.05 |         |  94.994 |    1.304 |        1160.9 |           918.6 |          |         |       1/1 |          0 |      0 |
| bench proto, zstd -19 per stream | per-file |   all |      237391034 |                0 |    16891030 | 14.05 |         |  99.390 |    1.099 |         934.5 |           692.3 |          |         |       1/1 |          0 |      0 |

## Prototype

`bench proto` on every file: 0 of 2809 lines stored unchanged (fallback, 0.00 %), 1 bit-exact files of 1, dedup saved bytes 22211159, base64 in 0 stored strings: 0 bytes, 0 bytes as binary.

## Base64 images

All files: images 0, image bytes 0 (0.0 % of 237391034 bytes). Measure split: images 0, image bytes 0 (0.0 % of 237391034 bytes).
