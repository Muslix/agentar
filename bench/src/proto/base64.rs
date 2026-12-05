//! Base64 in long strings as binary (ADR 0037). Two places count, in a string value as
//! written:
//!
//! - **the whole text** of the value, alone or after a `data:<media type>;base64,` prefix,
//!   with at least [`MIN_CHARS`] bytes and an uppercase letter, a lowercase letter and a digit
//!   (as in `bench analyze`, so hex digests and long words do not count): any base64;
//! - **an image inside the text**: a run of base64 that decodes to the start of a PNG, JPEG,
//!   GIF or WebP file ([`images::format`]), wherever it sits, for example in JSON escaped
//!   inside a tool output or in a data URL inside Markdown. Other text on lines of its own
//!   before or after it (`shot.png\n<base64>`, `<base64>\nDone`) stays text. An image cut off
//!   in the middle of a group of four keeps as bytes the first of these that comes back as
//!   written: all of it, its whole lines, its whole groups. In lines its cut-off last line
//!   thus stays text, on one line its last one to three characters.
//!
//! Base64 counts in each of its [`Form`]s: the standard or the URL alphabet, with or without
//! padding, `/` escaped as `\/` or not, in lines of a fixed width broken by the JSON escape
//! `\n` or `\r\n`, with or without a break after the last line. It counts only when its
//! bytes, written in that form, give back exactly the text as written; everything else stays
//! text. Only unpacked and counted: an image stays the bytes it is. Pure: knows no files.

use std::sync::LazyLock;

use super::bytes::{put_len, take, take_len};
use crate::images::{self, Format};

/// Base64 needs at least this many characters, as in `bench analyze`.
const MIN_CHARS: usize = 64;

/// The characters decoded to recognise an image: 12 bytes, enough for every signature.
const HEAD: usize = 16;

/// The standard alphabet (RFC 4648, section 4).
const STANDARD: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The URL alphabet (RFC 4648, section 5).
const URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Marks a byte that is not in an alphabet.
const NONE: u8 = 0xff;

/// The six bits of every byte of [`STANDARD`] and of [`URL`], [`NONE`] for every other byte.
static SEXTETS: LazyLock<[[u8; 256]; 2]> = LazyLock::new(|| [sextets(STANDARD), sextets(URL)]);

/// The flags of a [`Form`] in its first byte.
const FLAG_URL: u8 = 1;
const FLAG_PADDED: u8 = 2;
const FLAG_ESCAPED_SLASH: u8 = 4;
const FLAG_LINES: u8 = 8;
const FLAG_CRLF: u8 = 16;
const FLAG_TRAILING: u8 = 32;
/// Every flag set.
const FLAGS: u8 = 63;

/// How base64 is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Form {
    /// The URL alphabet: `-` and `_` in place of `+` and `/`.
    url: bool,
    /// `=` up to a whole group of four.
    padded: bool,
    /// `/` written as the JSON escape `\/`.
    escaped_slash: bool,
    /// The lines, `None` for one line.
    lines: Option<Lines>,
}

/// Lines of a fixed width.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Lines {
    /// Characters per line; the last line may hold fewer.
    width: usize,
    /// Broken by `\r\n` instead of `\n`.
    crlf: bool,
    /// A break after the last line too.
    trailing: bool,
}

impl Lines {
    /// The break as written in a JSON string.
    fn line_break(self) -> &'static [u8] {
        if self.crlf { b"\\r\\n" } else { b"\\n" }
    }
}

impl Form {
    /// Appends the form: a byte of flags, then the width of a line if there are lines.
    fn put(self, out: &mut Vec<u8>) {
        let flags = [
            (self.url, FLAG_URL),
            (self.padded, FLAG_PADDED),
            (self.escaped_slash, FLAG_ESCAPED_SLASH),
            (self.lines.is_some(), FLAG_LINES),
            (self.lines.is_some_and(|lines| lines.crlf), FLAG_CRLF),
            (
                self.lines.is_some_and(|lines| lines.trailing),
                FLAG_TRAILING,
            ),
        ];
        out.push(
            flags
                .iter()
                .filter(|(set, _)| *set)
                .fold(0, |byte, (_, flag)| byte | flag),
        );
        if let Some(lines) = self.lines {
            put_len(out, lines.width);
        }
    }

