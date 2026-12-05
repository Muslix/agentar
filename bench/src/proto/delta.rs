//! A long string as a delta against the most similar earlier one (prototype A, ADR 0029):
//! copies from the earlier string and the bytes between them. Pure: gets bytes, knows no files.
//!
//! The earlier string is found with `MinHash` ([`crate::minhash`], ADR 0024) among the entries
//! of the store before it, so a reference always points back and new entries can be appended.
//! A copy is at least [`MIN_COPY`] bytes long; shorter matches stay in the inserted bytes, where
//! zstd over the stream still finds them. A delta is kept only when it copies at least half of
//! the string.
//!
//! The delta of one string is two parts. The inserted bytes go to the text stream of the store
//! in place of the string, so zstd sees them next to the other text. The copies go to a stream
//! of their own: their number, then per copy the inserted bytes before it, where it starts in
//! the earlier string and its length less [`MIN_COPY`], each a length ([`bytes::put_len`]). The
//! start is told as the step from where the copy before it ended (from 0 for the first), zigzag
//! coded: an edit in the middle of a file then costs a small number. The inserted bytes after
//! the last copy are what is left of the text record.

use std::collections::HashMap;

use super::bytes;
use crate::minhash::{self, Index};

/// Bytes of the earlier string a copy is found by: the windows at every multiple of it are
/// looked up, so every match of [`MIN_COPY`] bytes or more holds one. Chosen on
/// `public-agents-subset`, see the table and the command in ADR 0029: windows of 8 and 16
/// pack the store larger than without deltas, 48 to 128 about the same.
const WINDOW: usize = 64;
/// The shortest copy.
pub const MIN_COPY: usize = 2 * WINDOW;

/// A string as copies from an earlier string and the bytes between them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Delta {
    /// The copies, as written to the stream of copies.
    pub copies: Vec<u8>,
    /// The inserted bytes, in order.
    pub inserted: Vec<u8>,
    /// The bytes the copies hold.
    pub copied: usize,
}

/// The delta of `target` against `reference`: greedy, the first window of `reference` that
/// matches is taken and the copy grows backwards over inserted bytes and forwards as far as
/// both agree.
pub fn diff(reference: &[u8], target: &[u8]) -> Delta {
    let mut starts: HashMap<&[u8], usize> = HashMap::new();
    for (at, window) in (0..).step_by(WINDOW).zip(reference.chunks_exact(WINDOW)) {
        starts.entry(window).or_insert(at);
    }
    let mut copies = Vec::new();
    let (mut at, mut inserted_from) = (0_usize, 0_usize);
    while let Some(window) = target.get(at..at.saturating_add(WINDOW)) {
        let found = starts
            .get(window)
            .map(|&start| grow(reference, target, (start, at), inserted_from))
            .filter(|&(_, _, len)| len >= MIN_COPY);
        if let Some((from, to, len)) = found {
            copies.push((to.saturating_sub(inserted_from), from, len));
            at = to.saturating_add(len);
            inserted_from = at;
        } else {
            at = at.saturating_add(1);
        }
    }
    encode(target, &copies)
}

/// The copy that the window at `start` in `reference` and `at` in `target` starts: where it
/// starts in each and how long it is. It grows backwards no further than `floor` in `target`.
fn grow(
    reference: &[u8],
    target: &[u8],
    (start, at): (usize, usize),
    floor: usize,
) -> (usize, usize, usize) {
    let before_reference = reference.get(..start).unwrap_or_default().iter().rev();
    let before_target = target.get(floor..at).unwrap_or_default().iter().rev();
    let back = before_reference
        .zip(before_target)
        .take_while(|(a, b)| a == b)
        .count();
    let after_reference = reference.get(start..).unwrap_or_default();
    let after_target = target.get(at..).unwrap_or_default();
    let forward = after_reference
        .iter()
        .zip(after_target)
        .take_while(|(a, b)| a == b)
        .count();
    (
        start.saturating_sub(back),
        at.saturating_sub(back),
        back.saturating_add(forward),
    )
}

/// The delta of `target` with `copies`, each the bytes inserted before it, where it starts in
/// the earlier string and its length, in the order of `target`.
fn encode(target: &[u8], copies: &[(usize, usize, usize)]) -> Delta {
    let mut delta = Delta::default();
    bytes::put_len(&mut delta.copies, copies.len());
    let (mut read, mut expected) = (0_usize, 0_usize);
    for &(inserted, from, len) in copies {
        let end = read.saturating_add(inserted);
        delta
            .inserted
            .extend_from_slice(target.get(read..end).unwrap_or_default());
        bytes::put_len(&mut delta.copies, inserted);
        bytes::put_len(&mut delta.copies, zigzag(from, expected));
        bytes::put_len(&mut delta.copies, len.saturating_sub(MIN_COPY));
        delta.copied = delta.copied.saturating_add(len);
        read = end.saturating_add(len);
        expected = from.saturating_add(len);
    }
    delta
        .inserted
        .extend_from_slice(target.get(read..).unwrap_or_default());
    delta
}

