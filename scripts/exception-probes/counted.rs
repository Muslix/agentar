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

// Not counted: a test field, which ends with a comma. Counted: the item after the struct.
pub struct Options {
    pub level: u8,
    #[cfg(test)]
    pub probe: bool,
}

#[expect(clippy::struct_excessive_bools, reason = "counted after a test field")]
pub struct Flags {
    pub a: bool,
    pub b: bool,
    pub c: bool,
    pub d: bool,
}

// Not counted: a test variant. Counted: the item after the enum.
pub enum Mode {
    Fast,
    #[cfg(test)]
    Probe,
}

#[expect(clippy::large_enum_variant, reason = "counted after a test variant")]
pub enum Block {
    Small(u8),
    Large([u8; 4096]),
}

// Not counted: a test match arm. Counted: the arm right after it, at the same indentation.
pub fn level(value: u8) -> u8 {
    match value {
        #[cfg(test)]
        0 => 1,
        #[expect(clippy::match_same_arms, reason = "counted after a test arm")]
        1 => 1,
        _ => value,
    }
}

// Not counted: a test item whose last line is indented deeper than its attribute, as rustfmt
// writes a long value. Counted: the item after it.
#[cfg(test)]
const SAMPLE: &str =
    "an invented line, long enough that rustfmt moves the literal onto a line of its own";

#[expect(clippy::doc_markdown, reason = "counted after a wrapped test constant")]
pub fn after_sample() {}

// Not counted: a wrapped test statement. Counted: the statement after it.
pub fn statements(value: Option<u8>) -> u8 {
    #[cfg(test)]
    let _probe = value
        .map(|byte| byte.saturating_add(1))
        .filter(|byte| *byte > 1)
        .map(|byte| byte.saturating_mul(2))
        .unwrap_or_default();
    #[expect(
        clippy::shadow_unrelated,
        reason = "counted after a wrapped test statement"
    )]
    let value = value.unwrap_or(0);
    value
}

// Not counted: a test item with a `where` clause, whose bounds end with a comma.
#[cfg(test)]
pub fn generic<T>(value: T) -> T
where
    T: Copy,
{
    #[expect(clippy::too_many_arguments, reason = "test code")]
    let copy = value;
    copy
}

// Not counted: brackets in char literals, strings and comments of a test item.
#[cfg(test)]
pub fn brackets() -> (char, char, &'static str) {
    // A comment with ( and {
    ('{', '\'', r#"a raw string with one " and { and ["#)
}

// Not counted: a test macro call that ends the block without a semicolon. Counted: the
// statement in the next block, after the brackets of the test item are closed.
pub fn tail(flag: bool) -> u8 {
    if flag {
        #[cfg(test)]
        println!("probe")
    } else {
        #[expect(clippy::redundant_else, reason = "counted after an unended test item")]
        let level = 2;
        return level;
    }
    1
}

/* Not counted: a block comment over several lines, also when a line in it looks like test
code and opens a test region:
#[cfg(test)]
#[expect(clippy::too_many_arguments, reason = "a block comment")]
*/
#[expect(
    clippy::items_after_statements,
    reason = "counted after a block comment"
)]
pub fn after_comment() {}

// Not counted: a string over several lines, also when a line in it looks like test code.
pub const LINES: &str = "
#[test]
#[expect(clippy::too_many_arguments, reason = \"a string\")]
{ [ (
";

#[expect(
    clippy::if_not_else,
    reason = "counted after a string over several lines"
)]
pub fn after_string() {}

// Counted: an item right after test code.
#[expect(clippy::disallowed_methods, reason = "counted")]
pub fn now() -> std::time::SystemTime {
    std::time::SystemTime::now()
}
