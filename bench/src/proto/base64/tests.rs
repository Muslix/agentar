use proptest::prelude::*;

use super::*;

/// A string value as written: `prefix`, then `text`, in quotes.
fn value(prefix: &str, text: &str) -> Vec<u8> {
    format!("\"{prefix}{text}\"").into_bytes()
}

/// `value` after [`cut`] and [`join`]: the text without the runs and the runs, joined again.
fn through_streams(value: &[u8], runs: &[Run]) -> Vec<u8> {
    let (mut text, mut binary) = (Vec::new(), Vec::new());
    cut(value, runs, &mut text, &mut binary);
    let mut rest = binary.as_slice();
    let back = join(&text, &mut rest).unwrap();
    assert_eq!(rest, b"");
    back
}

/// The form of base64 on one line of the standard alphabet.
const PLAIN: Form = Form {
    url: false,
    padded: true,
    escaped_slash: false,
    lines: None,
};

/// `head` and then the bytes 0 to 255, `copies` times.
fn file(head: &[u8], copies: usize) -> Vec<u8> {
    let mut bytes = head.to_vec();
    for _ in 0..copies {
        bytes.extend(0_u8..=255);
    }
    bytes
}

/// Lines of `width` characters broken by `\n` (or `\r\n`), with a break at the end or not.
fn wrapped(width: usize, crlf: bool, trailing: bool) -> Lines {
    Lines {
        width,
        crlf,
        trailing,
    }
}

#[test]
fn base64_alone_or_after_a_data_prefix_becomes_binary() {
    let binary: Vec<u8> = (0_u8..=255).collect();
    let text = String::from_utf8(encode(&binary, PLAIN)).unwrap();
    assert!(text.ends_with("+/w=="), "{text}");
    for prefix in ["", "data:image/png;base64,"] {
        let written = value(prefix, &text);
        let runs = find(&written);
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].start, prefix.len().saturating_add(1));
        assert_eq!(runs[0].end, written.len().saturating_sub(1));
        assert_eq!(runs[0].binary, binary);
        assert_eq!(runs[0].format(), None);
        assert_eq!(through_streams(&written, &runs), written);
    }
    assert_eq!(encode(b"ab", PLAIN), b"YWI=");
    assert_eq!(decode(b"YWI=", false), Some(b"ab".to_vec()));
}

/// Every form of base64 the block takes, on the same bytes, comes back as written.
#[test]
fn every_form_comes_back_as_written() {
    let binary = file(b"", 1);
    let forms = [
        (false, false, false, None, "+/w"),
        (true, false, false, None, "-_w"),
        (true, true, false, None, "-_w=="),
        (false, true, true, None, "+\\/w=="),
        (false, true, false, Some(wrapped(76, false, false)), "+/w=="),
        (
            false,
            true,
            false,
            Some(wrapped(64, true, true)),
            "+/w==\\r\\n",
        ),
        (
            false,
            false,
            true,
            Some(wrapped(60, false, true)),
            "+\\/w\\n",
        ),
    ];
    for (url, padded, escaped_slash, lines, end) in forms {
        let form = Form {
            url,
            padded,
            escaped_slash,
            lines,
        };
        let text = encode(&binary, form);
        let shown = String::from_utf8_lossy(&text).into_owned();
        assert!(shown.ends_with(end), "{shown}");
        assert_eq!(read(&text), Some((form, binary.clone())), "{shown}");
        let written = value("", &shown);
        let runs = find(&written);
        assert_eq!(runs.len(), 1, "{shown}");
        assert_eq!(through_streams(&written, &runs), written);
    }
    assert_eq!(
        encode(
            &binary,
            Form {
                lines: Some(wrapped(4, false, false)),
                ..PLAIN
            }
        )
        .get(..10),
        Some(&b"AAEC\\nAwQF"[..])
    );
}

