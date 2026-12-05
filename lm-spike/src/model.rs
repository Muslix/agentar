//! A Llama-style decoder (the architecture of `SmolLM2`) with int8 weights and integer
//! arithmetic only.
//!
//! Numbers: the residual stream and every vector between two steps are fixed point in Q24
//! (`i64`). A vector that goes into a matrix is cut to 13-bit integers and a power of two
//! ([`Quant`]); a row of int8 weights has one scale in Q40. A dot product of up to 4128 terms
//! then fits an `i32`. Norm weights, cos and sin are Q30, softmax weights Q20.

use crate::fixed::{self, Exp};
use crate::safetensors::Tensors;
use serde::Deserialize;

/// The share of 2^24 the softmax hands out; every token gets 1 on top.
const PROBABILITY_BITS: u32 = 24;

#[derive(Deserialize)]
struct Config {
    hidden_size: usize,
    num_attention_heads: usize,
    num_hidden_layers: usize,
    num_key_value_heads: usize,
    rms_norm_eps: f64,
    rope_theta: f64,
}

/// A vector in Q24 as 13-bit integers and a power of two: value ≈ `q` × 2^`shift`.
struct Quant {
    q: Vec<i16>,
    shift: i32,
}

impl Quant {
    fn new(x: &[i64]) -> Self {
        let max = x.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0);
        let bits = 64_i32.wrapping_sub(i32::try_from(max.leading_zeros()).unwrap_or(0));
        let shift = bits.wrapping_sub(12);
        let q = x
            .iter()
            .map(|&v| i16::try_from(fixed::shift(i128::from(v), shift.wrapping_neg())))
            .map(Result::unwrap_or_default)
            .collect();
        Self { q, shift }
    }
}

/// The sum of the products, in an `i32`.
fn dot<T: Copy + Into<i16>>(a: &[T], b: &[i16]) -> i32 {
    a.iter().zip(b).fold(0_i32, |sum, (&x, &y)| {
        sum.wrapping_add(i32::from(x.into()).wrapping_mul(i32::from(y)))
    })
}

/// `a` / `b` rounded to the nearest integer, 0 when `b` is 0.
fn div_round(a: i128, b: i128) -> i128 {
    let half = if a < 0 { b.wrapping_neg() } else { b };
    a.wrapping_mul(2)
        .wrapping_add(half)
        .checked_div(b.wrapping_mul(2))
        .unwrap_or(0)
}

/// A matrix of int8 weights, one scale (Q40) per row.
struct Matrix {
    cols: usize,
    weights: Vec<i8>,
    scales: Vec<i64>,
}

impl Matrix {
    /// From bfloat16 values, row after row of `cols`: each row is scaled to ±127.
    fn new(values: &[u16], cols: usize) -> Self {
        let cols = cols.max(1);
        let mut weights = Vec::with_capacity(values.len());
        let mut scales = Vec::new();
        for row in values.chunks(cols) {
            let row: Vec<i128> = row
                .iter()
                .map(|&b| i128::from(fixed::from_bf16(b, 40)))
                .collect();
            let max = row.iter().map(|v| v.abs()).max().unwrap_or(0);
            let quantized = row
                .iter()
                .map(|&v| i8::try_from(div_round(v.wrapping_mul(127), max)));
            weights.extend(quantized.map(Result::unwrap_or_default));
            scales.push(i64::try_from(div_round(max, 127)).unwrap_or_default());
        }
        Self {
            cols,
            weights,
            scales,
        }
    }

    /// The product with `x`, in Q24.
    fn mul(&self, x: &Quant) -> Vec<i64> {
        let by = x.shift.wrapping_sub(40);
        let rows = self.weights.chunks(self.cols).zip(&self.scales);
        rows.map(|(row, &scale)| {
            let sum = i128::from(dot(row, &x.q));
            fixed::shift64(sum.wrapping_mul(i128::from(scale)), by)
        })
        .collect()
    }

    /// Row `index`, in Q24 (an embedding).
    fn row(&self, index: usize) -> Vec<i64> {
        let row = self
            .weights
            .chunks(self.cols)
            .nth(index)
            .unwrap_or_default();
        let scale = i128::from(self.scales.get(index).copied().unwrap_or(0));
        let values = row.iter().map(|&w| i128::from(w).wrapping_mul(scale));
        values.map(|v| fixed::shift64(v, -16)).collect()
    }
}

