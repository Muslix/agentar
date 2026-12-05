//! The store of long strings: every string value with at least [`MIN_LEN`] bytes between its
//! quotes is kept once, found again by its BLAKE3, and its value stream holds only a reference
//! to it. One store serves every file of a source, so a string shared by lines or by files is
//! stored once. Prototype A keeps an entry close to an earlier one as a delta against it
//! ([`delta`], ADR 0029). Pure: knows no files.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use super::delta::{self, Earlier};
use super::{base64, bytes};

/// A string value is long when the bytes between its quotes, as written, are at least this
/// many.
pub const MIN_LEN: usize = 64;

/// Marks a reference in a value stream; the entry number follows in decimal digits. A value as
/// written starts with `"`, `-`, a digit or a letter, never with a byte below 0x20.
const REFERENCE: u8 = 0x00;

/// Marks an entry with base64 in the stream of the store; an entry as written starts with `"`.
const BASE64: u8 = 0x01;

/// Marks an entry kept as a delta in the stream of the store; its inserted bytes follow.
const DELTA: u8 = 0x02;

/// Every long string once, as written with its quotes and escapes, in the order first seen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Store {
    entries: Vec<Vec<u8>>,
    /// The entry number of each long string, by its BLAKE3.
    numbers: HashMap<blake3::Hash, usize>,
}

impl Store {
    /// The reference that stands for `value` in its value stream, `None` when `value` is not a
    /// long string. A long string that the store does not hold yet becomes its next entry.
    pub fn reference(&mut self, value: &[u8]) -> Option<Vec<u8>> {
        if !is_long(value) {
            return None;
        }
        let next = self.entries.len();
        let number = match self.numbers.entry(blake3::hash(value)) {
            Entry::Occupied(entry) => *entry.get(),
            Entry::Vacant(entry) => {
                self.entries.push(value.to_vec());
                *entry.insert(next)
            }
        };
        let mut reference = vec![REFERENCE];
        reference.extend_from_slice(number.to_string().as_bytes());
        Some(reference)
    }

    /// The value a record of a value stream stands for: the entry a reference names, else the
    /// record itself. `None` when the store has no such entry.
    pub fn value<'a>(&'a self, record: &'a [u8]) -> Option<&'a [u8]> {
        match record.split_first() {
            Some((&REFERENCE, digits)) => self.entries.get(number(digits)?).map(Vec::as_slice),
            _ => Some(record),
        }
    }

    /// The number of entries: distinct long strings.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// The size of the store as a stream: every entry followed by a newline, as in the value
    /// streams. No entry holds one: it is part of a line.
    pub fn bytes(&self) -> usize {
        self.entries.iter().fold(0, |sum, entry| {
            sum.saturating_add(entry.len()).saturating_add(1)
        })
    }
}

/// The base64 among the entries of a store, as [`base64::split`] finds it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Base64 {
    /// Entries that hold base64.
    pub strings: u64,
    /// The base64 text of those entries, without quotes and prefix.
    pub text_bytes: u64,
    /// The bytes that text decodes to.
    pub binary_bytes: u64,
}

impl Store {
    /// The base64 among the entries.
    pub fn base64(&self) -> Base64 {
        let mut found = Base64::default();
        for entry in &self.entries {
            if let Some((before, binary)) = base64::split(entry) {
                let text = entry.len().saturating_sub(before).saturating_sub(1);
                found.strings = found.strings.saturating_add(1);
                found.text_bytes = found.text_bytes.saturating_add(len_u64(text));
                found.binary_bytes = found.binary_bytes.saturating_add(len_u64(binary.len()));
            }
        }
        found
    }

    /// The store as two streams to keep: `text` holds every entry and a newline, an entry with
    /// base64 as [`BASE64`] and the part before the base64; `binary` holds the bytes of each
    /// such base64, its length first ([`bytes::put_len`]).
    pub fn encode(&self) -> (Vec<u8>, Vec<u8>) {
        let mut streams = Encoded::default();
        for entry in &self.entries {
            if !streams.push_base64(entry) {
                streams.push_text(entry, None);
            }
        }
        (streams.text, streams.binary)
    }

