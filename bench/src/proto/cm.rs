//! The core of prototype B (ADR 0031, ADR 0032): streams coded bit by bit, each bit predicted
//! by a context model ([`model`]) and coded with that chance by a binary arithmetic coder
//! ([`coder`]), the principle of context mixing. Own code after published descriptions of the
//! method, no code of paq, lpaq or cmix. Only integer arithmetic, so the coded bytes are the
//! same on every machine. Pure: gets bytes, knows no files.
//!
//! The streams of one kind go through one model, one after the other, so a short stream
//! profits from what the model learned on the streams before it; the field path of each stream
//! is one of its contexts. The coded bytes do not state the streams, their names or lengths:
//! the frame around them does, and the model sizes its tables by the total length, so
//! unpacking needs the same names and lengths as packing had.

mod coder;
mod matcher;
mod mixer;
mod model;

use coder::{Decoder, Encoder};
use model::Model;

use super::prototype::Kind;

/// The knobs of the model of prototype B (ADR 0033): unpacking must use the same as packing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// The largest table of a context, log 2 of its slots: 22 is 16 MiB per context.
    pub max_bits: u32,
    /// Whether the model uses the contexts of its kind of stream (words, the record before,
    /// the field path; ADR 0032) or only the last 0 to 6 bytes.
    pub structure: bool,
}

/// Every context of ADR 0032, tables of up to 2^22 slots.
pub const FULL: Settings = Settings {
    max_bits: 22,
    structure: true,
};
/// As [`FULL`], tables of up to 2^18 slots: a sixteenth of the memory.
pub const SMALL: Settings = Settings {
    max_bits: 18,
    structure: true,
};
/// Only the last 0 to 6 bytes and the match model, tables as [`FULL`]: fewer models to mix.
pub const ORDERS: Settings = Settings {
    max_bits: 22,
    structure: false,
};

/// The streams of one `kind`, each a field path (or nothing) and its bytes, coded one after
/// the other with one model of `settings`, the highest bit of each byte first.
pub fn compress(kind: Kind, streams: &[(&[u8], &[u8])], settings: Settings) -> Vec<u8> {
    let len = streams.iter().map(|(_, bytes)| bytes.len()).sum();
    let mut model = Model::new(kind, len, settings);
    let mut encoder = Encoder::default();
    for &(name, bytes) in streams {
        model.start(name);
        for &byte in bytes {
            for shift in (0..8).rev() {
                let bit = byte.wrapping_shr(shift) & 1 == 1;
                encoder.code(bit, model.predict());
                model.update(bit);
            }
        }
    }
    encoder.finish()
}

