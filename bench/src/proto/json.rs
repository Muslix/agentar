//! Splitting one line of JSON into its skeleton and its values, and filling a skeleton again:
//! on bytes, nothing decoded or normalised. Pure: knows no files.
//!
//! The skeleton is the line with every scalar value (string, number, `true`, `false`, `null`)
//! cut out and replaced by [`HOLE`]. Brackets, commas, colons, whitespace and keys stay as
//! written, in their order, duplicates included. A value is its bytes as written: a string with
//! its quotes and escapes, a number in its own notation. Each value has a path: the keys and
//! array levels from the top of the line down to it.
//!
//! The grammar is RFC 8259 JSON text, with one value per line and whitespace around it. The
//! bytes inside a string are not checked to be UTF-8: they are copied, never decoded.

/// Marks a cut-out value in a skeleton. A byte below 0x20 other than whitespace cannot stand
/// unescaped in JSON text, so a skeleton never holds it otherwise.
pub const HOLE: u8 = 0x00;
/// Path element: an object member, followed by its key as written between the quotes.
const KEY: u8 = 0x01;
/// Path element: an element of an array (every element of an array shares it).
const ITEM: u8 = 0x02;

/// A line of JSON split into its skeleton and its values, in line order, each with its path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Split<'a> {
    pub skeleton: Vec<u8>,
    pub values: Vec<(Vec<u8>, &'a [u8])>,
}

/// Splits a line that is one JSON value, and checks the way back: filling the skeleton with
/// the values, by path, must give every byte of the line again. `None` when the line is not
/// JSON or does not come back byte for byte; such a line is stored unchanged.
pub fn split(line: &[u8]) -> Option<Split<'_>> {
    let split = parse(line)?;
    let mut values = split.values.iter();
    let back = fill(&split.skeleton, |path| {
        let (at, value) = values.next()?;
        (at.as_slice() == path).then_some(*value)
    });
    (back.as_deref() == Some(line) && values.next().is_none()).then_some(split)
}

/// Fills the holes of a skeleton made by [`split`]: `value(path)` gives the next value of a
/// path. `None` when a value is missing or the skeleton is not one that [`split`] makes.
pub fn fill<V: AsRef<[u8]>>(
    skeleton: &[u8],
    mut value: impl FnMut(&[u8]) -> Option<V>,
) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(skeleton.len());
    walk(skeleton, |piece| {
        match piece {
            Piece::Bytes(bytes) => out.extend_from_slice(bytes),
            Piece::Hole(path) => out.extend_from_slice(value(path)?.as_ref()),
        }
        Some(())
    })?;
    Some(out)
}

/// Calls `value(path)` for each hole of a skeleton made by [`split`], in line order, without
/// building the line: what searching the values of a line needs. `None` when `value` gives
/// `None` or the skeleton is not one that [`split`] makes.
pub fn holes(skeleton: &[u8], mut value: impl FnMut(&[u8]) -> Option<()>) -> Option<()> {
    walk(skeleton, |piece| match piece {
        Piece::Bytes(_) => Some(()),
        Piece::Hole(path) => value(path),
    })
}

