use std::fmt::Write as _;

use proptest::prelude::*;

use super::*;

/// `value` after [`cut`]: the text and the description of its runs. Checks that [`join`] gives
/// `value` back from them and takes the whole description.
fn cut_bytes(value: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let (mut text, mut runs) = (b"<".to_vec(), b"<".to_vec());
    cut(value, &mut text, &mut runs);
    assert_eq!(text.remove(0), b'<', "cut appends to the text");
    assert_eq!(runs.remove(0), b'<', "cut appends to the runs");
    let mut rest = runs.as_slice();
    assert_eq!(join(&text, &mut rest).as_deref(), Some(value));
    assert_eq!(rest, b"");
    (text, runs)
}

/// [`cut_bytes`] for a value written as a Rust string.
fn cut_value(value: &str) -> (String, Vec<u8>) {
    let (text, runs) = cut_bytes(value.as_bytes());
    (String::from_utf8(text).unwrap(), runs)
}

/// Invented values with runs, each with the text that [`cut`] leaves of it.
const FOUND: [(&str, &str, &str); 9] = [
    (
        "cat-n",
        r#""     1\tfn main() {\n     2\t    run();\n     3\t}\n""#,
        r#""fn main() {\n    run();\n}\n""#,
    ),
    (
        "unpadded-after-a-line",
        r#""Here it is:\n12\tlet a = 1;\n13\tlet b = 2;\n14\tlet c = 3;""#,
        r#""Here it is:\nlet a = 1;\nlet b = 2;\nlet c = 3;""#,
    ),
    ("arrow", r#""     8→a\n     9→b\n    10→c""#, r#""a\nb\nc""#),
    (
        "escaped-arrow-up-to-the-quote",
        r#""1\u2192x\n2\u2192y\n3\u2192z\n4\u2192""#,
        r#""x\ny\nz\n""#,
    ),
    (
        "jump",
        r#""     1\ta\n     2\tb\n     3\tc\n    40\td\n    41\te\n    42\tf""#,
        r#""a\nb\nc\nd\ne\nf""#,
    ),
    (
        "gap",
        r#""1\ta\n2\tb\n3\tc\n...\n10\tj\n11\tk\n12\tl\n""#,
        r#""a\nb\nc\n...\nj\nk\nl\n""#,
    ),
    (
        "wider-numbers",
        r#""    98\ta\n    99\tb\n   100\tc\n   101\td""#,
        r#""a\nb\nc\nd""#,
    ),
    (
        "as-wide-as-the-width",
        r#"" 9\ta\n10\tb\n11\tc\r\n""#,
        r#""a\nb\nc\r\n""#,
    ),
    (
        "escapes-in-lines",
        r#""1\t\\n\\t\n2\t\"x\"\n3\t\u00e9\\""#,
        r#""\\n\\t\n\"x\"\n\u00e9\\""#,
    ),
];

#[test]
fn file_views_lose_their_line_numbers() {
    for (name, value, text) in FOUND {
        assert_eq!(cut_value(value).0, text, "{name}");
    }
}

/// The bytes that describe the runs of each value of [`FOUND`], one line per value: its name,
/// its length, the length of its text, the description in hex.
fn described() -> String {
    let mut out = String::new();
    for (name, value, _) in FOUND {
        let (text, runs) = cut_value(value);
        write!(out, "{name} {} {} ", value.len(), text.len()).unwrap();
        for byte in runs {
            write!(out, "{byte:02x}").unwrap();
        }
        out.push('\n');
    }
    out
}

/// The description of runs stays as it is (`tests/golden/proto-views.txt`).
#[test]
fn the_description_of_runs_stays_as_it_is() {
    let golden = include_str!("../../../tests/golden/proto-views.txt");
    assert_eq!(described(), golden);
}

#[test]
fn other_lines_keep_their_numbers() {
    let wide: Vec<String> = (1..=3).map(|number| format!("{number:>33}\\tx")).collect();
    let wide = format!("\"{}\"", wide.join("\\n"));
    let kept = [
        r#""1\ta\n2\tb""#,
        r#""01\ta\n02\tb\n03\tc""#,
        r#""1\ta\n3\tb\n5\tc""#,
        r#""3\ta\n2\tb\n1\tc""#,
        r#""1\ta\n2→b\n3\tc""#,
        r#""1\\ta\n2\\tb\n3\\tc""#,
        r#""1:a\n2:b\n3:c""#,
        r#""1 a\n2 b\n3 c""#,
        r#""1  \ta\n2  \tb\n3  \tc""#,
        r#""  \ta\n  \tb\n  \tc""#,
        r#""1\ta\\n2\tb\\n3\tc""#,
        r#""1\ta\r2\tb\r3\tc""#,
        r#""1\ta\u000a2\tb\u000a3\tc""#,
        r#""9\ta\n 10\tb\n 11\tc""#,
        r"1\ta\n2\tb\n3\tc",
        "",
        &wide,
    ];
    for value in kept {
        assert_eq!(cut_value(value), (value.to_owned(), vec![0]), "{value}");
    }
}

#[test]
fn numbers_end_at_the_largest_one() {
    let lines = |first: usize| {
        let numbers: Vec<String> = (0..3)
            .map(|line| match first.checked_add(line) {
                Some(number) => format!("{number}\\tx"),
                None => "18446744073709551616\\tx".to_owned(),
            })
            .collect();
        format!("\"{}\"", numbers.join("\\n"))
    };
    let (text, runs) = cut_value(&lines(usize::MAX.saturating_sub(2)));
    assert_eq!(text, r#""x\nx\nx""#);
    assert_eq!(runs.len(), 15);
    let kept = lines(usize::MAX.saturating_sub(1));
    assert_eq!(cut_value(&kept), (kept.clone(), vec![0]));
}

#[test]
fn every_separator_has_its_index_as_code() {
    for (index, separator) in Separator::ALL.into_iter().enumerate() {
        assert_eq!(usize::from(separator.code()), index);
    }
}

#[test]
fn broken_descriptions_are_refused() {
    let three = br#""a\nb\nc""#;
    let run = |before: u8, value: u8, width: u8, separator: u8, count: u8| {
        vec![1, before, value, width, separator, count]
    };
    let mut overflow = vec![1, 0];
    Number {
        value: usize::MAX,
        width: 0,
        separator: Separator::Tab,
    }
    .put(&mut overflow);
    overflow.push(2);
    let mut second = run(0, 1, 0, 0, 1);
    second[0] = 2;
    put_len(&mut second, usize::MAX);
    second.extend([1, 0, 0, 1]);
    let refused: [(&[u8], Vec<u8>); 9] = [
        (three, vec![]),
        (b"a\\nb\\nc", run(0, 1, 0, 0, 3)),
        (three, run(3, 1, 0, 0, 1)),
        (three, run(0, 1, 0, 0, 4)),
        (three, run(0, 1, 33, 0, 3)),
        (three, run(0, 1, 0, 3, 3)),
        (three, vec![1, 0, 1, 0]),
        (three, overflow),
        (three, second),
    ];
    for (text, runs) in refused {
        assert_eq!(join(text, &mut runs.as_slice()), None, "{runs:?}");
    }
    assert_eq!(join(b"a", &mut &[0][..]), Some(b"a".to_vec()));
    assert_eq!(
        join(three, &mut run(0, 1, 32, 0, 3).as_slice()).map(|value| value.len()),
        // Three fields of 31 spaces, a digit and `\t`.
        Some(three.len().saturating_add(102))
    );
}

#[test]
fn the_probe_keeps_a_value_that_would_not_come_back() {
    let value = br#""1\ta\n2\tb\n3\tc""#;
    let wrong = (br#""a\nb\nc""#.to_vec(), vec![1, 0, 2, 0, 0, 3]);
    assert_eq!(checked(value, wrong), (value.to_vec(), vec![0]));
    let right = (br#""a\nb\nc""#.to_vec(), vec![1, 0, 1, 0, 0, 3]);
    assert_eq!(checked(value, right.clone()), right);
}

/// A piece of a line as written in a JSON string: a character or a whole escape, but never the
/// escape `\n`, so that it does not end the line.
fn piece() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec![
        "a", "Z", "{", " ", "0", "7", "n", "t", "\\t", "\\\\", "\\\"", "\\r", "\\/", "→",
        "\\u2192", "\\u00e9", "é",
    ])
}

/// What follows a line number.
fn content() -> impl Strategy<Value = String> {
    prop::collection::vec(piece(), 0..10).prop_map(|pieces| pieces.concat())
}

/// A line that does not start with a number.
fn text_line() -> impl Strategy<Value = String> {
    (
        prop::sample::select(vec!["a", "Z", "{", "\\\"", "é"]),
        content(),
    )
        .prop_map(|(first, rest)| format!("{first}{rest}"))
}

/// Lines of a file view.
#[derive(Debug, Clone)]
enum Block {
    /// Lines without numbers.
    Text(Vec<String>),
    /// Lines with numbers from `first` on in one form, each with its content.
    Numbered {
        first: Number,
        contents: Vec<String>,
    },
}

fn block() -> impl Strategy<Value = Block> {
    let number = (
        prop_oneof![
            0_usize..200,
            990_usize..1_010,
            99_990_usize..100_010,
            999_990_usize..1_000_010
        ],
        prop::sample::select(vec![0_usize, 1, 3, 6, 8]),
        prop::sample::select(Separator::ALL.to_vec()),
    )
        .prop_map(|(value, width, separator)| Number {
            value,
            width,
            separator,
        });
    prop_oneof![
        prop::collection::vec(text_line(), 1..3).prop_map(Block::Text),
        (number, prop::collection::vec(content(), 1..7))
            .prop_map(|(first, contents)| Block::Numbered { first, contents }),
    ]
}

/// The view of `blocks` as a string value (with a line break after the last line if
/// `trailing`), the value without the numbers of every numbered block of at least
/// [`MIN_LINES`] lines, and the number of these blocks. A numbered block that would go on with
/// the numbers of the one right before it starts one number later instead (a jump), so that
/// each block is its own run.
fn view(blocks: &[Block], trailing: bool) -> (String, String, usize) {
    let (mut lines, mut stripped, mut runs) = (Vec::new(), Vec::new(), 0_usize);
    let mut next = None;
    for block in blocks {
        match block {
            Block::Text(text) => {
                lines.extend(text.iter().cloned());
                stripped.extend(text.iter().cloned());
                next = None;
            }
            Block::Numbered { first, contents } => {
                let jump = usize::from(next == Some(first.value));
                let first = first.plus(jump).unwrap();
                let found = contents.len() >= MIN_LINES;
                runs = runs.saturating_add(usize::from(found));
                for (line, content) in (0..).zip(contents) {
                    let field = String::from_utf8(first.plus(line).unwrap().field()).unwrap();
                    lines.push(format!("{field}{content}"));
                    let kept = if found { "" } else { field.as_str() };
                    stripped.push(format!("{kept}{content}"));
                }
                next = first.plus(contents.len()).map(|number| number.value);
            }
        }
    }
    let end = if trailing { "\\n" } else { "" };
    let value = |lines: &[String]| format!("\"{}{end}\"", lines.join("\\n"));
    (value(&lines), value(&stripped), runs)
}

proptest! {
    #[test]
    fn any_bytes_come_back(quoted in any::<bool>(), bytes in prop::collection::vec(any::<u8>(), 0..200)) {
        let mut value = if quoted { b"\"".to_vec() } else { Vec::new() };
        value.extend(bytes);
        cut_bytes(&value);
    }

    #[test]
    fn any_string_comes_back(
        pieces in prop::collection::vec(
            prop::sample::select(vec![
                "\\n", "\\t", "1", "2", "3", "10", " ", "  ", "→", "\\u2192", "\\\\", "n", "\"", "a",
            ]),
            0..80,
        ),
    ) {
        cut_bytes(format!("\"{}\"", pieces.concat()).as_bytes());
    }

    #[test]
    fn file_views_are_found(blocks in prop::collection::vec(block(), 1..8), trailing in any::<bool>()) {
        let (value, stripped, runs) = view(&blocks, trailing);
        prop_assert_eq!(find(value.as_bytes()).len(), runs);
        prop_assert_eq!(cut_value(&value).0, stripped);
    }

    #[test]
    fn any_description_is_read_without_a_crash(
        text in prop::collection::vec(prop::sample::select(b"\"\\nt1 a".to_vec()), 0..40),
        runs in prop::collection::vec(0_u8..6, 0..16),
    ) {
        let value = join(&text, &mut runs.as_slice());
        prop_assert!(value.is_none_or(|value| value.len() >= text.len()));
    }
}
