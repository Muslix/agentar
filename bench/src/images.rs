//! Base64 images in agent logs: pure, on the bytes of a line, without parsing JSON.
//!
//! An image is a run of at least [`MIN_CHARS`] characters of `A-Z a-z 0-9 + / =` with no such
//! character right before or after it (the matches of the extended regular expression
//! `[A-Za-z0-9+/=]{1000,}`, leftmost first and each as long as it goes) whose first [`HEAD`]
//! characters decode as base64 to the start of a PNG, JPEG, GIF or WebP file. The key, spaces,
//! escapes and a `data:…;base64,` prefix around it do not matter: Claude Code's `"data":"…"` and
//! `"base64":"…"`, data URLs, JSON with spaces and JSON escaped inside a string all count, and
//! long base64 that is not an image (signatures of thinking blocks, for example) does not. The
//! bytes of an image are the characters of its run (ADR 0036).

use std::io::{self, BufRead, Write};
use std::ops::Range;

use serde::{Deserialize, Serialize};

/// The fewest characters of an image.
pub const MIN_CHARS: usize = 1000;

/// The characters decoded to recognise an image: 12 bytes, enough for every signature.
const HEAD: usize = 16;

/// The standard base64 alphabet, in the order of the values its characters stand for.
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Images found: how many, and their characters in bytes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub struct Found {
    pub strings: u64,
    pub bytes: u64,
}

impl Found {
    /// One string of `bytes` bytes.
    pub fn one(bytes: usize) -> Self {
        Self {
            strings: 1,
            bytes: bytes as u64,
        }
    }

    /// Both counts added up, saturating.
    pub fn and(self, other: Self) -> Self {
        Self {
            strings: self.strings.saturating_add(other.strings),
            bytes: self.bytes.saturating_add(other.bytes),
        }
    }
}

/// Where the characters of every image in `line` are, in order.
pub fn spans(line: &[u8]) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut start = 0_usize;
    for run in line.split(|&byte| !is_char(byte)) {
        let end = start.saturating_add(run.len());
        if run.len() >= MIN_CHARS && head(run).is_some_and(|head| is_image(&head)) {
            spans.push(start..end);
        }
        // The byte that ended the run is not a character of the next one.
        start = end.saturating_add(1);
    }
    spans
}

/// A character of a run: the standard alphabet and `=`.
fn is_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'=')
}

/// The bytes that the first [`HEAD`] characters of `run` decode to, `None` when it is shorter
/// or one of them is not in [`ALPHABET`] (padding included).
fn head(run: &[u8]) -> Option<[u8; 12]> {
    let mut bytes = [0_u8; 12];
    let groups = run.get(..HEAD)?.chunks_exact(4);
    for (group, out) in groups.zip(bytes.chunks_exact_mut(3)) {
        let bits = group.iter().try_fold(0_u32, |bits, &letter| {
            Some(bits.checked_shl(6)? | value(letter)?)
        })?;
        out.copy_from_slice(bits.to_be_bytes().get(1..)?);
    }
    Some(bytes)
}

/// The six bits a character of [`ALPHABET`] stands for.
fn value(letter: u8) -> Option<u32> {
    let at = ALPHABET.iter().position(|&known| known == letter)?;
    u32::try_from(at).ok()
}

/// Whether `head` is the start of a PNG, JPEG, GIF or WebP file.
fn is_image(head: &[u8; 12]) -> bool {
    format(head).is_some()
}

/// The formats of image files that the signature at their start names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Format {
    Png,
    Jpeg,
    Gif,
    Webp,
}

/// The format of the image file that `bytes` start with, `None` when they start no PNG, JPEG,
/// GIF or WebP file (a RIFF file whose form is `WEBP`; the four bytes between are its size).
pub fn format(bytes: &[u8]) -> Option<Format> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(Format::Png)
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        Some(Format::Jpeg)
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some(Format::Gif)
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP".as_slice()) {
        Some(Format::Webp)
    } else {
        None
    }
}

/// The images of one line.
pub fn count(line: &[u8]) -> Found {
    strip(line, &mut Vec::new())
}

