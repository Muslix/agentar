//! Sorting every byte of a log into one class: pure, reads lines from any `BufRead`.
//!
//! A string value is classed by its bytes between the quotes, escapes as written; its quotes,
//! the keys, `{}[]:,`, whitespace and the newline are keys and syntax. The first class that
//! fits wins, in this order: a long string seen before (in the same file, else in another
//! file), base64, timestamp, UUID, tool output, other. Numbers are timestamps, tool outputs
//! or other; `true`, `false` and `null` are tool outputs or other. Every byte of a line that
//! is not JSON is in the class not JSON. Apart from the classes, the base64 images of every
//! line are counted as [`images`] finds them, and the opaque base64 strings of every JSON line
//! as [`opaque`] finds them. Counters saturate at `u64::MAX` instead of overflowing.

use std::collections::HashMap;
use std::io::{self, BufRead};

use sha2::{Digest, Sha256};

use super::formats::{Formats, Rule};
use super::json::{self, Value};
use super::opaque;
use crate::images::{self, Found};

/// A string of at least this many bytes between its quotes is long: seen again, it counts as
/// repeated.
pub const LONG: usize = 64;

/// Base64 needs at least this many characters, after a `data:…;base64,` prefix if any.
const BASE64_MIN: usize = LONG;

/// Epoch timestamps in seconds up to 2099-12-31T23:59:59Z; the lower bound is the first
/// second with ten digits, 2001-09-09T01:46:40Z.
const EPOCH_SECONDS_MAX: u64 = 4_102_444_799;

/// The class of a byte. The order is the order of the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Syntax,
    RepeatedSameFile,
    RepeatedOtherFile,
    Base64,
    ToolOutput,
    Timestamp,
    Uuid,
    Other,
    NotJson,
}

impl Class {
    pub const ALL: [Self; 9] = [
        Self::Syntax,
        Self::RepeatedSameFile,
        Self::RepeatedOtherFile,
        Self::Base64,
        Self::ToolOutput,
        Self::Timestamp,
        Self::Uuid,
        Self::Other,
        Self::NotJson,
    ];

    /// Position in [`Class::ALL`].
    fn index(self) -> usize {
        self as usize
    }
}

/// Bytes per class and line counts of one source, or of all.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Counts {
    pub files: u64,
    pub lines: u64,
    /// Lines that are not JSON (or nested too deeply).
    pub lines_not_json: u64,
    /// JSON lines that no format matched: their tool outputs count as other.
    pub lines_without_format: u64,
    /// Base64 images in every line, JSON or not; their bytes are also in the classes.
    pub images: Found,
    /// Opaque base64 strings in every JSON line; their bytes are also in the classes.
    pub opaque: Found,
    bytes: [u64; Class::ALL.len()],
}

impl Counts {
    /// Bytes in `class`.
    pub fn bytes(&self, class: Class) -> u64 {
        self.bytes.get(class.index()).copied().unwrap_or_default()
    }

    /// All bytes.
    pub fn total(&self) -> u64 {
        self.bytes
            .iter()
            .fold(0, |total, &bytes| total.saturating_add(bytes))
    }

    fn add(&mut self, class: Class, bytes: u64) {
        for (count, each) in self.bytes.iter_mut().zip(Class::ALL) {
            if each == class {
                *count = count.saturating_add(bytes);
            }
        }
    }

    /// Adds the counts of `other`, for the total over several sources.
    pub fn merge(&mut self, other: &Self) {
        self.files = self.files.saturating_add(other.files);
        self.lines = self.lines.saturating_add(other.lines);
        self.lines_not_json = self.lines_not_json.saturating_add(other.lines_not_json);
        self.lines_without_format = self
            .lines_without_format
            .saturating_add(other.lines_without_format);
        self.images = self.images.and(other.images);
        self.opaque = self.opaque.and(other.opaque);
        for class in Class::ALL {
            self.add(class, other.bytes(class));
        }
    }

