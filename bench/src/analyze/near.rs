//! `bench analyze --near-duplicates`: how many bytes of the long strings of a source repeat an
//! earlier string of the same source exactly, almost or not at all, and what zstd with the
//! earlier string as prefix saves on the near ones. Pure: reads lines from any `BufRead`.
//!
//! A long string is a string value of at least [`LONG`] bytes between its quotes, escapes as
//! written, as in the byte classes. Each one is, in this order: an exact duplicate of an earlier
//! long string of the source; else near, by the difference to the most similar earlier one
//! ([`minhash`]): under 10 % or 10 to 30 %; else new. The difference is one minus the Jaccard
//! similarity of the two sets of 8-byte shingles. Every string that is not an exact duplicate is
//! compressed alone with zstd at [`LEVEL`]; a near one also with the earlier string as prefix,
//! and the smaller of the two is its delta. Counters saturate instead of overflowing.

pub mod render;

use std::collections::HashSet;
use std::io::{self, BufRead};

use super::classify::LONG;
use super::json::{self, Value};
use crate::minhash::{self, Index};

/// The zstd level, as for the streams of the prototype.
pub const LEVEL: i32 = 19;

/// What a long string is, compared with the earlier ones of its source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    /// The same bytes as an earlier long string.
    Exact,
    /// A difference under 10 % to the most similar earlier one.
    Under10,
    /// A difference of 10 % to under 30 %.
    Under30,
    /// Nothing earlier that close.
    New,
}

impl Tier {
    pub const ALL: [Self; 4] = [Self::Exact, Self::Under10, Self::Under30, Self::New];

    /// The tier of a string that shares `shared` of `union` shingles with the most similar
    /// earlier one: the difference is `1 - shared / union`.
    fn near(shared: usize, union: usize) -> Self {
        let tenfold = shared.saturating_mul(10);
        if tenfold > union.saturating_mul(9) {
            Self::Under10
        } else if tenfold > union.saturating_mul(7) {
            Self::Under30
        } else {
            Self::New
        }
    }
}

/// The long strings of one tier: how many, their bytes, and the zstd bytes alone and with
/// deltas. Both zstd counts are 0 for exact duplicates, which are not compressed again; for
/// new strings the delta is zstd alone.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Sizes {
    pub strings: u64,
    pub bytes: u64,
    pub zstd_alone: u64,
    pub zstd_delta: u64,
}

impl Sizes {
    fn merge(&mut self, other: &Self) {
        self.strings = self.strings.saturating_add(other.strings);
        self.bytes = self.bytes.saturating_add(other.bytes);
        self.zstd_alone = self.zstd_alone.saturating_add(other.zstd_alone);
        self.zstd_delta = self.zstd_delta.saturating_add(other.zstd_delta);
    }
}

/// The numbers of one source, or of all.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Counts {
    pub files: u64,
    /// Every byte of every file.
    pub bytes: u64,
    tiers: [Sizes; Tier::ALL.len()],
}

impl Counts {
    /// The long strings of `tier`.
    pub fn tier(&self, tier: Tier) -> Sizes {
        self.tiers.get(tier as usize).copied().unwrap_or_default()
    }

    /// All long strings.
    pub fn long_strings(&self) -> Sizes {
        let mut all = Sizes::default();
        self.tiers.iter().for_each(|sizes| all.merge(sizes));
        all
    }

    /// Adds the counts of `other`, for the total over several sources.
    pub fn merge(&mut self, other: &Self) {
        self.files = self.files.saturating_add(other.files);
        self.bytes = self.bytes.saturating_add(other.bytes);
        for (mine, theirs) in self.tiers.iter_mut().zip(&other.tiers) {
            mine.merge(theirs);
        }
    }

    fn add(&mut self, tier: Tier, sizes: &Sizes) {
        for (mine, each) in self.tiers.iter_mut().zip(Tier::ALL) {
            if each == tier {
                mine.merge(sizes);
            }
        }
    }
}

/// The long strings of one source seen so far, and its counts.
#[derive(Debug, Default)]
pub struct Finder {
    pub counts: Counts,
    /// BLAKE3 of every distinct long string.
    digests: HashSet<[u8; 32]>,
    /// Every distinct long string that is not an exact duplicate, by its number in `index`.
    strings: Vec<Box<[u8]>>,
    index: Index,
}

impl Finder {
    /// Counts one file of the source, read to its end. A line ends with a newline byte, a last
    /// line without one counts too; lines that are not JSON hold no long strings.
    pub fn add_file(&mut self, reader: &mut dyn BufRead) -> io::Result<()> {
        self.counts.files = self.counts.files.saturating_add(1);
        let mut line = Vec::new();
        while reader.read_until(b'\n', &mut line)? > 0 {
            self.counts.bytes = self.counts.bytes.saturating_add(len(&line));
            let mut long = Vec::new();
            if let Some(value) = json::parse(line.strip_suffix(b"\n").unwrap_or(&line)) {
                long_strings(&value, &mut long);
            }
            for text in long {
                self.add_string(text)?;
            }
            line.clear();
        }
        Ok(())
    }

    /// Sorts one long string into its tier and remembers it.
    fn add_string(&mut self, text: &[u8]) -> io::Result<()> {
        let bytes = len(text);
        if !self.digests.insert(blake3::hash(text).into()) {
            let sizes = Sizes {
                strings: 1,
                bytes,
                ..Sizes::default()
            };
            self.counts.add(Tier::Exact, &sizes);
            return Ok(());
        }
        let shingles = minhash::shingles(text);
        let signature = self.index.signature(&shingles);
        let zstd_alone = compressed(text, &[])?;
        let closest = self.index.closest(&signature);
        let earlier = closest
            .and_then(|id| self.strings.get(id))
            .map_or(&[][..], AsRef::as_ref);
        let (shared, union) = minhash::overlap(&shingles, &minhash::shingles(earlier));
        let tier = Tier::near(shared, union);
        let zstd_delta = match tier {
            Tier::New | Tier::Exact => zstd_alone,
            Tier::Under10 | Tier::Under30 => compressed(text, earlier)?.min(zstd_alone),
        };
        let sizes = Sizes {
            strings: 1,
            bytes,
            zstd_alone,
            zstd_delta,
        };
        self.counts.add(tier, &sizes);
        self.index.insert(&signature);
        self.strings.push(text.into());
        Ok(())
    }
}

/// Every string value of [`LONG`] bytes or more in `value`, in the order of the line.
fn long_strings<'a>(value: &Value<'a>, out: &mut Vec<&'a [u8]>) {
    match value {
        Value::Object(members) => {
            for (_, member) in members {
                long_strings(member, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                long_strings(item, out);
            }
        }
        Value::String(text) if text.len() >= LONG => out.push(text),
        Value::String(_) | Value::Number(_) | Value::Literal(_) => {}
    }
}

/// The bytes of one zstd frame of `text` at [`LEVEL`], with `prefix` as the content before it
/// (`ZSTD_CCtx_refPrefix`); no prefix when it is empty.
fn compressed(text: &[u8], prefix: &[u8]) -> io::Result<u64> {
    let mut compressor = zstd::bulk::Compressor::default();
    compressor.set_compression_level(LEVEL)?;
    let referenced = compressor.context_mut().ref_prefix(prefix).ok();
    referenced.ok_or(io::ErrorKind::InvalidInput)?;
    Ok(len(&compressor.compress(text)?))
}

/// The length of `bytes` as a count.
fn len(bytes: &[u8]) -> u64 {
    bytes.len() as u64
}

#[cfg(test)]
mod tests;
