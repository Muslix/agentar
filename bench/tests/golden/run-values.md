# bench run: demo\|set, 2026-12-04

## Machine

| machine       |        value |
| :------------ | -----------: |
| CPU           | Invented CPU |
| logical cores |            4 |
| memory GiB    |          7.6 |

## Tools

| tool    | version | threads |   files |               train |         pack |    unpack |
| :------ | ------: | ------: | ------: | ------------------: | -----------: | --------: |
| zstd -D |      v1 |       1 | measure | `zstd --train \| x` | `zstd "$IN"` | `zstd -d` |

## Split

Seed `agentar-split-1`, 20 % measured: train files 2 (30 bytes), measure files 1 (30 bytes). Input files changed during the run: 0.

## Runs

| tool    |     mode |   files | original bytes | dictionary bytes | total bytes | ratio | train s | pack s | unpack s | pack peak MiB | unpack peak MiB |                               identical |
| :------ | -------: | ------: | -------------: | ---------------: | ----------: | ----: | ------: | -----: | -------: | ------------: | --------------: | --------------------------------------: |
| zstd -D |      tar | measure |           3000 |              100 |        1000 |  3.00 |   0.500 |  1.250 |    0.062 |           1.5 |             1.0 |                                     2/2 |
| zstd -D | per-file |     all |           3000 |                  |             |       |         |        |          |               |                 | failed: pack: ended with exit status: 1 |