/// The string that a delta against `reference` stands for: its copies taken from the front of
/// `copies`, its inserted bytes `inserted`. `None` when the copies are broken or name bytes that
/// `reference` or `inserted` do not hold.
pub fn apply(reference: &[u8], copies: &mut &[u8], mut inserted: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut expected = 0_usize;
    for _ in 0..bytes::take_len(copies)? {
        let before = bytes::take_len(copies)?;
        out.extend_from_slice(bytes::take(&mut inserted, before)?);
        let from = unzigzag(bytes::take_len(copies)?, expected)?;
        let len = bytes::take_len(copies)?.checked_add(MIN_COPY)?;
        let end = from.checked_add(len)?;
        out.extend_from_slice(reference.get(from..end)?);
        expected = end;
    }
    out.extend_from_slice(inserted);
    Some(out)
}

/// The step from `expected` to `from`, zigzag coded: a step forward is even, a step back odd.
fn zigzag(from: usize, expected: usize) -> usize {
    match from.checked_sub(expected) {
        Some(forward) => forward.saturating_mul(2),
        None => expected
            .saturating_sub(from)
            .saturating_mul(2)
            .saturating_sub(1),
    }
}

/// The start that [`zigzag`] coded as `step` from `expected`; `None` when it does not fit.
fn unzigzag(step: usize, expected: usize) -> Option<usize> {
    let half = step.div_euclid(2);
    if step.rem_euclid(2) == 0 {
        expected.checked_add(half)
    } else {
        expected.checked_sub(half.checked_add(1)?)
    }
}

/// The earlier entries of a store that a delta can refer to: their signatures and their
/// numbers in the store.
#[derive(Debug, Default)]
pub struct Earlier {
    index: Index,
    /// The entry number of each signature in `index`.
    numbers: Vec<usize>,
}

