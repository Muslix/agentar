use std::io::{ErrorKind, Read};

use proptest::prelude::*;

use super::*;

/// One format `f`, detected by the key `k`: `out` is a tool output anywhere, `content` next to
/// `"type":"tool_result"`.
const FORMATS: &str = r#"{"formats": [{"name": "f", "detect": ["k"], "tool_output": [
    {"field": "out"},
    {"field": "content", "sibling": "type", "equals": "tool_result"}
]}]}"#;

fn context() -> Context {
    Context {
        formats: Formats::parse(FORMATS).expect("valid formats"),
        seen: Seen::default(),
    }
}

/// The counts of the files, each counted as its own file in one run.
fn counts(files: &[&str]) -> Counts {
    let mut context = context();
    let mut counts = Counts::default();
    for (index, file) in files.iter().enumerate() {
        counts
            .add_file(&mut file.as_bytes(), index, &mut context)
            .expect("a byte slice reads without error");
    }
    counts
}

/// Bytes per class, in the order of [`Class::ALL`].
fn bytes(counts: &Counts) -> [u64; 9] {
    Class::ALL.map(|class| counts.bytes(class))
}

#[test]
fn every_byte_of_a_line_lands_in_one_class() {
    let line = r#"{"k":1,"out":{"code":0,"text":"done"},"n":3.5,"ok":true}"#;
    let counts = counts(&[&format!("{line}\n")]);
    // Tool output: 0, "done" (4), true is outside. Other: 1, 3.5, true.
    let mut expected = [0; 9];
    expected[Class::ToolOutput.index()] = 1 + 4;
    expected[Class::Other.index()] = 1 + 3 + 4;
    expected[Class::Syntax.index()] = line.len() as u64 + 1 - 13;
    assert_eq!(bytes(&counts), expected);
    assert_eq!(counts.total(), line.len() as u64 + 1);
    assert_eq!((counts.files, counts.lines), (1, 1));
    assert_eq!((counts.lines_not_json, counts.lines_without_format), (0, 0));
}

#[test]
fn rules_need_the_sibling_value_in_any_order() {
    let file = concat!(
        r#"{"k":0,"m":[{"content":"abc","type":"tool_result"},{"type":"text","content":"de"}]}"#,
        "\n"
    );
    let counts = counts(&[file]);
    assert_eq!(counts.bytes(Class::ToolOutput), 3);
    // "tool_result", "text", "de" and 0.
    assert_eq!(counts.bytes(Class::Other), 11 + 4 + 2 + 1);
}

#[test]
fn lines_without_a_format_have_no_tool_outputs() {
    let counts = counts(&["{\"out\":\"text\"}\n[1]\n"]);
    assert_eq!(counts.lines_without_format, 2);
    assert_eq!(counts.bytes(Class::ToolOutput), 0);
    assert_eq!(counts.bytes(Class::Other), 5);
}

#[test]
fn long_strings_seen_before_count_by_file() {
    let long = "x".repeat(LONG);
    let short = "y".repeat(LONG - 1);
    let first =
        format!("{{\"a\":\"{long}\",\"b\":\"{long}\",\"c\":\"{short}\",\"d\":\"{short}\"}}\n");
    let second = format!("[\"{long}\",\"{long}\"]");
    let counts = counts(&[&first, &second]);
    let long = LONG as u64;
    assert_eq!(counts.bytes(Class::RepeatedSameFile), long * 2);
    assert_eq!(counts.bytes(Class::RepeatedOtherFile), long);
    assert_eq!(counts.bytes(Class::Other), long + (long - 1) * 2);
    assert_eq!((counts.files, counts.lines), (2, 2));
}

#[test]
fn repeated_beats_tool_output_and_tool_output_beats_other() {
    let long = "z".repeat(LONG);
    let file = format!("{{\"k\":1,\"out\":\"{long}\"}}\n{{\"k\":1,\"out\":\"{long}\"}}\n");
    let counts = counts(&[&file]);
    assert_eq!(counts.bytes(Class::ToolOutput), LONG as u64);
    assert_eq!(counts.bytes(Class::RepeatedSameFile), LONG as u64);
}

