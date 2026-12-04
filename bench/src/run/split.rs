//! Which files train a dictionary and which are measured, and how training files are cut into
//! samples: pure.

use sha2::{Digest, Sha256};

/// The fixed seed of the split. Another seed measures other files.
pub const SEED: &str = "agentar-split-1";

/// Share of the files that is measured, in percent, rounded up; the rest trains.
pub const MEASURE_PERCENT: usize = 20;

/// The files of a test set, split: indices into the list of paths, in its order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Split {
    pub train: Vec<usize>,
    pub measure: Vec<usize>,
}

/// Splits files by their paths: they are ordered by the SHA-256 of [`SEED`], a newline and the
/// path; the first ⌈20 %⌉ are measured, the others train. So the split does not depend on the
/// order or the contents of the files, and a file keeps its side when others are added, unless
/// the count of measured files moves past it.
pub fn split(paths: &[String]) -> Split {
    let mut ordered: Vec<([u8; 32], usize)> = paths
        .iter()
        .enumerate()
        .map(|(index, path)| (key(path), index))
        .collect();
    ordered.sort_unstable();
    let measured = paths.len().saturating_mul(MEASURE_PERCENT).div_ceil(100);
    let (measure, train) = ordered.split_at_checked(measured).unwrap_or_default();
    let indices = |part: &[([u8; 32], usize)]| {
        let mut indices: Vec<usize> = part.iter().map(|&(_, index)| index).collect();
        indices.sort_unstable();
        indices
    };
    Split {
        train: indices(train),
        measure: indices(measure),
    }
}

/// The sort key of a path.
fn key(path: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(SEED.as_bytes());
    hasher.update(b"\n");
    hasher.update(path.as_bytes());
    hasher.finalize().into()
}

/// Cuts the lines of a file into training samples of at most `max` bytes, at line
/// boundaries; a longer line is a sample of its own.
#[derive(Debug)]
pub struct Chunker {
    max: usize,
    sample: Vec<u8>,
}

impl Chunker {
    pub fn new(max: usize) -> Self {
        Self {
            max,
            sample: Vec::new(),
        }
    }

    /// Adds a line with its newline; returns the sample before it when the line does not fit.
    pub fn push(&mut self, line: &[u8]) -> Option<Vec<u8>> {
        let full =
            !self.sample.is_empty() && self.sample.len().saturating_add(line.len()) > self.max;
        let done = full.then(|| std::mem::take(&mut self.sample));
        self.sample.extend_from_slice(line);
        done
    }

    /// The last sample, unless it is empty.
    pub fn finish(self) -> Option<Vec<u8>> {
        (!self.sample.is_empty()).then_some(self.sample)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn paths(names: &[&str]) -> Vec<String> {
        names.iter().map(|&name| name.to_owned()).collect()
    }

    #[test]
    fn the_fixtures_measure_one_file_and_train_two() {
        let fixtures = paths(&[
            "agent-a/archive/session-0.jsonl",
            "agent-a/session-1.jsonl",
            "agent-b/trace-1.jsonl",
        ]);
        let split = split(&fixtures);
        assert_eq!(split.measure.len(), 1);
        assert_eq!(split.train.len(), 2);
        // Fixed by the seed: a change here moves files between the sides.
        assert_eq!(split.measure, [1]);
    }

    #[test]
    fn small_sets() {
        assert_eq!(
            split(&[]),
            Split {
                train: vec![],
                measure: vec![]
            }
        );
        assert_eq!(
            split(&paths(&["only"])),
            Split {
                train: vec![],
                measure: vec![0]
            }
        );
    }

    #[test]
    fn samples_are_cut_at_lines() {
        let mut chunker = Chunker::new(10);
        assert_eq!(chunker.push(b"1234\n"), None);
        assert_eq!(chunker.push(b"5678\n"), None);
        assert_eq!(chunker.push(b"9\n"), Some(b"1234\n5678\n".to_vec()));
        assert_eq!(chunker.push(b"a long line\n"), Some(b"9\n".to_vec()));
        assert_eq!(chunker.push(b"b\n"), Some(b"a long line\n".to_vec()));
        assert_eq!(chunker.finish(), Some(b"b\n".to_vec()));
        assert_eq!(Chunker::new(10).finish(), None);
    }

    proptest! {
        #[test]
        fn every_file_lands_on_exactly_one_side(count in 0_usize..300) {
            let all: Vec<String> = (0..count).map(|n| format!("source/file-{n}.jsonl")).collect();
            let split = split(&all);
            prop_assert_eq!(split.measure.len(), count.saturating_mul(20).div_ceil(100));
            let mut seen: Vec<usize> = split.train.iter().chain(&split.measure).copied().collect();
            seen.sort_unstable();
            prop_assert_eq!(seen, (0..count).collect::<Vec<_>>());
        }

        #[test]
        fn samples_keep_every_byte(
            lines in proptest::collection::vec(proptest::collection::vec(any::<u8>(), 0..40), 0..30),
            max in 1_usize..64,
        ) {
            let mut chunker = Chunker::new(max);
            let mut samples = Vec::new();
            for line in &lines {
                samples.extend(chunker.push(line));
            }
            samples.extend(chunker.finish());
            prop_assert_eq!(samples.concat(), lines.concat());
            for sample in &samples {
                prop_assert!(!sample.is_empty());
                let alone = lines.iter().any(|line| line == sample);
                prop_assert!(sample.len() <= max || alone, "{} bytes", sample.len());
            }
        }
    }
}
