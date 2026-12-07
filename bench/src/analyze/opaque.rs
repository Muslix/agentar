//! Opaque base64 in agent logs: base64 that is not an image, such as the signatures of thinking
//! blocks, which a packer of text cannot make much smaller. Pure, on the bytes of a line.
//!
//! An opaque base64 string is a JSON string value that the class base64 of `bench analyze` takes
//! (at least 64 characters of the standard or the URL alphabet with optional padding, alone or
//! after a `data:…;base64,` prefix, with an uppercase letter, a lowercase letter and a digit) and
//! in which [`images`] finds no image. Every one counts, also one seen before, which the classes
//! count as a repeated long string. Its bytes are its base64 characters, without the prefix.
//! Only lines that are JSON hold any (ADR 0021).

use std::io::{self, BufRead, Write};
use std::ops::Range;

use super::classify::{data_uri_payload, is_base64};
use super::json::{self, Value};
use crate::images::{self, Found};

/// The opaque base64 strings among the values of `value`.
pub fn found(value: &Value) -> Found {
    texts(value).iter().fold(Found::default(), |found, text| {
        found.and(Found::one(text.len()))
    })
}

/// The base64 characters of every opaque base64 string among the values of `value`, in order,
/// as slices of its line.
fn texts<'a>(value: &Value<'a>) -> Vec<&'a [u8]> {
    let mut texts = Vec::new();
    add(value, &mut texts);
    texts
}

fn add<'a>(value: &Value<'a>, texts: &mut Vec<&'a [u8]>) {
    match value {
        Value::Object(members) => {
            for (_, member) in members {
                add(member, texts);
            }
        }
        Value::Array(items) => {
            for item in items {
                add(item, texts);
            }
        }
        Value::String(text) => texts.extend(payload(text)),
        Value::Number(_) | Value::Literal(_) => {}
    }
}

/// The base64 characters of `text`, the bytes of a string value between its quotes, when it is
/// opaque base64.
fn payload(text: &[u8]) -> Option<&[u8]> {
    (is_base64(text) && images::spans(text).is_empty())
        .then(|| data_uri_payload(text).unwrap_or(text))
}

/// Where the base64 characters of every opaque base64 string in `line` are, in order; none when
/// the line, without its newline, is not JSON.
pub fn spans(line: &[u8]) -> Vec<Range<usize>> {
    let body = line.strip_suffix(b"\n").unwrap_or(line);
    let texts = json::parse(body).map_or_else(Vec::new, |value| texts(&value));
    let base = line.as_ptr().addr();
    texts
        .iter()
        .map(|text| {
            let start = text.as_ptr().addr().saturating_sub(base);
            start..start.saturating_add(text.len())
        })
        .collect()
}

/// Appends `line` to `out` with the characters of every image and of every opaque base64 string
/// left out, so `"signature":"…"` becomes `"signature":""` and nothing else changes; returns the
/// opaque base64 left out.
pub fn strip(line: &[u8], out: &mut Vec<u8>) -> Found {
    let opaque = spans(line);
    let mut both = images::spans(line);
    both.extend(opaque.iter().cloned());
    // An image is a whole run of base64 characters and an opaque string holds none, so the two
    // never overlap.
    both.sort_by_key(|span| span.start);
    images::cut(line, &both, out);
    opaque.iter().fold(Found::default(), |found, span| {
        found.and(Found::one(span.len()))
    })
}

/// Reads `reader` to its end and writes it to `writer` with every image and every opaque base64
/// string left out, line by line (a line ends with a newline byte, a last line without one
/// counts too); returns the opaque base64 left out.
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