    /// Counts one file, read to its end; `file` numbers it among all files of the run, for
    /// [`Seen`]. A line ends with a newline byte, a last line without one counts too.
    pub fn add_file(
        &mut self,
        reader: &mut dyn BufRead,
        file: usize,
        context: &mut Context,
    ) -> io::Result<()> {
        self.files = self.files.saturating_add(1);
        let mut line = Vec::new();
        while reader.read_until(b'\n', &mut line)? > 0 {
            self.add_line(&line, file, context);
            line.clear();
        }
        Ok(())
    }

    /// Counts one line, with its newline if it has one.
    fn add_line(&mut self, line: &[u8], file: usize, context: &mut Context) {
        self.lines = self.lines.saturating_add(1);
        self.images = self.images.and(images::count(line));
        let Some(value) = json::parse(line.strip_suffix(b"\n").unwrap_or(line)) else {
            self.lines_not_json = self.lines_not_json.saturating_add(1);
            self.add(Class::NotJson, len(line));
            return;
        };
        self.opaque = self.opaque.and(opaque::found(&value));
        let rules = context.formats.rules_for(&value);
        if rules.is_none() {
            self.lines_without_format = self.lines_without_format.saturating_add(1);
        }
        let mut walk = Walk {
            rules: rules.unwrap_or_default(),
            seen: &mut context.seen,
            file,
            counts: Counts::default(),
        };
        walk.value(&value, false);
        let values = walk.counts.total();
        self.merge(&walk.counts);
        self.add(Class::Syntax, len(line).saturating_sub(values));
    }
}

/// What lasts over all files of a run: the formats and the long strings seen so far.
#[derive(Debug)]
pub struct Context {
    pub formats: Formats,
    pub seen: Seen,
}

/// The long strings seen so far, by SHA-256, with the number of the file that held each one
/// last.
#[derive(Debug, Default)]
pub struct Seen {
    last_file: HashMap<[u8; 32], usize>,
}

impl Seen {
    /// Repeated in the same or in another file, when `text` is long and was seen before;
    /// remembers it as seen in `file`.
    fn class(&mut self, text: &[u8], file: usize) -> Option<Class> {
        if text.len() < LONG {
            return None;
        }
        match self.last_file.insert(Sha256::digest(text).into(), file)? {
            last if last == file => Some(Class::RepeatedSameFile),
            _ => Some(Class::RepeatedOtherFile),
        }
    }
}

/// Classes the values of one line.
struct Walk<'a> {
    /// The tool output rules of the line's format.
    rules: &'a [Rule],
    seen: &'a mut Seen,
    file: usize,
    /// Bytes of the values per class.
    counts: Counts,
}

impl Walk<'_> {
    /// `tool`: the value is part of a tool output.
    fn value(&mut self, value: &Value, tool: bool) {
        let (class, bytes) = match value {
            Value::Object(members) => {
                for (key, member) in members {
                    let inner = tool || self.rules.iter().any(|rule| rule.applies(key, value));
                    self.value(member, inner);
                }
                return;
            }
            Value::Array(items) => {
                for item in items {
                    self.value(item, tool);
                }
                return;
            }
            Value::String(text) => (self.string(text, tool), text),
            Value::Number(number) if is_epoch(number) => (Class::Timestamp, number),
            Value::Number(bytes) | Value::Literal(bytes) if tool => (Class::ToolOutput, bytes),
            Value::Number(bytes) | Value::Literal(bytes) => (Class::Other, bytes),
        };
        self.counts.add(class, len(bytes));
    }

    fn string(&mut self, text: &[u8], tool: bool) -> Class {
        if let Some(repeated) = self.seen.class(text, self.file) {
            repeated
        } else if is_base64(text) {
            Class::Base64
        } else if is_timestamp(text) {
            Class::Timestamp
        } else if is_uuid(text) {
            Class::Uuid
        } else if tool {
            Class::ToolOutput
        } else {
            Class::Other
        }
    }
}

