//! Base64 images in agent logs, found as the manual count of screenshots in real sessions found
//! them (`docs/measuring.md`): pure, on the bytes of a line, without parsing JSON.
//!
//! An image is the string value of a member written exactly as `"data":"…"` (no space, no escape
//! in the key) that holds at least [`MIN_CHARS`] characters of `A-Z a-z 0-9 + / =` and nothing
//! else: the matches of the extended regular expression `"data":"[A-Za-z0-9+/=]{1000,}"`,
//! leftmost first and without overlaps, as `grep -o` and `sed s///g` find them, in every line,
//! JSON or not. Claude Code writes the screenshots it sends to the model this way. The bytes of
//! an image are its characters between the quotes.

use std::io::{self, BufRead, Write};
use std::ops::Range;

use serde::{Deserialize, Serialize};

/// The fewest characters of an image.
pub const MIN_CHARS: usize = 1000;

/// What comes right before the characters of an image: the key and the opening quote.
const KEY: &[u8] = b"\"data\":\"";

/// Images found: how many, and their characters in bytes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub struct Found {
    pub strings: u64,
    pub bytes: u64,
}

impl Found {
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
    let mut from = 0;
    while let Some(key) = find(line, from) {
        let start = key.saturating_add(KEY.len());
        let rest = line.get(start..).unwrap_or_default();
        let run = rest.iter().take_while(|&&byte| is_char(byte)).count();
        let end = start.saturating_add(run);
        if run >= MIN_CHARS && rest.get(run) == Some(&b'"') {
            spans.push(start..end);
            from = end;
        } else {
            // As a regular expression does: the next match may start inside this attempt.
            from = key.saturating_add(1);
        }
    }
    spans
}

/// The position of the next [`KEY`] at or after `from`.
fn find(line: &[u8], from: usize) -> Option<usize> {
    let offset = line
        .get(from..)?
        .windows(KEY.len())
        .position(|window| window == KEY)?;
    from.checked_add(offset)
}

/// A character of base64 as the manual count took it: the standard alphabet and `=`.
fn is_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'=')
}

/// The images of one line.
pub fn count(line: &[u8]) -> Found {
    strip(line, &mut Vec::new())
}

/// Appends `line` to `out` with the characters of every image left out, so each image becomes
/// `"data":""` and nothing else changes; returns what was left out.
pub fn strip(line: &[u8], out: &mut Vec<u8>) -> Found {
    let mut kept = 0;
    let mut found = Found::default();
    for span in spans(line) {
        out.extend_from_slice(line.get(kept..span.start).unwrap_or_default());
        found = found.and(Found {
            strings: 1,
            bytes: span.len() as u64,
        });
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

    /// One character too few for an image, and the longest image of the property test.
    const SHORT: usize = MIN_CHARS - 1;
    const LONGEST: usize = MIN_CHARS + 50;

    /// `count` characters of base64, cycling through the whole alphabet and `=`.
    fn base64(count: usize) -> String {
        let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=";
        alphabet.chars().cycle().take(count).collect()
    }

    fn image(count: usize) -> String {
        format!("\"data\":\"{}\"", base64(count))
    }

    fn stripped(line: &str) -> (String, Found) {
        let mut out = Vec::new();
        let found = strip(line.as_bytes(), &mut out);
        (String::from_utf8(out).unwrap(), found)
    }

    #[test]
    fn an_image_has_at_least_a_thousand_characters() {
        let line = format!(
            "{{\"source\":{{\"type\":\"base64\",{}}}}}",
            image(MIN_CHARS)
        );
        let start = line.find(&base64(10)).unwrap();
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
        let short = format!("{{{}}}", image(SHORT));
        assert_eq!(spans(short.as_bytes()), []);
        assert_eq!(count(short.as_bytes()), Found::default());
    }

    #[test]
    fn only_the_exact_key_and_the_alphabet_count() {
        let chars = base64(1200);
        let cases = [
            format!("{{\"data\": \"{chars}\"}}"),
            format!("{{\"Data\":\"{chars}\"}}"),
            format!("{{\"d\\u0061ta\":\"{chars}\"}}"),
            format!("{{\"data\":\"{chars}-_\"}}"),
            format!("{{\"data\":\"{chars}\\n\"}}"),
            format!("{{\"data\":\"{chars}"),
            format!("{{\"text\":\"{chars}\"}}"),
        ];
        for line in cases {
            assert_eq!(count(line.as_bytes()), Found::default(), "{line}");
        }
    }

    #[test]
    fn every_image_of_a_line_and_in_lines_that_are_not_json() {
        let line = format!(
            "[{{{}}},{{\"data\":\"short\"}},{{{}}}] cut off {}",
            image(1000),
            image(2000),
            image(1500)
        );
        let (text, found) = stripped(&line);
        assert_eq!(
            text,
            "[{\"data\":\"\"},{\"data\":\"short\"},{\"data\":\"\"}] cut off \"data\":\"\""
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
    fn a_failed_attempt_does_not_hide_a_match_inside_it() {
        // The value of the first key starts with `data":"`: a regular expression finds the image
        // that starts at its quote.
        let line = format!("\"data\":{}", image(1000));
        assert_eq!(
            stripped(&line),
            ("\"data\":\"data\":\"\"".to_owned(), count(line.as_bytes()))
        );
        assert_eq!(count(line.as_bytes()).strings, 1);
    }

    #[test]
    fn whole_files_line_by_line() {
        let text = format!("{{{}}}\n{{\"a\":1}}\n\n{{{}}}", image(1100), image(1300));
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

    /// A line made of pieces: text without quotes, images and keys with short values.
    fn piece() -> impl Strategy<Value = String> {
        prop_oneof![
            "[ -!#-~]{0,20}",
            (MIN_CHARS..LONGEST).prop_map(image),
            (0..MIN_CHARS).prop_map(image),
            Just("\"data\":\"".to_owned()),
        ]
    }

    proptest! {
        /// Stripping leaves out exactly the characters of the images: what is left, with the
        /// spans put back in, is the line again, and every span is an image.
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
                prop_assert!(line[..span.start].ends_with("\"data\":\""));
                prop_assert_eq!(line.as_bytes().get(span.end), Some(&b'"'));
                prop_assert!(span.len() >= MIN_CHARS);
                prop_assert!(line[span.clone()].bytes().all(is_char));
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
    }
}
