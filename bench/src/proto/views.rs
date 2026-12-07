//! Line numbers of file views (ADR 0041). Tools that show a file put a number in front of every
//! line: `cat -n` right-aligns it to a fixed width with spaces and ends it with a tab, others
//! write it without spaces, and file reads of coding agents may end it with an arrow `→`. The
//! same lines shown twice, or once with numbers and once without, thus differ in every line.
//!
//! In a string value as written (with its quotes, escapes as in the JSON, so a line break is the
//! escape `\n`), every run of at least [`MIN_LINES`] lines in a row that start with consecutive
//! numbers in one [`Number`] form loses those numbers, and a few bytes describe the runs so that
//! they come back. The first line of a run may be the first line of the string. A value comes
//! out changed only when its runs give it back byte for byte ([`cut`]). Pure: knows no files.

use super::bytes::{put_len, take, take_len};

/// A run needs at least this many lines.
const MIN_LINES: usize = 3;

/// The widest number field: spaces and digits together. Wider ones are not found, and a
/// description with a wider one is refused, so that it cannot ask for huge padding.
const MAX_WIDTH: usize = 32;

/// What ends a line number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Separator {
    /// The JSON escape `\t`.
    Tab,
    /// `→` as UTF-8.
    Arrow,
    /// `→` as the JSON escape `\u2192`.
    EscapedArrow,
}

impl Separator {
    /// Every separator, at the index of its code in a description.
    const ALL: [Self; 3] = [Self::Tab, Self::Arrow, Self::EscapedArrow];

    /// The separator as written in a JSON string.
    fn bytes(self) -> &'static [u8] {
        match self {
            Self::Tab => b"\\t",
            Self::Arrow => "\u{2192}".as_bytes(),
            Self::EscapedArrow => b"\\u2192",
        }
    }

    /// Its code in a description: its index in [`Self::ALL`].
    fn code(self) -> u8 {
        match self {
            Self::Tab => 0,
            Self::Arrow => 1,
            Self::EscapedArrow => 2,
        }
    }
}

/// A line number in one form: as many spaces as `width` exceeds its digits (none when it has
/// as many digits or more, so `width` 0 means no spaces), its digits, its separator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Number {
    value: usize,
    width: usize,
    separator: Separator,
}

impl Number {
    /// The number as written.
    fn field(self) -> Vec<u8> {
        let digits = self.value.to_string();
        let mut field = vec![b' '; self.width.saturating_sub(digits.len())];
        field.extend_from_slice(digits.as_bytes());
        field.extend_from_slice(self.separator.bytes());
        field
    }

    /// The number `lines` further on, in the same form; `None` past the largest number.
    fn plus(self, lines: usize) -> Option<Self> {
        let value = self.value.checked_add(lines)?;
        Some(Self { value, ..self })
    }

    /// The number at the start of `line`: spaces, digits, a separator, and written exactly as
    /// [`Self::field`] writes it (so no leading zeros). Its width is the spaces and the digits
    /// together, 0 without spaces. `None` when the line does not start with a number.
    fn read(line: &[u8]) -> Option<Self> {
        let spaces = line.iter().take_while(|&&byte| byte == b' ').count();
        let rest = line.get(spaces..).unwrap_or_default();
        let digits = rest.iter().take_while(|byte| byte.is_ascii_digit()).count();
        let (digits, after) = rest.split_at_checked(digits)?;
        let value = std::str::from_utf8(digits).ok()?.parse().ok()?;
        let width = if spaces == 0 {
            0
        } else {
            line.len().saturating_sub(after.len())
        };
        let separator = Separator::ALL
            .into_iter()
            .find(|separator| after.starts_with(separator.bytes()))?;
        let number = Self {
            value,
            width,
            separator,
        };
        (width <= MAX_WIDTH && line.starts_with(&number.field())).then_some(number)
    }

    /// Appends the number to a description: its value, its width and its separator.
    fn put(self, out: &mut Vec<u8>) {
        put_len(out, self.value);
        put_len(out, self.width);
        out.push(self.separator.code());
    }

    /// Takes a number that [`Self::put`] wrote; `None` for a width above [`MAX_WIDTH`] or an
    /// unknown separator.
    fn take(input: &mut &[u8]) -> Option<Self> {
        let value = take_len(input)?;
        let width = take_len(input).filter(|&width| width <= MAX_WIDTH)?;
        let code = *take(input, 1)?.first()?;
        let separator = *Separator::ALL.get(usize::from(code))?;
        Some(Self {
            value,
            width,
            separator,
        })
    }
}

/// Lines in a row of a string value that start with consecutive numbers in one form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Run {
    /// The index of its first line in the value.
    line: usize,
    /// The number of its first line.
    first: Number,
    /// How many lines it has.
    count: usize,
}

/// Appends `value`, a string value as written, without the numbers of its runs to `text`, and
/// the description of its runs to `runs`: their number, then per run the lines before it (since
/// the line after the run before, since the first line for the first run), the value, width
/// and separator code of its first number, and its number of lines. Checks that [`join`] gives
/// `value` back; otherwise appends `value` as it is and no runs.
pub fn cut(value: &[u8], text: &mut Vec<u8>, runs: &mut Vec<u8>) {
    let found = find(value);
    if found.is_empty() {
        text.extend_from_slice(value);
        runs.push(0);
        return;
    }
    let (stripped, described) = checked(value, strip(value, &found));
    text.extend_from_slice(&stripped);
    runs.extend_from_slice(&described);
}