    /// Takes a form that [`Self::put`] wrote; `None` for unknown flags, line flags without
    /// lines or lines of no width.
    fn take(input: &mut &[u8]) -> Option<Self> {
        let flags = *take(input, 1)?.first()?;
        let set = |flag: u8| flags & flag != 0;
        let lines = if set(FLAG_LINES) {
            let width = take_len(input).filter(|&width| width > 0)?;
            Some(Lines {
                width,
                crlf: set(FLAG_CRLF),
                trailing: set(FLAG_TRAILING),
            })
        } else if set(FLAG_CRLF) || set(FLAG_TRAILING) {
            return None;
        } else {
            None
        };
        (flags <= FLAGS).then_some(Self {
            url: set(FLAG_URL),
            padded: set(FLAG_PADDED),
            escaped_slash: set(FLAG_ESCAPED_SLASH),
            lines,
        })
    }
}

/// Base64 in a string value as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// Where its text starts in the value.
    pub start: usize,
    /// Where its text ends in the value.
    pub end: usize,
    form: Form,
    /// The bytes it decodes to.
    pub binary: Vec<u8>,
}

impl Run {
    /// The image format its bytes start with, if any.
    pub fn format(&self) -> Option<Format> {
        images::format(&self.binary)
    }
}

/// The base64 in a string value as written, with its quotes, in order: its whole text, else
/// every image inside it. Empty when the value is no string or holds no base64 that comes back
/// as written.
pub fn find(value: &[u8]) -> Vec<Run> {
    let Some(inner) = value
        .strip_prefix(b"\"")
        .and_then(|rest| rest.strip_suffix(b"\""))
    else {
        return Vec::new();
    };
    let text = data_payload(inner).unwrap_or(inner);
    let start = value.len().saturating_sub(text.len()).saturating_sub(1);
    let mixed = text.iter().any(u8::is_ascii_uppercase)
        && text.iter().any(u8::is_ascii_lowercase)
        && text.iter().any(u8::is_ascii_digit);
    let whole = (text.len() >= MIN_CHARS && mixed)
        .then(|| read(text))
        .flatten();
    whole.map_or_else(
        || image_runs(inner, 1),
        |(form, binary)| {
            vec![Run {
                start,
                end: start.saturating_add(text.len()),
                form,
                binary,
            }]
        },
    )
}

/// Appends `value` without its `runs` to `text`, and the runs to `binary`: their number, then
/// per run the bytes of text before it (since the run before), its [`Form`], the length of its
/// bytes and the bytes.
pub fn cut(value: &[u8], runs: &[Run], text: &mut Vec<u8>, binary: &mut Vec<u8>) {
    put_len(binary, runs.len());
    let mut kept = 0;
    for run in runs {
        let before = value.get(kept..run.start).unwrap_or_default();
        text.extend_from_slice(before);
        put_len(binary, before.len());
        run.form.put(binary);
        put_len(binary, run.binary.len());
        binary.extend_from_slice(&run.binary);
        kept = run.end;
    }
    text.extend_from_slice(value.get(kept..).unwrap_or_default());
}

/// The value that [`cut`] wrote as `text` and the runs it took from the front of `binary`;
/// `None` when they do not fit together.
pub fn join(mut text: &[u8], binary: &mut &[u8]) -> Option<Vec<u8>> {
    let runs = take_len(binary)?;
    let mut value = Vec::with_capacity(text.len());
    for _ in 0..runs {
        let before = take_len(binary)?;
        value.extend_from_slice(take(&mut text, before)?);
        let form = Form::take(binary)?;
        let len = take_len(binary)?;
        value.extend_from_slice(&encode(take(binary, len)?, form));
    }
    value.extend_from_slice(text);
    Some(value)
}

