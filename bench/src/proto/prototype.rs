//! The interface every prototype of phase 0 packs through (ADR 0022, ADR 0025): pack, unpack
//! and train on bytes, and the packed bytes per kind of stream for `values.json`. Every
//! prototype splits lines into the field streams of ADR 0019. `bench proto pack`, `unpack` and
//! `train` run the prototype `--prototype` names, so `bench run` measures each one as an entry
//! of its list, in a process of its own. Pure: knows no files.

use std::io;

use serde::{Deserialize, Serialize};

use super::mixing;
use super::pack::{self, Coder, Coding, Variant};
use super::timings::Timer;

/// A packing method of phase 0.
pub trait Prototype {
    /// `input` packed with `dict` (none when empty), its zstd frames at the level of `coding`
    /// (none: [`pack::LEVEL`]), and where its bytes went. Fails when the input would not come
    /// back byte for byte, or when the prototype has no zstd frames and `coding` names a level.
    /// Only prototype 1 with a store coder ([`StoreCoder`]) codes its store with the coder of
    /// `coding`, and only prototype 1 times its steps with `timer` ([`pack::pack_timed`]); the
    /// others never call the coder and never lap.
    fn pack(
        &self,
        input: &[u8],
        dict: &[u8],
        coding: Coding,
        timer: &mut Timer,
    ) -> io::Result<Packed>;
    /// The input that [`Self::pack`] packed with the same `dict`, its store decoded by `store`
    /// when prototype 1 coded it with a store coder; timed as there.
    fn unpack(
        &self,
        packed: &[u8],
        dict: &[u8],
        store: &dyn Coder,
        timer: &mut Timer,
    ) -> io::Result<Vec<u8>>;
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

/// A reversible transform of the long strings before packing, by the name `--transforms`
/// takes; only prototype 1 takes one, and only one (ADR 0041).
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Transform {
    /// The line numbers of file views out, described in a stream of their own (ADR 0041)
    #[value(name = "line-numbers")]
    LineNumbers,
}

/// A coder of the store of long strings in place of zstd, by the name `--store-coder` takes;
/// only prototype 1 takes one (ADR 0042).
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum StoreCoder {
    /// The external tool bsc of the benchmark image (libbsc: BWT and context modelling), as
    /// `bsc e … -b1024 -e2`
    Bsc,
}

impl Name {
    /// The prototype of this name.
    pub fn prototype(self) -> &'static dyn Prototype {
        match self {
            Self::Zstd => &FieldsZstd(Variant::Whole),
            Self::Delta => &FieldsDelta,
            Self::Lz => &FieldsLz,
            Self::Cm => &FieldsCm(mixing::FULL),
            Self::CmSmall => &FieldsCm(mixing::SMALL),
            Self::CmOrders => &FieldsCm(mixing::ORDERS),
        }
    }

    /// The prototype of this name with `transform` before packing and its store coded by
    /// `store`; an error when there is either for another prototype than prototype 1.
    pub fn with(
        self,
        transform: Option<Transform>,
        store: Option<StoreCoder>,
    ) -> io::Result<&'static dyn Prototype> {
        use {StoreCoder::Bsc, Transform::LineNumbers};
        match (self, transform, store) {
            (_, None, None) => Ok(self.prototype()),
            (Self::Zstd, Some(LineNumbers), None) => Ok(&FieldsZstd(Variant::Lines)),
            (Self::Zstd, None, Some(Bsc)) => Ok(&FieldsZstd(Variant::WholeBsc)),
            (Self::Zstd, Some(LineNumbers), Some(Bsc)) => Ok(&FieldsZstd(Variant::LinesBsc)),
            (_, Some(_), _) => Err(only_prototype_1("transforms")),
            (_, None, Some(_)) => Err(only_prototype_1("a store coder")),
        }
    }
}

/// The error of another prototype than prototype 1 given what only it `takes`.
fn only_prototype_1(takes: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("only prototype 1 (fields-zstd) takes {takes}"),
    )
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
    /// The descriptions of the line numbers taken out of file views in the store; left out of
    /// the JSON when there are none, as for every prototype without `--transforms`.
    #[serde(default, skip_serializing_if = "is_default")]
    pub line_numbers: u64,
}

