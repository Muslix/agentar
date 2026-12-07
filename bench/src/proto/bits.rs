//! `bench proto bits`: bits per byte of every kind of stream, the streams of prototype 1 coded
//! by the context-mixing coder of prototype B ([`cm`], ADR 0031, ADR 0032), the streams of a
//! kind one after the other through one model, and by zstd -19 each on its own as prototype 1
//! compresses them, both without the framing of a packed file. Checks that the coder gives
//! every stream back byte for byte. Pure: gets bytes, knows no files; the table holds numbers
//! only.

use std::io;

use super::cm;
use super::pack;
use super::prototype::{KINDS, Kind, StreamBytes};
use crate::table;

/// Label of the row that sums up every kind.
const TOTAL: &str = "**total**";
const HEADER: [&str; 8] = [
    "stream",
    "streams",
    "bytes",
    "zstd -19",
    "zstd bits/byte",
    "cm",
    "cm bits/byte",
    "zstd / cm",
];

/// What [`bits`] counted, per kind of stream.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Bits {
    /// The streams that have bytes, each counted as one.
    pub streams: StreamBytes,
    /// Their bytes.
    pub bytes: StreamBytes,
    /// Their bytes after zstd -19, each stream on its own.
    pub zstd: StreamBytes,
    /// Their bytes after the context-mixing coder, the streams of a kind together.
    pub cm: StreamBytes,
}

/// Every kind prototype 1 splits into without transforms, in the order of
/// [`StreamBytes::list`].
const ALL: [Kind; 7] = [
    Kind::Skeleton,
    Kind::Values,
    Kind::Store,
    Kind::Codes,
    Kind::Fallback,
    Kind::Tar,
    Kind::Index,
];

/// Streams with their names, the field path in the index.
type Named = Vec<(Vec<u8>, Vec<u8>)>;

/// Codes every stream of `input` that has bytes with both, and counts. Fails when the coder
/// does not give a stream back byte for byte.
pub fn bits(input: &[u8]) -> io::Result<Bits> {
    let mut compressor = pack::compressor(&[], pack::LEVEL)?;
    let mut bits = Bits::default();
    let mut groups: [(Kind, Named); 7] = ALL.map(|kind| (kind, Vec::new()));
    let counted = pack::each_stream(input, |kind, name, stream| {
        if stream.is_empty() {
            return Ok(());
        }
        bits.streams.add(kind, 1);
        bits.bytes.add(kind, stream.len());
        bits.zstd.add(kind, compressor.compress(stream)?.len());
        for (group, streams) in &mut groups {
            if *group == kind {
                streams.push((name.to_vec(), stream.to_vec()));
            }
        }
        Ok(())
    });
    counted?;
    for (kind, streams) in groups.iter().filter(|(_, streams)| !streams.is_empty()) {
        bits.cm.add(*kind, coded(*kind, streams)?);
    }
    Ok(bits)
}

/// The bytes of `streams` of `kind` after the coder. Fails when it does not give them back.
fn coded(kind: Kind, streams: &Named) -> io::Result<usize> {
    let named: Vec<(&[u8], &[u8])> = streams
        .iter()
        .map(|(name, bytes)| (name.as_slice(), bytes.as_slice()))
        .collect();
    let lens: Vec<(&[u8], usize)> = named
        .iter()
        .map(|&(name, bytes)| (name, bytes.len()))
        .collect();
    let packed = cm::compress(kind, &named, cm::FULL);
    let originals: Vec<&[u8]> = named.iter().map(|&(_, bytes)| bytes).collect();
    same(&originals, &cm::decompress(kind, &packed, &lens, cm::FULL))?;
    Ok(packed.len())
}

/// An error unless the coder gave `streams` back as `back`.
fn same(streams: &[&[u8]], back: &[Vec<u8>]) -> io::Result<()> {
    if back.iter().map(Vec::as_slice).eq(streams.iter().copied()) {
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "the context-mixing coder did not give a stream back byte for byte",
    ))
}