/// A piece of a skeleton as [`walk`] gives it.
enum Piece<'a> {
    /// Bytes of the line as written: brackets, keys, colons, commas, whitespace.
    Bytes(&'a [u8]),
    /// A hole, with the path of its value.
    Hole(&'a [u8]),
}

/// Calls `piece` for every piece of a skeleton made by [`split`], in line order, keeping track
/// of the path of each hole. `None` when `piece` gives `None` or the skeleton is not one that
/// [`split`] makes.
fn walk(skeleton: &[u8], mut piece: impl FnMut(Piece<'_>) -> Option<()>) -> Option<()> {
    let mut path = Vec::new();
    // The path length at each open object or array.
    let mut open = Vec::new();
    let mut rest = skeleton;
    while let Some((byte, tail)) = rest.split_first() {
        let one = std::slice::from_ref(byte);
        rest = tail;
        match *byte {
            HOLE => piece(Piece::Hole(&path))?,
            b'"' => {
                // Outside of values, the only strings are keys.
                let len = string_len(rest)?;
                path.truncate(*open.last()?);
                path.push(KEY);
                path.extend_from_slice(rest.get(..len)?);
                piece(Piece::Bytes(one))?;
                piece(Piece::Bytes(rest.get(..=len)?))?;
                rest = rest.get(len..)?.get(1..)?;
            }
            b'{' => {
                open.push(path.len());
                piece(Piece::Bytes(one))?;
            }
            b'[' => {
                open.push(path.len());
                path.push(ITEM);
                piece(Piece::Bytes(one))?;
            }
            b'}' | b']' => {
                path.truncate(open.pop()?);
                piece(Piece::Bytes(one))?;
            }
            _ => piece(Piece::Bytes(one))?,
        }
    }
    Some(())
}

/// What the parser expects next.
#[derive(Debug, Clone, Copy)]
enum Next {
    /// A value.
    Value,
    /// A key of the object whose path has this length.
    Key(usize),
    /// A comma or the end of the open object or array, or the end of the line.
    After,
}

/// Parses a line into its skeleton and values, without the check of [`split`].
fn parse(line: &[u8]) -> Option<Split<'_>> {
    let mut parser = Parser {
        rest: line,
        skeleton: Vec::with_capacity(line.len()),
        path: Vec::new(),
        values: Vec::new(),
        open: Vec::new(),
    };
    let mut next = Next::Value;
    loop {
        parser.whitespace();
        next = match (next, parser.open.last().copied()) {
            (Next::Value, _) => parser.value()?,
            (Next::Key(start), _) => parser.key(start)?,
            (Next::After, Some((close, start))) => parser.after(close, start)?,
            (Next::After, None) => break,
        };
    }
    parser.rest.is_empty().then_some(Split {
        skeleton: parser.skeleton,
        values: parser.values,
    })
}

/// An iterative parser (no recursion, so no nesting depth can overflow the stack).
struct Parser<'a> {
    /// The bytes not read yet.
    rest: &'a [u8],
    skeleton: Vec<u8>,
    /// The path of the value being read.
    path: Vec<u8>,
    values: Vec<(Vec<u8>, &'a [u8])>,
    /// Each open object or array: its closing byte and the length of its path.
    open: Vec<(u8, usize)>,
}

impl<'a> Parser<'a> {
    /// Takes the first `len` bytes of the rest (all of it when it is shorter).
    fn take(&mut self, len: usize) -> &'a [u8] {
        let (head, tail) = self.rest.split_at_checked(len).unwrap_or((self.rest, &[]));
        self.rest = tail;
        head
    }

    /// Copies the first `len` bytes of the rest to the skeleton.
    fn copy(&mut self, len: usize) {
        let head = self.take(len);
        self.skeleton.extend_from_slice(head);
    }

    /// Copies the whitespace at the start of the rest to the skeleton.
    fn whitespace(&mut self) {
        let len = self
            .rest
            .iter()
            .take_while(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r'))
            .count();
        self.copy(len);
    }

    fn value(&mut self) -> Option<Next> {
        let len = match *self.rest.first()? {
            b'{' => return Some(self.open(b'}')),
            b'[' => return Some(self.open(b']')),
            b'"' => string_len(self.rest.get(1..)?)?.checked_add(2)?,
            _ => scalar_len(self.rest)?,
        };
        let value = self.take(len);
        self.skeleton.push(HOLE);
        self.values.push((self.path.clone(), value));
        Some(Next::After)
    }

    /// Opens an object or array that ends with `close`.
    fn open(&mut self, close: u8) -> Next {
        let start = self.path.len();
        self.copy(1);
        self.open.push((close, start));
        self.whitespace();
        if self.rest.first() == Some(&close) {
            self.close(start);
            Next::After
        } else if close == b'}' {
            Next::Key(start)
        } else {
            self.path.push(ITEM);
            Next::Value
        }
    }

    /// Closes the innermost object or array, whose path has length `start`.
    fn close(&mut self, start: usize) {
        self.copy(1);
        self.open.pop();
        self.path.truncate(start);
    }

    /// A key and its colon; the key becomes the last element of the path.
    fn key(&mut self, start: usize) -> Option<Next> {
        let len = string_len(self.rest.strip_prefix(b"\"")?)?;
        self.copy(1);
        let key = self.take(len);
        self.skeleton.extend_from_slice(key);
        self.copy(1);
        self.path.truncate(start);
        self.path.push(KEY);
        self.path.extend_from_slice(key);
        self.whitespace();
        self.expect(b':')?;
        Some(Next::Value)
    }

    /// After a value: a comma or the end of the innermost object or array.
    fn after(&mut self, close: u8, start: usize) -> Option<Next> {
        let byte = *self.rest.first()?;
        if byte == close {
            self.close(start);
            return Some(Next::After);
        }
        self.expect(b',')?;
        Some(if close == b'}' {
            Next::Key(start)
        } else {
            Next::Value
        })
    }

    /// Copies `byte` when the rest starts with it.
    fn expect(&mut self, byte: u8) -> Option<()> {
        (self.rest.first() == Some(&byte)).then(|| self.copy(1))
    }
}

/// The length of the content of a string, `rest` starting after its opening quote. `None` when
/// the string does not end, holds a control character or an escape that JSON does not know.
fn string_len(rest: &[u8]) -> Option<usize> {
    let mut bytes = rest.iter().enumerate();
    while let Some((at, &byte)) = bytes.next() {
        match byte {
            b'"' => return Some(at),
            b'\\' => match *bytes.next()?.1 {
                b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => {}
                // A string ends with a quote, which is not a hex digit: four bytes are there.
                b'u' if bytes.by_ref().take(4).all(|(_, b)| b.is_ascii_hexdigit()) => {}
                _ => return None,
            },
            0x00..=0x1f => return None,
            _ => {}
        }
    }
    None
}

/// The length of the number or literal at the start of `rest`, `None` when there is none.
fn scalar_len(rest: &[u8]) -> Option<usize> {
    [&b"true"[..], b"false", b"null"]
        .into_iter()
        .find(|literal| rest.starts_with(literal))
        .map(<[u8]>::len)
        .or_else(|| number_len(rest))
}

/// The length of the number at the start of `rest`: `-`, an integer without leading zeros, an
/// optional fraction and an optional exponent.
fn number_len(rest: &[u8]) -> Option<usize> {
    let unsigned = rest.strip_prefix(b"-").unwrap_or(rest);
    let after_integer = match unsigned.split_first()? {
        (b'0', tail) => tail,
        (b'1'..=b'9', tail) => digits(tail),
        _ => return None,
    };
    let after_fraction = match after_integer.strip_prefix(b".") {
        Some(tail) => some_digits(tail)?,
        None => after_integer,
    };
    let after_exponent = match after_fraction.split_first() {
        Some((b'e' | b'E', tail)) => some_digits(
            tail.strip_prefix(b"+")
                .or(tail.strip_prefix(b"-"))
                .unwrap_or(tail),
        )?,
        _ => after_fraction,
    };
    rest.len().checked_sub(after_exponent.len())
}

/// The bytes after the digits at the start of `bytes`.
fn digits(bytes: &[u8]) -> &[u8] {
    let len = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
    bytes.get(len..).unwrap_or_default()
}

/// The bytes after the digits at the start of `bytes`; `None` when there is no digit.
fn some_digits(bytes: &[u8]) -> Option<&[u8]> {
    let rest = digits(bytes);
    (rest.len() < bytes.len()).then_some(rest)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// The skeleton with `_` for each hole, and the values as text, each after its path with
    /// `.key` for a member and `[]` for an array element.
    fn show(line: &str) -> Option<(String, Vec<String>)> {
        let split = split(line.as_bytes())?;
        let skeleton = String::from_utf8(split.skeleton)
            .unwrap()
            .replace(char::from(HOLE), "_");
        let values = split
            .values
            .iter()
            .map(|(path, value)| {
                let path = String::from_utf8(path.clone())
                    .unwrap()
                    .replace(char::from(KEY), ".")
                    .replace(char::from(ITEM), "[]");
                format!("{path}={}", String::from_utf8_lossy(value))
            })
            .collect();
        Some((skeleton, values))
    }

    /// What [`show`] gives for a line that splits.
    fn shown(skeleton: &str, values: &[&str]) -> (String, Vec<String>) {
        let values = values.iter().map(|v| (*v).to_owned()).collect();
        (skeleton.to_owned(), values)
    }

    #[test]
    fn values_leave_the_skeleton_with_their_path() {
        assert_eq!(
            show(r#"{"type":"user","n":1,"m":{"content":[{"text":"hi"},true]}}"#),
            Some(shown(
                r#"{"type":_,"n":_,"m":{"content":[{"text":_},_]}}"#,
                &[
                    r#".type="user""#,
                    ".n=1",
                    r#".m.content[].text="hi""#,
                    ".m.content[]=true",
                ]
            ))
        );
    }

    #[test]
    fn values_are_kept_as_written() {
        let line = r#"{"e":"caf\u00e9 \ud83d\ude00 a\/b\t\u001b[0m","n":[18446744073709551615,-0.0,1.50,6.02e23,1E+300,2e-7]}"#;
        assert_eq!(
            show(line),
            Some(shown(
                r#"{"e":_,"n":[_,_,_,_,_,_]}"#,
                &[
                    r#".e="caf\u00e9 \ud83d\ude00 a\/b\t\u001b[0m""#,
                    ".n[]=18446744073709551615",
                    ".n[]=-0.0",
                    ".n[]=1.50",
                    ".n[]=6.02e23",
                    ".n[]=1E+300",
                    ".n[]=2e-7",
                ]
            ))
        );
    }

    #[test]
    fn duplicate_keys_whitespace_and_empty_containers_stay_in_the_skeleton() {
        assert_eq!(
            show(" { \"a\" : 1 ,\t\"a\":null, \"b\": [ ], \"c\" :{} , \"d\":[[\"x\"]] }\r"),
            Some(shown(
                " { \"a\" : _ ,\t\"a\":_, \"b\": [ ], \"c\" :{} , \"d\":[[_]] }\r",
                &[".a=1", ".a=null", r#".d[][]="x""#]
            ))
        );
    }

    #[test]
    fn any_value_can_stand_alone() {
        assert_eq!(show(r#""s""#), Some(shown("_", &[r#"="s""#])));
        assert_eq!(show("false"), Some(shown("_", &["=false"])));
        assert_eq!(show("[1,{}]"), Some(shown("[_,{}]", &["[]=1"])));
        assert_eq!(show("{}"), Some(shown("{}", &[])));
    }

    #[test]
    fn keys_may_hold_escapes_and_any_bytes_above_0x1f() {
        let line = "{\"k\\\"\\u0041\u{e9}\":1}".as_bytes();
        let split = split(line).unwrap();
        assert_eq!(split.skeleton, b"{\"k\\\"\\u0041\xc3\xa9\":\0}");
        assert_eq!(split.values.len(), 1);
        // Bytes that are not UTF-8 are copied too.
        assert!(super::split(b"{\"\xff\":\"\xfe\"}").is_some());
    }

    #[test]
    fn lines_that_are_not_json_are_refused() {
        for line in [
            "",
            "   ",
            "{",
            "[1,",
            "[1 2]",
            "{\"a\"}",
            "{\"a\":1,}",
            "{\"a\" 1}",
            "{1:2}",
            "{\"a\":1]",
            "[1}",
            "{} {}",
            "{}x",
            "\"open",
            "\"tab\tinside\"",
            "\"\\x\"",
            "\"\\u12g4\"",
            "\"\\u12",
            "\"\\",
            "01",
            "-",
            "+1",
            "1.",
            "1.e5",
            "1e",
            "1e+",
            ".5",
            "tru",
            "nul",
            "True",
            "\u{feff}{}",
        ] {
            assert_eq!(show(line), None, "{line:?}");
        }
    }

    #[test]
    fn numbers_end_where_their_grammar_ends() {
        assert_eq!(number_len(b"0"), Some(1));
        assert_eq!(number_len(b"-12.5E-3,"), Some(8));
        assert_eq!(number_len(b"1e5x"), Some(3));
        assert_eq!(number_len(b"00"), Some(1));
        assert_eq!(number_len(b"x"), None);
        assert_eq!(scalar_len(b"null]"), Some(4));
    }

    #[test]
    fn fill_refuses_what_split_never_makes() {
        let none = |_: &[u8]| -> Option<&[u8]> { None };
        let one = |_: &[u8]| Some(&b"1"[..]);
        // A hole without a value, a key outside an object, a key that does not end, a
        // bracket that closes nothing.
        assert_eq!(fill(b"[\0]", none), None);
        assert_eq!(fill(b"\"k\":\0", one), None);
        assert_eq!(fill(b"{\"k", one), None);
        assert_eq!(fill(b"]", one), None);
        assert_eq!(fill(b"[\0, \0]", one), Some(b"[1, 1]".to_vec()));
    }

    /// Whether `line` comes back from its skeleton and values in line order, or is refused.
    fn exact_or_refused(line: &[u8]) -> bool {
        split(line).is_none_or(|split| {
            let mut values = split.values.iter().map(|(_, value)| *value);
            fill(&split.skeleton, |_| values.next()).as_deref() == Some(line)
        })
    }

    #[test]
    fn exact_or_refused_holds_for_both_kinds() {
        assert!(exact_or_refused(b"[0, {\"a\": \"b\"}]"));
        assert!(exact_or_refused(b"[0,"));
    }

    /// Any JSON value, as text with random whitespace, escapes and number notations.
    fn json_value() -> impl Strategy<Value = String> {
        let ws = prop::sample::select(vec!["", " ", "  ", "\t", "\r", " \r "]);
        let string = prop::collection::vec(
            prop_oneof![
                "[a-zA-Z0-9 .:/_-]{1,8}",
                Just("\\\"".to_owned()),
                Just("\\\\".to_owned()),
                Just("\\/".to_owned()),
                Just("\\n\\t\\r\\b\\f".to_owned()),
                "\\\\u[0-9a-fA-F]{4}",
                "[\u{80}-\u{10ffff}]{1,3}",
            ],
            0..4,
        )
        .prop_map(|parts| format!("\"{}\"", parts.concat()));
        let leaf = prop_oneof![
            Just("true".to_owned()),
            Just("false".to_owned()),
            Just("null".to_owned()),
            "-?(0|[1-9][0-9]{0,30})(\\.[0-9]{1,5})?([eE][+-]?[0-9]{1,3})?",
            string.clone(),
        ];
        leaf.prop_recursive(5, 48, 6, move |inner| {
            let member = (string.clone(), ws.clone(), inner.clone(), ws.clone())
                .prop_map(|(key, before, value, after)| format!("{key}{before}:{after}{value}"));
            prop_oneof![
                (prop::collection::vec(inner, 0..6), ws.clone())
                    .prop_map(|(items, ws)| format!("[{ws}{}]", items.join(&format!(",{ws}")))),
                (prop::collection::vec(member, 0..6), ws.clone())
                    .prop_map(|(members, ws)| format!("{{{}{ws}}}", members.join(","))),
            ]
        })
    }

    proptest! {
        #[test]
        fn any_json_line_comes_back(value in json_value(), before in "[ \t]{0,2}", after in "[ \t\r]{0,2}") {
            let line = format!("{before}{value}{after}");
            let split = split(line.as_bytes());
            prop_assert!(split.is_some());
        }

        #[test]
        fn any_bytes_are_split_exactly_or_refused(line in prop_oneof![
            prop::collection::vec(any::<u8>(), 0..64),
            // Bytes of JSON syntax, so that some of the lines are JSON.
            prop::collection::vec(prop::sample::select(b"{}[]\":, \t\r01e.-\\u\x00a".to_vec()), 0..12),
        ]) {
            prop_assert!(exact_or_refused(&line));
        }
    }
}
