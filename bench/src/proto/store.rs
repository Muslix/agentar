//! The store of long strings: every string value with at least [`MIN_LEN`] bytes between its
//! quotes is kept once, found again by its BLAKE3, and its value stream holds only a reference
//! to it. One store serves every file of a source, so a string shared by lines or by files is
//! stored once. Prototype A keeps an entry close to an earlier one as a delta against it
//! ([`delta`], ADR 0029), and can keep the entries by field path with similar ones next to each
//! other ([`Store::order`], ADR 0030). Pure: knows no files.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use super::delta::{self, Earlier};
use super::timings::{Step, Timer};
use super::{base64, bytes, views};
use crate::images::Format;
use crate::minhash::{self, Index};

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

    /// The entries, each as written, in the order of their numbers.
    pub fn entries(&self) -> impl Iterator<Item = &[u8]> {
        self.entries.iter().map(Vec::as_slice)
    }

    /// The size of the store as a stream: every entry followed by a newline, as in the value
    /// streams. No entry holds one: it is part of a line.
    pub fn bytes(&self) -> usize {
        self.entries.iter().fold(0, |sum, entry| {
            sum.saturating_add(entry.len()).saturating_add(1)
        })
    }
}

/// The base64 among the entries of a store, as [`base64::find`] finds it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Base64 {
    /// Entries that hold base64.
    pub strings: u64,
    /// The base64 text of those entries as written, without the text around it.
    pub text_bytes: u64,
    /// The bytes that text decodes to.
    pub binary_bytes: u64,
    /// Pieces of base64 that decode to a PNG, JPEG, GIF or WebP file, per format.
    pub png: u64,
    pub jpeg: u64,
    pub gif: u64,
    pub webp: u64,
}

impl Store {
    /// The base64 among the entries.
    pub fn base64(&self) -> Base64 {
        let mut found = Base64::default();
        for runs in self.entries.iter().map(|entry| base64::find(entry)) {
            found.strings = found.strings.saturating_add(u64::from(!runs.is_empty()));
            for run in runs {
                let text = run.end.saturating_sub(run.start);
                found.text_bytes = found.text_bytes.saturating_add(len_u64(text));
                let binary = len_u64(run.binary.len());
                found.binary_bytes = found.binary_bytes.saturating_add(binary);
                let format = match run.format() {
                    Some(Format::Png) => &mut found.png,
                    Some(Format::Jpeg) => &mut found.jpeg,
                    Some(Format::Gif) => &mut found.gif,
                    Some(Format::Webp) => &mut found.webp,
                    None => continue,
                };
                *format = format.saturating_add(1);
            }
        }
        found
    }

