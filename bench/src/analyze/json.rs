//! A strict JSON parser for one line, on bytes: pure, keeps every key and value as the slice
//! of the line it came from (escapes as written), so a byte count is exact and nothing is
//! normalised.

/// Deepest nesting of objects and arrays that is parsed, as in `serde_json`; a deeper line
/// counts as not JSON. Bounds the recursion, so no input can exhaust the stack.
pub const MAX_DEPTH: usize = 128;

/// A JSON value as slices of the line.
#[derive(Debug, PartialEq, Eq)]
pub enum Value<'a> {
    /// Members in the order of the line: the key between its quotes, and its value.
    Object(Vec<(&'a [u8], Value<'a>)>),
    Array(Vec<Value<'a>>),
    /// The bytes between the quotes, escapes as written.
    String(&'a [u8]),
    Number(&'a [u8]),
    /// `true`, `false` or `null`.
    Literal(&'a [u8]),
}

/// Parses `line` (without its newline) as exactly one JSON value with optional whitespace
/// around it (RFC 8259). `None` when it is not valid UTF-8, not valid JSON or nested deeper
/// than [`MAX_DEPTH`]. Not checked: that `\u` escapes pair surrogates.
pub fn parse(line: &[u8]) -> Option<Value<'_>> {
    std::str::from_utf8(line).ok()?;
    let mut parser = Parser { rest: line };
    parser.skip_whitespace();
    let value = parser.value(0)?;
    parser.skip_whitespace();
    parser.rest.is_empty().then_some(value)
}

/// The part of the line not parsed yet.
struct Parser<'a> {
    rest: &'a [u8],
}

impl<'a> Parser<'a> {
    fn skip_whitespace(&mut self) {
        self.skip_while(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r'));
    }

    /// Skips the bytes that match and returns how many.
    fn skip_while(&mut self, matches: impl Fn(u8) -> bool) -> usize {
        let count = self.rest.iter().take_while(|&&byte| matches(byte)).count();
        self.rest = self.rest.get(count..).unwrap_or_default();
        count
    }

    fn peek(&self) -> Option<u8> {
        self.rest.first().copied()
    }

    /// Consumes `byte` if it comes next.
    fn eat(&mut self, byte: u8) -> Option<()> {
        let (&first, rest) = self.rest.split_first()?;
        (first == byte).then(|| self.rest = rest)
    }

    /// Consumes the next `count` bytes.
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.rest.split_at_checked(count)?;
        self.rest = rest;
        Some(head)
    }

    /// One value; `depth` is the number of objects and arrays around it.
    fn value(&mut self, depth: usize) -> Option<Value<'a>> {
        let inner = || depth.checked_add(1).filter(|&inner| inner <= MAX_DEPTH);
        match self.peek()? {
            b'{' => self.object(inner()?),
            b'[' => self.array(inner()?),
            b'"' => self.string().map(Value::String),
            b't' => self.literal(b"true"),
            b'f' => self.literal(b"false"),
            b'n' => self.literal(b"null"),
            _ => self.number(),
        }
    }

    fn object(&mut self, depth: usize) -> Option<Value<'a>> {
        self.eat(b'{')?;
        let mut members = Vec::new();
        self.skip_whitespace();
        if self.eat(b'}').is_some() {
            return Some(Value::Object(members));
        }
        loop {
            self.skip_whitespace();
            let key = self.string()?;
            self.skip_whitespace();
            self.eat(b':')?;
            self.skip_whitespace();
            members.push((key, self.value(depth)?));
            self.skip_whitespace();
            if self.eat(b',').is_none() {
                self.eat(b'}')?;
                return Some(Value::Object(members));
            }
        }
    }

    fn array(&mut self, depth: usize) -> Option<Value<'a>> {
        self.eat(b'[')?;
        let mut items = Vec::new();
        self.skip_whitespace();
        if self.eat(b']').is_some() {
            return Some(Value::Array(items));
        }
        loop {
            self.skip_whitespace();
            items.push(self.value(depth)?);
            self.skip_whitespace();
            if self.eat(b',').is_none() {
                self.eat(b']')?;
                return Some(Value::Array(items));
            }
        }
    }

    /// A string; returns the bytes between the quotes. Control characters must be escaped,
    /// and only the escapes of RFC 8259 are allowed.
    fn string(&mut self) -> Option<&'a [u8]> {
        self.eat(b'"')?;
        let mut bytes = self.rest.iter().enumerate();
        loop {
            let (index, &byte) = bytes.next()?;
            match byte {
                b'"' => {
                    let content = self.take(index)?;
                    self.eat(b'"')?;
                    return Some(content);
                }
                b'\\' => match bytes.next()?.1 {
                    b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => {}
                    b'u' => {
                        for _ in 0..4 {
                            bytes.next().filter(|(_, hex)| hex.is_ascii_hexdigit())?;
                        }
                    }
                    _ => return None,
                },
                0..=0x1f => return None,
                _ => {}
            }
        }
    }

    fn literal(&mut self, word: &[u8]) -> Option<Value<'a>> {
        let head = self.take(word.len())?;
        (head == word).then_some(Value::Literal(head))
    }

    /// `-? (0 | [1-9][0-9]*) (. [0-9]+)? ([eE] [+-]? [0-9]+)?`
    fn number(&mut self) -> Option<Value<'a>> {
        let start = self.rest;
        let _ = self.eat(b'-');
        match self.peek()? {
            b'0' => {
                self.take(1)?;
            }
            b'1'..=b'9' => {
                self.skip_while(|byte| byte.is_ascii_digit());
            }
            _ => return None,
        }
        if self.eat(b'.').is_some() {
            self.digits()?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.take(1)?;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.take(1)?;
            }
            self.digits()?;
        }
        let length = start.len().checked_sub(self.rest.len())?;
        start.get(..length).map(Value::Number)
    }

    /// At least one digit.
    fn digits(&mut self) -> Option<()> {
        (self.skip_while(|byte| byte.is_ascii_digit()) > 0).then_some(())
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn string(text: &str) -> Value<'_> {
        Value::String(text.as_bytes())
    }

    #[test]
    fn keys_and_values_are_slices_of_the_line() {
        let line = br#" {"a" : [1, -2.5e+3, true, false, null], "b\"c": "x\\y\u00e9", "d": {}} "#;
        let expected = Value::Object(vec![
            (
                &b"a"[..],
                Value::Array(vec![
                    Value::Number(b"1"),
                    Value::Number(b"-2.5e+3"),
                    Value::Literal(b"true"),
                    Value::Literal(b"false"),
                    Value::Literal(b"null"),
                ]),
            ),
            (&br#"b\"c"#[..], string(r"x\\y\u00e9")),
            (&b"d"[..], Value::Object(vec![])),
        ]);
        assert_eq!(parse(line), Some(expected));
    }

    #[test]
    fn any_value_can_stand_alone() {
        assert_eq!(parse(b"[]"), Some(Value::Array(vec![])));
        assert_eq!(parse(b"\t\"\"\r"), Some(string("")));
        assert_eq!(parse(b"0"), Some(Value::Number(b"0")));
        assert_eq!(parse(b"0.5E7"), Some(Value::Number(b"0.5E7")));
        assert_eq!(parse(b"12e-1"), Some(Value::Number(b"12e-1")));
        assert_eq!(parse(b"null"), Some(Value::Literal(b"null")));
    }

    #[test]
    fn invalid_lines_are_rejected() {
        let invalid: [&[u8]; 28] = [
            b"",
            b"   ",
            b"{",
            b"{\"a\"}",
            b"{\"a\":1,}",
            b"{\"a\":1 \"b\":2}",
            b"{a:1}",
            b"[1,]",
            b"[1 2]",
            b"[",
            b"\"open",
            b"\"bad \\x escape\"",
            b"\"short \\u12\"",
            b"\"bad \\u12g4\"",
            b"\"tab \t inside\"",
            b"\"ends in \\",
            b"tru",
            b"nul",
            b"falsy",
            b"01",
            b"-",
            b"1.",
            b"1e",
            b"1e+",
            b"+1",
            b"{} {}",
            b"\"\xff\"",
            b"\xef\xbb\xbf{}",
        ];
        for line in invalid {
            assert_eq!(parse(line), None, "{:?}", String::from_utf8_lossy(line));
        }
    }

    #[test]
    fn nesting_is_limited() {
        let nested = |depth: usize, open: &str, close: &str| {
            format!("{}{}", open.repeat(depth), close.repeat(depth)).into_bytes()
        };
        assert!(parse(&nested(MAX_DEPTH, "[", "]")).is_some());
        assert!(parse(&nested(MAX_DEPTH + 1, "[", "]")).is_none());
        assert!(parse(&nested(MAX_DEPTH, "{\"k\":[", "]}")).is_none());
        assert!(parse(&nested(100_000, "{\"k\":", "}")).is_none());
    }

    #[test]
    fn numbers_beyond_f64_are_kept_as_written() {
        assert_eq!(parse(b"1e310"), Some(Value::Number(b"1e310")));
        assert_eq!(parse(b"-1e400"), Some(Value::Number(b"-1e400")));
    }

    /// Whether `serde_json` reads `line` as a JSON value, or `None` when it rejects a number
    /// outside the range of `f64`: RFC 8259 allows those and this parser keeps them as
    /// written, so `serde_json` is no oracle for such a line.
    fn serde_json_reads(line: &[u8]) -> Option<bool> {
        match serde_json::from_slice::<serde_json::Value>(line) {
            Ok(_) => Some(true),
            Err(error) => (!error.to_string().starts_with("number out of range")).then_some(false),
        }
    }

    #[test]
    fn serde_json_is_no_oracle_for_numbers_beyond_f64() {
        assert_eq!(serde_json_reads(b"1e310"), None);
        assert_eq!(serde_json_reads(b"[-1e400]"), None);
        assert_eq!(serde_json_reads(b"[1e308, 1e-400]"), Some(true));
        assert_eq!(serde_json_reads(b"[1e308"), Some(false));
    }

    /// A byte of JSON text, now and then any byte.
    fn json_byte() -> impl Strategy<Value = u8> {
        let alphabet = b"{}[]\":, \t\r\n\\/0123456789.eE+-truefalsnbu\x01\xc3\xa9".to_vec();
        let other =
            any::<u8>().prop_filter("no surrogate escape", |&byte| byte != b'd' && byte != b'D');
        prop_oneof![9 => prop::sample::select(alphabet), 1 => other]
    }

    proptest! {
        /// Whatever serde_json reads as a JSON value from a line, this parser reads too, and
        /// the other way round. The bytes come from the characters of JSON, without `d` and
        /// `D`, so no lone surrogate escape (`\ud800`) is generated: serde_json rejects those.
        /// Lines where serde_json rejects a number outside the range of `f64` (`1e310`) are
        /// not compared, see [`serde_json_reads`].
        #[test]
        fn agrees_with_serde_json(line in prop::collection::vec(json_byte(), 0..40)) {
            let ours = parse(&line).is_some();
            let theirs = serde_json_reads(&line).unwrap_or(ours);
            prop_assert_eq!(ours, theirs);
        }

        /// Round trip: a JSON document written by serde_json parses, and its strings come
        /// back as the bytes between their quotes.
        #[test]
        fn strings_come_back_as_written(text in any::<String>()) {
            let line = serde_json::to_vec(&serde_json::json!({ "k": [text] }))
                .expect("a string serializes");
            let quoted = serde_json::to_vec(&text).expect("a string serializes");
            let inner = quoted
                .strip_prefix(b"\"")
                .and_then(|rest| rest.strip_suffix(b"\""))
                .expect("a quoted string");
            let expected = Value::Object(vec![(&b"k"[..], Value::Array(vec![Value::String(inner)]))]);
            prop_assert_eq!(parse(&line), Some(expected));
        }
    }
}
