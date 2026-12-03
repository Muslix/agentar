// clippy's pedantic group is on: a cast that can cut off bits is red.

pub fn narrow(value: u32) -> u8 {
    value as u8 // lint: clippy::cast_possible_truncation
}