    /// The bytes of every piece of base64 among the entries that decodes to an image of
    /// `format`, in the order of the entries.
    pub fn images(&self, format: Format) -> impl Iterator<Item = Vec<u8>> + '_ {
        self.entries
            .iter()
            .flat_map(|entry| base64::find(entry))
            .filter(move |run| run.format() == Some(format))
            .map(|run| run.binary)
    }

    /// The store as two streams to keep: `text` holds every entry and a newline, an entry with
    /// base64 as [`BASE64`] and the entry without its base64; `binary` holds per such entry
    /// where its base64 sat, how it was written and its bytes ([`base64::cut`]).
    pub fn encode(&self) -> (Vec<u8>, Vec<u8>) {
        self.encode_from(0)
    }

    /// The entries from number `first` on as [`Self::encode`] writes them: the part of the
    /// store a segment of an archive adds ([`super::segment`]).
    pub fn encode_from(&self, first: usize) -> (Vec<u8>, Vec<u8>) {
        let mut streams = Encoded::default();
        for entry in self.entries.iter().skip(first) {
            if !streams.push_base64(entry) {
                streams.push_text(entry, None);
            }
        }
        (streams.text, streams.binary)
    }

    /// The store as three streams to keep, as [`Self::encode`] writes them from every entry
    /// without the line numbers of its file views; `lines` holds per entry the description of
    /// the runs of numbers taken out ([`views::cut`], ADR 0041), one byte 0 for an entry without.
    pub fn encode_lines(&self) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let mut streams = Encoded::default();
        let mut lines = Vec::new();
        let mut stripped = Vec::new();
        for entry in &self.entries {
            stripped.clear();
            views::cut(entry, &mut stripped, &mut lines);
            if !streams.push_base64(&stripped) {
                streams.push_text(&stripped, None);
            }
        }
        (streams.text, streams.binary, lines)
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

    /// The store that [`Self::encode`] wrote, `None` when a stream is broken. Timed by `timer`:
    /// each entry read back, its base64 encoded again, as [`Step::Base64`], and found by its
    /// BLAKE3 as [`Step::Store`].
    pub fn decode(text: &[u8], binary: &[u8], timer: &mut Timer) -> Option<Self> {
        Self::decode_timed(text, binary, &[], None, timer)
    }

    /// This store with the entries that [`Self::encode_from`] wrote after the ones it holds,
    /// numbered on from them; `None` when a stream is broken.
    pub fn decode_onto(mut self, text: &[u8], binary: &[u8]) -> Option<Self> {
        let added = Self::decode(text, binary, &mut Timer::off())?;
        let first = self.entries.len();
        for (hash, number) in added.numbers {
            self.numbers.insert(hash, number.saturating_add(first));
        }
        self.entries.extend(added.entries);
        Some(self)
    }

    /// The store with entries that hold nothing up to number `len`, in place of entries that
    /// are not read: fetching one file of an archive ([`super::segment`]) reads only the
    /// segments whose long strings the file refers to. A reference to such an entry gives an
    /// empty value, so its file does not come back with its BLAKE3.
    pub fn skip_to(&mut self, len: usize) {
        self.entries.resize(len.max(self.entries.len()), Vec::new());
    }

    /// The store without the entries from number `len` on, as it was before they came.
    pub fn truncate(&mut self, len: usize) {
        let gone = self.entries.split_off(len.min(self.entries.len()));
        for entry in gone {
            self.numbers.remove(&blake3::hash(&entry));
        }
    }

    /// The store that [`Self::encode_lines`] wrote, `None` when a stream is broken; timed as
    /// [`Self::decode`] says, the line numbers put back as part of [`Step::Base64`].
    pub fn decode_lines(
        text: &[u8],
        binary: &[u8],
        lines: &[u8],
        timer: &mut Timer,
    ) -> Option<Self> {
        Self::decode_timed(text, binary, &[], Some(lines), timer)
    }

    /// The store that [`Self::encode_deltas`] wrote, `None` when a stream is broken or a delta
    /// refers to no earlier entry.
    pub fn decode_deltas(text: &[u8], binary: &[u8], copies: &[u8]) -> Option<Self> {
        Self::decode_timed(text, binary, copies, None, &mut Timer::off())
    }

    /// The store that [`Self::encode_deltas`] or, with `lines`, [`Self::encode_lines`] wrote,
    /// timed as [`Self::decode`] says.
    fn decode_timed(
        text: &[u8],
        mut binary: &[u8],
        mut copies: &[u8],
        mut lines: Option<&[u8]>,
        timer: &mut Timer,
    ) -> Option<Self> {
        let mut store = Self::default();
        for record in text.split_inclusive(|&byte| byte == b'\n') {
            let entry = record.strip_suffix(b"\n")?;
            let entry = match entry.split_first() {
                Some((&BASE64, text)) => base64::join(text, &mut binary)?,
                Some((&DELTA, inserted)) => {
                    let back = bytes::take_len(&mut copies)?;
                    let earlier = store.entries.len().checked_sub(back)?;
                    let reference = store.entries.get(earlier)?;
                    delta::apply(reference, &mut copies, inserted)?
                }
                _ => entry.to_vec(),
            };
            let entry = match &mut lines {
                Some(runs) => views::join(&entry, runs)?,
                None => entry,
            };
            timer.lap(Step::Base64);
            store
                .numbers
                .insert(blake3::hash(&entry), store.entries.len());
            store.entries.push(entry);
            timer.lap(Step::Store);
        }
        let rest = lines.unwrap_or_default();
        (binary.is_empty() && copies.is_empty() && rest.is_empty()).then_some(store)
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
        let runs = base64::find(entry);
        if runs.is_empty() {
            return false;
        }
        self.text.push(BASE64);
        base64::cut(entry, &runs, &mut self.text, &mut self.binary);
        self.text.push(b'\n');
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

impl Store {
    /// Every entry number once, in the order prototype A keeps the store in: group by group, an
    /// entry in the first of `groups` that names it, then the entries no group names as one
    /// group more. Inside a group an entry follows the most similar earlier entry of the group ([`Index::closest`])
    /// and the entries that follow that one already, so similar strings sit together; an entry
    /// with base64 or without a similar one starts a family of its own. Every entry comes after
    /// the one it follows, so a delta against it still points back.
    pub fn order(&self, groups: &[Vec<usize>]) -> Vec<usize> {
        let mut placed = vec![false; self.entries.len()];
        let mut order = Vec::with_capacity(self.entries.len());
        let rest: Vec<usize> = (0..self.entries.len()).collect();
        for group in groups.iter().chain([&rest]) {
            let fresh: Vec<usize> = group
                .iter()
                .copied()
                .filter(|&number| {
                    placed
                        .get_mut(number)
                        .is_some_and(|seen| !std::mem::replace(seen, true))
                })
                .collect();
            order.extend(self.families(&fresh));
        }
        order
    }

    /// The entries `group` names, each family together in the order of its first entry, and
    /// inside a family each entry after the one it is most similar to.
    fn families(&self, group: &[usize]) -> Vec<usize> {
        let mut index = Index::default();
        let mut indexed = Vec::new();
        let mut roots = Vec::new();
        let mut children: HashMap<usize, Vec<usize>> = HashMap::new();
        for (at, entry) in group
            .iter()
            .map(|&number| self.entries.get(number))
            .enumerate()
        {
            let Some(entry) = entry.filter(|entry| base64::find(entry).is_empty()) else {
                roots.push(at);
                continue;
            };
            let signature = index.signature(&minhash::shingles(entry));
            match index.closest(&signature).and_then(|id| indexed.get(id)) {
                Some(&parent) => children.entry(parent).or_default().push(at),
                None => roots.push(at),
            }
            index.insert(&signature);
            indexed.push(at);
        }
        let mut order = Vec::with_capacity(group.len());
        let mut next: Vec<usize> = roots.into_iter().rev().collect();
        while let Some(at) = next.pop() {
            order.extend(group.get(at));
            next.extend(children.remove(&at).into_iter().flatten().rev());
        }
        order
    }

    /// The store with its entries in `order`, entry numbers as [`Self::order`] gives them, and
    /// for each old entry number its new one.
    pub fn reordered(&self, order: &[usize]) -> (Self, Vec<usize>) {
        let mut store = Self::default();
        let mut new = vec![0; self.entries.len()];
        let mut unused = 0;
        for (position, (number, entry)) in order
            .iter()
            .filter_map(|&number| Some((number, self.entries.get(number)?)))
            .enumerate()
        {
            *new.get_mut(number).unwrap_or(&mut unused) = position;
            store.numbers.insert(blake3::hash(entry), position);
            store.entries.push(entry.clone());
        }
        (store, new)
    }
}

/// The entry number a record of a value stream refers to, `None` when it is no reference.
pub fn referenced(record: &[u8]) -> Option<usize> {
    match record.split_first() {
        Some((&REFERENCE, digits)) => number(digits),
        _ => None,
    }
}

/// `text`, the records of a value stream each followed by a newline, with every reference
/// naming the entry number that `new` gives for its old one.
pub fn renumbered(text: &[u8], new: &[usize]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for record in text.split_inclusive(|&byte| byte == b'\n') {
        let bare = record.strip_suffix(b"\n").unwrap_or(record);
        match referenced(bare).and_then(|number| new.get(number)) {
            Some(number) => {
                out.push(REFERENCE);
                out.extend_from_slice(number.to_string().as_bytes());
                out.push(b'\n');
            }
            None => out.extend_from_slice(record),
        }
    }
    out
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

    /// Prototype A keeps the entries group by group, an entry after the most similar earlier
    /// one of its group; base64 starts a family of its own, and the entries no group names come
    /// last, in their order.
    #[test]
    fn entries_are_ordered_by_group_and_then_by_similarity() {
        let (a, b) = (quoted(&letters(600, 1)), quoted(&letters(600, 2)));
        let (mut a_edited, mut b_edited) = (a.clone(), b.clone());
        a_edited.splice(300..305, *b"EDIT");
        b_edited.splice(100..101, *b"X");
        let image = format!("\"data:image/png;base64,{}\"", "aGk1".repeat(40)).into_bytes();
        let mut store = Store::default();
        for entry in [
            &a,
            &b,
            &a_edited,
            &image,
            &b_edited,
            &quoted(&letters(600, 3)),
        ] {
            store.reference(entry).unwrap();
        }
        let groups = [vec![1, 0, 2, 99, 4, 1], vec![3, 4, 0]];
        let order = store.order(&groups);
        assert_eq!(order, [1, 4, 0, 2, 3, 5]);
        let (reordered, new) = store.reordered(&order);
        assert_eq!(new, [2, 0, 3, 4, 1, 5]);
        for (position, &number) in order.iter().enumerate() {
            assert_eq!(reordered.entries[position], store.entries[number]);
            let reference = format!("\0{position}");
            assert_eq!(
                reordered.value(reference.as_bytes()),
                Some(store.entries[number].as_slice())
            );
        }
        // Found again by its hash under its new number.
        let mut found = reordered.clone();
        assert_eq!(found.reference(&a_edited), Some(b"\x003".to_vec()));
        assert_eq!(found, reordered);
        // The entries no group names are one group more.
        assert_eq!(store.order(&[]), [0, 2, 1, 4, 3, 5]);
    }

    #[test]
    fn references_in_a_value_stream_are_renumbered() {
        assert_eq!(referenced(b"\x0012"), Some(12));
        assert_eq!(referenced(b"\"x\""), None);
        let text = b"\x001\n\"plain\"\n\x005\n\x0042\n";
        let new = [3, 0, 1, 2, 4, 5];
        assert_eq!(renumbered(text, &new), b"\x000\n\"plain\"\n\x005\n\x0042\n");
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
        let png = format!("iVBORw0KGgoAAAAN{}", "aGk1".repeat(16));
        let gif = format!("R0lGODlhAQABAIAA{}", "aGk1".repeat(16));
        let escaped = format!("\"[{{\\\"a\\\":\\\"{png}\\\"}}, {gif}]\"").into_bytes();
        let jpeg = format!("/9j/4AAQSkZJRgAB{}", "aGk1".repeat(16));
        let webp = format!("UklGRiQAAABXRUJQ{}", "aGk1".repeat(16));
        let both = format!("\"{jpeg} {webp}\"").into_bytes();
        for value in [&string('a', 70), &image, &bare, &escaped, &both] {
            store.reference(value);
        }
        assert_eq!(
            store.base64(),
            Base64 {
                strings: 4,
                text_bytes: 80 + 64 + 4 * 80,
                binary_bytes: 60 + 48 + 4 * 60,
                png: 1,
                jpeg: 1,
                gif: 1,
                webp: 1,
            }
        );
        let bytes = |text: &str| {
            base64::find(format!("\"{text}\"").as_bytes())
                .pop()
                .unwrap()
        };
        for (format, text) in [
            (Format::Png, &png),
            (Format::Jpeg, &jpeg),
            (Format::Webp, &webp),
        ] {
            let images: Vec<Vec<u8>> = store.images(format).collect();
            assert_eq!(images, [bytes(text).binary], "{format:?}");
        }
        let (text, binary) = store.encode();
        assert_eq!(binary.len(), 4 + 60 + 4 + 48 + 2 * (1 + 2 * 3 + 60 + 60));
        assert!(text.starts_with(&string('a', 70)));
        assert!(text.ends_with(b"\n\x01\"\"\n\x01\"[{\\\"a\\\":\\\"\\\"}, ]\"\n\x01\" \"\n"));
        let back = Store::decode(&text, &binary, &mut Timer::off()).unwrap();
        assert_eq!(back, store);
        assert_eq!(
            Store::decode(b"", b"", &mut Timer::off()),
            Some(Store::default())
        );
        for (text, binary) in [
            (&b"\"x\""[..], &b""[..]),
            (b"\x01\"\n", b""),
            (b"\x01\"\n", b"\x05ab"),
            (b"\"x\"\n", b"\x00"),
        ] {
            assert_eq!(
                Store::decode(text, binary, &mut Timer::off()),
                None,
                "{text:?} {binary:?}"
            );
        }
    }

    /// With line numbers taken out, an entry with base64 keeps it as binary too, an entry
    /// without numbers is described by one byte 0, and the store comes back; a description
    /// that is broken, missing or left over is refused.
    #[test]
    fn line_numbers_are_taken_out_of_every_entry_and_put_back() {
        let view: Vec<String> = (1..=4)
            .map(|line| format!("{line}\\tline {line} of a file"))
            .collect();
        let view = quoted(view.join("\\n").as_bytes());
        let image = format!(
            "\"{}\\n1\\tA\\n2\\tB\\n3\\tC\"",
            "iVBORw0KGgoAAAAN".repeat(70)
        );
        let store = store_of(&[view, quoted(&letters(80, 1)), image.into_bytes()]);
        let (text, binary, lines) = store.encode_lines();
        assert_eq!(lines[0], 1);
        assert_eq!(
            text.split(|&byte| byte == b'\n').nth(1),
            Some(&quoted(&letters(80, 1))[..])
        );
        assert_eq!(text.split(|&byte| byte == b'\n').nth(2).unwrap()[0], BASE64);
        assert_ne!(binary, Vec::<u8>::new());
        let back = Store::decode_lines(&text, &binary, &lines, &mut Timer::off()).unwrap();
        assert_eq!(back, store);
        let mut longer = lines.clone();
        longer.push(0);
        for lines in [&lines[..lines.len().saturating_sub(1)], &longer, b"\x09"] {
            assert_eq!(
                Store::decode_lines(&text, &binary, lines, &mut Timer::off()),
                None,
                "{lines:?}"
            );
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

    /// Skipped entries hold nothing and are not found by a hash; skipping to a number the store
    /// has reached already changes nothing.
    #[test]
    fn skipped_entries_hold_nothing() {
        let mut store = Store::default();
        let a = string('a', 80);
        store.reference(&a);
        store.skip_to(3);
        assert_eq!(store.len(), 3);
        assert_eq!(store.value(b"\x002"), Some(&b""[..]));
        assert_eq!(store.reference(&a), Some(b"\x000".to_vec()));
        store.skip_to(1);
        assert_eq!(store.len(), 3);
        let b = string('b', 80);
        assert_eq!(store.reference(&b), Some(b"\x003".to_vec()));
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
        assert_eq!(Store::decode(&text, &binary, &mut Timer::off()), None);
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
