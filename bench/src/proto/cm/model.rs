//! The context model of prototype B (ADR 0031, ADR 0032): predicts each bit of a stream from
//! several contexts, chosen by the kind of stream, and mixes their predictions with weights it
//! learns. Only integer arithmetic, so packing and unpacking compute the same numbers on every
//! machine. Pure.
//!
//! Each context has a hash table of adaptive counters. The slot of a bit is the hash of the
//! context and the bits of the byte read so far; two contexts can share a slot, which costs
//! only some prediction. A counter holds a probability and how often it was used: it moves
//! towards each bit by `1 / (n + 1.5)` of the distance, so a new context learns fast, and by at
//! least `1 / (LIMIT + 1.5)`, so it keeps following the data.
//!
//! The contexts are the last 0 to 6 bytes (orders), the current and the last word of letters
//! and digits, the byte at the same place in the record before (records end with a newline:
//! lines in the skeleton, values in a value stream) and the field path of the stream. Next to
//! them the match model ([`Matcher`]) predicts the byte after the last place the bytes before
//! occurred. The [`Mixer`] adds the predictions in the logistic domain
//! (`stretch(p) = ln(p / (1 - p))`) with a set of weights chosen by the state of the match and
//! the bits of the byte so far, and two [`Apm`] stages refine the result.

use std::sync::LazyLock;

use super::Settings;
use super::coder::{MAX, PRECISION};
use super::matcher::{self, Matcher};
use super::mixer::{Apm, Mixer};
use crate::proto::prototype::Kind;

/// A context of a hashed table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Context {
    /// The last so many bytes.
    Order(u32),
    /// The current word and the last byte.
    Word,
    /// The current and the last word.
    Words,
    /// The byte at the same place in the record before, and the last byte.
    Above,
    /// The byte at the same place in the record before, and the place in the record.
    Column,
    /// The field path of the stream and the last two bytes.
    Path,
    /// The field path of the stream and the place in the record.
    PathColumn,
}

use Context::{Above, Column, Order, Path, PathColumn, Word, Words};

/// The contexts of the skeletons: lines of keys and brackets, much like the line before.
const SKELETON: [Context; 8] = [
    Order(0),
    Order(1),
    Order(2),
    Order(3),
    Order(4),
    Order(6),
    Above,
    Column,
];
/// The contexts of the value streams: the values of one field path each, one per record.
const VALUES: [Context; 10] = [
    Order(0),
    Order(1),
    Order(2),
    Order(3),
    Order(4),
    Order(6),
    Word,
    Path,
    PathColumn,
    Above,
];
/// The contexts of the store: long strings, mostly text.
const TEXT: [Context; 8] = [
    Order(0),
    Order(1),
    Order(2),
    Order(3),
    Order(4),
    Order(6),
    Word,
    Words,
];
/// The contexts of the code streams: UUIDs and timestamps as binary numbers, per field path.
const CODES: [Context; 7] = [
    Order(0),
    Order(1),
    Order(2),
    Order(3),
    Order(4),
    Path,
    PathColumn,
];
/// The contexts of every other stream.
const PLAIN: [Context; 6] = [Order(0), Order(1), Order(2), Order(3), Order(4), Order(6)];