impl Earlier {
    /// The delta of `entry` against the most similar of the earlier `entries`, and the number of
    /// that entry; `None` when none is close enough or the delta copies less than half of
    /// `entry`. Then remembers `entry` as entry number `number`, for the entries after it.
    pub fn delta(
        &mut self,
        number: usize,
        entry: &[u8],
        entries: &[Vec<u8>],
    ) -> Option<(usize, Delta)> {
        let signature = self.index.signature(&minhash::shingles(entry));
        let found = self
            .index
            .closest(&signature)
            .and_then(|id| self.numbers.get(id))
            .and_then(|&earlier| Some((earlier, diff(entries.get(earlier)?, entry))));
        self.index.insert(&signature);
        self.numbers.push(number);
        found.filter(|(_, delta)| delta.copied.saturating_mul(2) >= entry.len())
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// `len` invented lowercase letters, from a simple generator seeded with `seed`: no run of
    /// 16 of them repeats by chance.
    fn text(len: usize, seed: u64) -> Vec<u8> {
        let mut state = seed;
        (0..len)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                b'a'.wrapping_add(u8::try_from(state.wrapping_shr(59)).unwrap() % 26)
            })
            .collect()
    }

    fn round_trip(reference: &[u8], target: &[u8]) -> Delta {
        let delta = diff(reference, target);
        let mut copies = delta.copies.as_slice();
        assert_eq!(
            apply(reference, &mut copies, &delta.inserted).as_deref(),
            Some(target)
        );
        assert_eq!(copies, b"");
        assert_eq!(
            delta.inserted.len().saturating_add(delta.copied),
            target.len()
        );
        delta
    }

    #[test]
    fn an_edit_in_the_middle_costs_its_bytes_and_two_copies() {
        let reference = text(4000, 1);
        let mut target = reference.clone();
        target.splice(2000..2010, *b"AN EDIT OF MORE BYTES");
        let delta = round_trip(&reference, &target);
        assert_eq!(delta.inserted, b"AN EDIT OF MORE BYTES");
        // Two copies: 0 inserted, from 0, 2000 bytes; 21 inserted, 10 bytes after the first
        // ended (zigzag 20), 1990 bytes.
        let mut copies = delta.copies.as_slice();
        let numbers: Vec<usize> = (0..7)
            .map(|_| bytes::take_len(&mut copies).unwrap())
            .collect();
        assert_eq!(numbers, [2, 0, 0, 2000 - MIN_COPY, 21, 20, 1990 - MIN_COPY]);
        assert_eq!(copies, b"");
    }

    #[test]
    fn copies_go_back_and_short_matches_stay_inserted() {
        let reference = text(1000, 2);
        // The second half first, then the first half: the second copy steps back.
        let (first, second) = reference.split_at(500);
        let swapped = [second, first].concat();
        let delta = round_trip(&reference, &swapped);
        assert_eq!(delta.inserted, b"");
        assert_eq!(delta.copied, 1000);
        // Each 127 bytes of the reference alone: a window may match, the copy is too short.
        let short: Vec<u8> = reference
            .chunks(MIN_COPY - 1)
            .step_by(3)
            .flat_map(|chunk| [chunk, b"#"].concat())
            .collect();
        let delta = round_trip(&reference, &short);
        assert_eq!(delta.copied, 0);
        assert_eq!(delta.copies, [0]);
        assert_eq!(round_trip(b"", b"x").inserted, b"x");
        assert_eq!(round_trip(b"x", b"").copies, [0]);
    }

    #[test]
    fn zigzag_steps_come_back() {
        for (from, expected, step) in [(5, 5, 0), (6, 5, 2), (4, 5, 1), (0, 9, 17)] {
            assert_eq!(zigzag(from, expected), step);
            assert_eq!(unzigzag(step, expected), Some(from));
        }
        assert_eq!(unzigzag(3, 1), None);
        assert_eq!(unzigzag(2, usize::MAX), None);
    }

    #[test]
    fn broken_copies_are_refused() {
        let reference = text(160, 3);
        let target = [&reference[..], b"TAIL"].concat();
        let delta = diff(&reference, &target);
        assert!(apply(&reference, &mut delta.copies.as_slice(), &delta.inserted).is_some());
        let mut far = Vec::new();
        for number in [1, 0, 0, usize::MAX] {
            bytes::put_len(&mut far, number);
        }
        let mut overflow = Vec::new();
        for number in [1, 0, 2, usize::MAX - MIN_COPY] {
            bytes::put_len(&mut overflow, number);
        }
        let short = delta.copies.split_last().unwrap().1;
        for (copies, inserted) in [
            (&[][..], &b""[..]),
            (short, &delta.inserted),
            (&far, b""),
            (&overflow, b""),
            (&[1, 5][..], b"abc"),
            (&[1, 0, 1, 0][..], b""),
            (&[1, 0, 0, 0x80, 0x01][..], b""),
        ] {
            let mut copies = copies;
            let reference = reference.get(..150).unwrap();
            assert_eq!(apply(reference, &mut copies, inserted), None);
        }
    }

    #[test]
    fn a_delta_refers_to_the_closest_earlier_entry_if_it_copies_half() {
        let near = text(1200, 4);
        let mut edited = near.clone();
        edited.splice(500..520, *b"CHANGED");
        let stranger = text(1200, 5);
        // Shares many shingles with `near`, but every copy would be too short.
        let scrambled: Vec<u8> = near.chunks(20).rev().flatten().copied().collect();
        // Close to `near`, but a byte in 30 changed: no copy is long enough.
        let sprinkled: Vec<u8> = (0..)
            .zip(&near)
            .map(|(at, &byte)| if at % 30 == 29 { byte ^ 0x20 } else { byte })
            .collect();
        let entries = vec![near, stranger, edited, scrambled, sprinkled];
        let mut earlier = Earlier::default();
        let found: Vec<Option<usize>> = entries
            .iter()
            .enumerate()
            .map(|(number, entry)| {
                earlier
                    .delta(number, entry, &entries)
                    .map(|(reference, _)| reference)
            })
            .collect();
        assert_eq!(found, [None, None, Some(0), None, None]);
        let mut missing = Earlier::default();
        missing.delta(5, &entries[0], &entries);
        assert_eq!(missing.delta(6, &entries[2], &entries), None);
    }

    proptest! {
        #[test]
        fn any_target_comes_back_from_its_delta(
            reference in prop::collection::vec(prop_oneof![Just(b'a'), Just(b'b'), any::<u8>()], 0..400),
            edits in prop::collection::vec((0_usize..400, 0_usize..40, prop::collection::vec(any::<u8>(), 0..20)), 0..5),
        ) {
            let mut target = reference.clone();
            for (at, cut, insert) in edits {
                let at = at.min(target.len());
                let end = at.saturating_add(cut).min(target.len());
                target.splice(at..end, insert);
            }
            let delta = diff(&reference, &target);
            let mut copies = delta.copies.as_slice();
            prop_assert_eq!(apply(&reference, &mut copies, &delta.inserted), Some(target));
            prop_assert!(copies.is_empty());
        }
    }
}
