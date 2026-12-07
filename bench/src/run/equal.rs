//! Whether a file that did not come back byte-identical still holds the same JSON records:
//! reads two streams, prints nothing, keeps no line.
//!
//! Two JSONL files are JSON-equal when, after dropping blank lines (only spaces, tabs, carriage
//! returns), they have the same number of lines and each pair of lines is byte-identical or
//! both lines parse as JSON and give the same value. Values compare as `serde_json` reads them:
//! object keys in any order (a key given twice keeps its last value), strings after decoding
//! escapes, integers exactly up to 64 bits, other numbers as the nearest 64-bit float (`1.50`
//! equals `1.5`, `1e5` equals `100000.0`, `-1` does not equal `18446744073709551615`). A carriage
//! return before the newline and a missing final newline do not count where both lines parse
//! as JSON; lines that do not must be byte-identical, including those.

use std::io::{self, BufRead};

use serde_json::Value;

/// Whether `original` and `unpacked` hold the same JSON records in the same order.
pub fn json_equal(mut original: impl BufRead, mut unpacked: impl BufRead) -> io::Result<bool> {
    let (mut left, mut right) = (Vec::new(), Vec::new());
    loop {
        let more_left = record(&mut original, &mut left)?;
        let more_right = record(&mut unpacked, &mut right)?;
        match (more_left, more_right) {
            (false, false) => return Ok(true),
            (true, true) if same(&left, &right) => {}
            _ => return Ok(false),
        }
    }
}

/// Reads the next line that is not blank into `line`; false at the end.
fn record(reader: &mut impl BufRead, line: &mut Vec<u8>) -> io::Result<bool> {
    loop {
        line.clear();
        if reader.read_until(b'\n', line)? == 0 {
            return Ok(false);
        }
        if !line
            .iter()
            .all(|byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n'))
        {
            return Ok(true);
        }
    }
}

/// Two lines are the same when their bytes are, or both are JSON with the same value.
fn same(left: &[u8], right: &[u8]) -> bool {
    left == right || parse(left).is_some_and(|value| parse(right) == Some(value))
}

fn parse(line: &[u8]) -> Option<Value> {
    serde_json::from_slice(line).ok()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn equal(original: &str, unpacked: &str) -> bool {
        json_equal(original.as_bytes(), unpacked.as_bytes()).expect("in memory")
    }

    /// The cases of the round-trip check in docs/competitors.md, as clp-s changes them, and a
    /// few that must stay different.
    #[test]
    fn cases_of_the_round_trip_check() {
        let same = [
            ("{\"a\": 1, \"b\" : [1, 2]}\n", "{\"a\":1,\"b\":[1,2]}\n"),
            (
                "{\"t\":\"caf\\u00e9 \\u2603\",\"e\":\"\\ud83d\\ude00\"}\n",
                "{\"t\":\"café ☃\",\"e\":\"😀\"}\n",
            ),
            ("{\"p\":\"a\\/b\"}\n", "{\"p\":\"a/b\"}\n"),
            ("{\"x\":1.50,\"y\":1e5}\n", "{\"x\":1.5,\"y\":100000.0}\n"),
            ("{\"z\":1,\"a\":2}\n", "{\"a\":2,\"z\":1}\n"),
            ("{\"a\":1}\r\n", "{\"a\":1}\n"),
            ("{\"a\":1}", "{\"a\":1}\n"),
            ("{\"a\":1}\n\n \t\r\n{\"a\":2}\n", "{\"a\":1}\n{\"a\":2}\n"),
            ("not json\n", "not json\n"),
            ("", "\n"),
        ];
        for (original, unpacked) in same {
            assert!(equal(original, unpacked), "{original:?} vs {unpacked:?}");
            assert!(equal(unpacked, original), "{unpacked:?} vs {original:?}");
        }
        let different = [
            ("{\"m\":18446744073709551615}\n", "{\"m\":-1}\n"),
            ("{\"i\":1}\n{\"i\":2}\n", "{\"i\":2}\n{\"i\":1}\n"),
            ("{\"i\":1}\n{\"i\":2}\n", "{\"i\":1}\n"),
            ("{\"a\":1}\n", "{\"a\":\"1\"}\n"),
            ("not json\n", "not  json\n"),
            ("not json\r\n", "not json\n"),
            ("not json", "not json\n"),
            ("{\"a\":1}\n", "{\"a\":1}\nx"),
            ("{\"a\":1}\n", ""),
        ];
        for (original, unpacked) in different {
            assert!(!equal(original, unpacked), "{original:?} vs {unpacked:?}");
            assert!(!equal(unpacked, original), "{unpacked:?} vs {original:?}");
        }
    }

    #[test]
    fn a_read_error_is_an_error() {
        struct Broken;
        impl io::Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("broken"))
            }
        }
        let broken = io::BufReader::new(Broken);
        let err = json_equal(&b"{}\n"[..], broken).expect_err("read error");
        assert_eq!(err.to_string(), "broken");
    }

    /// JSON values without floats, which have no exact text form to compare.
    fn value() -> impl Strategy<Value = Value> {
        let leaf = prop_oneof![
            Just(Value::Null),
            any::<bool>().prop_map(Value::Bool),
            any::<i64>().prop_map(Value::from),
            any::<u64>().prop_map(Value::from),
            any::<String>().prop_map(Value::String),
        ];
        leaf.prop_recursive(3, 24, 4, |inner| {
            prop_oneof![
                prop::collection::vec(inner.clone(), 0..4).prop_map(Value::Array),
                prop::collection::btree_map(any::<String>(), inner, 0..4)
                    .prop_map(|map| Value::Object(map.into_iter().collect())),
            ]
        })
    }

    proptest! {
        /// The records written compactly come back equal when they are written with spaces,
        /// CRLF, blank lines and no final newline, and differ when one record changes.
        #[test]
        fn reformatted_records_are_equal(records in prop::collection::vec(value(), 1..6), at in any::<prop::sample::Index>()) {
            let compact: Vec<String> = records.iter().map(Value::to_string).collect();
            let original = compact.join("\n") + "\n";
            let reformatted = compact
                .iter()
                .map(|line| format!(" {line}\t"))
                .collect::<Vec<_>>()
                .join("\r\n\r\n");
            prop_assert!(equal(&original, &reformatted));
            prop_assert!(equal(&original, &original));
            let mut changed = compact.clone();
            let index = at.index(changed.len());
            changed[index] = format!("[{}]", changed[index]);
            prop_assert!(!equal(&original, &changed.join("\n")));
        }
    }
}
