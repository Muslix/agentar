//! Finding the most similar earlier string: `MinHash` over byte shingles, with an LSH index of
//! bands (ADR 0024). Pure: gets bytes, knows no files. `bench analyze --near-duplicates` and
//! the store of prototype A (ADR 0029) use it.
//!
//! A string is the set of its [`SHINGLE`]-byte windows. Its signature holds, for each of
//! [`HASHES`] hash functions, the smallest hash of any of its shingles; two signatures agree in
//! a share of places that estimates the Jaccard similarity of the two sets. The index groups
//! signatures by [`BANDS`] bands of [`ROWS`] places each: two strings that agree in all places
//! of one band are candidates of each other, and the candidate whose signature agrees most is
//! the most similar.

use std::collections::HashMap;

/// Bytes per shingle: a shingle is one `u64`.
pub const SHINGLE: usize = 8;
/// Hash functions per signature.
pub const HASHES: usize = 64;
/// Places of a signature per band of the index.
pub const ROWS: usize = 4;
/// Bands of the index.
pub const BANDS: usize = HASHES / ROWS;
/// Strings kept per bucket of a band, the newest ones: bounds the work per string when many
/// strings share a band.
pub const BUCKET: usize = 8;

/// The smallest hash per hash function.
pub type Signature = [u32; HASHES];

/// The distinct shingles of `text`, sorted. A text shorter than a shingle has none.
pub fn shingles(text: &[u8]) -> Vec<u64> {
    let mut all: Vec<u64> = text
        .windows(SHINGLE)
        .map(|window| <[u8; SHINGLE]>::try_from(window).map_or(0, u64::from_le_bytes))
        .collect();
    all.sort_unstable();
    all.dedup();
    all
}

/// The shingles two sorted sets share, and how many there are in both together: the Jaccard
/// similarity is the first divided by the second.
pub fn overlap(left: &[u64], right: &[u64]) -> (usize, usize) {
    let (mut left, mut right) = (left.iter().peekable(), right.iter().peekable());
    let (mut shared, mut union) = (0_usize, 0_usize);
    while let (Some(&&a), Some(&&b)) = (left.peek(), right.peek()) {
        if a <= b {
            left.next();
        }
        if b <= a {
            right.next();
        }
        shared = shared.saturating_add(usize::from(a == b));
        union = union.saturating_add(1);
    }
    let rest = left.count().saturating_add(right.count());
    (shared, union.saturating_add(rest))
}