/// The smallest table, log 2 of its slots: a table grows with the input up to the largest
/// one [`Settings`] allow.
const MIN_BITS: u32 = 12;
/// The largest table of the contexts of order 0 and 1, which have at most 255 × 256 slots.
const SMALL_BITS: u32 = 16;
/// The highest use count of a counter: from there it moves by `1 / (LIMIT + 1.5)`. Low, so a
/// counter keeps following a context that changes or that shares its slot (ADR 0031).
const LIMIT: u32 = 12;
/// A counter: the probability of a one in its 22 high bits, the use count in its 10 low bits.
/// A new counter says one half and was never used.
pub const NEW: u32 = 1 << 31;
/// The bits of the probability in a counter.
const P_BITS: u32 = 22;
/// The bits of the use count in a counter.
const COUNT_BITS: u32 = 10;
/// Odd numbers with mixed bits, for hashing (the first from the golden ratio).
const HASH: u64 = 0x9e37_79b9_7f4a_7c15;
const HASH_SLOT: u32 = 0x85eb_ca6b;
/// The input of the mixer that is always there, so it can learn a bias.
const BIAS: i32 = 256;
/// The states of the match model the mixer tells apart.
const MATCH_STATES: usize = 3;
/// The points of `squash` at -2048, -1920, … 2048 (steps of 128, 256 is a factor of e), each
/// `4096 / (1 + e^(-x / 256))` rounded; `squash` is linear between them.
const SQUASH: [i32; 33] = [
    1, 2, 4, 6, 10, 17, 27, 45, 74, 120, 194, 311, 488, 747, 1102, 1546, 2048, 2550, 2994, 3349,
    3608, 3785, 3902, 3976, 4022, 4051, 4069, 4079, 4086, 4090, 4092, 4094, 4095,
];
/// The largest value in the logistic domain.
const DOMAIN: i32 = 2047;

/// `stretch` of every probability, the inverse of [`squash`].
static STRETCH: LazyLock<Vec<i32>> = LazyLock::new(|| {
    let mut table = Vec::with_capacity(1 << PRECISION);
    let mut x = -DOMAIN;
    for p in 0..1 << PRECISION {
        while x < DOMAIN && squash(x) < p {
            x = x.wrapping_add(1);
        }
        table.push(x);
    }
    table
});

/// How far a counter moves with each use count: `65536 / (n + 1.5)`.
static RATES: LazyLock<Vec<i64>> = LazyLock::new(|| {
    (0..=i64::from(LIMIT))
        .map(|n| {
            131_072_i64
                .checked_div(n.wrapping_mul(2).wrapping_add(3))
                .unwrap_or_default()
        })
        .collect()
});

/// The probability of a one for `x` in the logistic domain, in 4096ths.
pub fn squash(x: i32) -> i32 {
    let x = x.clamp(-DOMAIN, DOMAIN).wrapping_add(2048);
    let at = usize::try_from(x.wrapping_shr(7)).unwrap_or_default();
    let weight = x & 127;
    let low = SQUASH.get(at).copied().unwrap_or_default();
    let high = SQUASH.get(at.wrapping_add(1)).copied().unwrap_or_default();
    low.wrapping_mul(128_i32.wrapping_sub(weight))
        .wrapping_add(high.wrapping_mul(weight))
        .wrapping_add(64)
        .wrapping_shr(7)
}

/// `p` (in 4096ths) in the logistic domain.
pub fn stretch(p: u32) -> i32 {
    let at = usize::try_from(p).unwrap_or_default();
    STRETCH.get(at).copied().unwrap_or_default()
}

/// The probability of a one that `counter` holds, in 4096ths.
pub fn probability(counter: u32) -> u32 {
    counter.wrapping_shr(P_BITS.wrapping_add(COUNT_BITS).wrapping_sub(PRECISION))
}

/// `counter` after coding `bit`.
pub fn adapt(counter: u32, bit: bool) -> u32 {
    let count = counter & ((1 << COUNT_BITS) - 1);
    let p = i64::from(counter.wrapping_shr(COUNT_BITS));
    let target: i64 = if bit { (1 << P_BITS) - 1 } else { 0 };
    let rate = RATES
        .get(usize::try_from(count).unwrap_or_default())
        .copied()
        .unwrap_or_default();
    let p = p.wrapping_add(target.wrapping_sub(p).wrapping_mul(rate).wrapping_shr(16));
    let p = u32::try_from(p).unwrap_or_default();
    p.wrapping_shl(COUNT_BITS) | count.wrapping_add(1).min(LIMIT)
}

/// `value` hashed into 32 bits.
fn hash(value: u64) -> u32 {
    let mixed = value.wrapping_add(1).wrapping_mul(HASH);
    u32::try_from(mixed.wrapping_shr(32)).unwrap_or_default()
}