/// Whether `value` is the default (0 bytes), for a kind left out of the JSON then.
fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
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
    LineNumbers,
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
            Kind::LineNumbers => &mut self.line_numbers,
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
    pub fn list(self) -> [u64; 8] {
        [
            self.skeleton,
            self.values,
            self.store,
            self.codes,
            self.fallback,
            self.tar,
            self.index,
            self.line_numbers,
        ]
    }

    /// The bytes of every kind together: the packed size.
    pub fn total(self) -> u64 {
        self.list().into_iter().fold(0, u64::saturating_add)
    }

    fn slots(&mut self) -> [&mut u64; 8] {
        [
            &mut self.skeleton,
            &mut self.values,
            &mut self.store,
            &mut self.codes,
            &mut self.fallback,
            &mut self.tar,
            &mut self.index,
            &mut self.line_numbers,
        ]
    }
}

/// The names of the kinds as in `values.json`, in the order of [`StreamBytes::list`].
pub const KINDS: [&str; 8] = [
    "skeleton",
    "values",
    "store",
    "codes",
    "fallback",
    "tar",
    "index",
    "line_numbers",
];

/// Prototype 1 (ADR 0020), packing as its variant says: [`Variant::Whole`], or
/// [`Variant::Lines`] with `--transforms line-numbers` (ADR 0041), each also with the store
/// coded by bsc with `--store-coder bsc` (ADR 0042).
struct FieldsZstd(Variant);

impl Prototype for FieldsZstd {
    fn pack(
        &self,
        input: &[u8],
        dict: &[u8],
        coding: Coding,
        timer: &mut Timer,
    ) -> io::Result<Packed> {
        pack::pack_timed(input, dict, self.0, coding, timer)
    }

    /// Unpacks every variant, the one its magic names.
    fn unpack(
        &self,
        packed: &[u8],
        dict: &[u8],
        store: &dyn Coder,
        timer: &mut Timer,
    ) -> io::Result<Vec<u8>> {
        let variant = Variant::of_prototype_1(packed);
        pack::unpack_timed(packed, dict, variant, store, timer)
    }

    fn train(&self, samples: &[Vec<u8>]) -> Vec<u8> {
        pack::train(samples, self.0)
    }
}

/// Prototype A (ADR 0029).
struct FieldsDelta;

impl Prototype for FieldsDelta {
    fn pack(
        &self,
        input: &[u8],
        dict: &[u8],
        coding: Coding,
        _timer: &mut Timer,
    ) -> io::Result<Packed> {
        let level = coding.level.unwrap_or(pack::LEVEL);
        pack::pack(input, dict, Variant::Deltas, level)
    }

    fn unpack(
        &self,
        packed: &[u8],
        dict: &[u8],
        _store: &dyn Coder,
        _timer: &mut Timer,
    ) -> io::Result<Vec<u8>> {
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
        coding: Coding,
        _timer: &mut Timer,
    ) -> io::Result<Packed> {
        let level = coding.level.unwrap_or(pack::LEVEL);
        pack::pack(input, dict, Variant::Lz, level)
    }

