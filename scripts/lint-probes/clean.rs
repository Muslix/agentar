// Code that keeps the rules passes: checked arithmetic, `get` instead of indexing, `Option`
// instead of a panic, the clock read only in an edge function with a counted `#[expect]`, and
// unwrap, expect, panic and indexing in tests.

use std::time::SystemTime;

// `must_use_candidate` is allowed: a public function may return a value without `#[must_use]`.
pub fn add(a: u64, b: u64) -> Option<u64> {
    a.checked_add(b)
}

pub fn second(bytes: &[u8]) -> Option<u8> {
    bytes.get(1).copied()
}

// The edge of a binary: the only place that reads the clock.
#[expect(clippy::disallowed_methods, reason = "the edge reads the clock")]
pub fn now() -> SystemTime {
    SystemTime::now()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests_may_unwrap_expect_panic_and_index() {
        let bytes: &[u8] = &[1, 2];
        assert_eq!(bytes[1], 2);
        assert_eq!(add(1, 2).unwrap(), 3);
        assert_eq!(second(bytes).expect("two bytes"), 2);
        let Some(byte) = second(bytes) else {
            panic!("two bytes have a second one");
        };
        assert_eq!(byte, 2);
        assert!(now() > SystemTime::UNIX_EPOCH);
    }
}
