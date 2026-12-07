# bench run: demo\|set, 2026-12-04

## Machine

| machine       |        value |
| :------------ | -----------: |
| CPU           | Invented CPU |
| logical cores |            4 |
| memory GiB    |          7.6 |

## Tools

| tool                |     version | bit-exact | threads |   files |               train |         pack |    unpack |                        search |
| :------------------ | ----------: | --------: | ------: | ------: | ------------------: | -----------: | --------: | ----------------------------: |
| zstd -D             |          v1 |        no |       1 | measure | `zstd --train \| x` | `zstd "$IN"` | `zstd -d` | `zstd -dc "$IN" \| grep -c x` |
| bench proto archive | bench 0.0.0 |       yes |       1 |     all |                     |              |           |                               |

## Split

Seed `agentar-split-1`, 20 % measured: train files 2 (30 bytes), measure files 1 (30 bytes). Input files changed during the run: 0.

## Runs

| tool                |     mode |   files | original bytes | dictionary bytes | total bytes | ratio | train s | pack s | unpack s | pack peak MiB | unpack peak MiB | search s | matches |                               identical | JSON-equal |                                failed |
| :------------------ | -------: | ------: | -------------: | ---------------: | ----------: | ----: | ------: | -----: | -------: | ------------: | --------------: | -------: | ------: | --------------------------------------: | ---------: | ------------------------------------: |
| zstd -D             |      tar | measure |           3000 |              100 |        1000 |  2.50 |   0.500 |  1.250 |    0.062 |           1.5 |             1.0 |    0.250 |       7 |                                     1/3 |          1 | 1 (unpack: ended with exit status: 2) |
| zstd -D             | per-file |     all |           3000 |                  |             |       |         |        |          |               |                 |          |         | failed: pack: ended with exit status: 1 |            |                                       |
| bench proto archive | appended |     all |           3000 |                0 |        1200 |  2.50 |         |  0.750 |    0.125 |           3.0 |             2.0 |    0.062 |       3 |                                     3/3 |          0 |                                     0 |

## Appended

The files appended one by one in path order, the archive unpacked whole, three files fetched one at a time and the archive searched once.

| tool                |                                  append |                                 unpack_archive |                                                        fetch |                                   search_archive |
| :------------------ | --------------------------------------: | ---------------------------------------------: | -----------------------------------------------------------: | -----------------------------------------------: |
| bench proto archive | `bench proto append "$ARCHIVE" "$NAME"` | `bench proto unpack-archive "$ARCHIVE" "$OUT"` | `bench proto fetch --read "$READ" "$ARCHIVE" "$NAME" "$OUT"` | `bench proto search --count "$OUT" "$ARCHIVE" x` |

| tool                |     file | original bytes | fetch s | fetch peak MiB | bytes read |
| :------------------ | -------: | -------------: | ------: | -------------: | ---------: |
| bench proto archive | smallest |            500 |   0.016 |            2.0 |        400 |
| bench proto archive |   median |           1000 |   0.031 |            2.0 |        700 |
| bench proto archive |  largest |           1500 |   0.047 |            2.0 |       1100 |

## Prototype

`bench proto` on every file: 3 of 400 lines stored unchanged (fallback, 0.75 %), 3 bit-exact files of 3, dedup saved bytes -12, base64 in 2 stored strings: 1200 bytes, 900 bytes as binary.

## Base64 images

All files: images 2, image bytes 24 (40.0 % of 60 bytes). Measure split: images 1, image bytes 12 (40.0 % of 30 bytes).

## Runs without images

The same runs on the files with every image emptied (its base64 characters left out).

| tool    | mode |   files | original bytes | dictionary bytes | total bytes | ratio | train s | pack s | unpack s | pack peak MiB | unpack peak MiB | search s | matches | identical | JSON-equal | failed |
| :------ | ---: | ------: | -------------: | ---------------: | ----------: | ----: | ------: | -----: | -------: | ------------: | --------------: | -------: | ------: | --------: | ---------: | -----: |
| zstd -D |  tar | measure |           2976 |              100 |         500 |  5.95 |   0.500 |  1.250 |    0.062 |           1.5 |             1.0 |    0.250 |       7 |       3/3 |          0 |      0 |

## Opaque base64

All files: strings 2, bytes 18 (30.0 % of 60 bytes). Measure split: strings 1, bytes 9 (30.0 % of 30 bytes).

## Runs of the baseline without images and opaque base64

The runs of the baseline on the files with every image and every opaque base64 string emptied.

| tool    | mode |   files | original bytes | dictionary bytes | total bytes | ratio | train s | pack s | unpack s | pack peak MiB | unpack peak MiB | search s | matches | identical | JSON-equal | failed |
| :------ | ---: | ------: | -------------: | ---------------: | ----------: | ----: | ------: | -----: | -------: | ------------: | --------------: | -------: | ------: | --------: | ---------: | -----: |
| zstd -D |  tar | measure |           2676 |              100 |         430 |  6.22 |   0.500 |  1.250 |    0.062 |           1.5 |             1.0 |    0.250 |       7 |       3/3 |          0 |      0 |
