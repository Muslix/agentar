//! Prototype B as a packer (ADR 0033): the frames of prototype 1 ([`pack::split`]) coded by
//! the context-mixing coder ([`cm`]), the frames of one kind of stream together through one
//! model, so that `bench run` measures B next to the other tools. Pure: gets bytes, knows no
//! files. Not the archive format of phase L1.
//!
//! The packed bytes: the magic of the [`Variant`], the length of the index and the index
//! coded on its own, then the length of every frame after the index (the tar headers, the two
//! frames of the store and one per stream, in the order the index names them), then for every
//! kind of [`CODED`] the length of its coded bytes and the bytes. The index states the names
//! of the streams and so their kinds; with the lengths that is all the coder needs to give the
//! frames back. Packing unpacks again and compares; if the input does not come back byte for
//! byte, packing fails. Unpacking refuses bytes left over and lengths that cannot be reserved.

use std::io;

use super::bytes::{put_len, take, take_len};
use super::cm::{self, Settings};
use super::pack;
use super::prototype::{Kind, Packed, StreamBytes};

/// The kinds coded after the index, each in one piece, in this order.
const CODED: [Kind; 6] = [
    Kind::Skeleton,
    Kind::Values,
    Kind::Store,
    Kind::Codes,
    Kind::Fallback,
    Kind::Tar,
];

/// A variant of prototype B: the start of its packed files, with its version, and the knobs
/// of its model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Variant {
    magic: &'static [u8],
    settings: Settings,
}

/// Every context of ADR 0032, tables of up to 2^22 slots: `fields-cm`.
pub const FULL: Variant = Variant {
    magic: b"agentar-cm-2\n",
    settings: cm::FULL,
};
/// Tables of up to 2^18 slots: `fields-cm-small`.
pub const SMALL: Variant = Variant {
    magic: b"agentar-cm-small-2\n",
    settings: cm::SMALL,
};
/// Only the orders and the match model: `fields-cm-orders`.
pub const ORDERS: Variant = Variant {
    magic: b"agentar-cm-orders-2\n",
    settings: cm::ORDERS,
};

/// Packs `input` with `variant` and counts the bytes of each kind of stream: the magic, the
/// index and the lengths count for the index.
pub fn pack(input: &[u8], variant: Variant) -> io::Result<Packed> {
    let (index, frames) = pack::split(input);
    let settings = variant.settings;
    let mut out = variant.magic.to_vec();
    put_len(&mut out, index.len());
    put_coded(
        &mut out,
        &cm::compress(Kind::Index, &[(b"", &index)], settings),
    );
    for (_, _, bytes) in &frames {
        put_len(&mut out, bytes.len());
    }
    let mut streams = StreamBytes::default();
    streams.add(Kind::Index, out.len());
    for kind in CODED {
        let group: Vec<(&[u8], &[u8])> = frames
            .iter()
            .filter(|(of, _, _)| *of == kind)
            .map(|(_, name, bytes)| (name.as_slice(), bytes.as_slice()))
            .collect();
        let start = out.len();
        put_coded(&mut out, &cm::compress(kind, &group, settings));
        streams.add(kind, out.len().saturating_sub(start));
    }
    checked(
        input,
        Packed {
            bytes: out,
            streams,
        },
        variant,
    )
}

/// `packed` when it unpacks to `input`, else an error: the split did not give the input back.
fn checked(input: &[u8], packed: Packed, variant: Variant) -> io::Result<Packed> {
    if unpack(&packed.bytes, variant).is_ok_and(|back| back == input) {
        return Ok(packed);
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "the split did not give the input back byte for byte",
    ))
}

/// The input that [`pack`] packed with the same `variant`.
pub fn unpack(packed: &[u8], variant: Variant) -> io::Result<Vec<u8>> {
    unpacked(packed, variant).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "not a packed file of bench proto, or broken",
        )
    })
}

