// Packing and unpacking read untrusted data and must never crash: outside tests no unwrap,
// expect, panic, indexing, slicing or arithmetic that can overflow.

pub fn unwrap(value: Option<u8>) -> u8 {
    value.unwrap() // lint: clippy::unwrap_used
}

pub fn expect(value: Result<u8, String>) -> u8 {
    value.expect("a value") // lint: clippy::expect_used
}

pub fn fail() {
    panic!("untrusted input") // lint: clippy::panic
}

pub fn index(bytes: &[u8]) -> u8 {
    bytes[0] // lint: clippy::indexing_slicing
}

pub fn slice(bytes: &[u8]) -> &[u8] {
    &bytes[1..] // lint: clippy::indexing_slicing
}

pub fn add(a: u64, b: u64) -> u64 {
    a + b // lint: clippy::arithmetic_side_effects
}