/// The part after `data:<media type>;base64,`, `None` without such a prefix.
fn data_payload(inner: &[u8]) -> Option<&[u8]> {
    let rest = inner.strip_prefix(b"data:")?;
    let comma = rest.iter().position(|&byte| byte == b',')?;
    let (head, payload) = rest.split_at_checked(comma)?;
    head.ends_with(b";base64").then(|| payload.get(1..))?
}

/// The images inside `inner`, the text of a string between its quotes, which starts at
/// `offset` in the value. A candidate is a longest run of base64 characters, `\/` and line
/// breaks, without breaks at either end; it may hold several images, and other text on lines
/// of their own around them.
fn image_runs(inner: &[u8], offset: usize) -> Vec<Run> {
    let mut runs = Vec::new();
    let mut at = 0;
    while let Some(rest) = inner.get(at..).filter(|rest| !rest.is_empty()) {
        let len = run_len(rest);
        let (mut from, end) = trimmed(rest.get(..len).unwrap_or_default());
        let candidate = |from: usize| rest.get(from..end).filter(|text| text.len() >= MIN_CHARS);
        while let Some((skipped, taken, form, binary)) = candidate(from).and_then(image) {
            let start = from.saturating_add(skipped);
            let first = offset.saturating_add(at).saturating_add(start);
            runs.push(Run {
                start: first,
                end: first.saturating_add(taken),
                form,
                binary,
            });
            from = start.saturating_add(taken);
        }
        at = at.saturating_add(len.max(1));
    }
    runs
}

/// The bytes at the start of `rest` that a run of base64 may hold: characters of either
/// alphabet, `=`, and the escapes `\/`, `\n` and `\r`.
fn run_len(rest: &[u8]) -> usize {
    let mut len = 0;
    loop {
        let step = match rest.get(len..).unwrap_or_default() {
            [b'\\', b'/' | b'n' | b'r', ..] => 2,
            [byte, ..] if is_char(*byte) => 1,
            _ => return len,
        };
        len = len.saturating_add(step);
    }
}

/// A character of a run: either alphabet and `=`.
fn is_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'=' | b'-' | b'_')
}

/// Where `run` starts and ends without the breaks (`\n`, `\r`) at either end.
fn trimmed(run: &[u8]) -> (usize, usize) {
    let is_break = |pair: &[u8]| pair == b"\\n" || pair == b"\\r";
    let (mut start, mut end) = (0_usize, run.len());
    while run
        .get(start..start.saturating_add(2))
        .is_some_and(is_break)
    {
        start = start.saturating_add(2);
    }
    while end > start && run.get(end.saturating_sub(2)..end).is_some_and(is_break) {
        end = end.saturating_sub(2);
    }
    (start, end)
}

/// The first image in `text`, part of a candidate: the bytes of text before it (whole lines),
/// the bytes it takes, its form and its bytes. It starts with the first line whose first
/// [`HEAD`] characters decode to the start of an image file and ends with its lines
/// ([`image_end`]), else one line earlier, else after its last whole group of four (cut off in
/// the middle of one): the first of these that comes back as written. `None` when no line
/// starts an image of at least [`MIN_CHARS`] bytes that comes back as written.
fn image(text: &[u8]) -> Option<(usize, usize, Form, Vec<u8>)> {
    let start = lines(text)
        .into_iter()
        .filter(|(start, end)| start < end)
        .map(|(start, _)| start)
        .find(|&start| is_image_head(text.get(start..).unwrap_or_default()))?;
    let rest = text.get(start..).unwrap_or_default();
    let (end, before) = image_end(rest);
    let piece = rest.get(..end).unwrap_or_default();
    let whole = letters(piece).count();
    let groups = whole.saturating_sub(whole.rem_euclid(4));
    let cut = letters(piece)
        .take(groups)
        .last()
        .map_or(0, |(after, _)| after);
    [end, before, cut].into_iter().find_map(|end| {
        let piece = rest.get(..end).filter(|piece| piece.len() >= MIN_CHARS)?;
        read(piece).map(|(form, binary)| (start, end, form, binary))
    })
}