/// The input of `packed`, `None` when it is broken.
fn unpacked(packed: &[u8], variant: Variant) -> Option<Vec<u8>> {
    let settings = variant.settings;
    let mut rest = packed.strip_prefix(variant.magic)?;
    let index_len = take_len(&mut rest)?;
    let index = decoded(&mut rest, Kind::Index, &[(b"", index_len)], settings)?.concat();
    let named = pack::frames_after(&index)?;
    let mut lens = Vec::with_capacity(named.len());
    for _ in &named {
        lens.push(take_len(&mut rest)?);
    }
    let mut kinds = Vec::with_capacity(CODED.len());
    for kind in CODED {
        let group: Vec<(&[u8], usize)> = named
            .iter()
            .zip(&lens)
            .filter(|((of, _), _)| *of == kind)
            .map(|((_, name), &len)| (name.as_slice(), len))
            .collect();
        kinds.push((
            kind,
            decoded(&mut rest, kind, &group, settings)?.into_iter(),
        ));
    }
    rest.is_empty().then_some(())?;
    let mut frames = vec![index];
    for (kind, _) in &named {
        let mut of_kind = kinds.iter_mut().filter(|(of, _)| of == kind);
        frames.push(of_kind.next()?.1.next()?);
    }
    pack::rebuild(frames)
}

/// The next coded piece of `rest` decoded as the `streams` of `kind`; `None` when it is cut
/// off or its lengths together cannot be reserved.
fn decoded(
    rest: &mut &[u8],
    kind: Kind,
    streams: &[(&[u8], usize)],
    settings: Settings,
) -> Option<Vec<Vec<u8>>> {
    let len = take_len(rest)?;
    let coded = take(rest, len)?;
    let total = streams
        .iter()
        .try_fold(0_usize, |total, &(_, len)| total.checked_add(len))?;
    Vec::<u8>::new().try_reserve_exact(total).ok()?;
    Some(cm::decompress(kind, coded, streams, settings))
}