#[test]
fn lines_that_are_not_json_count_with_every_byte() {
    let counts = counts(&["{\"k\":1}\n{broken\n\nlast"]);
    assert_eq!(counts.lines, 4);
    assert_eq!(counts.lines_not_json, 3);
    assert_eq!(counts.bytes(Class::NotJson), 8 + 1 + 4);
    assert_eq!(counts.bytes(Class::Syntax), 7);
    assert_eq!(counts.total(), 21);
}

#[test]
fn values_are_sorted_by_their_shape() {
    let uuid = "0F8fad5b-d9cb-469f-a165-70867728950e";
    let base64 = format!("{}Zz9", "QUJD".repeat(16));
    let data_uri = format!("data:image/png;base64,{base64}==");
    let line = format!(
        r#"{{"k":["{uuid}","2026-11-02T09:14:03.120Z",1762074843120000000,"{base64}","{data_uri}"]}}"#
    );
    let counts = counts(&[&line]);
    assert_eq!(counts.bytes(Class::Uuid), 36);
    assert_eq!(counts.bytes(Class::Timestamp), 24 + 19);
    assert_eq!(
        counts.bytes(Class::Base64),
        (base64.len() + data_uri.len()) as u64
    );
}

#[test]
fn base64_needs_length_mixed_case_digits_and_padding_at_the_end() {
    let good = format!("{}aZ9", "a".repeat(BASE64_MIN - 3));
    assert!(is_base64(good.as_bytes()));
    assert!(is_base64(format!("{good}=").as_bytes()));
    assert!(is_base64(format!("{good}==").as_bytes()));
    assert!(is_base64(
        format!("data:text/plain;base64,{good}").as_bytes()
    ));
    let bad = [
        good[1..].to_owned(),
        format!("{good}==="),
        format!("{good}=a"),
        format!("{good} "),
        "0123456789abcdef".repeat(4),
        "Abcdefgh".repeat(8),
        "ABCDEFG1".repeat(8),
        format!("data:text/plain,{good}"),
        format!("data:;base64{good}"),
    ];
    for text in bad {
        assert!(!is_base64(text.as_bytes()), "{text}");
    }
}

/// Base64 images count apart from the classes, in every line: the first one here is base64,
/// the same again in the next file is a long string seen before, the third is in a line cut off.
#[test]
fn images_count_apart_from_the_classes() {
    // A PNG file, then invented characters.
    let chars: String = "iVBORw0KGgoAAAAN"
        .chars()
        .chain("Ab0+/".chars().cycle())
        .take(1200)
        .collect();
    let image = format!(r#"{{"k":0,"source":{{"type":"base64","data":"{chars}"}}}}"#);
    let cut = format!(r#"{{"k":0,"data":"{chars}","#);
    let counts = counts(&[&format!("{image}\n"), &format!("{image}\n{cut}\n")]);
    assert_eq!(
        counts.images,
        Found {
            strings: 3,
            bytes: 3600
        }
    );
    assert_eq!(counts.bytes(Class::Base64), 1200);
    assert_eq!(counts.bytes(Class::RepeatedOtherFile), 1200);
    assert_eq!(counts.lines_not_json, 1);
    let mut total = Counts::default();
    total.merge(&counts);
    total.merge(&counts);
    assert_eq!(total.images.bytes, 7200);
}

#[test]
fn timestamps_are_iso_8601_date_and_time() {
    for text in [
        "2026-11-02T09:14:03",
        "2026-11-02 09:14:03",
        "2026-11-02T09:14:03.1Z",
        "2026-11-02T09:14:03.123456789+01:00",
        "2026-11-02T09:14:03-0530",
    ] {
        assert!(is_timestamp(text.as_bytes()), "{text}");
    }
    for text in [
        "2026-11-02",
        "2026-11-02T09:14",
        "2026-11-02X09:14:03",
        "2026/11/02T09:14:03",
        "2026-11-02T09-14-03",
        "2026-11-02T09:14:03.",
        "2026-11-02T09:14:03.5ZZ",
        "2026-11-02T09:14:03+1",
        "2026-11-02T09:14:03 ",
    ] {
        assert!(!is_timestamp(text.as_bytes()), "{text}");
    }
}

#[test]
fn uuids_are_8_4_4_4_12_hex_digits() {
    assert!(is_uuid(b"9d3e7b21-6a4f-4e0b-8c55-2f1a9e6d7b04"));
    assert!(!is_uuid(b"9d3e7b21-6a4f-4e0b-8c55-2f1a9e6d7b0"));
    assert!(!is_uuid(b"9d3e7b21-6a4f-4e0b-8c55-2f1a9e6d7b0g"));
    assert!(!is_uuid(b"9d3e7b21x6a4f-4e0b-8c55-2f1a9e6d7b04"));
}

#[test]
fn epoch_numbers_have_10_13_16_or_19_digits_up_to_2100() {
    for number in [
        "1762074843",
        "1762074843.5",
        "1762074843120",
        "1762074843120000",
        "1762074843120000000",
        "4102444799",
    ] {
        assert!(is_epoch(number.as_bytes()), "{number}");
    }
    for number in [
        "176207484",
        "17620748431",
        "4102444800",
        "-1762074843",
        "1762074843e3",
        "17620748431200000000",
        "812",
    ] {
        assert!(!is_epoch(number.as_bytes()), "{number}");
    }
}

#[test]
fn read_errors_are_returned() {
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(ErrorKind::PermissionDenied.into())
        }
    }
    let mut reader = io::BufReader::new(Broken);
    let err = Counts::default()
        .add_file(&mut reader, 0, &mut context())
        .expect_err("the error comes back");
    assert_eq!(err.kind(), ErrorKind::PermissionDenied);
}