/// Base64 (standard or URL-safe alphabet, padding optional) of at least [`BASE64_MIN`]
/// characters, alone or after a `data:…;base64,` prefix. It must hold an uppercase letter, a
/// lowercase letter and a digit, so hex digests and long words do not count.
pub(super) fn is_base64(text: &[u8]) -> bool {
    let payload = data_uri_payload(text).unwrap_or(text);
    let alphabet = |byte: &u8| byte.is_ascii_alphanumeric() || b"+/-_".contains(byte);
    let length = payload.iter().take_while(|byte| alphabet(byte)).count();
    let (body, padding) = payload.split_at_checked(length).unwrap_or_default();
    body.len() >= BASE64_MIN
        && padding.len() <= 2
        && padding.iter().all(|&byte| byte == b'=')
        && body.iter().any(u8::is_ascii_uppercase)
        && body.iter().any(u8::is_ascii_lowercase)
        && body.iter().any(u8::is_ascii_digit)
}

/// The part after `data:<media type>;base64,`.
pub(super) fn data_uri_payload(text: &[u8]) -> Option<&[u8]> {
    let rest = text.strip_prefix(b"data:")?;
    let comma = rest.iter().position(|&byte| byte == b',')?;
    let (head, payload) = rest.split_at_checked(comma)?;
    head.ends_with(b";base64").then(|| payload.get(1..))?
}

/// An ISO 8601 date and time: `YYYY-MM-DD`, `T` or a space, `hh:mm:ss`, optional fraction,
/// optional `Z` or offset (`+hh:mm`, `+hhmm`).
fn is_timestamp(text: &[u8]) -> bool {
    timestamp(text).is_some()
}

fn timestamp(text: &[u8]) -> Option<()> {
    let (date, rest) = text.split_at_checked(10)?;
    let (&separator, rest) = rest.split_first()?;
    let (time, mut rest) = rest.split_at_checked(8)?;
    if !(shape(date, b"dddd-dd-dd") && matches!(separator, b'T' | b' ') && shape(time, b"dd:dd:dd"))
    {
        return None;
    }
    if let Some(fraction) = rest.strip_prefix(b".") {
        let digits = fraction
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        rest = fraction.get(digits..).filter(|_| digits > 0)?;
    }
    let offset = |hours: &[u8]| shape(hours, b"dd:dd") || shape(hours, b"dddd");
    let zone = match rest.split_first() {
        None => true,
        Some((b'Z', zone)) => zone.is_empty(),
        Some((b'+' | b'-', zone)) => offset(zone),
        Some(_) => false,
    };
    zone.then_some(())
}

/// A UUID in its text form: 8-4-4-4-12 hex digits, either case.
fn is_uuid(text: &[u8]) -> bool {
    shape(text, b"xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")
}

/// Whether `text` has the `pattern`: `d` a digit, `x` a hex digit, anything else itself.
fn shape(text: &[u8], pattern: &[u8]) -> bool {
    text.len() == pattern.len()
        && text.iter().zip(pattern).all(|(&byte, &want)| match want {
            b'd' => byte.is_ascii_digit(),
            b'x' => byte.is_ascii_hexdigit(),
            _ => byte == want,
        })
}

/// A JSON number that reads as a Unix time in seconds, milliseconds, microseconds or
/// nanoseconds: a positive integer part of 10, 13, 16 or 19 digits whose first ten digits are
/// at most [`EPOCH_SECONDS_MAX`]; a fraction is allowed, an exponent is not.
fn is_epoch(number: &[u8]) -> bool {
    let integer = number
        .split(|&byte| byte == b'.')
        .next()
        .unwrap_or_default();
    let no_exponent = !number.iter().any(|byte| b"eE-".contains(byte));
    let seconds = integer
        .get(..10)
        .and_then(|digits| std::str::from_utf8(digits).ok()?.parse::<u64>().ok());
    no_exponent
        && matches!(integer.len(), 10 | 13 | 16 | 19)
        && seconds.is_some_and(|seconds| seconds <= EPOCH_SECONDS_MAX)
}

/// The length of `bytes` as a count.
fn len(bytes: &[u8]) -> u64 {
    bytes.len() as u64
}

#[cfg(test)]
mod tests;