#[test]
fn other_strings_stay_text() {
    let long = "aGk1".repeat(16);
    assert_eq!(find(&value("", &long)).len(), 1);
    assert_eq!(find(&value("", &format!("{long}QUI_"))).len(), 1);
    let refused = [
        value("", &"aGk1".repeat(15)),
        value("", &"QUJD".repeat(16)),
        value("", &"0123456789abcdef".repeat(4)),
        value("", &format!("{long}Q")),
        value("", &format!("{long}Q===")),
        value("", &format!("{long}QUJ=")),
        value("", &format!("{long}====")),
        value("", &format!("QU=1{long}")),
        value("", &format!("{long}+/-_")),
        value("", &format!("aGk1\\naGk\\n{long}")),
        value("", &format!("{long}\\r")),
        value("", &format!("{long}\\\\")),
        value("data:text/plain,", &long),
        value("data:image/png;base64", &long),
        long.clone().into_bytes(),
        format!("\"{long}").into_bytes(),
    ];
    for written in refused {
        let text = String::from_utf8_lossy(&written).into_owned();
        assert_eq!(find(&written), Vec::new(), "{text}");
    }
    assert_eq!(read(format!("\\n{long}").as_bytes()), None);
}

/// Images inside a longer string: in JSON escaped inside a tool output, in a data URL inside
/// Markdown, after a line break, and cut off; base64 that is no image stays text there.
#[test]
fn images_inside_a_string_become_binary() {
    let png = file(b"\x89PNG\r\n\x1a\n", 1);
    let jpeg = file(b"\xff\xd8\xff\xe0", 1);
    let gif = file(b"GIF89a", 1);
    let webp = file(b"RIFF\0\0\0\0WEBPVP8 ", 1);
    let text = |bytes: &[u8], form: Form| String::from_utf8(encode(bytes, form)).unwrap();
    let url = Form {
        url: true,
        padded: false,
        ..PLAIN
    };
    let escaped = Form {
        escaped_slash: true,
        ..PLAIN
    };
    let (png_text, jpeg_text) = (text(&png, PLAIN), text(&jpeg, escaped));
    let (gif_text, webp_text) = (text(&gif, url), text(&webp, PLAIN));
    let not_image = text(&file(b"", 1), PLAIN);
    let written = value(
        "",
        &format!(
            "out: [{{\\\"data\\\":\\\"{png_text}\\\"}},{{\\\"image_url\\\":\\\"data:image/jpeg;base64,{jpeg_text}\\\"}}]\\n![a](data:image/gif;base64,{gif_text}) \\n{webp_text}\\n {not_image}",
        ),
    );
    let runs = find(&written);
    let formats: Vec<Option<Format>> = runs.iter().map(Run::format).collect();
    let found = [Format::Png, Format::Jpeg, Format::Gif, Format::Webp].map(Some);
    assert_eq!(formats, found);
    for (run, bytes) in runs.iter().zip([&png, &jpeg, &gif, &webp]) {
        assert_eq!(&run.binary, bytes);
    }
    assert_eq!(through_streams(&written, &runs), written);

    let cut_off = &png_text[..png_text.len().saturating_sub(3)];
    let written = value("data:image/png;base64,", cut_off);
    let runs = find(&written);
    assert_eq!(runs.len(), 1);
    let left = written.len().saturating_sub(runs[0].end);
    assert_eq!(left, cut_off.len().rem_euclid(4).saturating_add(1));
    assert_eq!(through_streams(&written, &runs), written);

    let short = value("x ", &png_text[..60]);
    let few_chars = value("x ", &format!("i{}abc", "\\r".repeat(40)));
    for written in [short, few_chars] {
        let shown = String::from_utf8_lossy(&written).into_owned();
        assert_eq!(find(&written), Vec::new(), "{shown}");
    }
}

/// Text on lines of its own around an image stays text, also when it is base64 itself, and
/// an image followed by more base64 on its line keeps its whole groups, also with escaped
/// slashes.
#[test]
fn lines_around_an_image_and_base64_right_after_it() {
    let png = file(b"\x89PNG\r\n\x1a\n", 1);
    let jpeg = file(b"\xff\xd8\xff\xe0", 1);
    let text = |bytes: &[u8], form: Form| String::from_utf8(encode(bytes, form)).unwrap();
    let png_text = text(&png, PLAIN);
    let escaped = Form {
        escaped_slash: true,
        ..PLAIN
    };
    let jpeg_lines = Form {
        lines: Some(wrapped(76, false, false)),
        ..escaped
    };
    let whole = [
        (
            format!("see shot.png\\n{png_text}\\nDone"),
            &png,
            "\\nDone\"",
        ),
        (format!("x\\\\n{png_text}"), &png, "\""),
        (
            format!("x {}\\nDone", text(&jpeg, jpeg_lines)),
            &jpeg,
            "\\nDone\"",
        ),
        (format!("x {}Q", text(&jpeg, escaped)), &jpeg, "Q\""),
    ];
    for (inner, bytes, after) in whole {
        let written = value("", &inner);
        let runs = find(&written);
        assert_eq!(runs.len(), 1, "{inner}");
        assert_eq!(&runs[0].binary, bytes);
        assert_eq!(&written[runs[0].end..], after.as_bytes());
        assert_eq!(through_streams(&written, &runs), written);
    }
}