    fn unpack(
        &self,
        packed: &[u8],
        dict: &[u8],
        _store: &dyn Coder,
        _timer: &mut Timer,
    ) -> io::Result<Vec<u8>> {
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
        coding: Coding,
        _timer: &mut Timer,
    ) -> io::Result<Packed> {
        Self::no_dict(dict)?;
        if coding.level.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "prototype B takes no zstd level",
            ));
        }
        mixing::pack(input, self.0)
    }

    fn unpack(
        &self,
        packed: &[u8],
        dict: &[u8],
        _store: &dyn Coder,
        _timer: &mut Timer,
    ) -> io::Result<Vec<u8>> {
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

    use super::super::pack::{NoCoder, StandIn};
    use super::*;

    /// zstd at its default level, no store coder.
    const DEFAULT: Coding = Coding {
        level: None,
        store: &NoCoder,
    };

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
            Kind::LineNumbers,
        ];
        for (bytes, kind) in (1..).zip(kinds) {
            one.add(kind, bytes);
        }
        assert_eq!(one.list(), [1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(one.and(one).list(), [2, 4, 6, 8, 10, 12, 14, 16]);
        assert_eq!(one.total(), 36);
        let fields: Vec<String> = KINDS
            .iter()
            .zip(one.list())
            .map(|(name, bytes)| format!("\"{name}\":{bytes}"))
            .collect();
        let json = format!("{{{}}}", fields.join(","));
        assert_eq!(serde_json::to_string(&one).unwrap(), json);
        assert_eq!(serde_json::from_str::<StreamBytes>(&json).unwrap(), one);
        // Without line numbers, the JSON is that of the seven kinds before them.
        one.line_numbers = 0;
        let json = json.replace(",\"line_numbers\":8", "");
        assert_eq!(serde_json::to_string(&one).unwrap(), json);
        assert_eq!(serde_json::from_str::<StreamBytes>(&json).unwrap(), one);
    }

    /// Only prototype 1 takes transforms; without, every prototype is the one of its name.
    /// Prototype 1 unpacks what it packed with or without them, by the magic.
    #[test]
    fn only_prototype_1_takes_transforms() {
        let input = include_bytes!("../../fixtures/agent-a/session-1.jsonl");
        let off = &mut Timer::off();
        let lines = Name::Zstd.with(Some(Transform::LineNumbers), None).unwrap();
        let packed = lines.pack(input, &[], DEFAULT, off).unwrap();
        let plain = Name::Zstd
            .with(None, None)
            .unwrap()
            .pack(input, &[], DEFAULT, off)
            .unwrap();
        assert_ne!(packed.bytes, plain.bytes);
        assert_eq!(plain.streams.line_numbers, 0);
        for prototype in [lines, Name::Zstd.prototype()] {
            for bytes in [&packed.bytes, &plain.bytes] {
                assert_eq!(prototype.unpack(bytes, &[], &NoCoder, off).unwrap(), input);
            }
        }
        assert!(
            Name::Delta
                .prototype()
                .unpack(&packed.bytes, &[], &NoCoder, off)
                .is_err()
        );
        for name in Name::value_variants() {
            let Err(err) = name.with(Some(Transform::LineNumbers), None) else {
                assert_eq!(*name, Name::Zstd);
                continue;
            };
            assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
            assert_eq!(
                err.to_string(),
                "only prototype 1 (fields-zstd) takes transforms"
            );
        }
    }

    /// Only prototype 1 takes a store coder, with or without a transform: it codes its store
    /// with the coder it is given, and unpacks what it packed by the magic, with that coder;
    /// without one, both fail. The other prototypes refuse a store coder and never call one.
    #[test]
    fn only_prototype_1_takes_a_store_coder() {
        let input = include_bytes!("../../fixtures/agent-a/session-1.jsonl");
        let off = &mut Timer::off();
        let coding = Coding {
            level: Some(9),
            store: &StandIn,
        };
        let mut packed = Vec::new();
        for transform in [None, Some(Transform::LineNumbers)] {
            let bsc = Name::Zstd.with(transform, Some(StoreCoder::Bsc)).unwrap();
            let coded = bsc.pack(input, &[], coding, off).unwrap().bytes;
            let back = Name::Zstd.prototype().unpack(&coded, &[], &StandIn, off);
            assert_eq!(back.unwrap(), input);
            assert!(bsc.unpack(&coded, &[], &NoCoder, off).is_err());
            assert!(bsc.pack(input, &[], DEFAULT, off).is_err());
            packed.push(coded);
        }
        assert_ne!(packed[0], packed[1]);
        for name in Name::value_variants()
            .iter()
            .filter(|&&name| name != Name::Zstd)
        {
            for (transform, refused) in [
                (None, "a store coder"),
                (Some(Transform::LineNumbers), "transforms"),
            ] {
                let err = name.with(transform, Some(StoreCoder::Bsc)).err();
                let message = format!("only prototype 1 (fields-zstd) takes {refused}");
                let expected = (io::ErrorKind::InvalidInput, message);
                assert_eq!(err.map(|err| (err.kind(), err.to_string())), Some(expected));
            }
            let prototype = name.prototype();
            let plain = prototype.pack(input, &[], DEFAULT, off).unwrap().bytes;
            let back = prototype.unpack(&plain, &[], &NoCoder, off).unwrap();
            assert_eq!(back, input, "{name:?}");
        }
    }

    #[test]
    fn prototype_b_takes_no_dictionary_and_no_level() {
        let input = include_bytes!("../../fixtures/agent-a/session-1.jsonl");
        for name in [Name::Cm, Name::CmSmall, Name::CmOrders] {
            let b = name.prototype();
            assert_eq!(b.train(&[input.to_vec()]), Vec::<u8>::new());
            let off = &mut Timer::off();
            let packed = b.pack(input, &[], DEFAULT, off).unwrap();
            assert_eq!(b.unpack(&packed.bytes, &[], &NoCoder, off).unwrap(), input);
            for err in [
                b.pack(input, b"dict", DEFAULT, off).unwrap_err(),
                b.unpack(&packed.bytes, b"dict", &NoCoder, off).unwrap_err(),
            ] {
                assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
                assert_eq!(err.to_string(), "prototype B takes no dictionary");
            }
            let err = b
                .pack(input, &[], Coding::zstd(pack::LEVEL), off)
                .unwrap_err();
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
