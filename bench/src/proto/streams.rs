//! One file as field streams and back: pure, gets the bytes of a file, knows no paths.
//!
//! Every stream is a list of records, each followed by a newline byte. No record holds one: a
//! line ends at a newline, and skeletons and values are parts of a line. A long string goes to
//! the [`Store`] of its source, and its value stream holds a reference instead. A UUID or a
//! timestamp goes to the code stream of its path when its code gives it back as written, and
//! its value stream holds a short record instead ([`codes`]).

use std::borrow::Cow;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::codes::{self, Codes, Kind, Reader};
use super::json;
use super::search::Text;
use super::store::{self, Store};
use super::timings::{Step, Timer};

/// A file split into streams, with the BLAKE3 of the original to check the way back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Streams {
    /// One record per line: its skeleton, or nothing when the line is in `fallback`.
    skeletons: Vec<u8>,
    /// The lines stored unchanged: not JSON, or not given back byte for byte by the split.
    fallback: Vec<u8>,
    /// The values of each path, in line order.
    values: BTreeMap<Vec<u8>, Stream>,
    /// Whether the last line has no newline.
    unterminated: bool,
    lines: u64,
    fallback_lines: u64,
    bytes: u64,
    /// Long strings replaced by a reference.
    long_strings: u64,
    /// Bytes the references save in the value streams: each long string less its reference.
    referenced_bytes: u64,
    /// Values in the code streams.
    timestamps: u64,
    uuids: u64,
    /// Bytes the codes save: each value less its record and its code.
    code_saved_bytes: u64,
    checksum: blake3::Hash,
}

/// The values of one path.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Stream {
    /// A record per value: the value as written, a reference into the store or the record of a
    /// code.
    text: Vec<u8>,
    /// The codes of the UUIDs and timestamps.
    codes: Codes,
}

impl Streams {
    /// Splits every line of `file` into its skeleton and values. A line that [`json::split`]
    /// refuses goes to the fallback unchanged; a skeleton is never empty, so an empty skeleton
    /// record marks it. Long strings go to `store`, which may hold strings of other files.
    pub fn split(file: &[u8], store: &mut Store) -> Self {
        Self::split_timed(file, store, &mut Timer::off())
    }

    /// [`Self::split`], timed by `timer`: the BLAKE3 of `file` as [`Step::Checksum`], every
    /// line and the streams of its values as [`Step::Split`], long strings as [`Step::Store`]
    /// and every other value as [`Step::Codes`], whether it has a code or not.
    pub fn split_timed(file: &[u8], store: &mut Store, timer: &mut Timer) -> Self {
        let checksum = blake3::hash(file);
        timer.lap(Step::Checksum);
        let mut streams = Self {
            skeletons: Vec::new(),
            fallback: Vec::new(),
            values: BTreeMap::new(),
            unterminated: !file.is_empty() && !file.ends_with(b"\n"),
            lines: 0,
            fallback_lines: 0,
            bytes: len_u64(file.len()),
            long_strings: 0,
            referenced_bytes: 0,
            timestamps: 0,
            uuids: 0,
            code_saved_bytes: 0,
            checksum,
        };
        for line in records(file) {
            streams.lines = streams.lines.saturating_add(1);
            if let Some(split) = json::split(line) {
                streams.skeletons.extend_from_slice(&split.skeleton);
                for (path, value) in split.values {
                    streams.push(path, value, store, timer);
                }
            } else {
                streams.fallback_lines = streams.fallback_lines.saturating_add(1);
                streams.fallback.extend_from_slice(line);
                streams.fallback.push(b'\n');
            }
            streams.skeletons.push(b'\n');
        }
        timer.lap(Step::Split);
        streams
    }

