//! The first context model of prototype B (ADR 0031): predicts each bit of a byte from the bytes
//! before it, in contexts of order 1 to 4 (the last one to four bytes), and mixes the four
//! predictions into one. Only integer arithmetic, so packing and unpacking compute the same
//! numbers on every machine. Pure.
//!
//! Each order has a hash table of adaptive counters. The slot of a bit is the hash of the
//! context and the bits of the byte read so far; two contexts can share a slot, which costs
//! only some prediction. A counter holds a probability and how often it was used: it moves
//! towards each bit by `1 / (n + 1.5)` of the distance, so a new context learns fast, and by at
//! least `1 / (LIMIT + 1.5)`, so it keeps following the data.
//!
//! The mixer adds the predictions in the logistic domain (`stretch(p) = ln(p / (1 - p))`) with
//! fixed weights, higher orders weighing more, and turns the sum back into a probability
//! (`squash`). A context never seen predicts one half, which stretches to 0 and leaves the sum
//! alone. Learned weights are the next step of prototype B.

use std::sync::LazyLock;

use super::coder::{MAX, PRECISION};

/// The orders of the contexts: the last 1, 2, 3 and 4 bytes.
const ORDERS: usize = 4;
/// The bytes each order keeps of the last four.
const MASKS: [u32; ORDERS] = [0xff, 0xffff, 0x00ff_ffff, 0xffff_ffff];
/// The weight of each order in the mixer, in 256ths.
const WEIGHTS: [i32; ORDERS] = [64, 80, 96, 112];
/// The smallest table, log 2 of its slots: a table grows with the input.
const MIN_BITS: u32 = 12;
/// The largest table of each order, log 2 of its slots. Order 1 has at most 255 × 256
/// contexts: a larger table holds nothing more.
const MAX_BITS: [u32; ORDERS] = [16, 22, 22, 22];
/// The highest use count of a counter: from there it moves by `1 / (LIMIT + 1.5)`. Low, so a
/// counter keeps following a context that changes or that shares its slot (12 packs the
/// subset smaller than 30, 60 or 255; ADR 0031).
const LIMIT: u32 = 12;
/// A counter: the probability of a one in its 22 high bits, the use count in its 10 low bits.
/// A new counter says one half and was never used.
const NEW: u32 = 1 << 31;
/// The bits of the probability in a counter.
const P_BITS: u32 = 22;
/// The bits of the use count in a counter.
const COUNT_BITS: u32 = 10;
/// Two odd numbers with mixed bits, for hashing (the first from the golden ratio).
const HASH: u32 = 0x9e37_79b1;
const HASH_SLOT: u32 = 0x85eb_ca6b;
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
fn squash(x: i32) -> i32 {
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
fn stretch(p: u32) -> i32 {
    let at = usize::try_from(p).unwrap_or_default();
    STRETCH.get(at).copied().unwrap_or_default()
}

/// `counter` after coding `bit`.
fn adapt(counter: u32, bit: bool) -> u32 {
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

/// One order: its table, the hash of its context and the slot of the next bit.
#[derive(Debug)]
struct Order {
    table: Vec<u32>,
    /// 32 minus log 2 of the slots: the hash shifted right by it is a slot.
    shift: u32,
    context: u32,
    slot: usize,
}

/// Predicts the bits of a stream, one after the other.
#[derive(Debug)]
pub struct Model {
    orders: Vec<Order>,
    /// The last four bytes, the last one lowest.
    history: u32,
    /// The bits of the current byte so far, after a leading one.
    partial: u32,
    /// Where a slot outside its table would go; there is none.
    spare: u32,
}

impl Model {
    /// A model for a stream of `len` bytes: its tables have about four slots per byte.
    pub fn new(len: usize) -> Self {
        let bits = len
            .checked_next_power_of_two()
            .map_or(u32::MAX, |slots| slots.trailing_zeros().wrapping_add(2))
            .max(MIN_BITS);
        let orders = MAX_BITS
            .iter()
            .map(|&max| {
                let bits = bits.min(max);
                Order {
                    table: vec![NEW; 1 << bits],
                    shift: 32_u32.wrapping_sub(bits),
                    context: 0,
                    slot: 0,
                }
            })
            .collect();
        Self {
            orders,
            history: 0,
            partial: 1,
            spare: NEW,
        }
    }

    /// The chance that the next bit is a one, in 4096ths, between 1 and [`MAX`].
    pub fn predict(&mut self) -> u32 {
        let partial = self.partial;
        let mut sum = 0_i32;
        for (order, weight) in self.orders.iter_mut().zip(WEIGHTS) {
            let hash = (order.context ^ partial).wrapping_mul(HASH_SLOT);
            order.slot = usize::try_from(hash.wrapping_shr(order.shift)).unwrap_or_default();
            let counter = order.table.get(order.slot).copied().unwrap_or(NEW);
            let p = counter.wrapping_shr(P_BITS.wrapping_add(COUNT_BITS).wrapping_sub(PRECISION));
            sum = sum.wrapping_add(weight.wrapping_mul(stretch(p)));
        }
        let p = squash(sum.wrapping_shr(8)).clamp(1, i32::try_from(MAX).unwrap_or_default());
        u32::try_from(p).unwrap_or(1)
    }

    /// Learns `bit`, the bit [`Self::predict`] predicted.
    pub fn update(&mut self, bit: bool) {
        for order in &mut self.orders {
            let counter = order.table.get_mut(order.slot).unwrap_or(&mut self.spare);
            *counter = adapt(*counter, bit);
        }
        self.partial = self.partial.wrapping_shl(1) | u32::from(bit);
        if self.partial > 0xff {
            self.history = self.history.wrapping_shl(8) | (self.partial & 0xff);
            self.partial = 1;
            for (order, mask) in self.orders.iter_mut().zip(MASKS) {
                order.context = (self.history & mask).wrapping_add(1).wrapping_mul(HASH);
            }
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
        assert_eq!(counter >> 20, 0);
        assert_eq!(counter & 1023, LIMIT);
        for _ in 0..1000 {
            counter = adapt(counter, true);
        }
        assert!(counter >> 20 > 4000);
    }

    #[test]
    fn tables_grow_with_the_input() {
        let slots = |len| -> Vec<usize> {
            Model::new(len)
                .orders
                .iter()
                .map(|order| order.table.len())
                .collect()
        };
        assert_eq!(slots(0), [1 << 12; 4]);
        assert_eq!(slots(100_000), [1 << 16, 1 << 19, 1 << 19, 1 << 19]);
        assert_eq!(slots(usize::MAX), [1 << 16, 1 << 22, 1 << 22, 1 << 22]);
    }

    #[test]
    fn a_repeated_byte_becomes_certain() {
        let mut model = Model::new(1000);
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