/// Whether the first [`HEAD`] characters of `text` decode to the start of an image file.
fn is_image_head(text: &[u8]) -> bool {
    let head: Vec<u8> = letters(text).take(HEAD).map(|(_, letter)| letter).collect();
    let url = head.iter().any(|&byte| matches!(byte, b'-' | b'_'));
    head.len() == HEAD && decode(&head, url).is_some_and(|bytes| images::format(&bytes).is_some())
}

/// Where each line of `run` starts and ends, between the breaks `\n`, `\r\n` and `\r`.
fn lines(run: &[u8]) -> Vec<(usize, usize)> {
    let mut lines = Vec::new();
    let (mut start, mut at) = (0_usize, 0_usize);
    while let Some(rest) = run.get(at..).filter(|rest| !rest.is_empty()) {
        let (step, line_break) = match rest {
            [b'\\', b'r', b'\\', b'n', ..] => (4, true),
            [b'\\', b'n' | b'r', ..] => (2, true),
            [b'\\', ..] => (2, false),
            _ => (1, false),
        };
        if line_break {
            lines.push((start, at));
            start = at.saturating_add(step);
        }
        at = at.saturating_add(step);
    }
    lines.push((start, run.len()));
    lines
}

/// Where base64 that starts `text` ends, and where the line before that ends. Lines as wide as
/// the first belong to it; it ends before a wider line, after the first shorter line and after a
/// line that ends in `=` once the characters so far make whole groups of four. Otherwise the
/// padding goes on in the next line, which always belongs to it. A shorter line right after the
/// first is other text, as in `<base64>\nDone`.
fn image_end(text: &[u8]) -> (usize, usize) {
    let lines = lines(text);
    let count =
        |&(start, end): &(usize, usize)| letters(text.get(start..end).unwrap_or_default()).count();
    let width = lines.first().map_or(0, count);
    let (mut ends, mut total, mut padding) = (vec![0], 0_usize, false);
    for (index, line) in lines.iter().enumerate() {
        let chars = count(line);
        if !padding && (chars > width || (chars < width && index < 2)) {
            break;
        }
        ends.push(line.1);
        total = total.saturating_add(chars);
        let last = text
            .get(..line.1)
            .is_some_and(|piece| piece.ends_with(b"="));
        if padding || chars < width || (last && total.rem_euclid(4) == 0) {
            break;
        }
        padding = last;
    }
    let mut taken = ends.into_iter().rev();
    let end = taken.next().unwrap_or(0);
    (end, taken.next().unwrap_or(0))
}

/// The form of `text` and the bytes it decodes to, `None` when they do not give back exactly
/// `text`.
fn read(text: &[u8]) -> Option<(Form, Vec<u8>)> {
    let letters = chars(text);
    let lines = text
        .windows(2)
        .position(|pair| pair == b"\\n" || pair == b"\\r")
        .map(|at| {
            let crlf = text.get(at.saturating_add(1)) == Some(&b'r');
            let width = chars(text.get(..at).unwrap_or_default()).len();
            let lines = Lines {
                width,
                crlf,
                trailing: false,
            };
            Lines {
                trailing: text.ends_with(lines.line_break()),
                ..lines
            }
        });
    let form = Form {
        url: letters.iter().any(|&byte| matches!(byte, b'-' | b'_')),
        padded: letters.last() == Some(&b'='),
        escaped_slash: text.windows(2).any(|pair| pair == b"\\/"),
        lines: match lines {
            Some(lines) if lines.width == 0 => return None,
            lines => lines,
        },
    };
    let binary = decode(&letters, form.url)?;
    (encode(&binary, form) == text).then_some((form, binary))
}

/// The characters of base64 as written: escapes left out, but `\/` as `/`.
fn chars(text: &[u8]) -> Vec<u8> {
    letters(text).map(|(_, letter)| letter).collect()
}