    /// Adds `value` to the stream of `path`: a long string as its reference into `store`, a
    /// UUID or timestamp as its code.
    fn push(&mut self, path: Vec<u8>, value: &[u8], store: &mut Store, timer: &mut Timer) {
        let stream = self.values.entry(path).or_default();
        timer.lap(Step::Split);
        let codes_before = stream.codes.len();
        if let Some(reference) = store.reference(value) {
            timer.lap(Step::Store);
            stream.text.extend_from_slice(&reference);
            self.long_strings = self.long_strings.saturating_add(1);
            let saved = value.len().saturating_sub(reference.len());
            self.referenced_bytes = self.referenced_bytes.saturating_add(len_u64(saved));
        } else if let Some(record) = stream.codes.encode(value) {
            timer.lap(Step::Codes);
            stream.text.extend_from_slice(&record);
            let count = match codes::kind(&record) {
                Some(Kind::Timestamp) => &mut self.timestamps,
                _ => &mut self.uuids,
            };
            *count = count.saturating_add(1);
            let code = stream.codes.len().saturating_sub(codes_before);
            let saved = value
                .len()
                .saturating_sub(record.len())
                .saturating_sub(code);
            self.code_saved_bytes = self.code_saved_bytes.saturating_add(len_u64(saved));
        } else {
            timer.lap(Step::Codes);
            stream.text.extend_from_slice(value);
        }
        stream.text.push(b'\n');
    }

    /// Builds the file again from the streams and the store of its source. `None` when a
    /// stream ends too early, a skeleton is broken, a reference names no entry or a code is
    /// broken.
    pub fn rebuild(&self, store: &Store) -> Option<Vec<u8>> {
        self.rebuild_timed(store, &mut Timer::off())
    }

