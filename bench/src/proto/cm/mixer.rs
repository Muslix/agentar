//! The learning mixer of prototype B and its second stage (ADR 0032). Only integer arithmetic,
//! so packing and unpacking compute the same numbers on every machine. Pure.
//!
//! The [`Mixer`] adds its inputs, predictions in the logistic domain, each times a weight of a
//! set the caller selects by a small context, and turns the sum into a probability. After each
//! bit it moves every weight of that set against the error of its prediction, in the direction
//! of the input: online gradient descent on the coding cost, so the inputs that predicted well
//! in a context weigh more there.
//!
//! The [`Apm`] (adaptive probability map, also called SSE) refines a probability in a context:
//! per context it keeps 33 probabilities at the points -2048, -1920, … 2048 of the logistic
//! domain, interpolates between the two around the input and moves the nearer one towards each
//! bit.

use super::coder::MAX;
use super::model::{squash, stretch};

/// The weight of every input at the start, in 65536ths.
const START: i32 = 1 << 14;
/// The largest weight, in 65536ths, so a sum of weighted inputs always fits.
const LIMIT: i32 = 1 << 22;
/// How fast the weights learn: a weight moves by the input times the error, shifted right by
/// this.
const RATE: u32 = 10;
/// How fast a point of an [`Apm`] moves: by `1 / 2^APM_RATE` of the distance to the bit.
const APM_RATE: u32 = 7;
/// The points of an [`Apm`] per context.
const POINTS: usize = 33;

/// Mixes the predictions of the inputs with weights it learns.
#[derive(Debug)]
pub struct Mixer {
    /// The weights, `inputs` per set.
    weights: Vec<i32>,
    /// The inputs of the current bit, as many as each set has weights.
    inputs: Vec<i32>,
    /// Where the weights of the selected set start.
    set: usize,
    /// The last mixed probability, in 4096ths.
    p: i32,
}

impl Mixer {
    /// A mixer of `inputs` inputs with `sets` sets of weights.
    pub fn new(inputs: usize, sets: usize) -> Self {
        Self {
            weights: vec![START; inputs.saturating_mul(sets)],
            inputs: Vec::with_capacity(inputs),
            set: 0,
            p: 2048,
        }
    }

    /// Adds `input`, a prediction in the logistic domain, for the next mix.
    pub fn add(&mut self, input: i32) {
        self.inputs.push(input);
    }

    /// The chance that the next bit is a one, in 4096ths between 1 and [`MAX`], mixed with
    /// the weights of set `set`.
    pub fn mix(&mut self, set: usize) -> u32 {
        self.set = set.saturating_mul(self.inputs.len());
        let sum: i64 = self
            .inputs
            .iter()
            .zip(self.selected())
            .map(|(&input, &weight)| i64::from(input).wrapping_mul(i64::from(weight)))
            .fold(0, i64::wrapping_add);
        let x = i32::try_from(sum.wrapping_shr(16).clamp(-2047, 2047)).unwrap_or_default();
        self.p = squash(x);
        u32::try_from(self.p).unwrap_or(1).clamp(1, MAX)
    }

    /// Learns `bit`, the bit [`Self::mix`] predicted, and forgets the inputs.
    pub fn update(&mut self, bit: bool) {
        let error = (i32::from(bit).wrapping_shl(12)).wrapping_sub(self.p);
        let set = self.set;
        let len = self.inputs.len();
        let weights = self
            .weights
            .get_mut(set..set.saturating_add(len))
            .unwrap_or_default();
        for (weight, &input) in weights.iter_mut().zip(&self.inputs) {
            let step = input.wrapping_mul(error).wrapping_shr(RATE);
            *weight = weight.wrapping_add(step).clamp(-LIMIT, LIMIT);
        }
        self.inputs.clear();
    }

