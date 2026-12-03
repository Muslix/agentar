#![allow(clippy::unwrap_used, reason = "a whole crate or module")] // lint: inner_lint_attribute
#![expect(clippy::expect_used, reason = "a whole crate or module")] // lint: inner_lint_attribute
// No exception for a whole crate or module: clippy does not catch these, `scripts/ci.sh` does.

pub fn unwrap(value: Option<u8>) -> u8 {
    value.unwrap()
}

pub fn expect(value: Option<u8>) -> u8 {
    value.expect("a value")
}