/// The splitmix64 finalizer: spreads every bit of `value` over the whole word.
fn mix(value: u64) -> u64 {
    let value = (value ^ value.wrapping_shr(30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let value = (value ^ value.wrapping_shr(27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ value.wrapping_shr(31)
}

/// The key of one band of a signature.
fn key(rows: &[u32]) -> u64 {
    rows.iter().fold(0, |key, &row| mix(key ^ u64::from(row)))
}

/// The signatures of the strings seen so far, by number in the order added, and the bands that
/// find them. The strings stay with the caller.
#[derive(Debug)]
pub struct Index {
    /// Multiplier (odd) and addend of each hash function.
    functions: [(u64, u64); HASHES],
    signatures: Vec<Signature>,
    /// Per band: the strings by the key of their band, at most [`BUCKET`] each.
    bands: [HashMap<u64, Vec<usize>>; BANDS],
}

impl Default for Index {
    fn default() -> Self {
        Self {
            functions: std::array::from_fn(|function| {
                let seed = mix(u64::try_from(function).unwrap_or_default());
                (mix(seed) | 1, mix(seed ^ 1))
            }),
            signatures: Vec::new(),
            bands: std::array::from_fn(|_| HashMap::new()),
        }
    }
}

impl Index {
    /// The signature of a set of shingles: per hash function the high 32 bits of the smallest
    /// hash. All `u32::MAX` for no shingles.
    pub fn signature(&self, shingles: &[u64]) -> Signature {
        let mut signature = [u32::MAX; HASHES];
        for &shingle in shingles {
            let spread = mix(shingle);
            for (least, &(times, plus)) in signature.iter_mut().zip(&self.functions) {
                let hash = spread
                    .wrapping_mul(times)
                    .wrapping_add(plus)
                    .wrapping_shr(32);
                *least = (*least).min(u32::try_from(hash).unwrap_or(u32::MAX));
            }
        }
        signature
    }

    /// The number of the earlier string whose signature agrees most with `signature`, among the
    /// candidates that share a band with it, if it agrees in at least half of the places; of
    /// two that agree as much, the newer one.
    pub fn closest(&self, signature: &Signature) -> Option<usize> {
        let mut best: Option<(usize, usize)> = None;
        for (rows, band) in signature.chunks_exact(ROWS).zip(&self.bands) {
            for &id in band.get(&key(rows)).into_iter().flatten() {
                let agree = self.signatures.get(id).map_or(0, |other| {
                    signature.iter().zip(other).filter(|(a, b)| a == b).count()
                });
                best = best.max(Some((agree, id)));
            }
        }
        let (_, id) = best.filter(|&(agree, _)| agree.saturating_mul(2) >= HASHES)?;
        Some(id)
    }

    /// Adds the signature of the next string; its number is the count of strings before it.
    pub fn insert(&mut self, signature: &Signature) {
        let id = self.signatures.len();
        for (rows, band) in signature.chunks_exact(ROWS).zip(&mut self.bands) {
            let ids = band.entry(key(rows)).or_default();
            if ids.len() == BUCKET {
                ids.remove(0);
            }
            ids.push(id);
        }
        self.signatures.push(*signature);
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// The decimal numbers below `count`, each padded to eight digits.
    fn text(count: usize) -> Vec<u8> {
        (0..count)
            .flat_map(|number| format!("{number:08}").into_bytes())
            .collect()
    }

    #[test]
    fn shingles_are_distinct_and_sorted() {
        assert_eq!(shingles(b"1234567"), Vec::<u64>::new());
        assert_eq!(
            shingles(b"aaaaaaaaaaaa"),
            [u64::from_le_bytes(*b"aaaaaaaa")]
        );
        let some = shingles(b"0123456789");
        assert_eq!(some.len(), 3);
        assert!(some.is_sorted());
    }

    #[test]
    fn overlap_counts_shared_and_all_shingles() {
        assert_eq!(overlap(&[], &[]), (0, 0));
        assert_eq!(overlap(&[1, 2, 3], &[]), (0, 3));
        assert_eq!(overlap(&[1, 3, 5, 7], &[2, 3, 4, 7, 9]), (2, 7));
        assert_eq!(overlap(&[2, 3, 4, 7, 9], &[1, 3, 5, 7]), (2, 7));
    }

    #[test]
    fn a_string_finds_its_near_copy_but_not_a_stranger() {
        let mut index = Index::default();
        let earlier = text(200);
        index.insert(&index.signature(&shingles(&earlier)));
        // Letters instead of digits: not one shingle in common.
        let stranger: Vec<u8> = earlier.iter().map(|digit| digit.wrapping_add(17)).collect();
        let signature = index.signature(&shingles(&stranger));
        assert_eq!(index.closest(&signature), None);
        let mut edited = earlier.clone();
        edited.splice(800..808, *b"edited!!");
        let signature = index.signature(&shingles(&edited));
        assert_eq!(index.closest(&signature), Some(0));
    }

    #[test]
    fn of_two_as_close_the_newer_wins_and_full_buckets_drop_the_oldest() {
        let mut index = Index::default();
        let signature = index.signature(&shingles(&text(100)));
        for _ in 0..=BUCKET {
            index.insert(&signature);
        }
        assert_eq!(index.closest(&signature), Some(BUCKET));
        assert!(
            index
                .bands
                .iter()
                .all(|band| band.values().all(|ids| ids.len() == BUCKET))
        );
        assert!(
            index
                .bands
                .iter()
                .all(|band| band.values().all(|ids| ids[0] == 1))
        );
    }

    #[test]
    fn half_the_places_is_close_enough() {
        const HALF: usize = HASHES / 2;
        const LESS: usize = HALF - 1;
        let mut index = Index::default();
        let mut half = [0; HASHES];
        half[HALF..].fill(1);
        index.insert(&half);
        assert_eq!(index.closest(&[0; HASHES]), Some(0));
        let mut probe = [2; HASHES];
        probe[LESS..].fill(3);
        assert_eq!(index.closest(&probe), None);
    }

    proptest! {
        #[test]
        fn overlap_is_symmetric_and_bounded(
            left in proptest::collection::btree_set(0_u64..64, 0..40),
            right in proptest::collection::btree_set(0_u64..64, 0..40),
        ) {
            let (left, right): (Vec<u64>, Vec<u64>) =
                (left.into_iter().collect(), right.into_iter().collect());
            let (shared, union) = overlap(&left, &right);
            prop_assert_eq!(overlap(&right, &left), (shared, union));
            prop_assert_eq!(shared.saturating_add(union), left.len().saturating_add(right.len()));
            prop_assert_eq!(overlap(&left, &left), (left.len(), left.len()));
        }

        #[test]
        fn a_string_is_closest_to_itself(bytes in proptest::collection::vec(any::<u8>(), 8..300)) {
            let mut index = Index::default();
            let signature = index.signature(&shingles(&bytes));
            index.insert(&signature);
            prop_assert_eq!(index.closest(&signature), Some(0));
        }
    }
}