/// RMS norm of `x` times `gamma` (Q30), in Q24.
fn rms_norm(x: &[i64], gamma: &[i64], eps: i128) -> Vec<i64> {
    let squares = x.iter().fold(0_i128, |sum, &v| {
        sum.wrapping_add(i128::from(v).wrapping_mul(i128::from(v)))
    });
    let count = i128::try_from(x.len()).unwrap_or(1);
    let mean = squares.checked_div(count).unwrap_or(0).wrapping_add(eps);
    let rms = i128::try_from(mean.unsigned_abs().isqrt()).unwrap_or(1);
    let scaled = x
        .iter()
        .zip(gamma)
        .map(|(&v, &g)| i128::from(v).wrapping_mul(i128::from(g)));
    scaled
        .map(|v| fixed::shift64(v.checked_div(rms).unwrap_or(0), -6))
        .collect()
}

fn add(sum: &mut [i64], x: &[i64]) {
    for (s, &v) in sum.iter_mut().zip(x) {
        *s = s.wrapping_add(v);
    }
}

struct Layer {
    attention_norm: Vec<i64>,
    q: Matrix,
    k: Matrix,
    v: Matrix,
    o: Matrix,
    mlp_norm: Vec<i64>,
    gate: Matrix,
    up: Matrix,
    down: Matrix,
}

/// What the model has seen in a window: keys and values per layer, position after position.
pub struct State {
    position: usize,
    keys: Vec<Vec<Quant>>,
    values: Vec<Vec<Quant>>,
}

pub struct Model {
    embedding: Matrix,
    layers: Vec<Layer>,
    norm: Vec<i64>,
    heads: usize,
    kv_heads: usize,
    head_dim: usize,
    eps: i128,
    inv_sqrt: i64,
    rope: Vec<(i64, i64)>,
    exp: Exp,
}

impl Model {
    /// Loads a model with tied embeddings from `config.json` and its tensors, with a table of
    /// cos and sin for `positions` positions.
    ///
    /// # Errors
    ///
    /// When `config.json` or a tensor is missing or not as expected.
    pub fn load(config: &str, tensors: &Tensors, positions: usize) -> Result<Self, String> {
        let config: Config =
            serde_json::from_str(config).map_err(|e| format!("config.json: {e}"))?;
        let head_dim = config
            .hidden_size
            .checked_div(config.num_attention_heads)
            .unwrap_or(0);
        let matrix = |name: &str| -> Result<Matrix, String> {
            let (values, shape) = tensors.bf16(name)?;
            Ok(Matrix::new(&values, shape.last().copied().unwrap_or(1)))
        };
        let vector = |name: &str| -> Result<Vec<i64>, String> {
            Ok(tensors
                .bf16(name)?
                .0
                .iter()
                .map(|&b| fixed::from_bf16(b, 30))
                .collect())
        };
        let mut layers = Vec::new();
        for i in 0..config.num_hidden_layers {
            let name = |part: &str| format!("model.layers.{i}.{part}.weight");
            layers.push(Layer {
                attention_norm: vector(&name("input_layernorm"))?,
                q: matrix(&name("self_attn.q_proj"))?,
                k: matrix(&name("self_attn.k_proj"))?,
                v: matrix(&name("self_attn.v_proj"))?,
                o: matrix(&name("self_attn.o_proj"))?,
                mlp_norm: vector(&name("post_attention_layernorm"))?,
                gate: matrix(&name("mlp.gate_proj"))?,
                up: matrix(&name("mlp.up_proj"))?,
                down: matrix(&name("mlp.down_proj"))?,
            });
        }
        let dim = i128::try_from(head_dim).unwrap_or(1);
        let exp = Exp::default();
        Ok(Self {
            embedding: matrix("model.embed_tokens.weight")?,
            layers,
            norm: vector("model.norm.weight")?,
            heads: config.num_attention_heads,
            kv_heads: config.num_key_value_heads,
            head_dim,
            eps: i128::from(fixed::from_f64(config.rms_norm_eps, 48)),
            inv_sqrt: i64::try_from(
                (1_u128 << 60)
                    .checked_div(dim.unsigned_abs())
                    .unwrap_or(0)
                    .isqrt(),
            )
            .unwrap_or(0),
            rope: rope(
                &exp,
                fixed::from_f64(config.rope_theta, 30),
                head_dim,
                positions,
            ),
            exp,
        })
    }

