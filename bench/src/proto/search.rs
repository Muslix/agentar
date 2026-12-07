//! What searching an archive for a fixed text counts as a match ([`super::segment::search`]):
//! a string value that holds the text between its quotes, as written, so escapes are not
//! decoded; a key, a number or a literal never matches, nor does a match across the end of a
//! value. A line that is not split into values (fallback) matches when it holds the text
//! anywhere. Pure: knows no files.

use memchr::memmem::Finder;

/// The text to search for, with what finds it fast.
#[derive(Debug, Clone)]
pub struct Text<'a> {
    finder: Finder<'a>,
}

impl<'a> Text<'a> {
    /// The text `text`, as bytes; an empty text is in every string value and every line.
    pub fn new(text: &'a [u8]) -> Self {
        Self {
            finder: Finder::new(text),
        }
    }

    /// Whether `value`, a value as written, is a string with the text between its quotes.
    pub fn in_value(&self, value: &[u8]) -> bool {
        value
            .strip_prefix(b"\"")
            .and_then(|value| value.strip_suffix(b"\""))
            .is_some_and(|inner| self.in_line(inner))
    }

    /// Whether `line` holds the text anywhere.
    pub fn in_line(&self, line: &[u8]) -> bool {
        self.finder.find(line).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_inside_of_a_string_value_matches() {
        let text = Text::new(b"error");
        for value in [&br#""an error""#[..], br#""error""#, br#""x\nerror\"""#] {
            assert!(text.in_value(value), "{value:?}");
        }
        for value in [
            &b"\"err\""[..],
            b"\"Error\"",
            b"12",
            b"null",
            b"\"",
            b"",
            b"error",
        ] {
            assert!(!text.in_value(value), "{value:?}");
        }
        assert!(Text::new(b"\"a").in_value(br#""\"a""#));
        assert!(!Text::new(b"a\"").in_value(br#""xa""#));
        assert!(text.in_line(b"{\"error\":1}"));
        assert!(!text.in_line(b"{\"err\":\"or\"}"));
        let empty = Text::new(b"");
        assert!(empty.in_value(b"\"\"") && empty.in_line(b"") && !empty.in_value(b"0"));
    }
}
