//! Fixed-point numbers and the few functions a transformer needs, in integer arithmetic only.
//!
//! Integer operations give the same result on every CPU and with every compiler setting, so
//! packing and unpacking see the same probabilities. Floats from the model files are turned into
//! integers by their bits, never by float arithmetic.

/// One in Q30, the format of factors and of the results of [`Exp`].
pub const ONE: i64 = 1 << 30;
/// ln 2 in Q30.
const LN2: i64 = 744_261_118;
/// log2 e in Q30.
const LOG2E: i64 = 1_549_082_005;
/// π and 2π in Q30.
const PI: i64 = 3_373_259_426;
const TWO_PI: i64 = 6_746_518_852;
/// Steps of the table of 2^x on [0, 1] in [`Exp`].
const EXP_STEPS: u32 = 10;

/// `value` × 2^`by`, rounded to the nearest integer (halves away from zero) when `by` < 0.
pub fn shift(value: i128, by: i32) -> i128 {
    let amount = by.unsigned_abs();
    if by >= 0 {
        return value.checked_shl(amount).unwrap_or(0);
    }
    let magnitude = value.unsigned_abs();
    let whole = magnitude.checked_shr(amount).unwrap_or(0);
    let half = magnitude.checked_shr(amount.wrapping_sub(1)).unwrap_or(0) & 1;
    let rounded = i128::try_from(whole.wrapping_add(half)).unwrap_or(i128::MAX);
    if value < 0 {
        rounded.wrapping_neg()
    } else {
        rounded
    }
}

/// The same as [`shift`], saturated to `i64`.
pub fn shift64(value: i128, by: i32) -> i64 {
    let shifted = shift(value, by);
    i64::try_from(shifted).unwrap_or(if shifted < 0 { i64::MIN } else { i64::MAX })
}

/// A binary float given by its parts, as a fixed-point number with `frac` fraction bits:
/// (−1)^`negative` × `mantissa` × 2^`exponent`, rounded.
pub fn from_parts(negative: bool, mantissa: u64, exponent: i32, frac: i32) -> i64 {
    let value = shift64(i128::from(mantissa), exponent.wrapping_add(frac));
    if negative {
        value.wrapping_neg()
    } else {
        value
    }
}

/// A bfloat16 (its bits) in fixed point with `frac` fraction bits; zero and subnormals are 0.
pub fn from_bf16(bits: u16, frac: i32) -> i64 {
    let exponent = i32::from(bits.wrapping_shr(7) & 0xff);
    if exponent == 0 {
        return 0;
    }
    let mantissa = u64::from((bits & 0x7f) | 0x80);
    from_parts(
        bits.wrapping_shr(15) == 1,
        mantissa,
        exponent.wrapping_sub(134),
        frac,
    )
}

/// A float64 in fixed point with `frac` fraction bits; zero and subnormals are 0. Used for the
/// few settings in `config.json`, read as JSON numbers.
pub fn from_f64(value: f64, frac: i32) -> i64 {
    let bits = value.to_bits();
    let exponent = i32::try_from(bits.wrapping_shr(52) & 0x7ff).unwrap_or(0);
    if exponent == 0 {
        return 0;
    }
    let mantissa = (bits & ((1 << 52) - 1)) | (1 << 52);
    from_parts(
        bits.wrapping_shr(63) == 1,
        mantissa,
        exponent.wrapping_sub(1075),
        frac,
    )
}

/// The sums of the even and the odd terms of Σ ±`x`^n / n! in Q30, for |`x`| ≤ 4 (Q30), with
/// the sign of term n at `signs[n % 4]`: e^x from all 1, cos and sin from (1, 1, −1, −1).
fn series(x: i64, signs: [i64; 4]) -> [i64; 2] {
    let (mut even, mut odd) = (0_i128, 0_i128);
    let mut term = i128::from(ONE);
    for (n, &sign) in (1..=40_i128).zip(signs.iter().cycle()) {
        let signed = term.wrapping_mul(i128::from(sign));
        if n % 2 == 1 {
            even = even.wrapping_add(signed);
        } else {
            odd = odd.wrapping_add(signed);
        }
        let next = shift(term.wrapping_mul(i128::from(x)), -30);
        term = next.checked_div(n).unwrap_or(0);
    }
    [even, odd].map(|sum| i64::try_from(sum).unwrap_or(0))
}

/// cos and sin of `angle` (Q30, any size) in Q30.
pub fn cos_sin(angle: i64) -> (i64, i64) {
    let mut reduced = angle.rem_euclid(TWO_PI);
    if reduced > PI {
        reduced = reduced.wrapping_sub(TWO_PI);
    }
    let [cos, sin] = series(reduced, [1, 1, -1, -1]);
    (cos, sin)
}