    /// [`Self::rebuild`], timed by `timer`: every value from a code as [`Step::Codes`], the
    /// rest, other values taken from the store or as written too, as [`Step::Join`].
    pub fn rebuild_timed(&self, store: &Store, timer: &mut Timer) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(usize::try_from(self.bytes).unwrap_or_default());
        let mut fallback = records(&self.fallback);
        let mut values: BTreeMap<&[u8], _> = self
            .values
            .iter()
            .map(|(path, stream)| {
                (
                    path.as_slice(),
                    (records(&stream.text), stream.codes.reader()),
                )
            })
            .collect();
        for skeleton in records(&self.skeletons) {
            if skeleton.is_empty() {
                out.extend_from_slice(fallback.next()?);
            } else {
                let line = json::fill(skeleton, |path| {
                    let (records, codes) = values.get_mut(path)?;
                    let record = records.next()?;
                    timer.lap(Step::Join);
                    value(record, store, codes, timer)
                })?;
                out.extend_from_slice(&line);
            }
            out.push(b'\n');
        }
        if self.unterminated {
            out.pop();
        }
        timer.lap(Step::Join);
        Some(out)
    }

    /// Whether [`Self::rebuild`] gives the file back byte for byte: its BLAKE3 is the
    /// original's.
    pub fn bit_exact(&self, store: &Store) -> bool {
        self.rebuild(store)
            .is_some_and(|file| blake3::hash(&file) == self.checksum)
    }

    /// The lines of the file and how many of them hold `text` as [`search`](super::search)
    /// counts it, told without rebuilding a line: the skeletons name the path of each value, a
    /// value is looked at as its value stream holds it, a long string by `found`, which tells
    /// for every entry of the store whether it holds `text`, and a UUID or timestamp decoded
    /// from its code. `None` when a stream ends too early, a skeleton or a code is broken, or
    /// a reference names no entry of `found`.
    pub fn search(&self, text: &Text, found: &[bool]) -> Option<(u64, u64)> {
        let mut fallback = records(&self.fallback);
        let mut values: BTreeMap<&[u8], _> = self
            .values
            .iter()
            .map(|(path, stream)| {
                (
                    path.as_slice(),
                    (records(&stream.text), stream.codes.reader()),
                )
            })
            .collect();
        let (mut lines, mut matching) = (0_u64, 0_u64);
        for skeleton in records(&self.skeletons) {
            let hit = if skeleton.is_empty() {
                text.in_line(fallback.next()?)
            } else {
                let mut hit = false;
                json::holes(skeleton, |path| {
                    let (records, codes) = values.get_mut(path)?;
                    hit |= holds(records.next()?, text, found, codes)?;
                    Some(())
                })?;
                hit
            };
            lines = lines.saturating_add(1);
            matching = matching.saturating_add(u64::from(hit));
        }
        Some((lines, matching))
    }

    /// The entry numbers of the store that each value stream refers to, path by path, each in
    /// the order of its first reference and only in the first path that refers to it: the
    /// groups of [`Store::order`].
    pub fn groups(&self) -> Vec<Vec<usize>> {
        self.values
            .values()
            .map(|stream| {
                records(&stream.text)
                    .filter_map(store::referenced)
                    .collect()
            })
            .collect()
    }

    /// Makes every reference name the entry number that `new` gives for its old one, after the
    /// store was reordered ([`Store::reordered`]).
    pub fn renumber(&mut self, new: &[usize]) {
        for stream in self.values.values_mut() {
            stream.text = store::renumbered(&stream.text, new);
        }
    }

    /// The streams to keep, each with its name: `s` the skeletons, `f` the fallback, and for
    /// each path `v` and the path for its values and `c` and the path for its codes. Empty
    /// streams are left out.
    pub fn parts(&self) -> Vec<(Vec<u8>, &[u8])> {
        let mut parts = vec![
            (b"s".to_vec(), self.skeletons.as_slice()),
            (b"f".to_vec(), self.fallback.as_slice()),
        ];
        for (path, stream) in &self.values {
            parts.push(([b"v", path.as_slice()].concat(), stream.text.as_slice()));
            parts.push(([b"c", path.as_slice()].concat(), stream.codes.bytes()));
        }
        parts.retain(|(_, bytes)| !bytes.is_empty());
        parts
    }

    /// The streams of a file that ends with a newline, read back from the parts that
    /// [`Self::parts`] named, only to rebuild the file. `None` for a name it does not write.
    pub fn from_parts(parts: Vec<(Vec<u8>, Vec<u8>)>) -> Option<Self> {
        let mut streams = Self::split(b"", &mut Store::default());
        for (name, bytes) in parts {
            match name.split_first()? {
                (&b's', []) => streams.skeletons = bytes,
                (&b'f', []) => streams.fallback = bytes,
                (&b'v', path) => streams.values.entry(path.to_vec()).or_default().text = bytes,
                (&b'c', path) => {
                    let stream = streams.values.entry(path.to_vec()).or_default();
                    stream.codes = Codes::from_bytes(bytes);
                }
                _ => return None,
            }
        }
        Some(streams)
    }

    /// The numbers of this file, rebuilt with `store`. The store itself counts on its own,
    /// once per source: [`Counts::store`].
    pub fn counts(&self, store: &Store) -> Counts {
        Counts {
            files: 1,
            files_bit_exact: u64::from(self.bit_exact(store)),
            lines: self.lines,
            fallback_lines: self.fallback_lines,
            value_streams: len_u64(self.values.len()),
            bytes: self.bytes,
            skeleton_bytes: len_u64(self.skeletons.len()),
            value_bytes: self.values.values().fold(0, |sum, stream| {
                sum.saturating_add(len_u64(stream.text.len()))
            }),
            fallback_bytes: len_u64(self.fallback.len()),
            timestamps: self.timestamps,
            uuids: self.uuids,
            code_bytes: self.values.values().fold(0, |sum, stream| {
                sum.saturating_add(len_u64(stream.codes.len()))
            }),
            code_saved_bytes: self.code_saved_bytes,
            long_strings: self.long_strings,
            dedup_saved_bytes: i64::try_from(self.referenced_bytes).unwrap_or(i64::MAX),
            ..Counts::default()
        }
    }
}