    /// The number of weights.
    pub fn parameters(&self) -> usize {
        let matrices = self
            .layers
            .iter()
            .flat_map(|l| [&l.q, &l.k, &l.v, &l.o, &l.gate, &l.up, &l.down]);
        let norms = self
            .layers
            .iter()
            .map(|l| l.attention_norm.len().saturating_add(l.mlp_norm.len()));
        let weights = matrices
            .chain([&self.embedding])
            .map(|m| m.weights.len().saturating_add(m.scales.len()));
        weights.chain(norms).chain([self.norm.len()]).sum()
    }

    pub fn state(&self) -> State {
        let empty = || self.layers.iter().map(|_| Vec::new()).collect();
        State {
            position: 0,
            keys: empty(),
            values: empty(),
        }
    }

    /// Feeds `token` and returns the logits (Q24) of the token after it.
    pub fn step(&self, state: &mut State, token: u32) -> Vec<i64> {
        let mut h = self
            .embedding
            .row(usize::try_from(token).unwrap_or(usize::MAX));
        let caches = state.keys.iter_mut().zip(state.values.iter_mut());
        for (layer, (keys, values)) in self.layers.iter().zip(caches) {
            let x = Quant::new(&rms_norm(&h, &layer.attention_norm, self.eps));
            let attended = self.attention(layer, (keys, values), &x, state.position);
            add(&mut h, &layer.o.mul(&Quant::new(&attended)));
            let x = Quant::new(&rms_norm(&h, &layer.mlp_norm, self.eps));
            let gate = layer.gate.mul(&x).into_iter().map(|g| self.exp.silu(g));
            let products = gate
                .zip(layer.up.mul(&x))
                .map(|(g, u)| i128::from(g).wrapping_mul(i128::from(u)));
            let act: Vec<i64> = products.map(|p| fixed::shift64(p, -24)).collect();
            add(&mut h, &layer.down.mul(&Quant::new(&act)));
        }
        state.position = state.position.saturating_add(1);
        self.embedding
            .mul(&Quant::new(&rms_norm(&h, &self.norm, self.eps)))
    }

    /// The integer frequencies a range coder would use for the next token: 1 for every token
    /// plus its share of 2^24 by the softmax of `logits`.
    pub fn frequencies(&self, logits: &[i64]) -> Vec<u32> {
        let max = logits.iter().copied().max().unwrap_or(0);
        let e: Vec<i64> = logits
            .iter()
            .map(|&l| self.exp.eval(l.wrapping_sub(max)))
            .collect();
        let total = i128::from(e.iter().fold(0_i64, |sum, &v| sum.wrapping_add(v)));
        let share = |v: i64| {
            i128::from(v)
                .wrapping_shl(PROBABILITY_BITS)
                .checked_div(total)
                .unwrap_or(0)
        };
        e.into_iter()
            .map(|v| u32::try_from(share(v).wrapping_add(1)).unwrap_or(u32::MAX))
            .collect()
    }

    fn attention(
        &self,
        layer: &Layer,
        cache: (&mut Vec<Quant>, &mut Vec<Quant>),
        x: &Quant,
        position: usize,
    ) -> Vec<i64> {
        let (keys, values) = cache;
        let mut q = layer.q.mul(x);
        let mut k = layer.k.mul(x);
        self.rotate(&mut q, position);
        self.rotate(&mut k, position);
        let d = self.head_dim.max(1);
        keys.extend(k.chunks(d).map(Quant::new));
        values.extend(layer.v.mul(x).chunks(d).map(Quant::new));
        let group = self.heads.checked_div(self.kv_heads).unwrap_or(1).max(1);
        let kv = self.kv_heads.max(1);
        let heads = q.chunks(d).enumerate().flat_map(|(head, q)| {
            let index = head.checked_div(group).unwrap_or(0);
            let keys = keys.iter().skip(index).step_by(kv);
            let values: Vec<&Quant> = values.iter().skip(index).step_by(kv).collect();
            self.head(&Quant::new(q), keys, &values)
        });
        heads.collect()
    }