/// Reads `reader` to its end and counts its opaque base64.
pub fn count_all(reader: &mut dyn BufRead) -> io::Result<Found> {
    strip_all(reader, &mut io::sink())
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// `count` characters of an invented signature: the alphabet from `start` on, again and
    /// again, so it holds an uppercase letter, a lowercase letter and a digit from 62 on.
    fn signature(count: usize) -> String {
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
            .chars()
            .cycle()
            .take(count)
            .collect()
    }

    /// `count` characters of an invented PNG image.
    fn png(count: usize) -> String {
        "iVBORw0KGgoAAAAN"
            .chars()
            .chain("Ab9+/".chars().cycle())
            .take(count)
            .collect()
    }

    fn stripped(line: &str) -> (String, Found) {
        let mut out = Vec::new();
        let found = strip(line.as_bytes(), &mut out);
        (String::from_utf8(out).unwrap(), found)
    }

    fn parsed(line: &str) -> Found {
        found(&json::parse(line.as_bytes()).unwrap())
    }

    #[test]
    fn a_signature_of_a_thinking_block_is_emptied() {
        let sig = signature(344);
        let line = format!(
            "{{\"type\":\"thinking\",\"thinking\":\"Let me see.\",\"signature\":\"{sig}==\",\"n\":[1,true]}}\n"
        );
        let expected = Found::one(346);
        assert_eq!(parsed(line.trim_end()), expected);
        assert_eq!(
            stripped(&line),
            (
                "{\"type\":\"thinking\",\"thinking\":\"Let me see.\",\"signature\":\"\",\"n\":[1,true]}\n"
                    .to_owned(),
                expected
            )
        );
    }

    #[test]
    fn the_rule_of_the_class_base64() {
        let cases = [
            // Too short, no digit, hex digests, too much padding, other characters.
            (format!("\"{}\"", signature(63)), 0),
            (format!("\"{}\"", "Ab".repeat(40)), 0),
            (format!("\"{}\"", "0123456789abcdef".repeat(4)), 0),
            (format!("\"{}===\"", signature(64)), 0),
            (format!("\"{} {}\"", signature(64), signature(64)), 0),
            (format!("\"{}\\/\"", signature(64)), 0),
            // The URL alphabet, and a data URL whose prefix stays.
            (format!("\"{}-_\"", signature(64)), 66),
            (
                format!(
                    "[\"data:application/octet-stream;base64,{}\"]",
                    signature(100)
                ),
                100,
            ),
        ];
        for (line, bytes) in cases {
            assert_eq!(parsed(&line).bytes, bytes, "{line}");
        }
    }

    #[test]
    fn images_and_their_strings_are_not_opaque() {
        let image = png(1200);
        let line = format!(
            "{{\"data\":\"{image}\",\"url\":\"data:image/png;base64,{image}\",\"u\":\"{image}-{}\",\"s\":\"{}\"}}",
            signature(64),
            signature(80)
        );
        assert_eq!(parsed(&line), Found::one(80));
        let (text, found) = stripped(&line);
        let sig = signature(64);
        assert_eq!(
            text,
            format!(
                "{{\"data\":\"\",\"url\":\"data:image/png;base64,\",\"u\":\"-{sig}\",\"s\":\"\"}}"
            )
        );
        assert_eq!(found, Found::one(80));
    }

    #[test]
    fn keys_lines_not_json_and_escaped_json_stay() {
        let sig = signature(100);
        let lines = [
            format!("{{\"{sig}\":1}}"),
            format!("{{\"s\":\"{sig}\""),
            format!("{sig}\n"),
            format!("{{\"out\":\"{{\\\"signature\\\":\\\"{sig}\\\"}}\"}}"),
        ];
        for line in lines {
            assert_eq!(stripped(&line), (line.clone(), Found::default()), "{line}");
        }
    }

    #[test]
    fn whole_files_line_by_line() {
        let sig = signature(200);
        let text = format!(
            "{{\"s\":\"{sig}\"}}\n{{\"a\":1}}\n\n{{\"data\":\"{}\",\"s\":\"{sig}\"}}",
            png(1000)
        );
        let mut out = Vec::new();
        let found = strip_all(&mut text.as_bytes(), &mut out).unwrap();
        assert_eq!(
            out,
            b"{\"s\":\"\"}\n{\"a\":1}\n\n{\"data\":\"\",\"s\":\"\"}"
        );
        let expected = Found {
            strings: 2,
            bytes: 400,
        };
        assert_eq!(found, expected);
        assert_eq!(count_all(&mut text.as_bytes()).unwrap(), expected);
        assert_eq!(count_all(&mut &b""[..]).unwrap(), Found::default());
    }

    /// A string value of one of the kinds the rule tells apart.
    fn string() -> impl Strategy<Value = (String, u64)> {
        prop_oneof![
            (64..300_usize).prop_map(|count| (signature(count), count as u64)),
            (0..64_usize).prop_map(|count| (signature(count), 0)),
            (1000..1100_usize).prop_map(|count| (png(count), 0)),
            "[ -!#-\\[\\]-~]{0,80}".prop_map(|text| (text, 0)),
        ]
    }

    proptest! {
        /// Stripping leaves out exactly the opaque strings and the images of a line: the line
        /// with every value of a kind that counts emptied, and nothing found in it again.
        #[test]
        fn stripping_empties_exactly_the_opaque_strings(
            values in prop::collection::vec(string(), 0..6),
        ) {
            let line = |empty: bool| {
                let items: Vec<String> = values
                    .iter()
                    .map(|(text, opaque)| {
                        let gone = empty && (*opaque > 0 || text.len() >= 1000);
                        format!("{{\"v\":\"{}\"}}", if gone { "" } else { text })
                    })
                    .collect();
                format!("[{}]\n", items.join(","))
            };
            let (text, found) = stripped(&line(false));
            prop_assert_eq!(&text, &line(true));
            let opaque = values.iter().filter(|(_, opaque)| *opaque > 0);
            prop_assert_eq!(found.strings, opaque.clone().count() as u64);
            prop_assert_eq!(found.bytes, opaque.map(|(_, opaque)| opaque).sum::<u64>());
            prop_assert_eq!(stripped(&text), (text.clone(), Found::default()));
        }
    }
}
