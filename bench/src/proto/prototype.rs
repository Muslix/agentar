//! The interface every prototype of phase 0 packs through (ADR 0022, ADR 0025): pack, unpack
//! and train on bytes, and the packed bytes per kind of stream for `values.json`. Every
//! prototype splits lines into the field streams of ADR 0019. `bench proto pack`, `unpack` and
//! `train` run the prototype `--prototype` names, so `bench run` measures each one as an entry
//! of its list, in a process of its own. Pure: knows no files.

use std::io;

use serde::{Deserialize, Serialize};

use super::mixing;
use super::pack::{self, Variant};
use super::timings::Timer;

/// A packing method of phase 0.
pub trait Prototype {
    /// `input` packed with `dict` (none when empty) and its zstd frames at `level` (none:
    /// [`pack::LEVEL`]), and where its bytes went. Fails when the input would not come back
    /// byte for byte, or when the prototype has no zstd frames and `level` names one. Only
    /// prototype 1 times its steps with `timer` ([`pack::pack_timed`]); the others never lap.
    fn pack(
        &self,
        input: &[u8],
        dict: &[u8],
        level: Option<i32>,
        timer: &mut Timer,
    ) -> io::Result<Packed>;
    /// The input that [`Self::pack`] packed with the same `dict`; timed as there.
    fn unpack(&self, packed: &[u8], dict: &[u8], timer: &mut Timer) -> io::Result<Vec<u8>>;
    /// A dictionary trained on `samples`; empty when there is none to train.
    fn train(&self, samples: &[Vec<u8>]) -> Vec<u8>;
}

/// The prototypes, by the name `--prototype` takes: each splits lines into field streams.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Name {
    /// Prototype 1: field streams, long strings stored once, codes, each stream zstd -19 on
    /// its own (ADR 0020)
    #[value(name = "fields-zstd")]
    Zstd,
    /// Prototype A: as prototype 1, and a long string close to an earlier one as a delta
    /// against it (ADR 0029)
    #[value(name = "fields-delta")]
    Delta,
    /// Prototype A: as fields-delta, the store by field path with similar strings next to each
    /// other, each stream the smallest of zstd, LZMA2 and brotli (ADR 0030)
    #[value(name = "fields-lz")]
    Lz,
    /// Prototype B: the streams of prototype 1, those of a kind coded together bit by bit by
    /// context mixing, no dictionary (ADR 0031 to ADR 0033)
    #[value(name = "fields-cm")]
    Cm,
    /// Prototype B with tables of up to 2^18 instead of 2^22 slots per context (ADR 0033)
    #[value(name = "fields-cm-small")]
    CmSmall,
    /// Prototype B with only the last 0 to 6 bytes and the match model as contexts (ADR 0033)
    #[value(name = "fields-cm-orders")]
    CmOrders,
}

impl Name {
    /// The prototype of this name.
    pub fn prototype(self) -> &'static dyn Prototype {
        match self {
            Self::Zstd => &FieldsZstd,
            Self::Delta => &FieldsDelta,
            Self::Lz => &FieldsLz,
            Self::Cm => &FieldsCm(mixing::FULL),
            Self::CmSmall => &FieldsCm(mixing::SMALL),
            Self::CmOrders => &FieldsCm(mixing::ORDERS),
        }
    }
}

/// What a prototype packed: the bytes and where they went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packed {
    pub bytes: Vec<u8>,
    pub streams: StreamBytes,
}

/// The packed bytes of a prototype by the kind of stream they hold, framing included, so that
/// they add up to the packed size. `bench proto pack --streams` writes them as JSON and
/// `bench run` keeps them per run in `values.json`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub struct StreamBytes {
    /// The skeletons of the lines: keys, brackets, commas and whitespace.
    pub skeleton: u64,
    /// The value streams, one per field path, with references in place of long strings.
    pub values: u64,
    /// The store of long strings, each kept once; base64 as binary.
    pub store: u64,
    /// The code streams: UUIDs as 16 bytes, timestamps as a difference.
    pub codes: u64,
    /// The lines stored unchanged.
    pub fallback: u64,
    /// The tar headers, padding and end of a tar input.
    pub tar: u64,
    /// The start of the packed file and its index: the files, their lines and the streams.
    pub index: u64,
}

