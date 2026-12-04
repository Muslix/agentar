//! Timestamps of RFC 3339 such as `2026-11-02T09:14:03.120Z`: their date and time as
//! nanoseconds since 1970-01-01T00:00:00, read in their own offset, and the [`Shape`] they are
//! written in. Pure: knows no files and no clock.
//!
//! [`read`] takes the six fields at their places: four digits of the year, two each of month,
//! day, hour, minute and second, then up to nine digits of a fraction of a second and the zone.
//! It does not check the bytes between the fields, nor whether the date and time exist (no
//! 30 February, no leap second 60): [`write`] writes `-` and `:` and real dates only, so such a
//! text does not come back as written, and the caller keeps it as text.

use std::num::Saturating;

const NANOS_PER_SECOND: i128 = 1_000_000_000;
const NANOS_PER_DAY: i128 = 86_400 * NANOS_PER_SECOND;
/// Nanoseconds in a step of the last digit of a fraction with 0 to 9 digits.
const UNITS: [i128; 10] = [
    1_000_000_000,
    100_000_000,
    10_000_000,
    1_000_000,
    100_000,
    10_000,
    1_000,
    100,
    10,
    1,
];
/// Days of an era: 400 years, after which the calendar repeats.
const ERA: i128 = 146_097;
/// Days from 0000-03-01 to 1970-01-01.
const EPOCH: i128 = 719_468;
/// Days from 1970-01-01 to 0000-01-01 and to 9999-12-31, the dates four digits of a year
/// write.
const FIRST_DAY: i128 = -719_528;
const LAST_DAY: i128 = 2_932_896;

/// How a timestamp is written apart from its date and time, as a short text: the byte between
/// date and time (`T`, `t` or a space, which RFC 3339 allows too), the number of digits of the
/// fraction (`0` to `9`, `0` for none) and the zone as written (`Z`, `z` or `+HH:MM`/`-HH:MM`).
/// `T3Z` is the shape of `2026-11-02T09:14:03.120Z`. The text holds no newline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shape(Vec<u8>);

impl Shape {
    /// The shape with this text, `None` when the text is not one.
    pub fn new(text: &[u8]) -> Option<Self> {
        let [separator, digits, zone @ ..] = text else {
            return None;
        };
        let zone = match zone {
            b"Z" | b"z" => true,
            [b'+' | b'-', h1, h2, b':', m1, m2] => {
                [h1, h2, m1, m2].iter().all(|b| b.is_ascii_digit())
            }
            _ => false,
        };
        (b"Tt ".contains(separator) && digits.is_ascii_digit() && zone).then(|| Self(text.to_vec()))
    }

    pub fn text(&self) -> &[u8] {
        &self.0
    }

    /// Nanoseconds in a step of the last digit of the fraction: 1 second without a fraction.
    pub fn unit(&self) -> i128 {
        UNITS.get(self.digits()).copied().unwrap_or(1)
    }

    fn digits(&self) -> usize {
        let digit = self.0.get(1).copied().unwrap_or(b'0');
        usize::from(digit.saturating_sub(b'0'))
    }
}