/// The contexts of a kind of stream; only the orders when `structure` is off.
fn contexts(kind: Kind, structure: bool) -> &'static [Context] {
    if !structure {
        return &PLAIN;
    }
    match kind {
        Kind::Skeleton => &SKELETON,
        Kind::Values => &VALUES,
        Kind::Store => &TEXT,
        Kind::Codes => &CODES,
        Kind::Fallback | Kind::Tar | Kind::Index | Kind::LineNumbers => &PLAIN,
    }
}

/// One context: its table, its hash at the current byte and the slot of the next bit.
#[derive(Debug)]
struct Table {
    context: Context,
    counters: Vec<u32>,
    /// 32 minus log 2 of the slots: the hash shifted right by it is a slot.
    shift: u32,
    hash: u32,
    slot: usize,
}

/// What the model knows of the bytes so far, to compute the contexts.
#[derive(Debug, Default)]
struct State {
    /// Every byte so far.
    bytes: Vec<u8>,
    /// The last eight bytes, the last one lowest.
    last: u64,
    /// The hash of the current word, 0 between words.
    word: u32,
    /// The hash of the word before.
    last_word: u32,
    /// Where the current record starts in `bytes`.
    record: usize,
    /// Where the record before starts.
    above: usize,
    /// The hash of the field path of the stream.
    path: u32,
}

impl State {
    /// Learns `byte`.
    fn push(&mut self, byte: u8) {
        self.bytes.push(byte);
        self.last = self.last.wrapping_shl(8) | u64::from(byte);
        if byte.is_ascii_alphanumeric() {
            self.word = hash(u64::from(self.word).wrapping_shl(8) | u64::from(byte));
        } else if self.word != 0 {
            self.last_word = self.word;
            self.word = 0;
        }
        if byte == b'\n' {
            self.above = self.record;
            self.record = self.bytes.len();
        }
    }

    /// The hash of `context` at the current byte.
    fn hash(&self, context: Context) -> u32 {
        let column = self.bytes.len().saturating_sub(self.record);
        let above = self
            .bytes
            .get(self.above.saturating_add(column))
            .filter(|_| self.above.saturating_add(column) < self.record)
            .copied()
            .map_or(0, u64::from);
        let column = u64::try_from(column.min(255)).unwrap_or_default();
        let path = u64::from(self.path);
        let value = match context {
            Order(bytes) => {
                let mask = 1_u64.checked_shl(bytes.wrapping_mul(8)).unwrap_or_default();
                self.last & mask.wrapping_sub(1)
            }
            Word => u64::from(self.word).wrapping_shl(8) | (self.last & 0xff),
            Words => u64::from(self.word).wrapping_shl(32) | u64::from(self.last_word),
            Above => above.wrapping_shl(8) | (self.last & 0xff),
            Column => above.wrapping_shl(8) | column,
            Path => path.wrapping_shl(16) | (self.last & 0xffff),
            PathColumn => path.wrapping_shl(8) | column,
        };
        hash(value)
    }
}

/// Predicts the bits of the streams of one kind, one after the other.
#[derive(Debug)]
pub struct Model {
    tables: Vec<Table>,
    matcher: Matcher,
    mixer: Mixer,
    /// The second stage: one map by the bits of the byte so far, one by the last byte too.
    apms: [Apm; 2],
    state: State,
    /// The bits of the current byte so far, after a leading one.
    partial: u32,
    /// Where a slot outside its table would go; there is none.
    spare: u32,
}