/// The characters of base64 as written, each with the index in `text` right after it: escapes
/// left out, but `\/` as `/`.
fn letters(text: &[u8]) -> impl Iterator<Item = (usize, u8)> + '_ {
    let mut escaped = false;
    text.iter().enumerate().filter_map(move |(at, &byte)| {
        let letter = match (escaped, byte) {
            (false, b'\\') => {
                escaped = true;
                None
            }
            (false, _) | (true, b'/') => {
                escaped = false;
                Some(byte)
            }
            (true, _) => {
                escaped = false;
                None
            }
        };
        letter.map(|letter| (at.saturating_add(1), letter))
    })
}

/// The six bits of every byte of `alphabet`, [`NONE`] for every other byte.
fn sextets(alphabet: &[u8; 64]) -> [u8; 256] {
    std::array::from_fn(|byte| {
        alphabet
            .iter()
            .position(|&letter| usize::from(letter) == byte)
            .and_then(|sextet| u8::try_from(sextet).ok())
            .unwrap_or(NONE)
    })
}

/// `binary` as base64 written in `form`.
pub fn encode(binary: &[u8], form: Form) -> Vec<u8> {
    let alphabet = if form.url { URL } else { STANDARD };
    let mut chars = Vec::with_capacity(
        binary
            .len()
            .div_euclid(3)
            .saturating_add(1)
            .saturating_mul(4),
    );
    for chunk in binary.chunks(3) {
        let [a, b, c] = [0, 1, 2].map(|index| chunk.get(index).copied().unwrap_or(0));
        let bits = u32::from_be_bytes([0, a, b, c]);
        for (index, shift) in [18_u32, 12, 6, 0].into_iter().enumerate() {
            let sextet = bits.checked_shr(shift).unwrap_or(0) & 0x3f;
            let letter = usize::try_from(sextet).ok().and_then(|at| alphabet.get(at));
            match letter {
                Some(&letter) if index <= chunk.len() => chars.push(letter),
                _ if form.padded => chars.push(b'='),
                _ => {}
            }
        }
    }
    let width = form.lines.map_or(chars.len().max(1), |lines| lines.width);
    let line_break = form.lines.map_or(&b""[..], Lines::line_break);
    let mut text = Vec::with_capacity(chars.len().saturating_add(chars.len().div_euclid(8)));
    for (index, line) in chars.chunks(width.max(1)).enumerate() {
        if index > 0 {
            text.extend_from_slice(line_break);
        }
        for &letter in line {
            if letter == b'/' && form.escaped_slash {
                text.push(b'\\');
            }
            text.push(letter);
        }
    }
    if form.lines.is_some_and(|lines| lines.trailing) {
        text.extend_from_slice(line_break);
    }
    text
}

/// The bytes of base64 characters of the `url` alphabet or the standard one, in groups of four,
/// the last one shorter without padding. `None` for a character outside the alphabet or a group
/// that is all padding. Where padding sits and the bits left over in the last group are not
/// checked here: [`read`] encodes back and compares.
fn decode(chars: &[u8], url: bool) -> Option<Vec<u8>> {
    let sextets = SEXTETS.get(usize::from(url))?;
    let mut binary = Vec::with_capacity(chars.len());
    for group in chars.chunks(4) {
        let mut bits = 0_u32;
        let mut count = 0_u32;
        for &byte in group.iter().filter(|&&byte| byte != b'=') {
            let sextet = *sextets.get(usize::from(byte))?;
            (sextet != NONE).then_some(())?;
            bits = bits.checked_shl(6)? | u32::from(sextet);
            count = count.saturating_add(1);
        }
        let bits = bits.checked_shl(6_u32.saturating_mul(4_u32.saturating_sub(count)))?;
        let end = usize::try_from(count).ok()?;
        binary.extend_from_slice(bits.to_be_bytes().get(1..end)?);
    }
    Some(binary)
}

#[cfg(test)]
mod tests;