/// The date and time of a string value that is a timestamp, as written with its quotes, in
/// nanoseconds since 1970-01-01T00:00:00 in its own offset, and its shape. `None` when the
/// fields are not digits or the shape is not one (see the module).
pub fn read(value: &[u8]) -> Option<(i128, Shape)> {
    let text = value.strip_prefix(b"\"")?.strip_suffix(b"\"")?;
    let (date_time, rest) = text.split_at_checked(19)?;
    let field = |from: usize, to: usize| date_time.get(from..to).and_then(number);
    let (year, month, day) = (field(0, 4)?, field(5, 7)?, field(8, 10)?);
    let (hour, minute, second) = (field(11, 13)?, field(14, 16)?, field(17, 19)?);
    let (fraction, zone) = match rest.strip_prefix(b".") {
        Some(rest) => rest.split_at(rest.iter().take_while(|b| b.is_ascii_digit()).count()),
        None => (&b""[..], rest),
    };
    // More than nine digits give no digit here, and the shape refuses it.
    let digits = u8::try_from(fraction.len()).unwrap_or(u8::MAX);
    let mut shape = vec![*date_time.get(10)?, b'0'.saturating_add(digits)];
    shape.extend_from_slice(zone);
    let shape = Shape::new(&shape)?;
    let s = Saturating;
    let seconds =
        s(days(year, month, day)) * s(86_400) + s(hour) * s(3_600) + s(minute) * s(60) + s(second);
    let nanos = seconds * s(NANOS_PER_SECOND) + s(number(fraction)?) * s(shape.unit());
    Some((nanos.0, shape))
}

/// The string value of a timestamp, with its quotes, as [`read`] takes it. `None` when the
/// year does not have four digits.
pub fn write(nanos: i128, shape: &Shape) -> Option<Vec<u8>> {
    let days = nanos.div_euclid(NANOS_PER_DAY);
    if !(FIRST_DAY..=LAST_DAY).contains(&days) {
        return None;
    }
    let (year, month, day) = civil(days);
    let of_day = nanos.rem_euclid(NANOS_PER_DAY);
    let seconds = of_day.div_euclid(NANOS_PER_SECOND);
    let (hour, minute) = (
        seconds.div_euclid(3_600),
        seconds.div_euclid(60).rem_euclid(60),
    );
    let second = seconds.rem_euclid(60);
    let digits = shape.digits();
    let fraction = if digits > 0 {
        let steps = of_day.rem_euclid(NANOS_PER_SECOND).div_euclid(shape.unit());
        format!(".{steps:0digits$}")
    } else {
        String::new()
    };
    let separator = char::from(*shape.0.first()?);
    let mut out = format!(
        "\"{year:04}-{month:02}-{day:02}{separator}{hour:02}:{minute:02}:{second:02}{fraction}"
    )
    .into_bytes();
    out.extend_from_slice(shape.0.get(2..)?);
    out.push(b'"');
    Some(out)
}

/// The number of a field of ASCII digits, `None` when a byte is not a digit; nothing is 0.
fn number(digits: &[u8]) -> Option<i128> {
    digits
        .iter()
        .try_fold(Saturating(0), |sum, byte| {
            let digit = char::from(*byte).to_digit(10)?;
            Some(sum * Saturating(10) + Saturating(i128::from(digit)))
        })
        .map(|sum| sum.0)
}

/// `value` divided by a positive `divisor`, rounded down.
fn div(value: Saturating<i128>, divisor: i128) -> Saturating<i128> {
    Saturating(value.0.div_euclid(divisor))
}

/// The remainder of `value` divided by a positive `divisor`.
fn rem(value: Saturating<i128>, divisor: i128) -> Saturating<i128> {
    Saturating(value.0.rem_euclid(divisor))
}

/// Days from 1970-01-01 to a date of the proleptic Gregorian calendar. A month or day out of
/// range gives some other date, so the text does not come back as written.
fn days(year: i128, month: i128, day: i128) -> i128 {
    let s = Saturating;
    // Years count from March, so the leap day ends a year; one era more keeps all positive.
    let year = s(year) + s(400) - s(i128::from(month <= 2));
    let (era, year_of_era) = (div(year, 400), rem(year, 400));
    let day_of_year = div(s(153) * rem(s(month) + s(9), 12) + s(2), 5) + s(day) - s(1);
    let day_of_era =
        year_of_era * s(365) + div(year_of_era, 4) - div(year_of_era, 100) + day_of_year;
    (era * s(ERA) + day_of_era - s(EPOCH) - s(ERA)).0
}

