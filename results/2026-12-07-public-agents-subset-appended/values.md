# bench run: public-agents-subset, 2026-12-07

## Machine

| machine       |                               value |
| :------------ | ----------------------------------: |
| CPU           | 12th Gen Intel(R) Core(TM) i3-12100 |
| logical cores |                                   6 |
| memory GiB    |                                31.2 |

## Tools

| tool                                     |     version | bit-exact | threads | files | train |                                                 pack |                                 unpack |                                                                                                                                                       search |
| :--------------------------------------- | ----------: | --------: | ------: | ----: | ----: | ---------------------------------------------------: | -------------------------------------: | -----------------------------------------------------------------------------------------------------------------------------------------------------------: |
| zstd -19 --long=31                       |       1.6.0 |       yes |       1 |   all |       | `zstd -q -19 --long=31 -T"$THREADS" "$IN" -o "$OUT"` | `zstd -q -d --long=31 "$IN" -o "$OUT"` | `rm -f "$OUT.failed"; { zstd -q -d -c --long=31 "$IN" \|\| : > "$OUT.failed"; } \| { grep -F -c error; test $? -le 1; } > "$OUT" && test ! -e "$OUT.failed"` |
| bench proto archive, zstd -19 per stream | bench 0.0.0 |       yes |       1 |   all |       |                                                      |                                        |                                                                                                                                                              |
| bench proto archive, zstd -9 per stream  | bench 0.0.0 |       yes |       1 |   all |       |                                                      |                                        |                                                                                                                                                              |

## Split

Seed `agentar-split-1`, 20 % measured: train files 399 (14434579 bytes), measure files 100 (85563382 bytes). Input files changed during the run: 0.

## Runs

| tool                                     |     mode | files | original bytes | dictionary bytes | total bytes | ratio | train s | pack s | unpack s | pack peak MiB | unpack peak MiB | search s | matches | identical | JSON-equal | failed |
| :--------------------------------------- | -------: | ----: | -------------: | ---------------: | ----------: | ----: | ------: | -----: | -------: | ------------: | --------------: | -------: | ------: | --------: | ---------: | -----: |
| zstd -19 --long=31                       |      tar |   all |       99997961 |                0 |     4937158 | 20.25 |         | 23.773 |    0.085 |         247.5 |            99.4 |    0.077 |    2826 |   499/499 |          0 |      0 |
| zstd -19 --long=31                       | per-file |   all |       99997961 |                0 |     6402123 | 15.62 |         | 24.313 |    0.797 |         229.8 |            81.9 |    1.087 |    2826 |   499/499 |          0 |      0 |
| bench proto archive, zstd -19 per stream | appended |   all |       99997961 |                0 |     6771293 | 14.77 |         | 23.213 |    0.395 |         451.8 |           193.0 |    0.249 |     783 |   499/499 |          0 |      0 |
| bench proto archive, zstd -9 per stream  | appended |   all |       99997961 |                0 |     7353940 | 13.60 |         | 11.411 |    0.388 |         357.3 |           193.5 |    0.246 |     783 |   499/499 |          0 |      0 |

## Appended

The files appended one by one in path order, the archive unpacked whole, three files fetched one at a time and the archive searched once.

| tool                                     |                                                                                  append |                                 unpack_archive |                                                        fetch |                                       search_archive |
| :--------------------------------------- | --------------------------------------------------------------------------------------: | ---------------------------------------------: | -----------------------------------------------------------: | ---------------------------------------------------: |
| bench proto archive, zstd -19 per stream |           `cd "$ROOT" && bench proto append --prototype fields-zstd "$ARCHIVE" "$NAME"` | `bench proto unpack-archive "$ARCHIVE" "$OUT"` | `bench proto fetch --read "$READ" "$ARCHIVE" "$NAME" "$OUT"` | `bench proto search --count "$OUT" "$ARCHIVE" error` |
| bench proto archive, zstd -9 per stream  | `cd "$ROOT" && bench proto append --prototype fields-zstd --level 9 "$ARCHIVE" "$NAME"` | `bench proto unpack-archive "$ARCHIVE" "$OUT"` | `bench proto fetch --read "$READ" "$ARCHIVE" "$NAME" "$OUT"` | `bench proto search --count "$OUT" "$ARCHIVE" error` |

| tool                                     |     file | original bytes | fetch s | fetch peak MiB | bytes read |
| :--------------------------------------- | -------: | -------------: | ------: | -------------: | ---------: |
| bench proto archive, zstd -19 per stream | smallest |           2355 |   0.007 |            5.6 |     212927 |
| bench proto archive, zstd -19 per stream |   median |          22806 |   0.008 |            5.8 |     300737 |
| bench proto archive, zstd -19 per stream |  largest |       82038213 |   0.272 |          185.6 |    3340000 |
| bench proto archive, zstd -9 per stream  | smallest |           2355 |   0.007 |            5.5 |     214392 |
| bench proto archive, zstd -9 per stream  |   median |          22806 |   0.008 |            5.7 |     302827 |
| bench proto archive, zstd -9 per stream  |  largest |       82038213 |   0.308 |          185.8 |    3849191 |

## Prototype

`bench proto` on every file: 0 of 7376 lines stored unchanged (fallback, 0.00 %), 499 bit-exact files of 499, dedup saved bytes 29029308, base64 in 0 stored strings: 0 bytes, 0 bytes as binary.

## Base64 images

All files: images 0, image bytes 0 (0.0 % of 99997961 bytes). Measure split: images 0, image bytes 0 (0.0 % of 85563382 bytes).

## Opaque base64

All files: strings 0, bytes 0 (0.0 % of 99997961 bytes). Measure split: strings 0, bytes 0 (0.0 % of 85563382 bytes).