/// The numbers of one file or the sum of several. Stream sizes count the newline after every
/// record.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub struct Counts {
    pub files: u64,
    /// Files whose rebuild has the BLAKE3 of the original.
    pub files_bit_exact: u64,
    pub lines: u64,
    /// Lines stored unchanged.
    pub fallback_lines: u64,
    /// Streams of values, one per path in each file.
    pub value_streams: u64,
    /// Size of the original files.
    pub bytes: u64,
    pub skeleton_bytes: u64,
    /// Value streams with references in place of long strings and records in place of codes.
    pub value_bytes: u64,
    pub fallback_bytes: u64,
    /// UUIDs and timestamps of RFC 3339 replaced by a code, each giving its value back as
    /// written.
    pub timestamps: u64,
    pub uuids: u64,
    /// The code streams: 16 bytes per UUID, a varint per timestamp.
    pub code_bytes: u64,
    /// Bytes that value streams and code streams hold less than the value streams would
    /// without codes.
    pub code_saved_bytes: u64,
    /// String values with at least 64 bytes between their quotes, each replaced by a reference.
    pub long_strings: u64,
    /// Distinct long strings, each stored once per source.
    pub stored_strings: u64,
    /// The store: each distinct long string once, as written, plus a newline.
    pub store_bytes: u64,
    /// Bytes that value streams and store hold less than the value streams would without the
    /// store; negative when long strings seldom repeat. A file counts what its references save,
    /// the store what it holds.
    pub dedup_saved_bytes: i64,
    /// Stored strings that hold base64 ([`base64`](super::base64)).
    pub base64_strings: u64,
    /// Their base64 as written, without the text around it: the bytes before unpacking.
    pub base64_bytes: u64,
    /// The bytes that base64 decodes to: after unpacking, as the store keeps them.
    pub base64_binary_bytes: u64,
    /// Pieces of that base64 that decode to a PNG, JPEG, GIF or WebP file, per format. Results
    /// written before they were counted read as 0.
    #[serde(default)]
    pub base64_png: u64,
    #[serde(default)]
    pub base64_jpeg: u64,
    #[serde(default)]
    pub base64_gif: u64,
    #[serde(default)]
    pub base64_webp: u64,
}

impl Counts {
    /// The numbers of the store of a source.
    pub fn store(store: &Store) -> Self {
        let bytes = store.bytes();
        let base64 = store.base64();
        Self {
            stored_strings: len_u64(store.len()),
            store_bytes: len_u64(bytes),
            dedup_saved_bytes: 0_i64.saturating_sub_unsigned(len_u64(bytes)),
            base64_strings: base64.strings,
            base64_bytes: base64.text_bytes,
            base64_binary_bytes: base64.binary_bytes,
            base64_png: base64.png,
            base64_jpeg: base64.jpeg,
            base64_gif: base64.gif,
            base64_webp: base64.webp,
            ..Self::default()
        }
    }

    /// Adds the numbers of `other`, saturating.
    pub fn add(&mut self, other: &Self) {
        for (sum, value) in [
            (&mut self.files, other.files),
            (&mut self.files_bit_exact, other.files_bit_exact),
            (&mut self.lines, other.lines),
            (&mut self.fallback_lines, other.fallback_lines),
            (&mut self.value_streams, other.value_streams),
            (&mut self.bytes, other.bytes),
            (&mut self.skeleton_bytes, other.skeleton_bytes),
            (&mut self.value_bytes, other.value_bytes),
            (&mut self.fallback_bytes, other.fallback_bytes),
            (&mut self.timestamps, other.timestamps),
            (&mut self.uuids, other.uuids),
            (&mut self.code_bytes, other.code_bytes),
            (&mut self.code_saved_bytes, other.code_saved_bytes),
            (&mut self.long_strings, other.long_strings),
            (&mut self.stored_strings, other.stored_strings),
            (&mut self.store_bytes, other.store_bytes),
            (&mut self.base64_strings, other.base64_strings),
            (&mut self.base64_bytes, other.base64_bytes),
            (&mut self.base64_binary_bytes, other.base64_binary_bytes),
            (&mut self.base64_png, other.base64_png),
            (&mut self.base64_jpeg, other.base64_jpeg),
            (&mut self.base64_gif, other.base64_gif),
            (&mut self.base64_webp, other.base64_webp),
        ] {
            *sum = sum.saturating_add(value);
        }
        self.dedup_saved_bytes = self
            .dedup_saved_bytes
            .saturating_add(other.dedup_saved_bytes);
    }
}

