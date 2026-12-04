//! Shorter forms of values, each used only when it gives the value back as written: a UUID as
//! its 16 bytes, a timestamp of RFC 3339 as the difference to the timestamp before it in the
//! same path. Every path has a code stream next to its value stream; the value stream holds a
//! short record in place of the value. Pure: knows no files.
//!
//! A record starts with a marker below 0x20, which no value as written starts with, and holds
//! no newline:
//!
//! - [`UUID_LOWER`] or [`UUID_UPPER`] alone: the UUID is the next 16 bytes of the code stream,
//!   written with hex letters in lower or upper case.
//! - [`TIMESTAMP`], followed by the text of its [`Shape`] when that is not the shape of the
//!   timestamp before it in the path: the next varint of the code stream is the difference to
//!   that timestamp, in steps of the last digit of its own fraction.
//!
//! A varint is a signed number in LEB128, seven bits to a byte, lowest first, the sign in the
//! lowest bit (zigzag): small differences, forwards or backwards, take one or two bytes.

use std::num::Saturating;

use super::timestamp::{self, Shape};
use super::uuid;

/// Record of a UUID written with lower-case hex letters, or with digits only.
pub const UUID_LOWER: u8 = 0x03;
/// Record of a UUID written with upper-case hex letters.
pub const UUID_UPPER: u8 = 0x04;
/// Marker of the record of a timestamp.
pub const TIMESTAMP: u8 = 0x05;

/// What a record of a value stream stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Uuid,
    Timestamp,
}

/// The kind of value a record stands for, `None` when the record is a value as written or a
/// reference into the store.
pub fn kind(record: &[u8]) -> Option<Kind> {
    match *record.first()? {
        UUID_LOWER | UUID_UPPER => Some(Kind::Uuid),
        TIMESTAMP => Some(Kind::Timestamp),
        _ => None,
    }
}

/// What the next code of a path refers to: the last timestamp and its shape. Writing and
/// reading a code stream go through the same states.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Last {
    /// Nanoseconds of the last timestamp, as [`timestamp::read`] counts them; 0 before the
    /// first.
    nanos: i128,
    shape: Option<Shape>,
}

/// The code stream of one path while it is written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Codes {
    bytes: Vec<u8>,
    last: Last,
}

impl Codes {
    /// The record that stands for `value` in the value stream, its code added to this stream.
    /// `None`, and nothing added, when `value` is no UUID or timestamp, or when the record and
    /// code do not give it back byte for byte.
    pub fn encode(&mut self, value: &[u8]) -> Option<Vec<u8>> {
        let (record, code) = if let Some((bytes, upper)) = uuid::read(value) {
            let marker = if upper { UUID_UPPER } else { UUID_LOWER };
            (vec![marker], bytes.to_vec())
        } else {
            let (nanos, shape) = timestamp::read(value)?;
            let unit = shape.unit();
            let delta =
                Saturating(nanos.div_euclid(unit)) - Saturating(self.last.nanos.div_euclid(unit));
            let mut record = vec![TIMESTAMP];
            if self.last.shape.as_ref() != Some(&shape) {
                record.extend_from_slice(shape.text());
            }
            let mut code = Vec::new();
            put_varint(&mut code, delta.0);
            (record, code)
        };
        // The way back, from the state the reader will be in at this record.
        let mut reader = Reader {
            rest: &code,
            last: self.last.clone(),
        };
        if reader.decode(&record)? != value {
            return None;
        }
        self.last = reader.last;
        self.bytes.extend_from_slice(&code);
        Some(record)
    }

    /// A reader of the codes from the start, to rebuild the values in their order.
    pub fn reader(&self) -> Reader<'_> {
        Reader {
            rest: &self.bytes,
            last: Last::default(),
        }
    }

    /// The size of the code stream in bytes.
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    /// The code stream as bytes, to store it.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// A code stream read back from its bytes, only to rebuild values from it.
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self {
            bytes,
            last: Last::default(),
        }
    }
}