    /// The store as three streams to keep, as [`Self::encode`], but an entry without base64
    /// that is close to an earlier one is [`DELTA`] and the bytes its delta inserts in `text`;
    /// `copies` holds per delta how many entries back its earlier entry is, then its copies
    /// ([`delta`]).
    pub fn encode_deltas(&self) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let mut streams = Encoded::default();
        let mut earlier = Earlier::default();
        for (number, entry) in self.entries.iter().enumerate() {
            if !streams.push_base64(entry) {
                let found = earlier.delta(number, entry, &self.entries);
                let back =
                    found.map(|(reference, delta)| (number.saturating_sub(reference), delta));
                streams.push_text(entry, back);
            }
        }
        (streams.text, streams.binary, streams.copies)
    }

    /// The store that [`Self::encode`] wrote, `None` when a stream is broken.
    pub fn decode(text: &[u8], binary: &[u8]) -> Option<Self> {
        Self::decode_deltas(text, binary, &[])
    }

    /// The store that [`Self::encode_deltas`] wrote, `None` when a stream is broken or a delta
    /// refers to no earlier entry.
    pub fn decode_deltas(text: &[u8], mut binary: &[u8], mut copies: &[u8]) -> Option<Self> {
        let mut store = Self::default();
        for record in text.split_inclusive(|&byte| byte == b'\n') {
            let entry = record.strip_suffix(b"\n")?;
            let entry = match entry.split_first() {
                Some((&BASE64, before)) => {
                    let len = bytes::take_len(&mut binary)?;
                    base64::join(before, bytes::take(&mut binary, len)?)
                }
                Some((&DELTA, inserted)) => {
                    let back = bytes::take_len(&mut copies)?;
                    let earlier = store.entries.len().checked_sub(back)?;
                    let reference = store.entries.get(earlier)?;
                    delta::apply(reference, &mut copies, inserted)?
                }
                _ => entry.to_vec(),
            };
            store
                .numbers
                .insert(blake3::hash(&entry), store.entries.len());
            store.entries.push(entry);
        }
        (binary.is_empty() && copies.is_empty()).then_some(store)
    }
}

/// The streams of a store being encoded.
#[derive(Debug, Default)]
struct Encoded {
    text: Vec<u8>,
    binary: Vec<u8>,
    copies: Vec<u8>,
}

impl Encoded {
    /// Adds `entry` with its base64 as binary; `false`, adding nothing, when it holds none.
    fn push_base64(&mut self, entry: &[u8]) -> bool {
        let Some((before, bytes)) = base64::split(entry) else {
            return false;
        };
        self.text.push(BASE64);
        self.text
            .extend_from_slice(entry.get(..before).unwrap_or_default());
        self.text.push(b'\n');
        bytes::put_len(&mut self.binary, bytes.len());
        self.binary.extend_from_slice(&bytes);
        true
    }

    /// Adds `entry`, which holds no base64, as the delta `found` names (how many entries back
    /// its earlier entry is, and the delta), else as it is.
    fn push_text(&mut self, entry: &[u8], found: Option<(usize, delta::Delta)>) {
        if let Some((back, delta)) = found {
            self.text.push(DELTA);
            self.text.extend_from_slice(&delta.inserted);
            bytes::put_len(&mut self.copies, back);
            self.copies.extend_from_slice(&delta.copies);
        } else {
            self.text.extend_from_slice(entry);
        }
        self.text.push(b'\n');
    }
}

/// A length as `u64`; no length in memory is longer.
fn len_u64(len: usize) -> u64 {
    u64::try_from(len).unwrap_or(u64::MAX)
}

/// Whether `value` is a string with at least [`MIN_LEN`] bytes between its quotes.
fn is_long(value: &[u8]) -> bool {
    value.first() == Some(&b'"') && value.len().saturating_sub(2) >= MIN_LEN
}

