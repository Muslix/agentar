//! Counting lines and bytes: pure, reads from any `Read`, knows no files or directories.
//!
//! Counters saturate at `u64::MAX` instead of overflowing; no input that can be read gets
//! there (16 EiB).

use std::collections::BTreeMap;
use std::io::{self, ErrorKind, Read};

/// Bytes read at a time, so a file without newlines never has to fit into memory.
const CHUNK: usize = 64 * 1024;

/// Files, lines and bytes of one source, with the length of every line.
///
/// A line ends with a newline byte (`\n`); a last line without one counts too, an empty file
/// has no lines. A line's length is its number of bytes without the `\n`. Lengths are kept as
/// a histogram (length → number of lines): percentiles are exact, and memory grows with the
/// number of distinct lengths, not with the number of lines.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Stats {
    pub files: u64,
    pub lines: u64,
    pub bytes: u64,
    lengths: BTreeMap<u64, u64>,
}

impl Stats {
    /// Counts one file, read to its end. Not generic over the reader, so that one function
    /// holds every path and the line coverage of the tests counts for the binary too.
    pub fn add_file(&mut self, file: &mut dyn Read) -> io::Result<()> {
        let mut buf = vec![0; CHUNK];
        // Bytes of the line that has started but not ended yet.
        let mut open = 0_u64;
        self.files = self.files.saturating_add(1);
        loop {
            let read = match file.read(&mut buf) {
                Ok(0) => break,
                Ok(read) => read,
                Err(err) if err.kind() == ErrorKind::Interrupted => continue,
                Err(err) => return Err(err),
            };
            let chunk = buf.get(..read).ok_or_else(|| {
                io::Error::new(
                    ErrorKind::InvalidData,
                    "the reader reported more bytes than the buffer holds",
                )
            })?;
            self.bytes = self.bytes.saturating_add(len(chunk));
            for piece in chunk.split_inclusive(|&byte| byte == b'\n') {
                if let Some(line) = piece.strip_suffix(b"\n") {
                    self.add_lines(open.saturating_add(len(line)), 1);
                    open = 0;
                } else {
                    open = open.saturating_add(len(piece));
                }
            }
        }
        if open > 0 {
            self.add_lines(open, 1);
        }
        Ok(())
    }

    /// Adds `count` lines of `length` bytes each.
    fn add_lines(&mut self, length: u64, count: u64) {
        self.lines = self.lines.saturating_add(count);
        let lines = self.lengths.entry(length).or_default();
        *lines = lines.saturating_add(count);
    }

    /// Adds the counts of `other`, for the total over several sources.
    pub fn merge(&mut self, other: &Self) {
        self.files = self.files.saturating_add(other.files);
        self.bytes = self.bytes.saturating_add(other.bytes);
        for (&length, &count) in &other.lengths {
            self.add_lines(length, count);
        }
    }

    /// The line length at `percent` by the nearest-rank method: the shortest length that at
    /// least `percent` % of the lines do not exceed. `None` without lines.
    pub fn line_length_percentile(&self, percent: u64) -> Option<u64> {
        let rank = self.lines.saturating_mul(percent).div_ceil(100).max(1);
        let mut seen = 0_u64;
        self.lengths.iter().find_map(|(&length, &count)| {
            seen = seen.saturating_add(count);
            (seen >= rank).then_some(length)
        })
    }
}

