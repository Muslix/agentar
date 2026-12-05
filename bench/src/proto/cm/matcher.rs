//! The match model of prototype B (ADR 0032): finds the last place where the bytes before the
//! current one occurred, at least [`MIN`] of them, and predicts that the byte after it comes
//! again. This reaches repeats of any length, which the hashed contexts of a few bytes cannot
//! see. Only integer arithmetic. Pure: reads the bytes coded so far, which the caller keeps.
//!
//! A hash table maps the hash of the last [`MIN`] bytes to the position after them. When no
//! match runs, the table names a candidate, and the bytes before it are compared backwards to
//! find how long the match is (none when they differ: two contexts shared a slot). Each bit of
//! the predicted byte gets the chance of an adaptive counter chosen by the length of the match
//! and the predicted bit; after the first wrong bit of a byte the model predicts nothing until
//! the next byte.

use super::model::{NEW, adapt, probability, stretch};

/// The bytes a match needs at least.
pub const MIN: usize = 6;
/// The longest match counted: a longer one is as good.
const MAX_LEN: usize = 64;
/// The groups of match lengths that choose a counter.
const BUCKETS: usize = 16;

/// Predicts the next byte from the last place the bytes before it occurred.
#[derive(Debug)]
pub struct Matcher {
    /// The position after the last [`MIN`] bytes with this hash, plus one; 0 for none.
    table: Vec<u32>,
    /// 32 minus log 2 of the slots of `table`.
    shift: u32,
    /// The position of the predicted byte.
    ptr: usize,
    /// The length of the match, 0 when none runs.
    len: usize,
    /// The predicted byte after a leading one, 0 when there is none.
    expected: u32,
    /// The counters, two per group of lengths: by the predicted bit.
    counters: [u32; BUCKETS * 2],
    /// The counter of the current bit, none when the model predicts nothing.
    counter: Option<usize>,
    /// Where a slot outside the table would go; there is none.
    spare: u32,
}

impl Matcher {
    /// A match model with `1 << bits` slots.
    pub fn new(bits: u32) -> Self {
        Self {
            table: vec![0; 1_usize.wrapping_shl(bits)],
            shift: 32_u32.wrapping_sub(bits),
            ptr: 0,
            len: 0,
            expected: 0,
            counters: [NEW; BUCKETS * 2],
            counter: None,
            spare: 0,
        }
    }

    /// Learns the last byte of `bytes`, every byte coded so far; `hash` is the hash of its last
    /// [`MIN`] bytes.
    pub fn byte(&mut self, bytes: &[u8], hash: u32) {
        let end = bytes.len();
        let last = bytes.last().copied();
        if self.len > 0 && bytes.get(self.ptr).copied() == last {
            self.len = self.len.saturating_add(1).min(MAX_LEN);
            self.ptr = self.ptr.saturating_add(1);
        } else {
            self.len = 0;
        }
        let slot = usize::try_from(hash.wrapping_shr(self.shift)).unwrap_or_default();
        if self.len == 0 && end >= MIN {
            let candidate = self.table.get(slot).copied().unwrap_or_default();
            let candidate = usize::try_from(candidate).unwrap_or_default();
            self.ptr = candidate.saturating_sub(1);
            self.len = common(bytes, self.ptr, end);
        }
        let entry = self.table.get_mut(slot).unwrap_or(&mut self.spare);
        *entry = u32::try_from(end.saturating_add(1)).unwrap_or_default();
        self.expected = bytes
            .get(self.ptr)
            .filter(|_| self.len > 0)
            .map_or(0, |&byte| u32::from(byte) | 0x100);
    }

    /// The prediction for the next bit in the logistic domain, 0 for none; `partial` holds the
    /// bits of the current byte so far after a leading one.
    pub fn predict(&mut self, partial: u32) -> i32 {
        let done = partial.checked_ilog2().unwrap_or_default();
        let agrees = self.expected.wrapping_shr(8_u32.wrapping_sub(done)) == partial;
        self.counter = (self.expected != 0 && agrees).then(|| {
            let bit = self.expected.wrapping_shr(7_u32.wrapping_sub(done)) & 1;
            let bucket = self.len.min(BUCKETS).wrapping_sub(1);
            bucket
                .wrapping_mul(2)
                .wrapping_add(usize::try_from(bit).unwrap_or_default())
        });
        self.counter
            .and_then(|at| self.counters.get(at))
            .map_or(0, |&counter| stretch(probability(counter)))
    }