/// The entry number in the digits of a reference.
fn number(digits: &[u8]) -> Option<usize> {
    std::str::from_utf8(digits).ok()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use proptest::prelude::*;

    use super::*;

    /// A string value as written with `len` bytes between its quotes.
    fn string(fill: char, len: usize) -> Vec<u8> {
        format!("\"{}\"", fill.to_string().repeat(len)).into_bytes()
    }

    #[test]
    fn long_strings_are_stored_once_and_referenced_by_number() {
        let mut store = Store::default();
        let (a, b) = (string('a', MIN_LEN), string('b', 100));
        assert_eq!(store.reference(&a), Some(b"\x000".to_vec()));
        assert_eq!(store.reference(&b), Some(b"\x001".to_vec()));
        assert_eq!(store.reference(&a), Some(b"\x000".to_vec()));
        assert_eq!(store.entries, [a.clone(), b.clone()]);
        assert_eq!(store.len(), 2);
        // Each entry with its quotes and a newline.
        assert_eq!(store.bytes(), 67 + 103);
        assert_eq!(store.value(b"\x000"), Some(a.as_slice()));
        assert_eq!(store.value(b"\x001"), Some(b.as_slice()));
    }

    #[test]
    fn short_strings_and_other_values_stay_in_the_stream() {
        let mut store = Store::default();
        let number = vec![b'1'; 200];
        for value in [&string('a', 63)[..], b"\"\"", b"true", &number, b""] {
            assert_eq!(store.reference(value), None, "{value:?}");
            assert_eq!(store.value(value), Some(value));
        }
        assert_eq!(store, Store::default());
        assert_eq!(store.bytes(), 0);
    }

    #[test]
    fn the_store_comes_back_from_its_streams_with_base64_as_binary() {
        let mut store = Store::default();
        let image = format!("\"data:image/png;base64,{}\"", "aGk1".repeat(20)).into_bytes();
        let bare = format!("\"{}\"", "aGk1".repeat(16)).into_bytes();
        for value in [&string('a', 70), &image, &bare] {
            store.reference(value);
        }
        assert_eq!(
            store.base64(),
            Base64 {
                strings: 2,
                text_bytes: 80 + 64,
                binary_bytes: 60 + 48,
            }
        );
        let (text, binary) = store.encode();
        assert_eq!(binary.len(), 1 + 60 + 1 + 48);
        assert!(text.starts_with(&string('a', 70)));
        assert!(text.ends_with(b"\n\x01\"\n"));
        let back = Store::decode(&text, &binary).unwrap();
        assert_eq!(back, store);
        assert_eq!(Store::decode(b"", b""), Some(Store::default()));
        for (text, binary) in [
            (&b"\"x\""[..], &b""[..]),
            (b"\x01\"\n", b""),
            (b"\x01\"\n", b"\x05ab"),
            (b"\"x\"\n", b"\x00"),
        ] {
            assert_eq!(Store::decode(text, binary), None, "{text:?} {binary:?}");
        }
    }

    #[test]
    fn references_to_no_entry_are_refused() {
        let mut store = Store::default();
        store.reference(&string('a', 80));
        for record in [&b"\x001"[..], b"\x00", b"\x00x", b"\x00\xff", b"\x00-1"] {
            assert_eq!(store.value(record), None, "{record:?}");
        }
    }

    /// A long string as written: `body` between quotes.
    fn quoted(body: &[u8]) -> Vec<u8> {
        [&b"\""[..], body, b"\""].concat()
    }

    /// `len` invented lowercase letters and spaces from a simple generator seeded with `seed`:
    /// no run of 16 of them repeats by chance.
    fn letters(len: usize, seed: u64) -> Vec<u8> {
        let mut state = seed;
        (0..len)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                match u8::try_from(state.wrapping_shr(59)).unwrap() {
                    26.. => b' ',
                    letter => b'a'.wrapping_add(letter),
                }
            })
            .collect()
    }

    /// The store with the long strings `values`, as written, added in order.
    fn store_of(values: &[Vec<u8>]) -> Store {
        let mut store = Store::default();
        for value in values {
            store.reference(value).unwrap();
        }
        store
    }

    /// The records of the text stream of a store that hold a delta.
    fn deltas(text: &[u8]) -> usize {
        text.split_inclusive(|&byte| byte == b'\n')
            .filter(|record| record.first() == Some(&DELTA))
            .count()
    }

    /// An entry edited from an earlier one and an entry edited from that one are deltas; the
    /// entry with base64 between them is no reference and stays binary.
    #[test]
    fn a_delta_of_a_delta_comes_back() {
        let first = letters(600, 1);
        let mut second = first.clone();
        second.splice(100..110, *b"FIRST EDIT");
        let mut third = second.clone();
        third.splice(400..400, *b"SECOND EDIT");
        let image = format!("\"data:image/png;base64,{}\"", "aGk1".repeat(100)).into_bytes();
        let store = store_of(&[quoted(&first), image, quoted(&second), quoted(&third)]);
        let (text, binary, copies) = store.encode_deltas();
        assert_eq!(deltas(&text), 2);
        assert_ne!(binary, Vec::<u8>::new());
        // The second entry refers to the first, two entries back, past the image.
        assert_eq!(copies.first(), Some(&2));
        assert_eq!(Store::decode_deltas(&text, &binary, &copies), Some(store));
        // Prototype 1 knows no deltas.
        assert_eq!(Store::decode(&text, &binary), None);
    }

    /// A delta that refers to itself or to an entry before the first, a delta without copies
    /// and copies left over are refused.
    #[test]
    fn deltas_that_refer_to_no_earlier_entry_are_refused() {
        let first = quoted(&letters(200, 2));
        let text = [&first[..], b"\n", &[DELTA], b"x\n"].concat();
        let back = Store::decode_deltas(&text, b"", &[1, 0]).unwrap();
        assert_eq!(back.entries, [first, b"x".to_vec()]);
        for copies in [&[0, 0][..], &[2, 0], b"", &[1, 0, 7]] {
            assert_eq!(Store::decode_deltas(&text, b"", copies), None, "{copies:?}");
        }
    }

    proptest! {
        #[test]
        fn entries_edited_from_earlier_ones_come_back(
            seed in any::<u64>(),
            edits in prop::collection::vec(
                (
                    any::<prop::sample::Index>(),
                    prop::collection::vec((any::<prop::sample::Index>(), 0_usize..20, "[A-Z]{0,12}"), 0..4),
                ),
                1..6,
            ),
        ) {
            // Long enough for copies; the edits can shorten it by 380 bytes at most.
            let mut bodies = vec![letters(2 * delta::MIN_COPY + 200, seed)];
            for (from, changes) in edits {
                let mut body = from.get(&bodies).clone();
                for (at, cut, insert) in changes {
                    let at = at.index(body.len());
                    let end = at.saturating_add(cut).min(body.len());
                    body.splice(at..end, insert.into_bytes());
                }
                bodies.push(body);
            }
            let values: Vec<Vec<u8>> = bodies.iter().map(|body| quoted(body)).collect();
            let store = store_of(&values);
            let (text, binary, copies) = store.encode_deltas();
            prop_assert_eq!(Store::decode_deltas(&text, &binary, &copies), Some(store));
        }

        #[test]
        fn every_long_string_is_stored_once_and_every_value_comes_back(
            values in prop::collection::vec(prop_oneof![
                prop::sample::select(vec![63, 64, 90]).prop_map(|len| String::from_utf8(string('x', len)).unwrap()),
                "\"[ab]{62,66}\"",
                "[0-9]{60,70}",
            ], 0..20),
        ) {
            let mut store = Store::default();
            for value in &values {
                let value = value.as_bytes();
                let record = store.reference(value).unwrap_or_else(|| value.to_vec());
                prop_assert_eq!(store.value(&record), Some(value));
            }
            let long: BTreeSet<&[u8]> = values
                .iter()
                .filter(|value| value.starts_with('"') && value.len() >= 66)
                .map(String::as_bytes)
                .collect();
            let stored: BTreeSet<&[u8]> = store.entries.iter().map(Vec::as_slice).collect();
            prop_assert_eq!(store.len(), long.len());
            prop_assert_eq!(stored, long);
        }
    }
}
