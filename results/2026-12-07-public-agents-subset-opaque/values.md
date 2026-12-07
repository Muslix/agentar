# bench run: public-agents-subset, 2026-12-07

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   6 |
| memory GiB    |                                31.2 |

## Tools

| tool               | version | bit-exact | threads | files | train |                                                 pack |                                 unpack |                                                                                                                                                       search |
| :----------------- | ------: | --------: | ------: | ----: | ----: | ---------------------------------------------------: | -------------------------------------: | -----------------------------------------------------------------------------------------------------------------------------------------------------------: |
| zstd -19 --long=31 |   1.6.0 |       yes |       1 |   all |       | `zstd -q -19 --long=31 -T"$THREADS" "$IN" -o "$OUT"` | `zstd -q -d --long=31 "$IN" -o "$OUT"` | `rm -f "$OUT.failed"; { zstd -q -d -c --long=31 "$IN" \|\| : > "$OUT.failed"; } \| { grep -F -c error; test $? -le 1; } > "$OUT" && test ! -e "$OUT.failed"` |

## Split

Seed `agentar-split-1`, 20 % measured: train files 399 (14434579 bytes), measure files 100 (85563382 bytes). Input files changed during the run: 0.

## Runs

| tool               |     mode | files | original bytes | dictionary bytes | total bytes | ratio | train s | pack s | unpack s | pack peak MiB | unpack peak MiB | search s | matches | identical | JSON-equal | failed |
| :----------------- | -------: | ----: | -------------: | ---------------: | ----------: | ----: | ------: | -----: | -------: | ------------: | --------------: | -------: | ------: | --------: | ---------: | -----: |
| zstd -19 --long=31 |      tar |   all |       99997961 |                0 |     4937158 | 20.25 |         | 28.066 |    0.084 |         247.7 |            99.7 |    0.088 |    2826 |   499/499 |          0 |      0 |
| zstd -19 --long=31 | per-file |   all |       99997961 |                0 |     6402123 | 15.62 |         | 26.274 |    0.842 |         229.8 |            82.8 |    1.123 |    2826 |   499/499 |          0 |      0 |

## Prototype

`bench proto` on every file: 0 of 7376 lines stored unchanged (fallback, 0.00 %), 499 bit-exact files of 499, dedup saved bytes 29029308, base64 in 0 stored strings: 0 bytes, 0 bytes as binary.

## Base64 images

All files: images 0, image bytes 0 (0.0 % of 99997961 bytes). Measure split: images 0, image bytes 0 (0.0 % of 85563382 bytes).

## Opaque base64

All files: strings 0, bytes 0 (0.0 % of 99997961 bytes). Measure split: strings 0, bytes 0 (0.0 % of 85563382 bytes).
