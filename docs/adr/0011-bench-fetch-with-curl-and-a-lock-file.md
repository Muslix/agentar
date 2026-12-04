# 0011: `bench fetch` downloads with curl and checks a lock file

- Status: accepted
- Date: 2026-12-04

## Context

Anybody must be able to download a public test set with one command and get the same bytes
([ADR 0001](0001-measure-before-building.md)). The list `bench/testsets/<name>.csv` names every
file with a URL pinned to a dataset revision and its published SHA-256
([test set](../testset.md)). The files come from Hugging Face over HTTPS, with redirects to a
CDN, about 600 MB in nearly 1000 files. The test set must stay the same over time, and a file
that changed on disk must never be overwritten without anyone noticing: measurements on it
would silently differ.

## Decision

1. **Download with curl.** `bench fetch` runs `curl --disable --fail --location --proto
   =http,https --retry 3` once per missing file. curl ships with Linux, macOS and Windows and
   handles TLS, redirects, proxies and retries. Integrity comes from the checksum, not from
   the transport.
2. **SHA-256 in Rust** with the crate `sha2` 0.10 (RustCrypto, MIT OR Apache-2.0, no C code),
   the same hash the list and Hugging Face use. 0.10 is the newest line that builds with the
   workspace's `rust-version` 1.85.
3. **Lock file** `bench/testsets/<name>.lock`, committed: one line `<sha256>  <path>` per file,
   sorted by path, in the format of `sha256sum`, so
   `cd testdata/<name> && sha256sum -c ../../bench/testsets/<name>.lock` checks a test set
   without `bench`. The first run writes it once every file is in place and checked; every
   later run first checks that list and lock file name the same files with the same SHA-256,
   then checks every file against it.
4. **Never replace silently.** A file that is there is only checked; a changed one is
   reported and left as it is. A missing one is downloaded to `testdata/<name>.partial` and
   moved into place only when its SHA-256 matches. Every problem is reported, and the command
   then fails without writing a lock file.
5. **No archives yet.** The current list holds plain JSONL files only, so nothing is unpacked.
   A test set with archives brings the unpacking, and lock entries for the unpacked files, in
   its own change.

Rejected: an HTTP client crate in `bench` (ureq or reqwest with rustls: dozens of crates, a TLS
stack with C and assembly code, and the bundled root certificates of `webpki-roots` are under
CDLA-Permissive-2.0, which is not on our license list); checking only against the list without
a lock file (the lock file records what is on disk, can be checked with `sha256sum` alone, and
is where unpacked archive members will be listed); overwriting changed files (hides a broken
or edited test set).

## Consequences

- `bench fetch` needs `curl` on `PATH`, also in CI and, once `bench` runs there, in the
  benchmark image.
- Tests run without network: `bench/tests/fetch.rs` serves invented files from a local HTTP
  server, and `scripts/ci.sh acceptance` runs the release binary on a test set made of the
  fixtures that is in place already.
- A new or changed file in a list needs a new lock file: delete it and run `bench fetch` again,
  and commit both files together.