    /// The weights of the selected set; none when the set is outside the table.
    fn selected(&self) -> &[i32] {
        let len = self.inputs.len();
        self.weights
            .get(self.set..self.set.saturating_add(len))
            .unwrap_or_default()
    }
}

/// Refines a probability in a context.
#[derive(Debug)]
pub struct Apm {
    /// [`POINTS`] probabilities per context, in 65536ths.
    table: Vec<i32>,
    /// The point the last refinement was nearest to.
    nearest: usize,
}

impl Apm {
    /// A map for `contexts` contexts that at first gives back what it gets.
    pub fn new(contexts: usize) -> Self {
        let row: Vec<i32> = (0..POINTS)
            .map(|point| {
                let x = i32::try_from(point).unwrap_or_default().wrapping_sub(16);
                squash(x.wrapping_mul(128)).wrapping_mul(16)
            })
            .collect();
        Self {
            table: row.repeat(contexts),
            nearest: 0,
        }
    }

    /// `p` (in 4096ths) refined in `context`, between 1 and [`MAX`].
    pub fn refine(&mut self, p: u32, context: usize) -> u32 {
        let x = stretch(p).wrapping_add(2048);
        let below = usize::try_from(x.wrapping_shr(7)).unwrap_or_default();
        let weight = x & 127;
        let at = context.saturating_mul(POINTS).saturating_add(below);
        let low = self.table.get(at).copied().unwrap_or_default();
        let high = self
            .table
            .get(at.saturating_add(1))
            .copied()
            .unwrap_or_default();
        self.nearest = at.saturating_add(usize::from(weight >= 64));
        let p = low
            .wrapping_mul(128_i32.wrapping_sub(weight))
            .wrapping_add(high.wrapping_mul(weight))
            .wrapping_shr(11);
        u32::try_from(p).unwrap_or(1).clamp(1, MAX)
    }

    /// Learns `bit`, the bit after the last [`Self::refine`].
    pub fn update(&mut self, bit: bool) {
        let target: i32 = if bit { 65535 } else { 0 };
        if let Some(point) = self.table.get_mut(self.nearest) {
            *point = point.wrapping_add(target.wrapping_sub(*point).wrapping_shr(APM_RATE));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mixer_learns_to_trust_the_input_that_is_right() {
        // The first input always says the right bit, the second the wrong one.
        let mut mixer = Mixer::new(2, 1);
        let mut cost = 0.0;
        for n in 0..4000 {
            let bit = n % 3 == 0;
            let right = if bit { 500 } else { -500 };
            mixer.add(right);
            mixer.add(right.wrapping_neg());
            let p = f64::from(mixer.mix(0)) / 4096.0;
            cost -= if bit { p } else { 1.0 - p }.log2();
            mixer.update(bit);
        }
        assert!(cost < 200.0, "{cost}");
        assert!(mixer.weights[0] > mixer.weights[1], "{:?}", mixer.weights);
    }

    #[test]
    fn a_set_outside_the_table_mixes_nothing() {
        let mut mixer = Mixer::new(1, 1);
        mixer.add(1000);
        assert_eq!(mixer.mix(5), 2048);
        mixer.update(true);
        assert_eq!(mixer.weights, [START]);
    }

    #[test]
    fn a_new_map_gives_back_what_it_gets() {
        let mut apm = Apm::new(2);
        for p in [1, 100, 2048, 3000, 4095] {
            let back = apm.refine(p, 1);
            assert!(back.abs_diff(p) <= p / 16 + 2, "{p} {back}");
        }
    }

    #[test]
    fn a_map_learns_what_a_context_means() {
        let mut apm = Apm::new(2);
        for _ in 0..500 {
            apm.refine(2048, 0);
            apm.update(true);
        }
        assert!(apm.refine(2048, 0) > 3900);
        assert_eq!(apm.refine(2048, 1), 2048);
        apm.refine(2048, 9);
        apm.update(false);
        assert_eq!(apm.refine(2048, 1), 2048);
    }
}