/// The value a record of a value stream stands for: decoded from the code stream of its path
/// (timed as [`Step::Codes`]), taken from the store, or the record itself (counted with the
/// next lap, [`Step::Join`]).
fn value<'a>(
    record: &'a [u8],
    store: &'a Store,
    codes: &mut Reader,
    timer: &mut Timer,
) -> Option<Cow<'a, [u8]>> {
    if codes::kind(record).is_some() {
        let value = codes.decode(record).map(Cow::Owned);
        timer.lap(Step::Codes);
        value
    } else {
        store.value(record).map(Cow::Borrowed)
    }
}

/// Whether the value a record of a value stream stands for holds `text` ([`Text::in_value`]):
/// a long string as `found` tells for its entry, a UUID or timestamp decoded from `codes`,
/// every other value as the record holds it. `None` when a reference names no entry of
/// `found` or a code is broken.
fn holds(record: &[u8], text: &Text, found: &[bool], codes: &mut Reader) -> Option<bool> {
    if let Some(entry) = store::referenced(record) {
        found.get(entry).copied()
    } else if codes::kind(record).is_some() {
        codes.decode(record).map(|value| text.in_value(&value))
    } else {
        Some(text.in_value(record))
    }
}

/// A length as `u64`; no length in memory is longer.
fn len_u64(len: usize) -> u64 {
    u64::try_from(len).unwrap_or(u64::MAX)
}