/// A kind of stream, a field of [`StreamBytes`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Skeleton,
    Values,
    Store,
    Codes,
    Fallback,
    Tar,
    Index,
}

impl StreamBytes {
    /// Counts `bytes` more for `kind`.
    pub fn add(&mut self, kind: Kind, bytes: usize) {
        let slot = match kind {
            Kind::Skeleton => &mut self.skeleton,
            Kind::Values => &mut self.values,
            Kind::Store => &mut self.store,
            Kind::Codes => &mut self.codes,
            Kind::Fallback => &mut self.fallback,
            Kind::Tar => &mut self.tar,
            Kind::Index => &mut self.index,
        };
        *slot = slot.saturating_add(u64::try_from(bytes).unwrap_or(u64::MAX));
    }

    /// Both counted together, kind by kind.
    pub fn and(self, other: Self) -> Self {
        let mut sum = self;
        for (slot, more) in sum.slots().into_iter().zip(other.list()) {
            *slot = slot.saturating_add(more);
        }
        sum
    }

    /// Every kind, in the order of the fields.
    pub fn list(self) -> [u64; 7] {
        [
            self.skeleton,
            self.values,
            self.store,
            self.codes,
            self.fallback,
            self.tar,
            self.index,
        ]
    }

    /// The bytes of every kind together: the packed size.
    pub fn total(self) -> u64 {
        self.list().into_iter().fold(0, u64::saturating_add)
    }

    fn slots(&mut self) -> [&mut u64; 7] {
        [
            &mut self.skeleton,
            &mut self.values,
            &mut self.store,
            &mut self.codes,
            &mut self.fallback,
            &mut self.tar,
            &mut self.index,
        ]
    }
}

/// The names of the kinds as in `values.json`, in the order of [`StreamBytes::list`].
pub const KINDS: [&str; 7] = [
    "skeleton", "values", "store", "codes", "fallback", "tar", "index",
];

/// Prototype 1 (ADR 0020).
struct FieldsZstd;

impl Prototype for FieldsZstd {
    fn pack(
        &self,
        input: &[u8],
        dict: &[u8],
        level: Option<i32>,
        timer: &mut Timer,
    ) -> io::Result<Packed> {
        let level = level.unwrap_or(pack::LEVEL);
        pack::pack_timed(input, dict, Variant::Whole, level, timer)
    }

    fn unpack(&self, packed: &[u8], dict: &[u8], timer: &mut Timer) -> io::Result<Vec<u8>> {
        pack::unpack_timed(packed, dict, Variant::Whole, timer)
    }

    fn train(&self, samples: &[Vec<u8>]) -> Vec<u8> {
        pack::train(samples, Variant::Whole)
    }
}

/// Prototype A (ADR 0029).
struct FieldsDelta;

impl Prototype for FieldsDelta {
    fn pack(
        &self,
        input: &[u8],
        dict: &[u8],
        level: Option<i32>,
        _timer: &mut Timer,
    ) -> io::Result<Packed> {
        pack::pack(input, dict, Variant::Deltas, level.unwrap_or(pack::LEVEL))
    }

    fn unpack(&self, packed: &[u8], dict: &[u8], _timer: &mut Timer) -> io::Result<Vec<u8>> {
        pack::unpack(packed, dict, Variant::Deltas)
    }

    fn train(&self, samples: &[Vec<u8>]) -> Vec<u8> {
        pack::train(samples, Variant::Deltas)
    }
}

/// Prototype A with the store ordered and the best LZ method per stream (ADR 0030).
struct FieldsLz;

impl Prototype for FieldsLz {
    fn pack(
        &self,
        input: &[u8],
        dict: &[u8],
        level: Option<i32>,
        _timer: &mut Timer,
    ) -> io::Result<Packed> {
        pack::pack(input, dict, Variant::Lz, level.unwrap_or(pack::LEVEL))
    }

    fn unpack(&self, packed: &[u8], dict: &[u8], _timer: &mut Timer) -> io::Result<Vec<u8>> {
        pack::unpack(packed, dict, Variant::Lz)
    }

    fn train(&self, samples: &[Vec<u8>]) -> Vec<u8> {
        pack::train(samples, Variant::Lz)
    }
}

/// Prototype B (ADR 0033): it learns while it codes and takes no dictionary and no zstd level.
struct FieldsCm(mixing::Variant);