    /// The group of the current match for the mixer: 0 for none, 1 for a short and 2 for a
    /// long one.
    pub fn state(&self) -> usize {
        match (self.counter, self.len) {
            (None, _) => 0,
            (Some(_), ..16) => 1,
            _ => 2,
        }
    }

    /// Learns `bit`, the bit after the last [`Self::predict`].
    pub fn update(&mut self, bit: bool) {
        if let Some(counter) = self.counter.and_then(|at| self.counters.get_mut(at)) {
            *counter = adapt(*counter, bit);
        }
    }
}

/// How many bytes before `ptr` equal those before `end` in `bytes`, at most [`MAX_LEN`]; 0
/// when fewer than [`MIN`] do or `ptr` is not before `end`.
fn common(bytes: &[u8], ptr: usize, end: usize) -> usize {
    if ptr >= end {
        return 0;
    }
    let before = bytes.get(..ptr).unwrap_or_default().iter().rev();
    let last = bytes.get(..end).unwrap_or_default().iter().rev();
    let len = before
        .zip(last)
        .take(MAX_LEN)
        .take_while(|(a, b)| a == b)
        .count();
    if len >= MIN { len } else { 0 }
}

/// The hash of the last [`MIN`] bytes of `last`, the last eight bytes, the last one lowest.
pub fn hash(last: u64) -> u32 {
    let bytes = last & 0xffff_ffff_ffff;
    let mixed = bytes.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    u32::try_from(mixed.wrapping_shr(32)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A matcher that has learned every byte of `bytes`.
    fn learned(bytes: &[u8]) -> Matcher {
        let mut matcher = Matcher::new(12);
        let mut last = 0_u64;
        for (end, &byte) in bytes.iter().enumerate() {
            last = last.wrapping_shl(8) | u64::from(byte);
            matcher.byte(&bytes[..=end], hash(last));
        }
        matcher
    }

    #[test]
    fn a_repeat_is_found_and_predicted() {
        let matcher = learned(b"abcdefgh--abcdefg");
        assert_eq!((matcher.len, matcher.ptr), (7, 7));
        assert_eq!(matcher.expected, u32::from(b'h') | 0x100);
        let mut matcher = learned(b"abcdefgh--abcdefgh");
        assert_eq!(matcher.len, 8);
        // The predicted byte is `-`, 0b0010_1101: its first bit is a zero, coded with the
        // counter of the eighth group of lengths.
        assert_eq!(matcher.predict(1), 0);
        assert_eq!(matcher.counter, Some(14));
        assert_eq!(matcher.state(), 1);
    }

    #[test]
    fn a_wrong_bit_ends_the_prediction_for_the_byte() {
        let mut matcher = learned(b"abcdefgh--abcdefg");
        // `h` is 0b0110_1000; a one as its first bit is wrong.
        matcher.predict(1);
        matcher.update(true);
        assert_eq!(matcher.predict(0b11), 0);
        assert_eq!(matcher.state(), 0);
        matcher.update(true);
        assert_eq!(matcher.counters.iter().filter(|&&c| c != NEW).count(), 1);
    }

    #[test]
    fn a_long_match_is_counted_up_to_its_limit() {
        let text = b"0123456789".repeat(20);
        let mut matcher = learned(&text);
        assert_eq!(matcher.len, MAX_LEN);
        matcher.predict(1);
        assert_eq!(matcher.state(), 2);
    }

    #[test]
    fn a_shared_slot_is_no_match() {
        assert_eq!(common(b"abcdefgh", 3, 8), 0);
        assert_eq!(common(b"abcdefgh", 8, 8), 0);
        assert_eq!(common(b"xabcdefyabcdef", 7, 14), 6);
        let mut matcher = Matcher::new(1);
        let mut last = 0_u64;
        let bytes = b"abcdefghijklmnop";
        for (end, &byte) in bytes.iter().enumerate() {
            last = last.wrapping_shl(8) | u64::from(byte);
            matcher.byte(&bytes[..=end], hash(last));
            assert_eq!(matcher.len, 0);
            assert_eq!(matcher.predict(1), 0);
        }
    }
}