impl Model {
    /// A model for `len` bytes of streams of `kind`: its tables have about four slots per
    /// byte, at most as many as `settings` allow.
    pub fn new(kind: Kind, len: usize, settings: Settings) -> Self {
        let bits = len
            .checked_next_power_of_two()
            .map_or(u32::MAX, |slots| slots.trailing_zeros().wrapping_add(2))
            .clamp(MIN_BITS, settings.max_bits.max(MIN_BITS));
        let tables: Vec<Table> = contexts(kind, settings.structure)
            .iter()
            .map(|&context| {
                let small = matches!(context, Order(0 | 1));
                let bits = if small { bits.min(SMALL_BITS) } else { bits };
                Table {
                    context,
                    counters: vec![NEW; 1_usize.wrapping_shl(bits)],
                    shift: 32_u32.wrapping_sub(bits),
                    hash: 0,
                    slot: 0,
                }
            })
            .collect();
        let inputs = tables.len().saturating_add(2);
        let mut model = Self {
            tables,
            matcher: Matcher::new(bits.saturating_sub(2).max(MIN_BITS)),
            mixer: Mixer::new(inputs, MATCH_STATES.saturating_mul(256)),
            apms: [Apm::new(256), Apm::new(1 << 16)],
            state: State::default(),
            partial: 1,
            spare: NEW,
        };
        model.rehash();
        model
    }

    /// Starts the next stream, of the field path in `name`: a new record and a new word.
    pub fn start(&mut self, name: &[u8]) {
        let state = &mut self.state;
        state.path = name.iter().fold(0, |path, &byte| {
            hash(u64::from(path).wrapping_shl(8) | u64::from(byte))
        });
        state.record = state.bytes.len();
        state.above = state.record;
        state.word = 0;
        state.last_word = 0;
        self.rehash();
    }

    /// The chance that the next bit is a one, in 4096ths, between 1 and [`MAX`].
    pub fn predict(&mut self) -> u32 {
        let partial = self.partial;
        for table in &mut self.tables {
            let hash = (table.hash ^ partial).wrapping_mul(HASH_SLOT);
            table.slot = usize::try_from(hash.wrapping_shr(table.shift)).unwrap_or_default();
            let counter = table.counters.get(table.slot).copied().unwrap_or(NEW);
            self.mixer.add(stretch(probability(counter)));
        }
        self.mixer.add(self.matcher.predict(partial));
        self.mixer.add(BIAS);
        let partial = usize::try_from(partial).unwrap_or_default();
        let set = self.matcher.state().wrapping_mul(256).wrapping_add(partial);
        let p = self.mixer.mix(set);
        let last = usize::try_from(self.state.last & 0xff).unwrap_or_default();
        let [first, second] = &mut self.apms;
        let refined = first.refine(p, partial);
        let both = second.refine(p, last.wrapping_shl(8) | partial);
        let p = p.wrapping_add(refined).wrapping_add(both.wrapping_mul(2));
        p.wrapping_add(2).wrapping_shr(2).clamp(1, MAX)
    }

    /// Learns `bit`, the bit [`Self::predict`] predicted.
    pub fn update(&mut self, bit: bool) {
        for table in &mut self.tables {
            let counter = table
                .counters
                .get_mut(table.slot)
                .unwrap_or(&mut self.spare);
            *counter = adapt(*counter, bit);
        }
        self.matcher.update(bit);
        self.mixer.update(bit);
        for apm in &mut self.apms {
            apm.update(bit);
        }
        self.partial = self.partial.wrapping_shl(1) | u32::from(bit);
        if self.partial > 0xff {
            let byte = u8::try_from(self.partial & 0xff).unwrap_or_default();
            self.partial = 1;
            self.state.push(byte);
            let hash = matcher::hash(self.state.last);
            self.matcher.byte(&self.state.bytes, hash);
            self.rehash();
        }
    }