/// Reads a code stream in the order it was written.
#[derive(Debug, Clone)]
pub struct Reader<'a> {
    /// The codes not read yet.
    rest: &'a [u8],
    last: Last,
}

impl Reader<'_> {
    /// The value a record of the value stream stands for, its code taken from the code stream.
    /// `None` when the record is not one that [`Codes::encode`] makes, or its code is missing
    /// or broken.
    pub fn decode(&mut self, record: &[u8]) -> Option<Vec<u8>> {
        match record {
            [UUID_LOWER | UUID_UPPER] => {
                let (bytes, rest) = self.rest.split_first_chunk::<16>()?;
                self.rest = rest;
                Some(uuid::write(bytes, record == [UUID_UPPER]))
            }
            [TIMESTAMP, shape @ ..] => {
                if !shape.is_empty() {
                    self.last.shape = Some(Shape::new(shape)?);
                }
                let shape = self.last.shape.as_ref()?;
                let delta = take_varint(&mut self.rest)?;
                let unit = shape.unit();
                let steps = Saturating(self.last.nanos.div_euclid(unit)) + Saturating(delta);
                let nanos = steps * Saturating(unit);
                self.last.nanos = nanos.0;
                timestamp::write(nanos.0, shape)
            }
            _ => None,
        }
    }
}

/// Appends `value` as a varint.
fn put_varint(out: &mut Vec<u8>, value: i128) {
    let (half, sign) = if value < 0 { (!value, 1) } else { (value, 0) };
    let mut rest = u128::try_from(half).unwrap_or_default().wrapping_shl(1) | sign;
    loop {
        let low = u8::try_from(rest & 0x7f).unwrap_or_default();
        rest = rest.wrapping_shr(7);
        if rest == 0 {
            out.push(low);
            return;
        }
        out.push(low | 0x80);
    }
}