/// Appends the length of `coded` and its bytes.
fn put_coded(out: &mut Vec<u8>, coded: &[u8]) {
    put_len(out, coded.len());
    out.extend_from_slice(coded);
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const FIXTURES: [&[u8]; 4] = [
        include_bytes!("../../fixtures/agent-a/session-1.jsonl"),
        include_bytes!("../../fixtures/agent-b/trace-1.jsonl"),
        include_bytes!("../../fixtures/agent-c/edge-cases.jsonl"),
        include_bytes!("../../fixtures/agent-c/timestamps-and-uuids.jsonl"),
    ];

    /// The packed bytes of `input`, after checking that every variant gives it back and counts
    /// every packed byte.
    fn round_trip(input: &[u8]) -> Vec<u8> {
        let mut full = Vec::new();
        for variant in [ORDERS, SMALL, FULL] {
            let packed = pack(input, variant).unwrap();
            assert_eq!(unpack(&packed.bytes, variant).unwrap(), input);
            assert_eq!(
                packed.streams.total(),
                u64::try_from(packed.bytes.len()).unwrap()
            );
            full = packed.bytes;
        }
        full
    }

    /// A ustar archive of `files` as `bench run` writes one.
    fn tar(files: &[&[u8]]) -> Vec<u8> {
        let mut out = Vec::new();
        for (index, content) in files.iter().enumerate() {
            let mut header = [0_u8; 512];
            let name = format!("file-{index}");
            header[..name.len()].copy_from_slice(name.as_bytes());
            let size = format!("{:011o}\0", content.len());
            header[124..136].copy_from_slice(size.as_bytes());
            header[156] = b'0';
            header[257..265].copy_from_slice(b"ustar\x0000");
            out.extend_from_slice(&header);
            out.extend_from_slice(content);
            out.resize(out.len().next_multiple_of(512), 0);
        }
        out.extend_from_slice(&[0; 1024]);
        out
    }

    #[test]
    fn files_and_tar_archives_come_back_smaller() {
        for fixture in FIXTURES {
            assert!(round_trip(fixture).len() < fixture.len());
        }
        let archive = tar(&FIXTURES);
        let packed = pack(&archive, FULL).unwrap();
        assert!(packed.bytes.len() < archive.len() / 4);
        let [skeleton, values, store, codes, _, tar_bytes, index, _] = packed.streams.list();
        assert!(
            [skeleton, values, store, codes, tar_bytes, index]
                .iter()
                .all(|&n| n > 2)
        );
        round_trip(&archive);
        round_trip(b"");
        round_trip(b"not json\n{\"a\":1}");
    }

    /// The packed bytes are a format: these are the bytes of one short line.
    #[test]
    fn the_packed_bytes_stay_the_same() {
        let packed = pack(b"{\"type\":\"ok\"}\n", FULL).unwrap().bytes;
        let hex: Vec<String> = packed.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(
            hex.concat(),
            "6167656e7461722d636d2d320a0e0cffd9f0b3a7071bd8747a48b50000000b050b975a0b7f17a9bc92e867c905e9182221020100010001000100"
        );
    }

    #[test]
    fn the_variants_differ_in_their_magic() {
        let packed = pack(FIXTURES[0], SMALL).unwrap().bytes;
        assert!(packed.starts_with(b"agentar-cm-small-2\n"));
        for other in [FULL, ORDERS] {
            assert!(unpack(&packed, other).is_err());
        }
        let orders = pack(FIXTURES[0], ORDERS).unwrap().bytes;
        assert!(orders.starts_with(b"agentar-cm-orders-2\n"));
    }

    #[test]
    fn an_input_that_would_not_come_back_is_an_error() {
        let wrong = pack(b"other", FULL).unwrap();
        let err = checked(FIXTURES[0], wrong, FULL).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert_eq!(
            err.to_string(),
            "the split did not give the input back byte for byte"
        );
    }

    #[test]
    fn broken_packed_files_are_refused() {
        let packed = pack(FIXTURES[3], FULL).unwrap().bytes;
        let refused = |bytes: &[u8]| {
            let err = unpack(bytes, FULL).unwrap_err();
            assert_eq!(
                err.to_string(),
                "not a packed file of bench proto, or broken"
            );
        };
        refused(b"");
        refused(b"agentar-cm-1\n");
        // Cut off in the lengths, in the coded bytes, or with bytes left over.
        refused(&packed[..FULL.magic.len().wrapping_add(1)]);
        refused(&packed[..packed.len().wrapping_sub(1)]);
        refused(&[packed.as_slice(), b"x"].concat());
        // An index that is no index.
        let mut index = FULL.magic.to_vec();
        put_len(&mut index, 3);
        put_coded(
            &mut index,
            &cm::compress(Kind::Index, &[(b"", b"\x09\x09\x09")], cm::FULL),
        );
        refused(&index);
        // Lengths that cannot be reserved.
        let mut huge = Vec::new();
        assert_eq!(
            decoded(&mut huge.as_slice(), Kind::Values, &[], cm::FULL),
            None
        );
        put_len(&mut huge, 0);
        let streams: [(&[u8], usize); 2] = [(b"", usize::MAX), (b"", 1)];
        assert_eq!(
            decoded(&mut huge.as_slice(), Kind::Values, &streams, cm::FULL),
            None
        );
        let streams: [(&[u8], usize); 1] = [(b"", usize::MAX)];
        assert_eq!(
            decoded(&mut huge.as_slice(), Kind::Values, &streams, cm::FULL),
            None
        );
    }

    proptest! {
        #[test]
        fn any_lines_come_back(
            lines in prop::collection::vec(
                prop::collection::vec(prop::sample::select(b"{}\":,ab1 \n".to_vec()), 0..60),
                0..20,
            ),
        ) {
            let input = lines.concat();
            let packed = pack(&input, FULL).unwrap();
            prop_assert_eq!(unpack(&packed.bytes, FULL).unwrap(), input);
        }
    }
}