    /// One attention head: softmax of the scaled dot products, then the mean of the values.
    fn head<'a>(
        &self,
        q: &Quant,
        keys: impl Iterator<Item = &'a Quant>,
        values: &[&Quant],
    ) -> Vec<i64> {
        let by = |k: &Quant| q.shift.wrapping_add(k.shift).wrapping_sub(54);
        let score = |k: &Quant| i128::from(dot(&q.q, &k.q)).wrapping_mul(i128::from(self.inv_sqrt));
        let scores: Vec<i64> = keys.map(|k| fixed::shift64(score(k), by(k))).collect();
        let max = scores.iter().copied().max().unwrap_or(0);
        let weights: Vec<i64> = scores
            .iter()
            .map(|&s| self.exp.eval(s.wrapping_sub(max)).wrapping_shr(10))
            .collect();
        let top = values.iter().map(|v| v.shift).max().unwrap_or(0);
        let mut sums = vec![0_i64; self.head_dim];
        for (&w, v) in weights.iter().zip(values) {
            let w = w
                .checked_shr(top.wrapping_sub(v.shift).unsigned_abs())
                .unwrap_or(0);
            for (sum, &x) in sums.iter_mut().zip(&v.q) {
                *sum = sum.wrapping_add(w.wrapping_mul(i64::from(x)));
            }
        }
        let total = i128::from(weights.iter().fold(0_i64, |sum, &w| sum.wrapping_add(w)));
        let mean = |sum: i64| {
            fixed::shift(i128::from(sum), top)
                .checked_div(total)
                .unwrap_or(0)
        };
        sums.into_iter()
            .map(|sum| i64::try_from(mean(sum)).unwrap_or_default())
            .collect()
    }

    /// Rotary position embedding of every head in `x` (the halves of a head are the pairs).
    fn rotate(&self, vector: &mut [i64], position: usize) {
        let half = self.head_dim.wrapping_div(2).max(1);
        let table = self.rope.chunks(half).nth(position).unwrap_or_default();
        for head in vector.chunks_mut(half.wrapping_mul(2)) {
            let (low, high) = head.split_at_mut(half.min(head.len()));
            for ((first, second), &(cos, sin)) in low.iter_mut().zip(high.iter_mut()).zip(table) {
                let (one, two) = (i128::from(*first), i128::from(*second));
                let (cos, sin) = (i128::from(cos), i128::from(sin));
                let turned = one.wrapping_mul(cos).wrapping_sub(two.wrapping_mul(sin));
                *second = fixed::shift64(
                    two.wrapping_mul(cos).wrapping_add(one.wrapping_mul(sin)),
                    -30,
                );
                *first = fixed::shift64(turned, -30);
            }
        }
    }
}

/// cos and sin (Q30) of position × θ^(−2i/d) for every position and i < d/2.
fn rope(exp: &Exp, theta: i64, head_dim: usize, positions: usize) -> Vec<(i64, i64)> {
    let ln_theta = i128::from(fixed::ln(theta));
    let dim = i128::try_from(head_dim).unwrap_or(1);
    let frequencies: Vec<i64> = (0..head_dim.wrapping_div(2))
        .map(|i| {
            i128::try_from(i)
                .unwrap_or(0)
                .wrapping_mul(2)
                .wrapping_mul(ln_theta)
        })
        .map(|x| fixed::shift64(x.checked_div(dim).unwrap_or(0), -6).wrapping_neg())
        .map(|x| exp.eval(x))
        .collect();
    let angles = (0..positions).flat_map(|p| {
        frequencies
            .iter()
            .map(move |&f| f.wrapping_mul(i64::try_from(p).unwrap_or(0)))
    });
    angles.map(fixed::cos_sin).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantized_vectors_keep_13_bits() {
        let quant = Quant::new(&[0, 4095, -8191, 3]);
        assert_eq!((quant.q, quant.shift), (vec![0, 2048, -4096, 2], 1));
        let quant = Quant::new(&[0, 0]);
        assert_eq!((quant.q, quant.shift), (vec![0, 0], -12));
        assert_eq!(div_round(-7, 2), -4);
        assert_eq!(div_round(7, 0), 0);
        assert_eq!(fixed::ONE, 1 << 30);
    }

    #[test]
    fn rows_are_scaled_to_127() {
        let matrix = Matrix::new(&[0x3f80, 0xbf00, 0, 0, 0x4000, 0x3f80], 2);
        assert_eq!(matrix.weights, [127, -64, 0, 0, 127, 64]);
        assert_eq!(matrix.row(2), [1 << 25, 16_909_320]);
        assert_eq!(matrix.row(5), Vec::<i64>::new());
    }
}
