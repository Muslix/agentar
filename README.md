# agentar

Packs JSONL logs and transcripts of AI agents much smaller than zstd, lets you append new
lines and search the archive without unpacking it. Every file comes back bit for bit.

**Status: experimental.** Nothing to use yet. Phase 0 measures whether the idea is worth
building: against `zstd -19 --long`, zstd with a trained dictionary, `xz`, OpenZL and clp-s,
on public agent trajectories only.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this work, as defined in the Apache-2.0 license, shall be dual licensed as above, without
any additional terms or conditions.