/// A Markdown table, one row per kind of stream that has bytes and a last row for the total.
pub fn table(bits: &Bits) -> String {
    let columns = [bits.streams, bits.bytes, bits.zstd, bits.cm].map(StreamBytes::list);
    let kinds = (0..KINDS.len())
        .map(|kind| columns.map(|column| column.get(kind).copied().unwrap_or_default()));
    let total = [bits.streams, bits.bytes, bits.zstd, bits.cm].map(StreamBytes::total);
    let rows: Vec<Vec<String>> = KINDS
        .iter()
        .map(|&name| name.to_owned())
        .zip(kinds)
        .filter(|(_, [streams, ..])| *streams > 0)
        .chain(std::iter::once((TOTAL.to_owned(), total)))
        .map(|(name, numbers)| row(name, numbers))
        .collect();
    table::markdown(&HEADER.map(str::to_owned), &rows)
}

/// The cells of a row: the streams, their bytes and both coded sizes with their bits per byte.
fn row(name: String, [streams, bytes, zstd, cm]: [u64; 4]) -> Vec<String> {
    let per_byte =
        |coded: u64| table::thousandths(u128::from(coded).saturating_mul(8), u128::from(bytes));
    vec![
        name,
        streams.to_string(),
        bytes.to_string(),
        zstd.to_string(),
        per_byte(zstd),
        cm.to_string(),
        per_byte(cm),
        table::hundredths(u128::from(zstd), u128::from(cm)),
    ]
}

#[cfg(test)]
mod tests {
    use super::super::prototype::Kind;
    use super::*;

    #[test]
    fn a_stream_that_does_not_come_back_is_an_error() {
        assert!(same(&[b"ab"], &[b"ab".to_vec()]).is_ok());
        let err = same(&[b"ab"], &[b"ac".to_vec()]).expect_err("they differ");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn every_stream_is_counted_once_by_its_kind() {
        let input = include_bytes!("../../fixtures/agent-c/timestamps-and-uuids.jsonl");
        let bits = bits(input).unwrap();
        let [skeleton, values, store, codes, fallback, tar, index, lines] = bits.streams.list();
        assert_eq!((skeleton, index, tar, fallback, lines), (1, 1, 0, 0, 0));
        assert!(values > 1 && codes > 0 && store <= 2, "{bits:?}");
        let mut streams = Vec::new();
        pack::each_stream(input, |_, _, stream| {
            streams.push(stream.len());
            Ok(())
        })
        .unwrap();
        let bytes: usize = streams.iter().sum();
        assert_eq!(bits.bytes.total(), u64::try_from(bytes).unwrap());
        assert!(bits.cm.total() < bits.bytes.total());
        assert!(bits.zstd.total() < bits.bytes.total());
    }

    #[test]
    fn the_table_has_a_row_per_kind_with_streams_and_a_total() {
        let mut bits = Bits::default();
        for (kind, bytes, zstd, cm) in [(Kind::Skeleton, 1000, 250, 200), (Kind::Index, 10, 2, 2)] {
            bits.streams.add(kind, 1);
            bits.bytes.add(kind, bytes);
            bits.zstd.add(kind, zstd);
            bits.cm.add(kind, cm);
        }
        let expected = "\
| stream    | streams | bytes | zstd -19 | zstd bits/byte |  cm | cm bits/byte | zstd / cm |
| :-------- | ------: | ----: | -------: | -------------: | --: | -----------: | --------: |
| skeleton  |       1 |  1000 |      250 |          2.000 | 200 |        1.600 |      1.25 |
| index     |       1 |    10 |        2 |          1.600 |   2 |        1.600 |      1.00 |
| **total** |       2 |  1010 |      252 |          1.996 | 202 |        1.600 |      1.25 |
";
        assert_eq!(table(&bits), expected);
    }
}