/// The records of a stream, or the lines of a file, without their newline. A last one without
/// a newline counts too; nothing has no records.
fn records(stream: &[u8]) -> impl Iterator<Item = &[u8]> {
    stream
        .split_inclusive(|&byte| byte == b'\n')
        .map(|record| record.strip_suffix(b"\n").unwrap_or(record))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const FILE: &[u8] = b"{\"type\":\"user\",\"n\":1}\nnot json\n\n[\"a\",{\"type\":\"x\"}]";

    /// Splits `file` with a store of its own.
    fn split(file: &[u8]) -> (Streams, Store) {
        let mut store = Store::default();
        (Streams::split(file, &mut store), store)
    }

    /// The groups of the store are the entries each path refers to first; after reordering the
    /// store and renumbering the references, the file comes back.
    #[test]
    fn groups_and_renumbered_references_follow_the_store() {
        let long = |fill: char| format!("\"{}\"", fill.to_string().repeat(70));
        let (x, y, z) = (long('x'), long('y'), long('z'));
        let file = format!("{{\"a\":{x},\"b\":{y}}}\n{{\"a\":{z},\"b\":{x}}}\n");
        let (mut streams, store) = split(file.as_bytes());
        assert_eq!(streams.groups(), [vec![0, 2], vec![1, 0]]);
        let (reordered, new) = store.reordered(&store.order(&streams.groups()));
        assert_eq!(new, [0, 2, 1]);
        streams.renumber(&new);
        assert_eq!(streams.groups(), [vec![0, 1], vec![2, 0]]);
        assert_eq!(streams.rebuild(&reordered), Some(file.into_bytes()));
        assert!(
            streams
                .rebuild(&store)
                .is_some_and(|other| other != streams.rebuild(&reordered).unwrap())
        );
    }

    #[test]
    fn values_go_to_one_stream_per_path() {
        let (streams, store) = split(FILE);
        assert_eq!(
            streams.skeletons,
            b"{\"type\":\0,\"n\":\0}\n\n\n[\0,{\"type\":\0}]\n"
        );
        assert_eq!(streams.fallback, b"not json\n\n");
        let values: Vec<(&[u8], &[u8])> = streams
            .values
            .iter()
            .map(|(path, stream)| (path.as_slice(), stream.text.as_slice()))
            .collect();
        assert_eq!(
            values,
            [
                (&b"\x01n"[..], &b"1\n"[..]),
                (b"\x01type", b"\"user\"\n"),
                (b"\x02", b"\"a\"\n"),
                (b"\x02\x01type", b"\"x\"\n"),
            ]
        );
        assert!(streams.unterminated);
        assert_eq!(streams.rebuild(&store).as_deref(), Some(FILE));
        assert_eq!(store, Store::default());
    }

    #[test]
    fn counts_hold_the_fallback_and_the_stream_sizes() {
        let (streams, store) = split(FILE);
        let counts = streams.counts(&store);
        assert_eq!(
            counts,
            Counts {
                files: 1,
                files_bit_exact: 1,
                lines: 4,
                fallback_lines: 2,
                value_streams: 4,
                bytes: 50,
                skeleton_bytes: 34,
                value_bytes: 17,
                fallback_bytes: 10,
                timestamps: 0,
                uuids: 0,
                code_bytes: 0,
                code_saved_bytes: 0,
                long_strings: 0,
                stored_strings: 0,
                store_bytes: 0,
                dedup_saved_bytes: 0,
                base64_strings: 0,
                base64_bytes: 0,
                base64_binary_bytes: 0,
                base64_png: 0,
                base64_jpeg: 0,
                base64_gif: 0,
                base64_webp: 0,
            }
        );
        let mut sum = counts;
        sum.add(&counts);
        assert_eq!((sum.files, sum.lines, sum.bytes), (2, 8, 100));
        sum.add(&Counts {
            bytes: u64::MAX,
            dedup_saved_bytes: i64::MIN,
            ..Counts::default()
        });
        assert_eq!((sum.bytes, sum.dedup_saved_bytes), (u64::MAX, i64::MIN));
        assert_eq!(len_u64(7), 7);
    }

    #[test]
    fn empty_files_and_lines_come_back() {
        for file in [&b""[..], b"\n", b"\n\n", b"{}", b"{}\n", b"x"] {
            let (streams, store) = split(file);
            assert_eq!(streams.rebuild(&store).as_deref(), Some(file), "{file:?}");
            assert!(streams.bit_exact(&store));
        }
        assert_eq!(split(b"").0.lines, 0);
        assert_eq!(split(b"\n").0.fallback_lines, 1);
    }

    #[test]
    fn streams_come_back_from_their_parts() {
        let mut store = Store::default();
        let file = b"{\"id\":\"6f1c2a3b-0000-4000-8000-000000000001\",\"n\":1}\nnot json\n";
        let streams = Streams::split(file, &mut store);
        let parts = streams.parts();
        let names: Vec<&[u8]> = parts.iter().map(|(name, _)| name.as_slice()).collect();
        assert_eq!(names, [&b"s"[..], b"f", b"v\x01id", b"c\x01id", b"v\x01n"]);
        let owned = parts
            .iter()
            .map(|(name, bytes)| (name.clone(), bytes.to_vec()))
            .collect();
        let back = Streams::from_parts(owned).unwrap();
        assert_eq!(back.rebuild(&store).as_deref(), Some(&file[..]));
        for name in [&b""[..], b"x", b"s1", b"f1"] {
            assert!(Streams::from_parts(vec![(name.to_vec(), Vec::new())]).is_none());
        }
    }

    #[test]
    fn broken_streams_are_caught() {
        let (streams, store) = split(FILE);
        let mut short = streams.clone();
        short.fallback.clear();
        assert_eq!(short.rebuild(&store), None);
        assert!(!short.bit_exact(&store));
        let mut missing = streams.clone();
        missing.values.clear();
        assert_eq!(missing.rebuild(&store), None);
        let mut changed = streams;
        changed.unterminated = false;
        assert!(changed.rebuild(&store).is_some());
        assert!(!changed.bit_exact(&store));
    }

    /// A system prompt with escapes as written (94 bytes between its quotes), a task of exactly
    /// 64 bytes and one of 63 bytes, too short to be stored.
    const PROMPT: &str = r#"You are a careful coding agent. Read every file before you change it, then run \"cargo test\"."#;
    const TASK: &str = "Rename the config key api_token to access_token in every module.";
    const SHORT: &str = "Rename the config key api_token to access_token in all modules.";

    /// Two invented files of one source that share the prompt and the tasks.
    fn two_files() -> [Vec<u8>; 2] {
        let system = format!(r#"{{"role":"system","text":"{PROMPT}"}}"#);
        let user = format!(r#"{{"role":"user","text":"{TASK}","note":"{SHORT}"}}"#);
        let first = format!("{system}\n{user}\n{system}\n");
        let second = format!("{system}\n[\"{TASK}\", \"{SHORT}\"]");
        [first.into_bytes(), second.into_bytes()]
    }

    #[test]
    fn long_strings_shared_by_lines_and_files_are_stored_once() {
        assert_eq!((PROMPT.len(), TASK.len(), SHORT.len()), (94, 64, 63));
        let [first, second] = two_files();
        let mut store = Store::default();
        let one = Streams::split(&first, &mut store);
        let two = Streams::split(&second, &mut store);
        // Each long string is in the store once, the value streams hold references only.
        assert_eq!(store.len(), 2);
        let prompt = format!("\"{PROMPT}\"");
        let task = format!("\"{TASK}\"");
        assert_eq!(store.value(b"\x000"), Some(prompt.as_bytes()));
        assert_eq!(store.value(b"\x001"), Some(task.as_bytes()));
        assert_eq!(one.values[&b"\x01text"[..]].text, b"\x000\n\x001\n\x000\n");
        assert_eq!(
            one.values[&b"\x01note"[..]].text,
            format!("\"{SHORT}\"\n").as_bytes()
        );
        assert_eq!(two.values[&b"\x01text"[..]].text, b"\x000\n");
        assert_eq!(
            two.values[&b"\x02"[..]].text,
            format!("\x001\n\"{SHORT}\"\n").as_bytes()
        );
        // Both files come back byte for byte with the store of their source.
        assert_eq!(one.rebuild(&store), Some(first));
        assert_eq!(two.rebuild(&store), Some(second));
        // What falls away: each reference saves its string less two bytes; the store holds
        // each string once with quotes and a newline.
        let mut counts = one.counts(&store);
        counts.add(&two.counts(&store));
        counts.add(&Counts::store(&store));
        assert_eq!(counts.files_bit_exact, 2);
        assert_eq!((counts.long_strings, counts.stored_strings), (5, 2));
        assert_eq!(counts.store_bytes, 97 + 67);
        assert_eq!(counts.dedup_saved_bytes, 94 * 3 + 64 * 2 - (97 + 67));
    }

    #[test]
    fn a_file_needs_the_store_of_its_source() {
        let [first, _] = two_files();
        let (streams, store) = split(&first);
        assert!(streams.bit_exact(&store));
        assert_eq!(streams.rebuild(&Store::default()), None);
        // Another store numbers the same strings in another order: the file comes out
        // different, and its BLAKE3 tells.
        let mut other = Store::default();
        Streams::split(format!("\"{TASK}\"").as_bytes(), &mut other);
        Streams::split(&first, &mut other);
        assert_eq!(other.len(), 2);
        assert!(streams.rebuild(&other).is_some());
        assert!(!streams.bit_exact(&other));
    }

    #[test]
    fn a_store_alone_costs_its_bytes() {
        let mut store = Store::default();
        assert_eq!(Counts::store(&store), Counts::default());
        Streams::split(format!("\"{TASK}\"").as_bytes(), &mut store);
        let counts = Counts::store(&store);
        assert_eq!((counts.stored_strings, counts.store_bytes), (1, 67));
        assert_eq!(counts.dedup_saved_bytes, -67);
    }

    /// Lines with a UUID and a timestamp each: lower case and three milliseconds, upper case
    /// and the same shape, then a mixed-case UUID and a date that does not exist, which stay
    /// text.
    const CODED: &[u8] =
        br#"{"id":"5f0c2a8e-1b7d-4c39-9e21-0a6b3d4f8c10","ts":"2026-11-02T09:14:03.120Z"}
{"id":"5F0C2A8E-1B7D-4C39-9E21-0A6B3D4F8C10","ts":"2026-11-02T09:14:05.481Z"}
{"id":"5f0c2a8e-1B7D-4c39-9e21-0a6b3d4f8c10","ts":"2026-02-30T00:00:00Z"}
"#;

    #[test]
    fn uuids_and_timestamps_go_to_the_code_stream_of_their_path() {
        let (streams, store) = split(CODED);
        let id = &streams.values[&b"\x01id"[..]];
        assert_eq!(
            id.text,
            b"\x03\n\x04\n\"5f0c2a8e-1B7D-4c39-9e21-0a6b3d4f8c10\"\n"
        );
        assert_eq!(id.codes.len(), 32);
        let ts = &streams.values[&b"\x01ts"[..]];
        assert_eq!(ts.text, b"\x05T3Z\n\x05\n\"2026-02-30T00:00:00Z\"\n");
        assert_eq!(ts.codes.len(), 6 + 2);
        assert_eq!(streams.rebuild(&store).as_deref(), Some(CODED));
        let counts = streams.counts(&store);
        assert_eq!((counts.uuids, counts.timestamps), (2, 2));
        assert_eq!(counts.code_bytes, 32 + 8);
        // A UUID of 38 bytes as written becomes a record of one byte and 16 bytes of code; the
        // timestamps of 26 bytes a record of 4 and 6 bytes, then of 1 and 2 bytes.
        assert_eq!(
            counts.code_saved_bytes,
            2 * (38 - 1 - 16) + (26 - 4 - 6) + (26 - 1 - 2)
        );
        assert!(streams.bit_exact(&store));
    }

    #[test]
    fn a_missing_code_is_caught() {
        let (streams, store) = split(CODED);
        let mut broken = streams.clone();
        broken.values.get_mut(&b"\x01ts"[..]).unwrap().codes = Codes::default();
        assert_eq!(broken.rebuild(&store), None);
        assert!(!broken.bit_exact(&store));
        assert!(streams.bit_exact(&store));
    }

    /// Lines of JSON objects as agents write them, mixed with lines that are not JSON. Long
    /// strings come from a small set, so that they repeat, or are around the length limit.
    fn line() -> impl Strategy<Value = String> {
        let long = prop::sample::select(vec![
            format!("\"{PROMPT}\""),
            format!("\"{TASK}\""),
            format!("\"{SHORT}\""),
        ]);
        let value = prop_oneof![
            "\"[a-z0-9 .:\\\\/\u{e9}-]{0,12}\"",
            "-?[0-9]{1,25}(\\.[0-9]{1,3})?([eE][+-]?[0-9]{1,3})?",
            Just("true".to_owned()),
            Just("null".to_owned()),
            Just("[]".to_owned()),
            Just("{\"k\":[1, {\"k\":2}]}".to_owned()),
            long,
            "\"[a-z ]{62,66}\"",
            // UUIDs in lower, upper and mixed case; timestamps in every notation, some not
            // RFC 3339 or of no real date.
            "\"[0-9a-fA-F]{8}-[0-9a-f]{4}-[0-9A-F]{4}-[0-9a-f]{4}-[0-9a-fA-F]{12}\"",
            "\"(19|20)[0-9]{2}-[01][0-9]-[0-3][0-9][Tt ][0-2][0-9]:[0-5][0-9]:[0-6][0-9](\\.[0-9]{1,10})?([Zz]|[+-][01][0-9]:[0-5][0-9])?\"",
        ];
        let member = ("[a-c]{1,2}", " ?", value).prop_map(|(k, ws, v)| format!("\"{k}\":{ws}{v}"));
        prop_oneof![
            4 => prop::collection::vec(member, 0..6)
                .prop_map(|members| format!("{{{}}}", members.join(","))),
            1 => "[^\n]{0,20}",
        ]
    }

    /// A file of such lines, with or without a newline at the end.
    fn file() -> impl Strategy<Value = Vec<u8>> {
        (prop::collection::vec(line(), 0..12), any::<bool>()).prop_map(|(lines, newline)| {
            let mut file = lines.join("\n");
            if newline {
                file.push('\n');
            }
            file.into_bytes()
        })
    }

    proptest! {
        #[test]
        fn any_files_of_a_source_come_back_byte_for_byte(files in prop::collection::vec(file(), 1..4)) {
            let mut store = Store::default();
            let streams: Vec<Streams> = files
                .iter()
                .map(|file| Streams::split(file, &mut store))
                .collect();
            for (file, streams) in files.iter().zip(&streams) {
                prop_assert_eq!(streams.rebuild(&store), Some(file.clone()));
                prop_assert!(streams.bit_exact(&store));
            }
        }
    }
}
