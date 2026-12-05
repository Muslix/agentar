//! What coding text with the model would cost: the bits a range coder needs with the model's
//! integer frequencies, window by window, on several threads.

use crate::model::Model;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01b3;

#[derive(Debug, PartialEq)]
pub struct Summary {
    pub tokens: usize,
    pub bits: f64,
    /// FNV-1a over every frequency table in window order: equal digests, equal probabilities.
    pub digest: u64,
}

/// `count` windows of `size` tokens spread evenly over `tokens`, all of them for `count` 0 or
/// more than there are.
pub fn windows(tokens: &[u32], size: usize, count: usize) -> Vec<&[u32]> {
    let all: Vec<&[u32]> = tokens.chunks(size.max(1)).collect();
    if count == 0 || count >= all.len() {
        return all;
    }
    let pick = |i: usize| i.wrapping_mul(all.len()).checked_div(count).unwrap_or(0);
    (0..count)
        .filter_map(|i| all.get(pick(i)).copied())
        .collect()
}

/// Codes every window from an empty context that starts with token `start`, the windows spread
/// over `threads` threads; the result does not depend on the number of threads.
pub fn measure(model: &Model, windows: &[&[u32]], threads: usize, start: u32) -> Summary {
    let threads = threads.max(1);
    let mut results: Vec<(usize, f64, u64)> = std::thread::scope(|scope| {
        let spawned: Vec<_> = (0..threads)
            .map(|first| {
                scope.spawn(move || {
                    let mine = windows.iter().enumerate().skip(first).step_by(threads);
                    mine.map(|(i, window)| (i, cost(model, window, start)))
                        .map(|(i, (bits, digest))| (i, bits, digest))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        spawned
            .into_iter()
            .flat_map(|thread| thread.join().unwrap_or_default())
            .collect()
    });
    results.sort_by_key(|&(i, _, _)| i);
    Summary {
        tokens: windows.iter().map(|w| w.len()).sum(),
        bits: results.iter().map(|&(_, bits, _)| bits).sum(),
        digest: results.iter().fold(FNV_OFFSET, |hash, &(_, _, digest)| {
            (hash ^ digest).wrapping_mul(FNV_PRIME)
        }),
    }
}

/// The bits of one window and the digest of its frequency tables.
fn cost(model: &Model, tokens: &[u32], start: u32) -> (f64, u64) {
    let mut state = model.state();
    let mut previous = start;
    let mut bits = 0.0;
    let mut digest = FNV_OFFSET;
    for &token in tokens {
        let frequencies = model.frequencies(&model.step(&mut state, previous));
        let total = frequencies
            .iter()
            .fold(0_u32, |sum, &f| sum.wrapping_add(f));
        let index = usize::try_from(token).unwrap_or(usize::MAX);
        let frequency = frequencies.get(index).copied().unwrap_or(1);
        bits += f64::from(total).log2() - f64::from(frequency).log2();
        digest = frequencies.iter().fold(digest, |hash, &f| {
            (hash ^ u64::from(f)).wrapping_mul(FNV_PRIME)
        });
        previous = token;
    }
    (bits, digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_are_spread_evenly() {
        let tokens: Vec<u32> = (0..10).collect();
        assert_eq!(windows(&tokens, 3, 0).len(), 4);
        assert_eq!(windows(&tokens, 3, 9).len(), 4);
        assert_eq!(windows(&tokens, 3, 2), [&[0, 1, 2][..], &[6, 7, 8]]);
    }
}