/// An image in lines cut off in the middle of a group of four keeps its whole lines, and its
/// cut-off last line stays text. Whole lines that end inside a group (30 characters a line)
/// do not come back here, so it keeps its whole groups, and its last characters stay text.
#[test]
fn an_image_cut_off_in_lines_keeps_its_whole_lines() {
    let jpeg = file(b"\xff\xd8\xff\xe0", 1);
    for (width, keeps_lines) in [(76, true), (30, false)] {
        let form = Form {
            escaped_slash: true,
            lines: Some(wrapped(width, false, false)),
            ..PLAIN
        };
        let text = String::from_utf8(encode(&jpeg, form)).unwrap();
        let cut_off = &text[..text.len().saturating_sub(3)];
        let count = chars(cut_off.as_bytes()).len();
        // The characters kept as bytes: its whole lines, or its whole groups of four.
        let kept = if keeps_lines {
            cut_off.matches("\\n").count().saturating_mul(width)
        } else {
            count.saturating_sub(count.rem_euclid(4))
        };
        let (end, _) = letters(cut_off.as_bytes()).take(kept).last().unwrap();
        let written = value("x ", cut_off);
        let runs = find(&written);
        assert_eq!(runs.len(), 1, "{width}");
        let bytes = kept.div_euclid(4).saturating_mul(3);
        assert_eq!(runs[0].binary, jpeg[..bytes], "{width}");
        let after = format!("{}\"", &cut_off[end..]);
        assert_eq!(&written[runs[0].end..], after.as_bytes(), "{width}");
        assert_eq!(through_streams(&written, &runs), written);
    }
}

/// Padding split over two lines belongs to the image, also right after its first line: the
/// 352 characters of this image end in `=\n=` at both widths.
#[test]
fn padding_over_two_lines_belongs_to_the_image() {
    let gif = file(b"GIF89a", 1);
    for width in [27, 351] {
        let form = Form {
            lines: Some(wrapped(width, false, false)),
            ..PLAIN
        };
        let text = String::from_utf8(encode(&gif, form)).unwrap();
        assert!(text.ends_with("=\\n="), "{text}");
        for after in [" y", "\\nDone"] {
            let written = value("x ", &format!("{text}{after}"));
            let runs = find(&written);
            assert_eq!(runs.len(), 1, "{width} {after}");
            assert_eq!(runs[0].binary, gif, "{width} {after}");
            assert_eq!(&written[runs[0].end..], format!("{after}\"").as_bytes());
            assert_eq!(through_streams(&written, &runs), written);
        }
    }
}

#[test]
fn breaks_at_either_end_of_a_run_stay_text() {
    assert_eq!(trimmed(b"\\n\\rab\\nc\\r\\n"), (4, 9));
    assert_eq!(trimmed(b"\\n\\n"), (4, 4));
    assert_eq!(run_len(b"ab\\/c\\nd\\\"e"), 8);
}

/// Every form comes back from its bytes; broken forms are refused.
#[test]
fn forms_come_back_from_their_bytes() {
    for (form, len) in [
        (PLAIN, 1),
        (
            Form {
                url: true,
                escaped_slash: true,
                lines: Some(wrapped(200, true, true)),
                ..PLAIN
            },
            3,
        ),
        (
            Form {
                padded: false,
                lines: Some(wrapped(76, false, false)),
                ..PLAIN
            },
            2,
        ),
    ] {
        let mut bytes = Vec::new();
        form.put(&mut bytes);
        assert_eq!(bytes.len(), len);
        let mut rest = bytes.as_slice();
        assert_eq!(Form::take(&mut rest), Some(form));
        assert_eq!(rest, b"");
    }
    for broken in [&b""[..], b"\x40", b"\x10", b"\x20", b"\x08\x00", b"\x08"] {
        assert_eq!(Form::take(&mut &broken[..]), None, "{broken:?}");
    }
    for (text, binary) in [(&b"ab"[..], &b"\x01\x05"[..]), (b"", b"\x01\x00\x40")] {
        assert_eq!(join(text, &mut &binary[..]), None, "{binary:?}");
    }
}

