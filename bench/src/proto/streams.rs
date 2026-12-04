//! One file as field streams and back: pure, gets the bytes of a file, knows no paths.
//!
//! Every stream is a list of records, each followed by a newline byte. No record holds one: a
//! line ends at a newline, and skeletons and values are parts of a line.

use std::collections::BTreeMap;

use serde::Serialize;

use super::json;

/// A file split into streams, with the BLAKE3 of the original to check the way back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Streams {
    /// One record per line: its skeleton, or nothing when the line is in `fallback`.
    skeletons: Vec<u8>,
    /// The lines stored unchanged: not JSON, or not given back byte for byte by the split.
    fallback: Vec<u8>,
    /// The values of each path, in line order.
    values: BTreeMap<Vec<u8>, Vec<u8>>,
    /// Whether the last line has no newline.
    unterminated: bool,
    lines: u64,
    fallback_lines: u64,
    bytes: u64,
    checksum: blake3::Hash,
}

impl Streams {
    /// Splits every line of `file` into its skeleton and values. A line that [`json::split`]
    /// refuses goes to the fallback unchanged; a skeleton is never empty, so an empty skeleton
    /// record marks it.
    pub fn split(file: &[u8]) -> Self {
        let mut streams = Self {
            skeletons: Vec::new(),
            fallback: Vec::new(),
            values: BTreeMap::new(),
            unterminated: !file.is_empty() && !file.ends_with(b"\n"),
            lines: 0,
            fallback_lines: 0,
            bytes: len_u64(file.len()),
            checksum: blake3::hash(file),
        };
        for line in records(file) {
            streams.lines = streams.lines.saturating_add(1);
            if let Some(split) = json::split(line) {
                streams.skeletons.extend_from_slice(&split.skeleton);
                for (path, value) in split.values {
                    let stream = streams.values.entry(path).or_default();
                    stream.extend_from_slice(value);
                    stream.push(b'\n');
                }
            } else {
                streams.fallback_lines = streams.fallback_lines.saturating_add(1);
                streams.fallback.extend_from_slice(line);
                streams.fallback.push(b'\n');
            }
            streams.skeletons.push(b'\n');
        }
        streams
    }

    /// Builds the file again from the streams alone. `None` when a stream ends too early or a
    /// skeleton is broken.
    pub fn rebuild(&self) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(usize::try_from(self.bytes).unwrap_or_default());
        let mut fallback = records(&self.fallback);
        let mut values: BTreeMap<&[u8], _> = self
            .values
            .iter()
            .map(|(path, stream)| (path.as_slice(), records(stream)))
            .collect();
        for skeleton in records(&self.skeletons) {
            if skeleton.is_empty() {
                out.extend_from_slice(fallback.next()?);
            } else {
                let line = json::fill(skeleton, |path| values.get_mut(path)?.next())?;
                out.extend_from_slice(&line);
            }
            out.push(b'\n');
        }
        if self.unterminated {
            out.pop();
        }
        Some(out)
    }

    /// Whether [`Self::rebuild`] gives the file back byte for byte: its BLAKE3 is the
    /// original's.
    pub fn bit_exact(&self) -> bool {
        self.rebuild()
            .is_some_and(|file| blake3::hash(&file) == self.checksum)
    }

    /// The numbers of this file.
    pub fn counts(&self) -> Counts {
        Counts {
            files: 1,
            files_bit_exact: u64::from(self.bit_exact()),
            lines: self.lines,
            fallback_lines: self.fallback_lines,
            value_streams: len_u64(self.values.len()),
            bytes: self.bytes,
            skeleton_bytes: len_u64(self.skeletons.len()),
            value_bytes: self
                .values
                .values()
                .fold(0, |sum, stream| sum.saturating_add(len_u64(stream.len()))),
            fallback_bytes: len_u64(self.fallback.len()),
        }
    }
}

/// The numbers of one file or the sum of several. Stream sizes count the newline after every
/// record.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize)]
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
    pub value_bytes: u64,
    pub fallback_bytes: u64,
}

impl Counts {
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
        ] {
            *sum = sum.saturating_add(value);
        }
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

    #[test]
    fn values_go_to_one_stream_per_path() {
        let streams = Streams::split(FILE);
        assert_eq!(
            streams.skeletons,
            b"{\"type\":\0,\"n\":\0}\n\n\n[\0,{\"type\":\0}]\n"
        );
        assert_eq!(streams.fallback, b"not json\n\n");
        let values: Vec<(&[u8], &[u8])> = streams
            .values
            .iter()
            .map(|(path, stream)| (path.as_slice(), stream.as_slice()))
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
        assert_eq!(streams.rebuild().as_deref(), Some(FILE));
    }

    #[test]
    fn counts_hold_the_fallback_and_the_stream_sizes() {
        let counts = Streams::split(FILE).counts();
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
            }
        );
        let mut sum = counts;
        sum.add(&counts);
        assert_eq!((sum.files, sum.lines, sum.bytes), (2, 8, 100));
        sum.add(&Counts {
            bytes: u64::MAX,
            ..Counts::default()
        });
        assert_eq!(sum.bytes, u64::MAX);
        assert_eq!(len_u64(7), 7);
    }

    #[test]
    fn empty_files_and_lines_come_back() {
        for file in [&b""[..], b"\n", b"\n\n", b"{}", b"{}\n", b"x"] {
            let streams = Streams::split(file);
            assert_eq!(streams.rebuild().as_deref(), Some(file), "{file:?}");
            assert!(streams.bit_exact());
        }
        assert_eq!(Streams::split(b"").lines, 0);
        assert_eq!(Streams::split(b"\n").fallback_lines, 1);
    }

    #[test]
    fn broken_streams_are_caught() {
        let streams = Streams::split(FILE);
        let mut short = streams.clone();
        short.fallback.clear();
        assert_eq!(short.rebuild(), None);
        assert!(!short.bit_exact());
        let mut missing = streams.clone();
        missing.values.clear();
        assert_eq!(missing.rebuild(), None);
        let mut changed = streams;
        changed.unterminated = false;
        assert!(changed.rebuild().is_some());
        assert!(!changed.bit_exact());
    }

    /// Lines of JSON objects as agents write them, mixed with lines that are not JSON.
    fn line() -> impl Strategy<Value = String> {
        let value = prop_oneof![
            "\"[a-z0-9 .:\\\\/\u{e9}-]{0,12}\"",
            "-?[0-9]{1,25}(\\.[0-9]{1,3})?([eE][+-]?[0-9]{1,3})?",
            Just("true".to_owned()),
            Just("null".to_owned()),
            Just("[]".to_owned()),
            Just("{\"k\":[1, {\"k\":2}]}".to_owned()),
        ];
        let member = ("[a-c]{1,2}", " ?", value).prop_map(|(k, ws, v)| format!("\"{k}\":{ws}{v}"));
        prop_oneof![
            4 => prop::collection::vec(member, 0..6)
                .prop_map(|members| format!("{{{}}}", members.join(","))),
            1 => "[^\n]{0,20}",
        ]
    }

    proptest! {
        #[test]
        fn any_file_comes_back_byte_for_byte(
            lines in prop::collection::vec(line(), 0..12),
            newline in any::<bool>(),
        ) {
            let mut file = lines.join("\n");
            if newline {
                file.push('\n');
            }
            let streams = Streams::split(file.as_bytes());
            prop_assert_eq!(streams.rebuild(), Some(file.into_bytes()));
            prop_assert!(streams.bit_exact());
        }
    }
}
