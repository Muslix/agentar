//! A binary arithmetic coder on 32-bit integers (ADR 0031). The interval `low..=high` starts as
//! every 32-bit number; each bit takes the part of it its probability gives it, the one below
//! the split for a one and the one above for a zero. When `low` and `high` agree in their top
//! byte, that byte is settled: it goes out and both shift left by a byte. Only integer
//! arithmetic, so every machine splits the same way. Pure.
//!
//! The coder ends with the top byte of `low`. The decoder reads four bytes ahead and takes
//! `0xff` for every byte after the end: the number it then reads lies inside the last interval.

/// The precision of a probability: the chance of a one is `p / 4096`.
pub const PRECISION: u32 = 12;
/// The highest probability: `4096 - 1`, so both bits always keep a part of the interval.
pub const MAX: u32 = (1 << PRECISION) - 1;

/// Codes bits into bytes.
#[derive(Debug)]
pub struct Encoder {
    low: u32,
    high: u32,
    out: Vec<u8>,
}

impl Default for Encoder {
    fn default() -> Self {
        Self {
            low: 0,
            high: u32::MAX,
            out: Vec::new(),
        }
    }
}

impl Encoder {
    /// Codes `bit`, a one with the chance `p / 4096`, `p` between 1 and [`MAX`].
    pub fn code(&mut self, bit: bool, p: u32) {
        let mid = split(self.low, self.high, p);
        if bit {
            self.high = mid;
        } else {
            self.low = mid.wrapping_add(1);
        }
        while settled(self.low, self.high) {
            self.out.push(top(self.high));
            self.low = self.low.wrapping_shl(8);
            self.high = self.high.wrapping_shl(8) | 0xff;
        }
    }

    /// The coded bytes, ended with the top byte of `low`.
    pub fn finish(mut self) -> Vec<u8> {
        self.out.push(top(self.low));
        self.out
    }
}

/// Reads back the bits an [`Encoder`] coded, given the same probabilities.
#[derive(Debug)]
pub struct Decoder<'a> {
    low: u32,
    high: u32,
    /// The next 32 bits of the coded bytes.
    x: u32,
    rest: &'a [u8],
}

impl<'a> Decoder<'a> {
    /// Starts reading `packed`.
    pub fn new(packed: &'a [u8]) -> Self {
        let mut decoder = Self {
            low: 0,
            high: u32::MAX,
            x: 0,
            rest: packed,
        };
        for _ in 0..4 {
            decoder.x = decoder.x.wrapping_shl(8) | decoder.next_byte();
        }
        decoder
    }

    /// The next bit, a one with the chance `p / 4096` as it was coded.
    pub fn decode(&mut self, p: u32) -> bool {
        let mid = split(self.low, self.high, p);
        let bit = self.x <= mid;
        if bit {
            self.high = mid;
        } else {
            self.low = mid.wrapping_add(1);
        }
        while settled(self.low, self.high) {
            self.low = self.low.wrapping_shl(8);
            self.high = self.high.wrapping_shl(8) | 0xff;
            self.x = self.x.wrapping_shl(8) | self.next_byte();
        }
        bit
    }

    /// The next coded byte, `0xff` after the end.
    fn next_byte(&mut self) -> u32 {
        let (&byte, rest) = self.rest.split_first().unwrap_or((&0xff, &[]));
        self.rest = rest;
        u32::from(byte)
    }
}

/// The split of `low..=high` for a one with the chance `p / 4096`: the highest number of the
/// part for a one. Below `high` for every `p` up to [`MAX`], so a zero keeps a part too.
fn split(low: u32, high: u32, p: u32) -> u32 {
    let range = u64::from(high.wrapping_sub(low));
    let part = range.wrapping_mul(u64::from(p)).wrapping_shr(PRECISION);
    low.wrapping_add(u32::try_from(part).unwrap_or_default())
}

/// Whether the top byte of the interval is settled.
fn settled(low: u32, high: u32) -> bool {
    (low ^ high).wrapping_shr(24) == 0
}

/// The top byte of `value`.
fn top(value: u32) -> u8 {
    value.to_be_bytes()[0]
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// `bits` coded with their probabilities, and read back.
    fn round_trip(bits: &[(bool, u32)]) -> Vec<u8> {
        let mut encoder = Encoder::default();
        for &(bit, p) in bits {
            encoder.code(bit, p);
        }
        let packed = encoder.finish();
        let mut decoder = Decoder::new(&packed);
        for &(bit, p) in bits {
            assert_eq!(decoder.decode(p), bit);
        }
        packed
    }

    #[test]
    fn nothing_is_one_byte() {
        assert_eq!(round_trip(&[]), [0]);
    }

    #[test]
    fn the_extreme_probabilities_keep_both_bits() {
        let bits: Vec<(bool, u32)> = (0..2000)
            .map(|n| (n % 7 == 0, if n % 2 == 0 { 1 } else { MAX }))
            .collect();
        round_trip(&bits);
    }

    #[test]
    fn a_well_predicted_bit_costs_little() {
        let bits = vec![(true, MAX); 80_000];
        // Each bit costs log2(4096 / 4095) bits: about 28 bits for all.
        assert!(round_trip(&bits).len() <= 6);
        let bits = vec![(false, 2048); 8000];
        assert_eq!(round_trip(&bits).len(), 1001);
    }

    #[test]
    fn the_split_stays_inside_the_interval() {
        assert_eq!(split(0, u32::MAX, MAX), 0xffef_ffff);
        assert_eq!(split(7, 8, MAX), 7);
        assert_eq!(split(5, 5, 1), 5);
    }

    proptest! {
        #[test]
        fn every_bit_comes_back(bits in prop::collection::vec((any::<bool>(), 1..=MAX), 0..3000)) {
            round_trip(&bits);
        }
    }
}