/// Bytes written in `form` come back from the text, and the form read from it writes the same
/// text again (it may differ from `form` where both write the same, as padding that is not
/// needed).
fn comes_back(binary: &[u8], form: Form) -> Result<(), TestCaseError> {
    let text = encode(binary, form);
    let (read_form, back) = read(&text).ok_or_else(|| TestCaseError::fail("not read"))?;
    prop_assert_eq!(&back, binary);
    prop_assert_eq!(encode(&back, read_form), text);
    Ok(())
}

/// Any form, in lines of 4 to 99 characters (an image of 264 bytes then has three lines or
/// more).
fn form() -> impl Strategy<Value = Form> {
    let lines = proptest::option::of((4_usize..100, any::<bool>(), any::<bool>()));
    (any::<bool>(), any::<bool>(), any::<bool>(), lines).prop_map(
        |(url, padded, escaped_slash, lines)| Form {
            url,
            padded,
            escaped_slash,
            lines: lines.map(|(width, crlf, trailing)| wrapped(width, crlf, trailing)),
        },
    )
}

/// Any bytes, at least one.
fn bytes() -> impl Strategy<Value = Vec<u8>> {
    proptest::collection::vec(any::<u8>(), 1..300)
}

proptest! {
    #[test]
    fn padded_base64_comes_back(binary in bytes()) {
        comes_back(&binary, PLAIN)?;
    }

    #[test]
    fn base64_without_padding_comes_back(binary in bytes()) {
        comes_back(&binary, Form { padded: false, ..PLAIN })?;
    }

    #[test]
    fn base64_of_the_url_alphabet_comes_back(binary in bytes(), padded in any::<bool>()) {
        comes_back(&binary, Form { url: true, padded, ..PLAIN })?;
    }

    #[test]
    fn base64_with_escaped_slashes_comes_back(binary in bytes()) {
        comes_back(&binary, Form { escaped_slash: true, ..PLAIN })?;
    }

    #[test]
    fn base64_in_lines_comes_back(
        binary in bytes(),
        width in 1_usize..100,
        crlf in any::<bool>(),
        trailing in any::<bool>(),
    ) {
        comes_back(&binary, Form { lines: Some(wrapped(width, crlf, trailing)), ..PLAIN })?;
    }

    /// Any text with escapes, images and other base64 in it, written in any form, comes back
    /// from its streams.
    #[test]
    fn a_string_with_images_comes_back(
        pieces in proptest::collection::vec(
            prop_oneof![
                "[ -~]{0,20}".prop_map(String::into_bytes),
                prop::sample::select(vec![&b"\\/"[..], b"\\n", b"\\r\\n", b"\\\\"])
                    .prop_map(<[u8]>::to_vec),
                (0_usize..3, 0_usize..4, form()).prop_map(|(head, copies, form)| {
                    let head: &[u8] = [&b"\x89PNG\r\n\x1a\n"[..], b"\xff\xd8\xff", b"plain"][head];
                    encode(&file(head, copies), form)
                }),
            ],
            0..8,
        ),
    ) {
        let mut written = b"\"".to_vec();
        for piece in pieces {
            written.extend(piece);
        }
        written.push(b'"');
        let runs = find(&written);
        prop_assert_eq!(through_streams(&written, &runs), written);
    }

    /// An image between spaces is found in every form, also in lines.
    #[test]
    fn an_image_is_found_in_every_form(head in 0_usize..4, form in form()) {
        let heads: [&[u8]; 4] = [b"\x89PNG\r\n\x1a\n", b"\xff\xd8\xff\xe0", b"GIF89a", b"RIFF\0\0\0\0WEBPVP8 "];
        let image = file(heads[head], 1);
        let text = String::from_utf8(encode(&image, form)).unwrap();
        let written = value("x ", &format!("{text} y"));
        let runs = find(&written);
        prop_assert_eq!(runs.len(), 1);
        prop_assert_eq!(&runs[0].binary, &image);
        prop_assert_eq!(through_streams(&written, &runs), written);
    }
}