/// Takes a varint from the start of `rest`. `None` when it does not end or is longer than any
/// that [`put_varint`] writes.
fn take_varint(rest: &mut &[u8]) -> Option<i128> {
    let mut code = 0_u128;
    let mut shift = 0_u32;
    let mut bytes = rest.iter();
    while let Some(&byte) = bytes.next() {
        code |= u128::from(byte & 0x7f).checked_shl(shift)?;
        shift = shift.saturating_add(7);
        if byte & 0x80 == 0 {
            *rest = bytes.as_slice();
            let half = i128::try_from(code.wrapping_shr(1)).unwrap_or_default();
            return Some(if code & 1 == 1 { !half } else { half });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// Encodes `values` in one path: the record of each, or the value itself when it stays
    /// text, and the codes.
    fn encode(values: &[&str]) -> (Vec<Vec<u8>>, Codes) {
        let mut codes = Codes::default();
        let records = values
            .iter()
            .map(|value| {
                let value = value.as_bytes();
                codes.encode(value).unwrap_or_else(|| value.to_vec())
            })
            .collect();
        (records, codes)
    }

    /// The values back from the records and codes of [`encode`].
    fn decode(records: &[Vec<u8>], codes: &Codes) -> Vec<String> {
        let mut reader = codes.reader();
        records
            .iter()
            .map(|record| {
                let value = match kind(record) {
                    Some(_) => reader.decode(record).unwrap(),
                    None => record.clone(),
                };
                String::from_utf8(value).unwrap()
            })
            .collect()
    }

    #[test]
    fn uuids_become_16_bytes_in_their_case() {
        let values = [
            r#""5f0c2a8e-1b7d-4c39-9e21-0a6b3d4f8c10""#,
            r#""5F0C2A8E-1B7D-4C39-9E21-0A6B3D4F8C10""#,
            r#""5f0c2a8e-1B7D-4c39-9e21-0a6b3d4f8c10""#,
        ];
        let (records, codes) = encode(&values);
        assert_eq!(records[0], [UUID_LOWER]);
        assert_eq!(records[1], [UUID_UPPER]);
        // Mixed case stays text.
        assert_eq!(records[2], values[2].as_bytes());
        assert_eq!(codes.len(), 32);
        assert_eq!(codes.bytes[..16], codes.bytes[16..]);
        assert_eq!(decode(&records, &codes), values);
        assert_eq!(kind(&records[0]), Some(Kind::Uuid));
        assert_eq!(kind(&records[1]), Some(Kind::Uuid));
        assert_eq!(kind(&records[2]), None);
    }

    #[test]
    fn timestamps_become_the_difference_to_the_one_before() {
        let values = [
            r#""2026-11-02T09:14:03.120Z""#,
            r#""2026-11-02T09:14:05.481Z""#,
            r#""2026-11-02T09:14:05.400Z""#,
            r#""2026-11-02T09:14:05.400123Z""#,
            r#""2026-11-02 10:14:06+01:00""#,
            r#""2016-12-31T23:59:60Z""#,
            r#""2026-11-02 10:14:06+01:00""#,
        ];
        let (records, codes) = encode(&values);
        let expected: [&[u8]; 7] = [
            b"\x05T3Z",
            b"\x05",
            b"\x05",
            b"\x05T6Z",
            b"\x05 0+01:00",
            values[5].as_bytes(),
            b"\x05",
        ];
        assert_eq!(records, expected);
        assert!(
            records
                .iter()
                .take(5)
                .all(|r| kind(r) == Some(Kind::Timestamp))
        );
        // The first in milliseconds since 1970, then +2361 ms and -81 ms; +123 µs from
        // 05.400000; an hour and a second later in whole seconds, read in its own offset; and
        // no step after the timestamp that stays text.
        let mut expected = Vec::new();
        for delta in [1_793_610_843_120, 2_361, -81, 123, 3_601, 0] {
            put_varint(&mut expected, delta);
        }
        assert_eq!(codes.bytes, expected);
        assert_eq!(codes.len(), 6 + 2 + 2 + 2 + 2 + 1);
        assert_eq!(decode(&records, &codes), values);
    }

    #[test]
    fn other_values_stay_text_and_add_no_code() {
        let mut codes = Codes::default();
        for value in [
            &br#""5f0c2a8e1b7d4c399e210a6b3d4f8c10""#[..],
            br#""2026-02-30T00:00:00Z""#,
            br#""9999-12-32T00:00:00Z""#,
            br#""2026-11-05T08:00:00""#,
            b"1793610843120",
            b"\"text\"",
            b"",
        ] {
            assert_eq!(
                codes.encode(value),
                None,
                "{}",
                String::from_utf8_lossy(value)
            );
        }
        assert_eq!(codes, Codes::default());
    }

    #[test]
    fn broken_records_and_codes_are_refused() {
        let (records, codes) = encode(&[
            r#""5f0c2a8e-1b7d-4c39-9e21-0a6b3d4f8c10""#,
            r#""2026-11-02T09:14:03.120Z""#,
        ]);
        let decode_one = |record: &[u8], bytes: &[u8]| {
            let mut reader = codes.reader();
            reader.rest = bytes;
            reader.decode(record)
        };
        // Records that encode never makes.
        for record in [&b""[..], b"\x03\x03", b"\x06", b"\"x\"", b"\x05", b"\x05T3"] {
            assert_eq!(decode_one(record, &codes.bytes), None, "{record:?}");
        }
        // Codes that are cut short or too long, an instant beyond the year 9999.
        assert_eq!(decode_one(&records[0], &codes.bytes[..15]), None);
        assert_eq!(decode_one(&records[1], b""), None);
        assert_eq!(decode_one(&records[1], b"\x80\x80"), None);
        assert_eq!(decode_one(&records[1], &[0xff; 20]), None);
        let mut huge = Vec::new();
        put_varint(&mut huge, i128::MAX);
        assert_eq!(huge.len(), 19);
        assert_eq!(decode_one(&records[1], &huge), None);
        assert_eq!(decode(&records, &codes).len(), 2);
    }

    #[test]
    fn varints_take_one_byte_up_to_63_either_way() {
        for (value, len) in [
            (0, 1),
            (63, 1),
            (-64, 1),
            (64, 2),
            (-65, 2),
            (i128::MAX, 19),
            (i128::MIN, 19),
        ] {
            let mut out = Vec::new();
            put_varint(&mut out, value);
            assert_eq!(out.len(), len, "{value}");
            let mut rest = &out[..];
            assert_eq!(take_varint(&mut rest), Some(value));
            assert_eq!(rest, b"");
        }
    }

    /// A UUID as written, each hex letter in lower or upper case as `upper` says.
    fn uuid_text(bytes: [u8; 16], upper: &[bool]) -> String {
        let text = String::from_utf8(uuid::write(&bytes, false)).unwrap();
        text.chars()
            .zip(upper.iter().cycle())
            .map(|(c, &up)| if up { c.to_ascii_uppercase() } else { c })
            .collect()
    }

    /// Days of a month, counted without the calendar code above.
    fn month_days(year: u32, month: u32) -> u32 {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        match month {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    /// A timestamp as agents write it, or nearly: fields sometimes out of range, every
    /// separator, 0 to 10 digits of a fraction, zones right and wrong. With whether it is a
    /// timestamp of RFC 3339 that [`Codes::encode`] must take.
    fn timestamp() -> impl Strategy<Value = (String, bool)> {
        let date = (
            prop_oneof![Just(2026_u32), 0..=9999_u32],
            0..=13_u32,
            0..=32_u32,
        );
        let time = (0..=24_u32, 0..=60_u32, 0..=60_u32);
        let fraction = (0..=10_usize, any::<u64>());
        let separator = prop::sample::select(vec!['T', 't', ' ', '_']);
        let zone = prop::sample::select(vec![
            "Z", "z", "+00:00", "-00:00", "+05:45", "-11:30", "", "+0100",
        ]);
        (date, time, fraction, separator, zone).prop_map(
            |((year, month, day), (hour, minute, second), (digits, fraction), separator, zone)| {
                let fraction = format!("{fraction:020}");
                let fraction = if digits == 0 {
                    String::new()
                } else {
                    format!(".{}", &fraction[..digits])
                };
                let text = format!(
                    "\"{year:04}-{month:02}-{day:02}{separator}{hour:02}:{minute:02}:{second:02}{fraction}{zone}\""
                );
                let valid = (1..=12).contains(&month)
                    && (1..=month_days(year, month)).contains(&day)
                    && hour < 24
                    && minute < 60
                    && second < 60
                    && digits < 10
                    && separator != '_'
                    && !zone.is_empty()
                    && zone != "+0100";
                (text, valid)
            },
        )
    }

    proptest! {
        #[test]
        fn uuids_are_coded_unless_their_case_is_mixed(
            uuids in prop::collection::vec((any::<[u8; 16]>(), prop::collection::vec(any::<bool>(), 1..4)), 1..8),
        ) {
            let values: Vec<String> = uuids.iter().map(|(bytes, upper)| uuid_text(*bytes, upper)).collect();
            let values: Vec<&str> = values.iter().map(String::as_str).collect();
            let (records, codes) = encode(&values);
            for (value, record) in values.iter().zip(&records) {
                let lower = !value.bytes().any(|b| b.is_ascii_uppercase());
                let upper = !value.bytes().any(|b| b.is_ascii_lowercase());
                prop_assert_eq!(kind(record).is_some(), lower || upper, "{}", value);
            }
            prop_assert_eq!(decode(&records, &codes), values);
        }

        #[test]
        fn timestamps_are_coded_exactly_when_they_come_back(
            timestamps in prop::collection::vec(timestamp(), 1..12),
        ) {
            let values: Vec<&str> = timestamps.iter().map(|(text, _)| text.as_str()).collect();
            let (records, codes) = encode(&values);
            for ((value, valid), record) in timestamps.iter().zip(&records) {
                prop_assert_eq!(kind(record).is_some(), *valid, "{}", value);
            }
            prop_assert_eq!(decode(&records, &codes), values);
        }
    }
}