/// ln of `value` (Q30, > 0) in Q30, by ln 2^k·m = k·ln 2 + 2·atanh((m − 1)/(m + 1)).
pub fn ln(value: i64) -> i64 {
    let bits = 63_i32.wrapping_sub(i32::try_from(value.leading_zeros()).unwrap_or(0));
    let k = bits.wrapping_sub(30);
    let m = shift64(i128::from(value), k.wrapping_neg());
    let z = shift(i128::from(m.wrapping_sub(ONE)), 30)
        .checked_div(i128::from(m.wrapping_add(ONE)))
        .unwrap_or(0);
    let z2 = shift(z.wrapping_mul(z), -30);
    let mut power = z;
    let mut sum = 0_i128;
    for n in (1..40_i128).step_by(2) {
        sum = sum.wrapping_add(power.checked_div(n).unwrap_or(0));
        power = shift(power.wrapping_mul(z2), -30);
    }
    i64::from(k)
        .wrapping_mul(LN2)
        .wrapping_add(i64::try_from(sum.wrapping_mul(2)).unwrap_or(0))
}

/// e^x for x ≤ 0 through a table of 2^x on [0, 1] with linear steps in between.
pub struct Exp {
    table: Vec<i64>,
}

impl Default for Exp {
    fn default() -> Self {
        let steps = 1_i64.wrapping_shl(EXP_STEPS);
        let table = (0..=steps)
            .map(|i| series(LN2.wrapping_mul(i).checked_div(steps).unwrap_or(0), [1; 4]))
            .map(|[even, odd]| even.wrapping_add(odd))
            .collect();
        Self { table }
    }
}

impl Exp {
    /// e^`x` for `x` ≤ 0 in Q24, as Q30; 0 when it is below 2^−30.
    pub fn eval(&self, x: i64) -> i64 {
        let y = shift64(i128::from(x).wrapping_mul(i128::from(LOG2E)), -30);
        let whole = y.wrapping_shr(24);
        let frac = y & ((1 << 24) - 1);
        let step = 24_u32.wrapping_sub(EXP_STEPS);
        let index = usize::try_from(frac.wrapping_shr(step)).unwrap_or(0);
        let low = self.table.get(index).copied().unwrap_or(0);
        let high = self.table.get(index.wrapping_add(1)).copied().unwrap_or(0);
        let rest = frac & 1_i64.wrapping_shl(step).wrapping_sub(1);
        let value = low.wrapping_add(shift64(
            i128::from(high.wrapping_sub(low)).wrapping_mul(i128::from(rest)),
            0_i32.wrapping_sub_unsigned(step),
        ));
        shift64(i128::from(value), i32::try_from(whole).unwrap_or(i32::MIN))
    }

    /// The `SiLU` x·σ(x) of `x` in Q24, as Q24.
    pub fn silu(&self, x: i64) -> i64 {
        let e = self.eval(x.saturating_abs().wrapping_neg());
        let numerator = if x >= 0 { ONE } else { e };
        let sigmoid = shift(i128::from(numerator), 30)
            .checked_div(i128::from(ONE.wrapping_add(e)))
            .unwrap_or(0);
        shift64(i128::from(x).wrapping_mul(sigmoid), -30)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: i64, expected: f64, frac: i32, tolerance: f64) {
        let high = f64::from(i32::try_from(actual.wrapping_shr(20)).unwrap());
        let low = f64::from(u32::try_from(actual & 0xf_ffff).unwrap());
        let value = (high * 1_048_576.0 + low) / 2_f64.powi(frac);
        assert!(
            (value - expected).abs() <= tolerance,
            "{value} != {expected}"
        );
    }

    #[test]
    fn shift_rounds_halves_away_from_zero_and_saturates() {
        assert_eq!(shift(5, -1), 3);
        assert_eq!(shift(-5, -1), -3);
        assert_eq!(shift(4, -1), 2);
        assert_eq!(shift(3, 2), 12);
        assert_eq!(shift(1, 200), 0);
        assert_eq!(shift(1, -200), 0);
        assert_eq!(shift(i128::MAX, -127), 1);
        assert_eq!(shift(i128::MAX, -1), 1 << 126);
        assert_eq!(shift64(1 << 80, 0), i64::MAX);
        assert_eq!(shift64(-(1 << 80), 0), i64::MIN);
    }

    #[test]
    fn floats_become_fixed_point_by_their_bits() {
        assert_eq!(from_bf16(0x3f80, 16), 1 << 16);
        assert_eq!(from_bf16(0xbfc0, 16), -(3 << 15));
        assert_eq!(from_bf16(0x0001, 16), 0);
        assert_eq!(from_f64(1e-5, 48), 2_814_749_767);
        assert_eq!(from_f64(-100_000.0, 30), -100_000 << 30);
        assert_eq!(from_f64(0.0, 30), 0);
    }

    #[test]
    fn functions_match_their_float_values() {
        let exp = Exp::default();
        for x in [0.0, -0.3, -1.0, -5.5, -20.0] {
            close(exp.eval(from_f64(x, 24)), x.exp(), 30, 3e-7);
        }
        assert_eq!(exp.eval(-(40 << 24)), 0);
        for x in [0.0, 1.0, -2.0, 7.5] {
            close(exp.silu(from_f64(x, 24)), x / (1.0 + (-x).exp()), 24, 1e-6);
        }
        for x in [0.0, 1.0, 3.0, -2.0, 1000.0] {
            let (cos, sin) = cos_sin(from_f64(x, 30));
            close(cos, x.cos(), 30, 1e-7);
            close(sin, x.sin(), 30, 1e-7);
        }
        for x in [1.0, 2.0, 0.25, 100_000.0] {
            close(ln(from_f64(x, 30)), x.ln(), 30, 1e-8);
        }
    }
}