/// Appends `line` to `out` with the characters of every image left out, so `"data":"…"` becomes
/// `"data":""`, `"data:image/png;base64,…"` becomes `"data:image/png;base64,"` and nothing else
/// changes; returns what was left out.
pub fn strip(line: &[u8], out: &mut Vec<u8>) -> Found {
    cut(line, &spans(line), out)
}

/// Appends `line` to `out` with the bytes of `spans` left out; returns how many spans and bytes
/// that were. The spans must be in order and must not overlap.
pub fn cut(line: &[u8], spans: &[Range<usize>], out: &mut Vec<u8>) -> Found {
    let mut kept = 0;
    let mut found = Found::default();
    for span in spans.iter().cloned() {
        out.extend_from_slice(line.get(kept..span.start).unwrap_or_default());
        found = found.and(Found::one(span.len()));
        kept = span.end;
    }
    out.extend_from_slice(line.get(kept..).unwrap_or_default());
    found
}

/// Reads `reader` to its end and writes it to `writer` with every image left out, line by line
/// (a line ends with a newline byte, a last line without one counts too); returns what was
/// left out.
pub fn strip_all(reader: &mut dyn BufRead, writer: &mut dyn Write) -> io::Result<Found> {
    let mut found = Found::default();
    let (mut line, mut out) = (Vec::new(), Vec::new());
    while reader.read_until(b'\n', &mut line)? > 0 {
        found = found.and(strip(&line, &mut out));
        writer.write_all(&out)?;
        line.clear();
        out.clear();
    }
    Ok(found)
}