/// The value that [`cut`] wrote as `text`, with the runs it described at the front of `runs`
/// taken from there; `None` when they do not fit together.
pub fn join(text: &[u8], runs: &mut &[u8]) -> Option<Vec<u8>> {
    let count = take_len(runs)?;
    (count == 0 || text.first() == Some(&b'"')).then_some(())?;
    let mut value = Vec::with_capacity(text.len());
    let (mut kept, mut at) = (0, 1);
    for index in 0..count {
        let before = take_len(runs)?;
        let skipped = if index == 0 {
            Some(before)
        } else {
            before.checked_add(1)
        };
        for _ in 0..skipped? {
            at = next_line(text, at)?;
        }
        let first = Number::take(runs)?;
        for line in 0..take_len(runs)? {
            if line > 0 {
                at = next_line(text, at)?;
            }
            value.extend_from_slice(text.get(kept..at)?);
            value.extend_from_slice(&first.plus(line)?.field());
            kept = at;
        }
    }
    value.extend_from_slice(text.get(kept..)?);
    Some(value)
}

/// The runs of `value` in order. A run starts at the first line that starts with a number and
/// takes the lines after it that start with the next numbers in the same form; it counts with
/// at least [`MIN_LINES`] lines. The next run is looked for after it.
fn find(value: &[u8]) -> Vec<Run> {
    let lines: Vec<&[u8]> = lines(value)
        .into_iter()
        .map(|(start, end)| value.get(start..end).unwrap_or_default())
        .collect();
    let mut runs = Vec::new();
    let mut index = 0;
    while let Some(rest) = lines.get(index..).filter(|rest| !rest.is_empty()) {
        let first = rest.first().and_then(|line| Number::read(line));
        let count = first.map_or(1, |first| run_len(first, rest));
        runs.extend(first.filter(|_| count >= MIN_LINES).map(|first| Run {
            line: index,
            first,
            count,
        }));
        index = index.saturating_add(count.max(1));
    }
    runs
}

/// How many of `lines` from the first one start with `first` and the numbers after it.
fn run_len(first: Number, lines: &[&[u8]]) -> usize {
    lines
        .iter()
        .zip(0..)
        .take_while(|&(line, offset)| {
            first
                .plus(offset)
                .is_some_and(|number| line.starts_with(&number.field()))
        })
        .count()
}

/// `value` without the numbers of `runs` and the description of the runs, as [`cut`] writes
/// them.
fn strip(value: &[u8], runs: &[Run]) -> (Vec<u8>, Vec<u8>) {
    let lines = lines(value);
    let mut text = Vec::with_capacity(value.len());
    let mut described = Vec::new();
    put_len(&mut described, runs.len());
    let (mut kept, mut next) = (0, 0);
    for run in runs {
        put_len(&mut described, run.line.saturating_sub(next));
        run.first.put(&mut described);
        put_len(&mut described, run.count);
        let numbers = (0..run.count).map_while(|line| run.first.plus(line));
        let starts = lines.iter().skip(run.line).map(|&(start, _)| start);
        for (start, number) in starts.zip(numbers) {
            text.extend_from_slice(value.get(kept..start).unwrap_or_default());
            kept = start.saturating_add(number.field().len());
        }
        next = run.line.saturating_add(run.count);
    }
    text.extend_from_slice(value.get(kept..).unwrap_or_default());
    (text, described)
}

/// The probe: `cut` (the text and the description of its runs) when [`join`] gives `value`
/// back from it, else `value` as it is and no runs.
fn checked(value: &[u8], cut: (Vec<u8>, Vec<u8>)) -> (Vec<u8>, Vec<u8>) {
    let (text, runs) = &cut;
    if join(text, &mut runs.as_slice()).as_deref() == Some(value) {
        cut
    } else {
        (value.to_vec(), vec![0])
    }
}

/// Where each line of a string value as written starts and ends: the first right after the
/// opening quote, each other right after a `\n` escape; the last one ends at the end of the
/// value, so it holds the closing quote. Empty when `value` does not start with a quote.
fn lines(value: &[u8]) -> Vec<(usize, usize)> {
    let mut lines = Vec::new();
    let mut start = 1;
    if value.first() != Some(&b'"') {
        return lines;
    }
    while let Some(next) = next_line(value, start) {
        lines.push((start, next.saturating_sub(2)));
        start = next;
    }
    lines.push((start, value.len()));
    lines
}

/// Where the line after the one at `at` starts: right after the next `\n` escape, reading the
/// escapes from `at` on (a backslash takes the byte after it). `None` without one.
fn next_line(text: &[u8], mut at: usize) -> Option<usize> {
    loop {
        match text.get(at..)? {
            [b'\\', b'n', ..] => return Some(at.saturating_add(2)),
            [b'\\', _, ..] => at = at.saturating_add(2),
            [_, ..] => at = at.saturating_add(1),
            [] => return None,
        }
    }
}

#[cfg(test)]
mod tests;