impl FieldsCm {
    /// An error when `dict` is not empty: prototype B has none.
    fn no_dict(dict: &[u8]) -> io::Result<()> {
        if dict.is_empty() {
            return Ok(());
        }
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "prototype B takes no dictionary",
        ))
    }
}

impl Prototype for FieldsCm {
    fn pack(
        &self,
        input: &[u8],
        dict: &[u8],
        level: Option<i32>,
        _timer: &mut Timer,
    ) -> io::Result<Packed> {
        Self::no_dict(dict)?;
        if level.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "prototype B takes no zstd level",
            ));
        }
        mixing::pack(input, self.0)
    }

    fn unpack(&self, packed: &[u8], dict: &[u8], _timer: &mut Timer) -> io::Result<Vec<u8>> {
        Self::no_dict(dict)?;
        mixing::unpack(packed, self.0)
    }

    fn train(&self, _samples: &[Vec<u8>]) -> Vec<u8> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use clap::ValueEnum;

    use super::*;

    #[test]
    fn kinds_add_up_in_the_order_of_their_names() {
        let mut one = StreamBytes::default();
        let kinds = [
            Kind::Skeleton,
            Kind::Values,
            Kind::Store,
            Kind::Codes,
            Kind::Fallback,
            Kind::Tar,
            Kind::Index,
        ];
        for (bytes, kind) in (1..).zip(kinds) {
            one.add(kind, bytes);
        }
        assert_eq!(one.list(), [1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(one.and(one).list(), [2, 4, 6, 8, 10, 12, 14]);
        assert_eq!(one.total(), 28);
        let fields: Vec<String> = KINDS
            .iter()
            .zip(one.list())
            .map(|(name, bytes)| format!("\"{name}\":{bytes}"))
            .collect();
        let json = format!("{{{}}}", fields.join(","));
        assert_eq!(serde_json::to_string(&one).unwrap(), json);
        assert_eq!(serde_json::from_str::<StreamBytes>(&json).unwrap(), one);
    }

    #[test]
    fn prototype_b_takes_no_dictionary_and_no_level() {
        let input = include_bytes!("../../fixtures/agent-a/session-1.jsonl");
        for name in [Name::Cm, Name::CmSmall, Name::CmOrders] {
            let b = name.prototype();
            assert_eq!(b.train(&[input.to_vec()]), Vec::<u8>::new());
            let off = &mut Timer::off();
            let packed = b.pack(input, &[], None, off).unwrap();
            assert_eq!(b.unpack(&packed.bytes, &[], off).unwrap(), input);
            for err in [
                b.pack(input, b"dict", None, off).unwrap_err(),
                b.unpack(&packed.bytes, b"dict", off).unwrap_err(),
            ] {
                assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
                assert_eq!(err.to_string(), "prototype B takes no dictionary");
            }
            let err = b.pack(input, &[], Some(pack::LEVEL), off).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
            assert_eq!(err.to_string(), "prototype B takes no zstd level");
        }
    }

    /// Every prototype has an entry in the built-in list of `bench run` that packs and unpacks
    /// through `bench proto` with its name, and one that trains a dictionary unless it is
    /// prototype B, which takes none. The two variants of B are in the list of their
    /// measurement instead (ADR 0033).
    #[test]
    fn every_prototype_is_in_the_built_in_list() {
        let commands = |list: &str| -> Vec<String> {
            let tools: serde_json::Value = serde_json::from_str(list).unwrap();
            tools["tools"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|tool| ["pack", "unpack", "train"].map(|step| tool[step].to_string()))
                .collect()
        };
        let built_in = commands(include_str!("../../tools.json"));
        let measured = commands(include_str!(
            "../../../results/tools-public-agents-subset-cm.json"
        ));
        for name in Name::value_variants() {
            let value = name.to_possible_value().unwrap();
            let named = format!("--prototype {}", value.get_name());
            let variant = matches!(name, Name::CmSmall | Name::CmOrders);
            let listed = if variant { &measured } else { &built_in };
            let b = variant || *name == Name::Cm;
            let steps = if b {
                ["pack", "unpack"].as_slice()
            } else {
                ["pack", "unpack", "train"].as_slice()
            };
            for step in steps {
                let call = format!("bench proto {step} {named}");
                assert!(
                    listed.iter().any(|command| command.contains(&call)),
                    "{call}"
                );
            }
        }
    }
}