/// The streams that [`compress`] coded into `packed`, given their kind, names, lengths and the
/// same `settings`. Bytes that [`compress`] did not write give some streams of these lengths;
/// reading past the end of `packed` reads `0xff`.
pub fn decompress(
    kind: Kind,
    packed: &[u8],
    streams: &[(&[u8], usize)],
    settings: Settings,
) -> Vec<Vec<u8>> {
    let len = streams.iter().map(|&(_, len)| len).sum();
    let mut model = Model::new(kind, len, settings);
    let mut decoder = Decoder::new(packed);
    let mut out = Vec::with_capacity(streams.len());
    for &(name, len) in streams {
        model.start(name);
        let mut stream = Vec::with_capacity(len);
        for _ in 0..len {
            let mut byte = 0_u8;
            for _ in 0..8 {
                let bit = decoder.decode(model.predict());
                model.update(bit);
                byte = byte.wrapping_shl(1) | u8::from(bit);
            }
            stream.push(byte);
        }
        out.push(stream);
    }
    out
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// Every kind of stream.
    const KINDS: [Kind; 7] = [
        Kind::Skeleton,
        Kind::Values,
        Kind::Store,
        Kind::Codes,
        Kind::Fallback,
        Kind::Tar,
        Kind::Index,
    ];

    /// `streams` of `kind` coded and decoded again with [`FULL`].
    fn round_trip(kind: Kind, streams: &[(&[u8], &[u8])]) -> Vec<u8> {
        coded_with(kind, streams, FULL)
    }

    /// `streams` of `kind` coded and decoded again with `settings`.
    fn coded_with(kind: Kind, streams: &[(&[u8], &[u8])], settings: Settings) -> Vec<u8> {
        let packed = compress(kind, streams, settings);
        let lens: Vec<(&[u8], usize)> = streams
            .iter()
            .map(|&(name, bytes)| (name, bytes.len()))
            .collect();
        let back = decompress(kind, &packed, &lens, settings);
        let expected: Vec<&[u8]> = streams.iter().map(|&(_, bytes)| bytes).collect();
        assert_eq!(back, expected);
        packed
    }

    /// One stream of `kind` without a name, coded and decoded again.
    fn one(kind: Kind, bytes: &[u8]) -> Vec<u8> {
        round_trip(kind, &[(b"", bytes)])
    }

    /// The coded bytes are a format: these are the bytes of one short line, the same on every
    /// machine.
    #[test]
    fn the_coded_bytes_stay_the_same() {
        let line = br#"{"type":"assistant","text":"ok"}"#;
        let packed = one(Kind::Values, line);
        let hex: Vec<String> = packed.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(
            hex.concat(),
            "975a0b7f17a9bd11267ec694c3530d5949dea7a64d68a1093f76"
        );
    }

    #[test]
    fn nothing_and_one_byte_come_back() {
        for kind in KINDS {
            assert_eq!(one(kind, b""), [0]);
            assert_eq!(round_trip(kind, &[]), [0]);
            for byte in [0_u8, 1, 0x7f, 0x80, 0xff] {
                one(kind, &[byte]);
            }
        }
    }

    #[test]
    fn every_fixture_comes_back_smaller_as_every_kind() {
        for fixture in [
            include_bytes!("../../fixtures/agent-a/session-1.jsonl").as_slice(),
            include_bytes!("../../fixtures/agent-b/trace-1.jsonl"),
            include_bytes!("../../fixtures/agent-c/edge-cases.jsonl"),
            include_bytes!("../../fixtures/agent-c/timestamps-and-uuids.jsonl"),
        ] {
            for kind in KINDS {
                assert!(one(kind, fixture).len() < fixture.len());
            }
        }
    }

    #[test]
    fn repeated_text_costs_little() {
        let text = b"{\"role\":\"tool\",\"ok\":true}\n".repeat(400);
        assert!(one(Kind::Skeleton, &text).len() < 100);
    }

    #[test]
    fn streams_of_a_kind_learn_from_each_other() {
        let first = b"\"read the file and fix the test\"\n".repeat(3);
        let second = b"\"read the file and fix the build\"\n".repeat(3);
        let together = round_trip(Kind::Values, &[(b"va", &first), (b"vb", &second)]);
        let apart = one(Kind::Values, &first)
            .len()
            .wrapping_add(one(Kind::Values, &second).len());
        assert!(together.len() < apart, "{} {apart}", together.len());
    }

    #[test]
    fn other_bytes_give_some_streams_of_those_lengths() {
        let back = decompress(Kind::Values, b"", &[(b"va", 3), (b"vb", 0)], FULL);
        assert_eq!(back.iter().map(Vec::len).collect::<Vec<_>>(), [3, 0]);
        let other = decompress(Kind::Store, &[0x55; 9], &[(b"", 5)], SMALL);
        assert_eq!(other[0].len(), 5);
    }

    #[test]
    fn every_variant_comes_back_and_the_structure_pays() {
        let fixture = include_bytes!("../../fixtures/agent-a/session-1.jsonl");
        let full = coded_with(Kind::Values, &[(b"va", fixture)], FULL);
        let small = coded_with(Kind::Values, &[(b"va", fixture)], SMALL);
        let orders = coded_with(Kind::Values, &[(b"va", fixture)], ORDERS);
        // A small input fits tables of either size.
        assert_eq!(small, full);
        assert!(full.len() < orders.len(), "{} {}", full.len(), orders.len());
    }

    proptest! {
        #[test]
        fn every_stream_comes_back(
            kind in prop::sample::select(KINDS.to_vec()),
            bytes in prop::collection::vec(any::<u8>(), 0..2000),
        ) {
            one(kind, &bytes);
        }

        #[test]
        fn every_set_of_streams_of_few_symbols_comes_back(
            kind in prop::sample::select(KINDS.to_vec()),
            streams in prop::collection::vec(
                (
                    prop::collection::vec(prop::sample::select(b"vab".to_vec()), 0..4),
                    prop::collection::vec(prop::sample::select(b"{}\":,ab\n".to_vec()), 0..1500),
                ),
                0..4,
            ),
        ) {
            let streams: Vec<(&[u8], &[u8])> = streams
                .iter()
                .map(|(name, bytes)| (name.as_slice(), bytes.as_slice()))
                .collect();
            round_trip(kind, &streams);
        }
    }
}