/// Reads `reader` to its end and counts its images.
pub fn count_all(reader: &mut dyn BufRead) -> io::Result<Found> {
    strip_all(reader, &mut io::sink())
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// One character too few for an image, and the longest image of the property tests.
    const SHORT: usize = MIN_CHARS - 1;
    const LONGEST: usize = MIN_CHARS + 50;

    /// The first [`HEAD`] characters of an invented file of each format.
    const PNG: &str = "iVBORw0KGgoAAAAN";
    const JPEG: &str = "/9j/4AAQSkZJRgAB";
    const GIF87: &str = "R0lGODdhAQABAIAA";
    const GIF89: &str = "R0lGODlhAQABAIAA";
    const WEBP: &str = "UklGRiQAAABXRUJQ";
    const IMAGES: [&str; 5] = [PNG, JPEG, GIF87, GIF89, WEBP];

    /// Long base64 that is not an image: a RIFF file of another form (WAVE), and the alphabet
    /// from its start, as signatures of thinking blocks or other binary data look.
    const WAVE: &str = "UklGRiQAAABXQVZF";
    const PLAIN: &str = "ABCDEFGHIJKLMNOP";

    /// `count` characters: `start`, then the whole alphabet and `=` again and again.
    fn chars(start: &str, count: usize) -> String {
        let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=";
        start
            .chars()
            .chain(alphabet.chars().cycle())
            .take(count)
            .collect()
    }

    fn png(count: usize) -> String {
        chars(PNG, count)
    }

    fn stripped(line: &str) -> (String, Found) {
        let mut out = Vec::new();
        let found = strip(line.as_bytes(), &mut out);
        (String::from_utf8(out).unwrap(), found)
    }

    #[test]
    fn an_image_has_at_least_a_thousand_characters() {
        let line = format!(
            "{{\"source\":{{\"type\":\"base64\",\"data\":\"{}\"}}}}",
            png(MIN_CHARS)
        );
        let start = line.find(PNG).unwrap();
        let found = spans(line.as_bytes());
        assert_eq!(found.len(), 1);
        assert_eq!(
            (found[0].start, found[0].end),
            (start, start.saturating_add(MIN_CHARS))
        );
        assert_eq!(
            stripped(&line),
            (
                "{\"source\":{\"type\":\"base64\",\"data\":\"\"}}".to_owned(),
                Found {
                    strings: 1,
                    bytes: 1000
                }
            )
        );
        let short = format!("{{\"data\":\"{}\"}}", png(SHORT));
        assert_eq!(spans(short.as_bytes()), []);
        assert_eq!(count(short.as_bytes()), Found::default());
    }

    /// Every form the logs with screenshots write images in, each emptied the same way.
    #[test]
    fn whatever_the_key_spaces_escapes_or_prefix() {
        let image = png(1200);
        let forms = [
            ("{\"data\":\"", "\"}"),
            (
                "{\"type\": \"image\", \"data\": \"",
                "\", \"mimeType\": \"image/png\"}",
            ),
            ("{\"file\":{\"base64\":\"", "\",\"type\":\"image/png\"}}"),
            ("{\"image_url\":\"data:image/png;base64,", "\"}"),
            ("{\"output\":\"[{\\\"data\\\":\\\"", "\\\"}]\"}"),
            ("{\"text\":\"![shot](data:image/png;base64,", ")\"}"),
            ("{\"text\":\"cut off: ", "…\"}"),
            ("{\"data\":\"", ""),
        ];
        for (before, after) in forms {
            assert_eq!(
                stripped(&format!("{before}{image}{after}")),
                (
                    format!("{before}{after}"),
                    Found {
                        strings: 1,
                        bytes: 1200
                    }
                ),
                "{before}"
            );
        }
    }

    #[test]
    fn png_jpeg_gif_and_webp_are_images() {
        for start in IMAGES {
            let line = format!("\"{}\"", chars(start, MIN_CHARS));
            assert_eq!(count(line.as_bytes()).strings, 1, "{start}");
        }
        assert!(is_image(b"RIFF\0\0\0\0WEBP"));
        assert!(!is_image(b"RIFF\0\0\0\0WAVE"));
    }

    #[test]
    fn long_base64_that_is_not_an_image_stays() {
        let cases = [
            format!("{{\"signature\":\"{}\"}}", chars(PLAIN, 5000)),
            format!("{{\"data\":\"{}\"}}", chars(WAVE, 2000)),
            // Padding or another character among the first sixteen.
            format!("{{\"data\":\"{}\"}}", chars("iVBORw0KGgo=AAAN", 2000)),
            // A character of the alphabet right before the signature belongs to the run.
            format!("{{\"data\":\"x{}\"}}", png(2000)),
            format!("{{\"data\":\"\\u0069{}\"}}", png(2000).get(1..).unwrap()),
        ];
        for line in cases {
            assert_eq!(count(line.as_bytes()), Found::default(), "{line}");
        }
        assert_eq!(head(b"iVBORw0KGgoAAAA"), None);
        assert_eq!(value(b'-'), None);
    }

    /// A character outside the alphabet ends the run, so base64 of the URL alphabet or with
    /// escaped slashes (`\\/`) counts only up to the first such character.
    #[test]
    fn a_run_ends_at_the_first_character_outside_the_alphabet() {
        let image = png(1500);
        let line = format!("\"{image}-{image}_{image}\\/{image}\"");
        let (text, found) = stripped(&line);
        assert_eq!(text, format!("\"-_\\/{image}\""));
        assert_eq!(
            found,
            Found {
                strings: 3,
                bytes: 4500
            }
        );
    }

    #[test]
    fn every_image_of_a_line_and_in_lines_that_are_not_json() {
        let line = format!(
            "[{{\"data\":\"{}\"}},{{\"data\":\"short\"}},{{\"data\":\"{}\"}}] cut off {}",
            png(1000),
            chars(JPEG, 2000),
            chars(WEBP, 1500)
        );
        let (text, found) = stripped(&line);
        assert_eq!(
            text,
            "[{\"data\":\"\"},{\"data\":\"short\"},{\"data\":\"\"}] cut off "
        );
        assert_eq!(
            found,
            Found {
                strings: 3,
                bytes: 4500
            }
        );
    }

    #[test]
    fn whole_files_line_by_line() {
        let text = format!(
            "{{\"data\":\"{}\"}}\n{{\"a\":1}}\n\n{{\"data\":\"{}\"}}",
            png(1100),
            png(1300)
        );
        let mut out = Vec::new();
        let found = strip_all(&mut text.as_bytes(), &mut out).unwrap();
        assert_eq!(out, b"{\"data\":\"\"}\n{\"a\":1}\n\n{\"data\":\"\"}");
        let expected = Found {
            strings: 2,
            bytes: 2400,
        };
        assert_eq!(found, expected);
        assert_eq!(count_all(&mut text.as_bytes()).unwrap(), expected);
        assert_eq!(count_all(&mut &b""[..]).unwrap(), Found::default());
    }

    #[test]
    fn counts_saturate() {
        let most = Found {
            strings: u64::MAX,
            bytes: u64::MAX,
        };
        assert_eq!(most.and(most), most);
    }

    /// The start of a run of any of the formats, an image or not.
    fn start() -> impl Strategy<Value = &'static str> {
        prop::sample::select(vec![PNG, JPEG, GIF87, GIF89, WEBP, WAVE, PLAIN])
    }

    /// A line made of pieces: any printable text, runs of base64 long enough and too short.
    fn piece() -> impl Strategy<Value = String> {
        prop_oneof![
            "[ -~]{0,20}",
            (start(), MIN_CHARS..LONGEST).prop_map(|(start, count)| chars(start, count)),
            (start(), 0..MIN_CHARS).prop_map(|(start, count)| chars(start, count)),
        ]
    }

    /// The characters between two images in the forms of the logs.
    fn between() -> impl Strategy<Value = &'static str> {
        prop::sample::select(vec![
            "\",\"data\":\"",
            "\", \"data\": \"",
            "\"},{\"base64\":\"",
            "\"},{\"url\":\"data:image/jpeg;base64,",
            "\\\"},{\\\"data\\\":\\\"",
        ])
    }

    proptest! {
        /// Stripping leaves out exactly the characters of the images: what is left, with the
        /// spans put back in, is the line again, and every span is a whole run that is an image.
        #[test]
        fn stripping_leaves_out_only_the_images(
            pieces in prop::collection::vec(piece(), 0..8),
        ) {
            let line = pieces.concat();
            let (text, found) = stripped(&line);
            let spans = spans(line.as_bytes());
            let mut rebuilt = String::new();
            let mut kept = 0;
            for span in &spans {
                let outside = |at: Option<usize>| at.and_then(|at| line.as_bytes().get(at));
                prop_assert!(!outside(span.start.checked_sub(1)).is_some_and(|&b| is_char(b)));
                prop_assert!(!outside(Some(span.end)).is_some_and(|&b| is_char(b)));
                prop_assert!(span.len() >= MIN_CHARS);
                prop_assert!(line[span.clone()].bytes().all(is_char));
                // Which runs are images is checked by the next property, with runs kept apart.
                prop_assert!(head(line[span.clone()].as_bytes()).is_some_and(|head| is_image(&head)));
                rebuilt.push_str(&line[kept..span.start]);
                kept = span.end;
            }
            rebuilt.push_str(&line[kept..]);
            prop_assert_eq!(&rebuilt, &text);
            let bytes: usize = spans.iter().map(ExactSizeIterator::len).sum();
            prop_assert_eq!(found.bytes, bytes as u64);
            prop_assert_eq!(found.strings, spans.len() as u64);
            prop_assert_eq!(line.len().checked_sub(text.len()), Some(bytes));
            // Stripping again finds nothing.
            prop_assert_eq!(count(text.as_bytes()), Found::default());
        }

        /// Images written one after the other in the forms of the logs all count, and nothing
        /// else does.
        #[test]
        fn images_in_every_form_all_count(
            runs in prop::collection::vec((start(), 0..LONGEST, between()), 1..6),
        ) {
            let mut line = String::from("{\"data\":\"");
            let mut expected = Found::default();
            for (start, count, between) in &runs {
                let run = chars(start, *count);
                if *count >= MIN_CHARS && IMAGES.contains(start) {
                    expected = expected.and(Found { strings: 1, bytes: run.len() as u64 });
                }
                line.push_str(&run);
                line.push_str(between);
            }
            prop_assert_eq!(count(line.as_bytes()), expected);
        }
    }
}