    /// Computes the hash of every context at the current byte.
    fn rehash(&mut self) {
        for table in &mut self.tables {
            table.hash = self.state.hash(table.context);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squash_and_stretch_are_inverse() {
        assert_eq!(squash(0), 2048);
        assert_eq!(squash(-5000), 1);
        assert_eq!(squash(5000), 4095);
        assert_eq!(squash(64), squash(-64).wrapping_neg().wrapping_add(4096));
        assert_eq!(stretch(2048), 0);
        assert_eq!(stretch(0), -DOMAIN);
        for p in [1, 100, 1000, 2047, 3000, 4000, 4095] {
            let back = squash(stretch(p));
            assert!(back >= i32::try_from(p).unwrap(), "{p} {back}");
        }
        assert!(STRETCH.windows(2).all(|pair| pair[0] <= pair[1]));
    }

    #[test]
    fn a_counter_learns_fast_and_keeps_following() {
        let mut counter = NEW;
        counter = adapt(counter, true);
        // Two thirds of the way from one half to a one.
        assert_eq!(counter >> COUNT_BITS, 3_495_231);
        assert_eq!(counter & 1023, 1);
        for _ in 0..1000 {
            counter = adapt(counter, false);
        }
        assert_eq!(probability(counter), 0);
        assert_eq!(counter & 1023, LIMIT);
        for _ in 0..1000 {
            counter = adapt(counter, true);
        }
        assert!(probability(counter) > 4000);
    }

    #[test]
    fn tables_grow_with_the_input() {
        let slots = |kind, len| -> Vec<usize> {
            Model::new(kind, len, super::super::FULL)
                .tables
                .iter()
                .map(|table| table.counters.len())
                .collect()
        };
        assert_eq!(slots(Kind::Tar, 0), [1 << 12; 6]);
        assert_eq!(
            slots(Kind::Tar, 100_000),
            [1 << 16, 1 << 16, 1 << 19, 1 << 19, 1 << 19, 1 << 19]
        );
        assert_eq!(slots(Kind::Codes, usize::MAX).last(), Some(&(1 << 22)));
        let small = Model::new(Kind::Codes, usize::MAX, super::super::SMALL);
        assert_eq!(
            small.tables.last().map(|table| table.counters.len()),
            Some(1 << 18)
        );
    }

    #[test]
    fn every_kind_has_its_contexts() {
        let kinds = [
            Kind::Skeleton,
            Kind::Values,
            Kind::Store,
            Kind::Codes,
            Kind::Fallback,
            Kind::Tar,
            Kind::Index,
        ];
        let counts = kinds.map(|kind| contexts(kind, true).len());
        assert_eq!(counts, [8, 10, 8, 7, 6, 6, 6]);
        let orders = kinds.map(|kind| contexts(kind, false).len());
        assert_eq!(orders, [6; 7]);
    }

    #[test]
    fn the_contexts_see_words_records_and_paths() {
        let mut state = State::default();
        for &byte in b"ab cd\nxy" {
            state.push(byte);
        }
        assert_eq!((state.record, state.above), (6, 0));
        assert_ne!(state.word, 0);
        assert_ne!(state.last_word, 0);
        // The next byte is under the space.
        let column = state.hash(Column);
        let mut other = State::default();
        for &byte in b"zb cd\nqy" {
            other.push(byte);
        }
        assert_eq!(other.hash(Column), column);
        assert_ne!(other.hash(Word), state.hash(Word));
        assert_eq!(other.hash(Order(1)), state.hash(Order(1)));
        assert_ne!(other.hash(Order(2)), state.hash(Order(2)));
    }

    #[test]
    fn the_contexts_see_paths_and_the_end_of_the_record_before() {
        let mut state = State::default();
        let mut other = State::default();
        for &byte in b"ab cd\nxy" {
            state.push(byte);
            other.push(byte);
        }
        other.path = 7;
        assert_ne!(other.hash(Path), state.hash(Path));
        assert_ne!(other.hash(PathColumn), state.hash(PathColumn));
        assert_eq!(other.hash(Order(0)), state.hash(Order(0)));
        assert_eq!(other.hash(Order(8)), hash(other.last));
        // Past the end of the record before, nothing is above.
        for &byte in b"zzzz" {
            state.push(byte);
        }
        assert_eq!(state.hash(Above), hash(u64::from(b'z')));
    }

    #[test]
    fn a_repeated_byte_becomes_certain() {
        let mut model = Model::new(Kind::Values, 1000, super::super::FULL);
        model.start(b"vpath");
        let mut last = 0;
        for _ in 0..200 {
            for bit in [false, true, true, false, false, false, false, true] {
                let p = model.predict();
                assert!((1..=MAX).contains(&p));
                last = if bit { p } else { 4096_u32.wrapping_sub(p) };
                model.update(bit);
            }
        }
        assert!(last > 4000, "{last}");
    }
}