#[test]
fn counters_saturate_instead_of_overflowing() {
    let mut full = counts(&["{}\n"]);
    full.files = u64::MAX;
    full.add(Class::Other, u64::MAX);
    full.merge(&counts(&["1\n"]));
    assert_eq!(full.files, u64::MAX);
    assert_eq!(full.bytes(Class::Other), u64::MAX);
    assert_eq!(full.total(), u64::MAX);
}

/// A JSON value with strings that may repeat across lines: short words, long strings,
/// timestamps, UUIDs and nesting.
fn value() -> impl Strategy<Value = serde_json::Value> {
    let long = prop::sample::select(vec!["a".repeat(LONG), "b".repeat(LONG + 5)]);
    let leaf = prop_oneof![
        any::<i64>().prop_map(serde_json::Value::from),
        any::<bool>().prop_map(serde_json::Value::from),
        ".{0,8}".prop_map(serde_json::Value::from),
        long.prop_map(serde_json::Value::from),
        Just(serde_json::Value::from("2026-11-02T09:14:03Z")),
        Just(serde_json::Value::from(
            "9d3e7b21-6a4f-4e0b-8c55-2f1a9e6d7b04"
        )),
    ];
    leaf.prop_recursive(3, 16, 4, |inner| {
        let key = prop::sample::select(vec!["k", "out", "content", "type", "x"]);
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..4).prop_map(serde_json::Value::from),
            prop::collection::btree_map(key.prop_map(str::to_owned), inner, 0..4)
                .prop_map(|map| serde_json::Value::Object(map.into_iter().collect())),
        ]
    })
}

proptest! {
    /// Every byte of every file lands in exactly one class: the classes add up to the bytes
    /// of the files, and the lines to the lines written, also with broken lines among them.
    #[test]
    fn classes_add_up_to_the_bytes(
        files in prop::collection::vec(
            prop::collection::vec(
                prop_oneof![
                    4 => value().prop_map(|value| value.to_string()),
                    1 => "[^\n]{0,10}",
                ],
                0..5,
            ),
            1..4,
        ),
    ) {
        let texts: Vec<String> = files.iter().map(|lines| lines.join("\n")).collect();
        let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
        let counts = counts(&refs);
        let bytes: usize = texts.iter().map(String::len).sum();
        let lines: usize = texts.iter().map(|text| text.split_inclusive('\n').count()).sum();
        prop_assert_eq!(counts.total(), bytes as u64);
        prop_assert_eq!(counts.lines, lines as u64);
        prop_assert_eq!(counts.files, files.len() as u64);
    }
}