/// The length of `bytes` as a count.
fn len(bytes: &[u8]) -> u64 {
    bytes.len() as u64
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn stats(bytes: &[u8]) -> Stats {
        let mut stats = Stats::default();
        stats
            .add_file(&mut &bytes[..])
            .expect("a byte slice reads without error");
        stats
    }

    /// The line lengths as a sorted list, one entry per line.
    fn lengths(stats: &Stats) -> Vec<u64> {
        let mut all = Vec::new();
        for (&length, &count) in &stats.lengths {
            all.extend((0..count).map(|_| length));
        }
        all
    }

    /// Hands out its bytes in pieces of `step`, after one `Interrupted` error at the start.
    struct Trickle<'a> {
        bytes: &'a [u8],
        step: usize,
        interrupted: bool,
    }

    impl Read for Trickle<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if !self.interrupted {
                self.interrupted = true;
                return Err(ErrorKind::Interrupted.into());
            }
            let n = self.step.min(self.bytes.len()).min(buf.len());
            buf[..n].copy_from_slice(&self.bytes[..n]);
            self.bytes = &self.bytes[n..];
            Ok(n)
        }
    }

    #[test]
    fn empty_file_has_no_lines() {
        let stats = stats(b"");
        assert_eq!((stats.files, stats.lines, stats.bytes), (1, 0, 0));
        assert_eq!(stats.line_length_percentile(50), None);
        assert_eq!(stats.line_length_percentile(99), None);
    }

    #[test]
    fn newline_alone_is_one_empty_line() {
        let stats = stats(b"\n");
        assert_eq!((stats.lines, stats.bytes), (1, 1));
        assert_eq!(lengths(&stats), [0]);
    }

    #[test]
    fn last_line_without_newline_counts() {
        let with = stats(b"a\nbbb\n");
        let without = stats(b"a\nbbb");
        assert_eq!((with.lines, with.bytes), (2, 6));
        assert_eq!((without.lines, without.bytes), (2, 5));
        assert_eq!(lengths(&with), [1, 3]);
        assert_eq!(lengths(&without), [1, 3]);
    }

    #[test]
    fn empty_lines_count_and_carriage_returns_are_content() {
        let stats = stats(b"\n\r\nab\n\n");
        assert_eq!((stats.lines, stats.bytes), (4, 7));
        assert_eq!(lengths(&stats), [0, 0, 1, 2]);
    }

    #[test]
    fn lines_across_chunks_and_interrupted_reads_count_once() {
        let mut bytes = vec![b'x'; CHUNK + 10];
        bytes.extend_from_slice(b"\nyy\n\nzzz");
        let whole = stats(&bytes);
        for step in [1, 3, CHUNK - 1, CHUNK] {
            let mut pieces = Stats::default();
            let mut trickle = Trickle {
                bytes: &bytes,
                step,
                interrupted: false,
            };
            pieces
                .add_file(&mut trickle)
                .expect("interrupted reads are retried");
            assert_eq!(pieces, whole, "step {step}");
        }
        assert_eq!(lengths(&whole), [0, 2, 3, CHUNK as u64 + 10]);
    }

    #[test]
    fn read_errors_are_returned() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(ErrorKind::PermissionDenied.into())
            }
        }
        let err = Stats::default()
            .add_file(&mut Broken)
            .expect_err("the error comes back");
        assert_eq!(err.kind(), ErrorKind::PermissionDenied);
    }

    #[test]
    fn a_reader_claiming_more_than_the_buffer_is_an_error() {
        struct Liar;
        impl Read for Liar {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Ok(usize::MAX)
            }
        }
        let err = Stats::default()
            .add_file(&mut Liar)
            .expect_err("a wrong length is no panic");
        assert_eq!(err.kind(), ErrorKind::InvalidData);
    }

    #[test]
    fn counters_saturate_instead_of_overflowing() {
        let mut full = stats(b"a\nbb\n");
        full.files = u64::MAX;
        full.bytes = u64::MAX;
        full.merge(&stats(b"c\n"));
        assert_eq!(
            (full.files, full.lines, full.bytes),
            (u64::MAX, 3, u64::MAX)
        );

        let mut lines = Stats::default();
        lines.add_lines(7, u64::MAX);
        lines.merge(&stats(b"1234567\n"));
        assert_eq!(lines.lines, u64::MAX);
        assert_eq!(lines.line_length_percentile(99), Some(7));
    }

    #[test]
    fn percentiles_use_the_nearest_rank() {
        let mut bytes = Vec::new();
        for length in 1..=200 {
            bytes.extend(std::iter::repeat_n(b'x', length));
            bytes.push(b'\n');
        }
        let stats = stats(&bytes);
        assert_eq!(stats.line_length_percentile(50), Some(100));
        assert_eq!(stats.line_length_percentile(99), Some(198));
        assert_eq!(stats.line_length_percentile(100), Some(200));

        let two = self::stats(b"a\nbbbb\n");
        assert_eq!(two.line_length_percentile(50), Some(1));
        assert_eq!(two.line_length_percentile(99), Some(4));

        let one = self::stats(b"abc");
        assert_eq!(one.line_length_percentile(50), Some(3));
        assert_eq!(one.line_length_percentile(99), Some(3));
    }

    /// One line: any bytes except the newline.
    fn line() -> impl Strategy<Value = Vec<u8>> {
        let byte = any::<u8>().prop_filter("a line holds no newline", |&byte| byte != b'\n');
        prop::collection::vec(byte, 0..40)
    }

    proptest! {
        /// Round trip: lines joined into a file come back from the count, however the reads
        /// split the bytes. Their number, every length and the bytes of the file.
        #[test]
        fn lines_come_back_from_the_count(
            lines in prop::collection::vec(line(), 0..20),
            final_newline: bool,
            step in 1..50_usize,
        ) {
            // Without a final newline, an empty last line is no line: that file is the same as
            // the one with the line before it ending in a newline.
            prop_assume!(final_newline || lines.last().is_none_or(|last| !last.is_empty()));
            let mut file = lines.join(&b'\n');
            if final_newline && !lines.is_empty() {
                file.push(b'\n');
            }
            let mut counted = Stats::default();
            let mut trickle = Trickle { bytes: &file, step, interrupted: false };
            counted.add_file(&mut trickle).expect("interrupted reads are retried");

            let mut expected: Vec<u64> = lines.iter().map(|line| line.len() as u64).collect();
            expected.sort_unstable();
            prop_assert_eq!(lengths(&counted), expected);
            prop_assert_eq!(counted.lines, lines.len() as u64);
            prop_assert_eq!(counted.bytes, file.len() as u64);
            prop_assert_eq!(counted.files, 1);
        }
    }

    #[test]
    fn merge_adds_counts_and_lengths() {
        let mut total = stats(b"a\nbb\n");
        total.merge(&stats(b"bb\nccc"));
        total.merge(&Stats::default());
        assert_eq!((total.files, total.lines, total.bytes), (2, 4, 11));
        assert_eq!(lengths(&total), [1, 2, 2, 3]);
        assert_eq!(total.line_length_percentile(50), Some(2));
    }
}