/// Year, month and day of a day since 1970-01-01, from [`FIRST_DAY`] to [`LAST_DAY`].
fn civil(days: i128) -> (i128, i128, i128) {
    let s = Saturating;
    let days = s(days) + s(EPOCH) + s(ERA);
    let (era, day_of_era) = (div(days, ERA), rem(days, ERA));
    let year_of_era = div(
        day_of_era - div(day_of_era, 1_460) + div(day_of_era, 36_524) - div(day_of_era, 146_096),
        365,
    );
    let day_of_year =
        day_of_era - (year_of_era * s(365) + div(year_of_era, 4) - div(year_of_era, 100));
    let month_from_march = div(s(5) * day_of_year + s(2), 153);
    let day = day_of_year - div(s(153) * month_from_march + s(2), 5) + s(1);
    let month = rem(month_from_march + s(2), 12) + s(1);
    let year = era * s(400) + year_of_era - s(400) + s(i128::from(month.0 <= 2));
    (year.0, month.0, day.0)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn shape(text: &str) -> Shape {
        Shape::new(text.as_bytes()).unwrap()
    }

    /// Reads `value` and writes it again.
    fn again(value: &str) -> Option<String> {
        let (nanos, shape) = read(value.as_bytes())?;
        Some(String::from_utf8(write(nanos, &shape)?).unwrap())
    }

    #[test]
    fn dates_count_from_1970() {
        assert_eq!(days(1970, 1, 1), 0);
        assert_eq!(days(2000, 3, 1), 11_017);
        assert_eq!(days(1969, 12, 31), -1);
        assert_eq!(days(0, 1, 1), FIRST_DAY);
        assert_eq!(days(9999, 12, 31), LAST_DAY);
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(-1), (1969, 12, 31));
        assert_eq!(civil(FIRST_DAY), (0, 1, 1));
        assert_eq!(civil(LAST_DAY), (9999, 12, 31));
        // Leap days: every fourth year, not every hundredth, but every four hundredth.
        assert_eq!(civil(days(2024, 2, 29)), (2024, 2, 29));
        assert_eq!(civil(days(1900, 2, 29)), (1900, 3, 1));
        assert_eq!(civil(days(2000, 2, 29)), (2000, 2, 29));
    }

    #[test]
    fn timestamps_are_read_in_their_own_offset() {
        let (nanos, shape) = read(br#""2026-11-02T09:14:03.120Z""#).unwrap();
        assert_eq!(shape.text(), b"T3Z");
        assert_eq!(shape.unit(), 1_000_000);
        assert_eq!(nanos, 1_793_610_843_120_000_000);
        // The same date and time with an offset: the offset is part of the shape only.
        let (local, shape) = read(br#""2026-11-02 09:14:03.120+01:00""#).unwrap();
        assert_eq!((local, shape.text()), (nanos, &b" 3+01:00"[..]));
        let (whole, shape) = read(br#""1969-12-31t23:59:59z""#).unwrap();
        assert_eq!(whole, -1_000_000_000);
        assert_eq!(
            (shape.text(), shape.unit()),
            (&b"t0z"[..], NANOS_PER_SECOND)
        );
    }

    #[test]
    fn every_notation_comes_back_as_written() {
        for value in [
            r#""2026-11-02T09:14:03.120Z""#,
            r#""2026-11-02t09:14:03.120z""#,
            r#""2026-11-05 08:00:00.000000+00:00""#,
            r#""2026-11-05T08:00:00-00:00""#,
            r#""2026-11-05T08:00:00.123456789+05:45""#,
            r#""2026-11-05T08:00:00.5-11:30""#,
            r#""0000-01-01T00:00:00Z""#,
            r#""9999-12-31T23:59:59.999999999Z""#,
            r#""2024-02-29T12:00:00Z""#,
            // The zone is copied as written, an offset that no place has included.
            r#""2026-11-05T08:00:00+99:99""#,
        ] {
            assert_eq!(again(value).as_deref(), Some(value), "{value}");
        }
    }

    #[test]
    fn texts_that_write_does_not_make_do_not_come_back() {
        for value in [
            // Dates and times that do not exist.
            r#""2026-02-29T00:00:00Z""#,
            r#""2026-04-31T00:00:00Z""#,
            r#""2026-13-01T00:00:00Z""#,
            r#""2026-00-10T00:00:00Z""#,
            r#""2026-11-00T00:00:00Z""#,
            r#""2026-11-05T24:00:00Z""#,
            r#""2026-11-05T08:60:00Z""#,
            r#""2016-12-31T23:59:60Z""#,
            // Other bytes between the fields, a point without a fraction.
            r#""2026/11/05T08:00:00Z""#,
            r#""2026-11-05T08:00:00.Z""#,
            r#""2026-11-05T08.00.00Z""#,
        ] {
            let back = again(value);
            assert!(back.is_some() && back.as_deref() != Some(value), "{value}");
        }
        // Beyond the last day that four digits of a year can write.
        assert_eq!(again(r#""9999-12-32T00:00:00Z""#), None);
        assert_eq!(again(r#""9999-13-01T00:00:00Z""#), None);
    }

    #[test]
    fn other_texts_are_not_read() {
        for value in [
            r"2026-11-05T08:00:00Z",
            r#""2026-11-05T08:00:00""#,
            r#""2026-11-05T08:00:00.1234567890Z""#,
            r#""2026-11-05T08:00:00 Z""#,
            r#""2026-11-05T08:00:00+0100""#,
            r#""2026-11-05T08:00:00+01:0x""#,
            r#""2026-11-05T08:00:00+01:00 ""#,
            r#""2026-11-05_08:00:00Z""#,
            r#""2026-11-05""#,
            r#""+026-11-05T08:00:00Z""#,
            r#""2026-1a-05T08:00:00Z""#,
            "\"2026-11-05T08:00:00\u{e9}\"",
            "\"",
        ] {
            assert_eq!(read(value.as_bytes()), None, "{value}");
        }
        // An escape in place of the first hyphen: the month is no field of digits then.
        let escaped = format!("\"2026{}u002d11-05T08:00:00Z\"", '\\');
        assert_eq!(read(escaped.as_bytes()), None);
    }

    #[test]
    fn shapes_are_checked() {
        for text in ["T0Z", "t9z", " 3+01:00", "T6-00:00"] {
            assert_eq!(shape(text).text(), text.as_bytes());
        }
        for text in [
            "", "T", "T3", "x3Z", "TxZ", "T3Q", "T3+01:0", "T3*01:00", "T3+01-00", "T3Z\n",
        ] {
            assert_eq!(Shape::new(text.as_bytes()), None, "{text:?}");
        }
    }

    #[test]
    fn instants_beyond_four_digit_years_are_refused() {
        const FIRST: i128 = FIRST_DAY * NANOS_PER_DAY;
        const LAST: i128 = (LAST_DAY + 1) * NANOS_PER_DAY - 1;
        let shape = shape("T0Z");
        assert_eq!(
            write(FIRST, &shape),
            Some(br#""0000-01-01T00:00:00Z""#.to_vec())
        );
        assert_eq!(
            write(LAST, &shape),
            Some(br#""9999-12-31T23:59:59Z""#.to_vec())
        );
        assert_eq!(write(FIRST - 1, &shape), None);
        assert_eq!(write(LAST + 1, &shape), None);
        assert_eq!(write(i128::MIN, &shape), None);
        assert_eq!(write(i128::MAX, &shape), None);
    }

    proptest! {
        #[test]
        fn every_day_of_four_digit_years_comes_back(day in FIRST_DAY..=LAST_DAY) {
            let (year, month, date) = civil(day);
            prop_assert!((1..=12).contains(&month) && (1..=31).contains(&date));
            prop_assert_eq!(days(year, month, date), day);
        }
    }
}
