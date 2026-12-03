// Read by `scripts/ci.sh static`, never compiled: exceptions.txt lists what the lint exception
// count must find here. Each counted placement names its own lint, so a placement that is
// missed or counted twice shows as its own line. Test code and comments are not counted; their
// attributes all name `too_many_arguments`, which exceptions.txt does not allow.

// Counted: an item. `ci.sh` removes this line to check that one less is red.
#[expect(clippy::unwrap_used, reason = "counted")]
pub fn unwraps(value: Option<u8>) -> u8 {
    value.unwrap()
}

// Counted: an attribute over several lines, as rustfmt writes a long one.
#[expect(
    clippy::too_many_lines,
    reason = "counted, written over several lines because this reason is too long for one line"
)]
pub fn long() {}

// Counted: two lints in one attribute, each once.
#[expect(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "counted"
)]
pub fn first_plus_one(bytes: &[u8]) -> u8 {
    bytes[0] + 1
}

pub struct Reader;

impl Reader {
    // Counted: a method, indented.
    #[expect(clippy::expect_used, reason = "counted")]
    pub fn read(value: Option<u8>) -> u8 {
        value.expect("a value")
    }
}

pub fn statement(value: Option<u8>) -> u8 {
    // Counted: a statement.
    #[expect(clippy::panic, reason = "counted")]
    let Some(byte) = value else {
        panic!("no value");
    };
    byte
}

// Counted: `cfg(not(test))` is not test code.
#[cfg(not(test))]
#[expect(clippy::cast_possible_truncation, reason = "counted")]
pub fn low_byte(value: u32) -> u8 {
    value as u8
}

// Counted: `expect` inside `cfg_attr`, here over several lines.
#[cfg_attr(
    not(test),
    expect(clippy::needless_pass_by_value, reason = "counted inside cfg_attr")
)]
pub fn owned(value: String) -> usize {
    value.len()
}

// Counted: an attribute on a parameter, inside a line.
pub fn parameter(#[expect(unused_variables, reason = "counted")] value: u8) {}

// Counted: a reason with brackets, parentheses and commas.
#[expect(clippy::similar_names, reason = "counted: (a, [b])")]
pub fn names(apple: u8, apply: u8) -> u8 {
    apple.max(apply)
}

// Not counted: a string that holds an attribute and `//`.
pub const TEXT: &str = "#[expect(clippy::too_many_arguments)] // not a comment";

// Not counted: a comment #[expect(clippy::too_many_arguments, reason = "a comment")].
/// Not counted: docs that show `#[expect(clippy::too_many_arguments, reason = "docs")]`.
pub fn documented() {}

// Not counted: test code from `#[cfg(test)]` or `#[test]` to the end of the item, with the
// attributes below it and nested modules. The last line may end in a comment or in a string
// that holds `//`.
#[cfg(test)]
#[expect(clippy::too_many_arguments, reason = "test code")]
mod tests {
    #[expect(clippy::too_many_arguments, reason = "test code")]
    #[test]
    fn nested() {}

    #[cfg(test)]
    mod nested {
        #[expect(clippy::too_many_arguments, reason = "test code")]
        fn helper() {}
    }
} // end of the tests

#[test]
#[expect(clippy::too_many_arguments, reason = "test code")]
fn top_level() {}

#[cfg(test)]
#[expect(clippy::too_many_arguments, reason = "test code")]
const URL: &str = "https://example.com/";

// Counted: an item right after test code.
#[expect(clippy::disallowed_methods, reason = "counted")]
pub fn now() -> std::time::SystemTime {
    std::time::SystemTime::now()
}
